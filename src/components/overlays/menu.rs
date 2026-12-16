//! Menu building blocks: rows, separators and section labels for a
//! [`popup_menu`](crate::components::popup_menu), plus the small org mark the
//! account menu uses.
//!
//! A menu row is 30 pt tall with no spacing between rows; a separator is a
//! full-bleed hairline with 4 pt above and below; a section label is sentence
//! case, not the upper-case table-header caption.

use crate::theme::{
    elided_weighted_galley, text_format, weighted_galley, W_MEDIUM, W_REGULAR, W_SEMIBOLD,
};
use crate::{icons, Tokens};
use egui::{pos2, vec2, Align2, Color32, CornerRadius, Rect, Response, Sense, Stroke, Ui};
use std::hash::Hash;

/// Height of a [`menu_row`].
pub const MENU_ROW_H: f32 = crate::tokens::metrics::MENU_ROW_H;

/// What a [`menu_row`] shows.
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
#[must_use]
pub struct MenuRow<'a> {
    /// A Phosphor glyph ([`icons::ph`]) in `text_2`.
    pub icon: Option<&'a str>,
    /// An org-style initial drawn as an [`org_mark`] instead of an icon.
    pub mark: Option<&'a str>,
    /// Leave an empty icon slot, so the label lines up with iconed rows.
    pub indent: bool,
    pub label: &'a str,
    /// A muted keyboard-shortcut hint, right-aligned. Empty paints nothing.
    pub hint: &'a str,
    /// A check mark in `accent` at the right edge (the active choice).
    pub checked: bool,
    /// Whether the row reacts to the pointer. A display-only row (an org that
    /// cannot be switched to yet) has no hover and no click.
    pub interactive: bool,
    /// A 16 pt plan icon in the icon slot (the account menu's plan line).
    #[cfg(feature = "studio")]
    pub plan: Option<crate::brand::PlanIcon>,
    /// The hint as a status, not a shortcut: 12 in this colour with no
    /// tracking ("412 credits left" in `text_2`, "Payment failed" in `danger`).
    pub hint_ink: Option<Color32>,
    /// A 12 pt spinner before the hint ("Activating…").
    pub hint_spinner: bool,
}

impl Default for MenuRow<'_> {
    fn default() -> Self {
        Self {
            icon: None,
            mark: None,
            indent: false,
            label: "",
            hint: "",
            checked: false,
            interactive: true,
            #[cfg(feature = "studio")]
            plan: None,
            hint_ink: None,
            hint_spinner: false,
        }
    }
}

/// What the rows of the menu being built measured, and the width it was built at.
#[derive(Clone, Copy, Debug)]
struct MenuMeasure {
    /// The widest natural row width seen so far this frame.
    widest: f32,
    /// The content width this frame was laid out at.
    used: f32,
}

fn menu_measure_id() -> egui::Id {
    egui::Id::unique("tokito_ui_menu_measure")
}

fn menu_changed_key(popup: egui::Id) -> egui::Id {
    popup.with("tokito_ui_menu_changed")
}

fn menu_widest_key(popup: egui::Id) -> egui::Id {
    popup.with("tokito_ui_menu_widest")
}

/// Start the content of the popup `popup` whose least content width is
/// `inner_w`. The menu is laid out at the widest row of the *previous* frame,
/// clamped to `inner_w..=420`, so it grows for a long label, shrinks when the
/// label goes, and is the same width from the first frame it is drawn (no
/// frame at the old size). A width remembered from a popup that has since
/// closed is dropped. Pair with [`menu_end`].
pub(crate) fn menu_begin(ui: &mut Ui, popup: egui::Id, inner_w: f32) {
    ui.data_mut(|d| d.insert_temp(popup.with("navigation"), Vec::<(egui::Id, String)>::new()));
    ui.data_mut(|d| d.insert_temp(egui::Id::unique("tokito_ui.current_menu"), popup));
    let ctx = ui.ctx().clone();
    let now = ctx.cumulative_pass_nr();
    let prev = ctx
        .data(|d| d.get_temp::<(f32, u64)>(menu_widest_key(popup)))
        .filter(|(_, pass)| now.saturating_sub(*pass) <= 2)
        .map_or(0.0, |(w, _)| w);
    let used = prev.clamp(inner_w, row_cap(&ctx, inner_w));
    ui.set_width(used);
    ctx.data_mut(|d| d.insert_temp(menu_measure_id(), MenuMeasure { widest: 0.0, used }));
}

/// Reserve the viewport gutters and menu frame before capping a row.
fn row_cap(ctx: &egui::Context, inner_w: f32) -> f32 {
    let t = crate::theme::tokens(ctx);
    t.sizes
        .panel_width
        .min(ctx.content_rect().width() - 2.0 * (t.spacing.s2 + t.spacing.s1 + t.sizes.stroke))
        .max(inner_w)
}

/// Finish the popup `popup` started with [`menu_begin`]: remember the widest
/// row for the next frame. When the width it would now use differs from the
/// width this frame used, redo the pass at the new width (`request_discard`),
/// so the first frame anyone sees is already right: a reopened popup is
/// positioned from its stored size, and a frame drawn at the old width would
/// show a cut label, or stick out past a right-aligned trigger. If egui will not
/// redo the pass (its last allowed one), ask for another frame instead.
pub(crate) fn menu_end(ui: &mut Ui, popup: egui::Id, inner_w: f32) {
    let rows = ui.data_mut(|d| {
        d.remove::<egui::Id>(egui::Id::unique("tokito_ui.current_menu"));
        d.get_temp::<Vec<(egui::Id, String)>>(popup.with("navigation"))
            .unwrap_or_default()
    });
    if let Some(index) = ui
        .memory(|m| m.focused())
        .and_then(|id| rows.iter().position(|r| r.0 == id))
    {
        let labels: Vec<_> = rows.iter().map(|r| r.1.as_str()).collect();
        if let Some(next) = crate::keyboard::Roving::new(crate::keyboard::Axis::Vertical)
            .navigate_labels(ui.ctx(), popup, &labels, index)
        {
            ui.memory_mut(|m| m.request_focus(rows[next].0));
        }
    }
    let ctx = ui.ctx().clone();
    let Some(m) = ctx.data_mut(|d| {
        let m = d.get_temp::<MenuMeasure>(menu_measure_id());
        d.remove::<MenuMeasure>(menu_measure_id());
        m
    }) else {
        return;
    };
    let mut want = m.widest.clamp(inner_w, row_cap(&ctx, inner_w));
    let now = ctx.cumulative_pass_nr();
    // Two menus sharing one id in one pass (two triggers) agree on the wider.
    ctx.data_mut(|d| {
        if let Some((w, pass)) = d.get_temp::<(f32, u64)>(menu_widest_key(popup)) {
            if pass == now {
                want = want.max(w);
            }
        }
        d.insert_temp(menu_widest_key(popup), (want, now));
    });
    if (want - m.used).abs() > 0.5 {
        // A width that flips back on the very next pass (a label that changes
        // with every pass) would redo forever: change it at most once in two
        // passes, and keep the width in use meanwhile.
        let last = ctx
            .data(|d| d.get_temp::<u64>(menu_changed_key(popup)))
            .unwrap_or(0);
        if last != 0 && now.saturating_sub(last) <= 1 {
            ctx.data_mut(|d| d.insert_temp(menu_widest_key(popup), (m.used, now)));
            return;
        }
        ctx.data_mut(|d| d.insert_temp(menu_changed_key(popup), now));
        if want > m.used {
            // Size the area at the new width now, so the redone pass is placed for it.
            ui.set_min_width(want);
        }
        ctx.request_discard("menu width");
        if !ctx.will_discard() {
            ctx.request_repaint();
        }
    }
}

/// Record a row's natural width for the menu being built, if any.
fn menu_measure(ctx: &egui::Context, natural: f32) {
    ctx.data_mut(|d| {
        if let Some(m) = d.get_temp::<MenuMeasure>(menu_measure_id()) {
            let widest = m.widest.max(natural);
            d.insert_temp(menu_measure_id(), MenuMeasure { widest, ..m });
        }
    });
}

/// A 30 pt menu row. Rest: no fill. Hover or keyboard focus: `row_hover`.
/// Pressed: `row_selected`. Disabled (inside `add_enabled_ui(false, …)`):
/// `text_disabled` and no hover. Returns the row's [`Response`]; test
/// `.clicked()`.
///
/// A row reports its natural width to the popup around it, which is that
/// wide from the next frame (up to its cap); past the cap a label is cut with
/// "…" and shown in full on hover.
pub fn menu_row(ui: &mut Ui, t: &Tokens, row: MenuRow<'_>) -> Response {
    let sense = if row.interactive {
        Sense::click()
    } else {
        Sense::hover()
    };
    let enabled = ui.is_enabled();
    let label_g = weighted_galley(
        ui,
        row.label,
        t.typography.label,
        W_REGULAR,
        Color32::PLACEHOLDER,
    );
    let hint_g = (!row.hint.is_empty()).then(|| {
        let mut fmt = text_format(
            t.typography.small,
            match (enabled, row.hint_ink) {
                (false, _) => t.colors.disabled_foreground,
                (true, Some(ink)) => ink,
                (true, None) => t.colors.muted_foreground,
            },
            W_REGULAR,
        );
        if row.hint_ink.is_none() {
            fmt.extra_letter_spacing = 0.5;
        }
        ui.fonts_mut(|f| {
            f.layout_job(egui::text::LayoutJob::single_section(
                row.hint.to_owned(),
                fmt,
            ))
        })
    });
    // An icon and an org mark take the same slot.
    #[cfg(feature = "studio")]
    let has_plan = row.plan.is_some();
    #[cfg(not(feature = "studio"))]
    let has_plan = false;
    let lead_w = if row.icon.is_some() || row.mark.is_some() || has_plan || row.indent {
        t.sizes.icon_md + t.spacing.s2_5
    } else {
        0.0
    };
    let spin_w = if row.hint_spinner {
        t.spacing.s3 + t.spacing.s1_5
    } else {
        0.0
    };
    let natural = t.spacing.s2 * 2.0
        + lead_w
        + label_g.size().x
        + hint_g
            .as_ref()
            .map_or(0.0, |g| t.spacing.s2_5 + g.size().x + spin_w)
        + if row.checked {
            t.spacing.s2_5 + t.sizes.icon_md
        } else {
            0.0
        };
    menu_measure(ui.ctx(), natural);
    let width = ui.available_width();
    let (rect, response) =
        ui.allocate_exact_size(crate::focus::target(t, vec2(width, MENU_ROW_H)), sense);
    crate::focus::ring(ui, &response);
    crate::a11y::describe(
        &response,
        if !row.interactive {
            egui::Role::Label
        } else if row.checked {
            egui::Role::MenuItemRadio
        } else {
            egui::Role::MenuItem
        },
        row.label,
    );
    if row.checked {
        crate::a11y::checked(&response, true);
    }
    if row.hint_spinner {
        crate::a11y::busy(&response);
    }
    if row.interactive && enabled {
        ui.data_mut(|d| {
            if let Some(popup) = d.get_temp::<egui::Id>(egui::Id::unique("tokito_ui.current_menu"))
            {
                d.get_temp_mut_or_default::<Vec<(egui::Id, String)>>(popup.with("navigation"))
                    .push((response.id, row.label.to_owned()));
            }
        });
    }
    let live = row.interactive && enabled;
    // A row reached by the keyboard scrolls into view.
    if live && response.has_focus() {
        let key = egui::Id::unique("tokito_ui_menu_row_focus_scrolled");
        let now = ui.ctx().cumulative_pass_nr();
        let last = ui.data(|d| d.get_temp::<(egui::Id, u64)>(key));
        if last.is_none_or(|(id, pass)| id != response.id || now.saturating_sub(pass) > 2) {
            response.scroll_to_me(None);
        }
        ui.data_mut(|d| d.insert_temp(key, (response.id, now)));
    }
    let hv = crate::motion::hover(
        ui,
        response.id,
        live && (response.hovered() || response.has_focus()),
    );
    let fill = if live && response.is_pointer_button_down_on() {
        t.colors.row_selected
    } else {
        t.colors.row_hover.gamma_multiply(hv)
    };
    if fill.a() > 0 {
        ui.painter().rect_filled(rect, t.radius.rounding_sm(), fill);
    }

    let ink = if enabled {
        t.colors.foreground
    } else {
        t.colors.disabled_foreground
    };
    let icon_ink = if enabled {
        t.colors.subtle_foreground
    } else {
        t.colors.disabled_foreground
    };
    let cy = rect.center().y;
    let mut x = rect.left() + t.spacing.s2;
    if let Some(glyph) = row.icon {
        ui.painter().text(
            pos2(x + t.sizes.icon_md / 2.0, cy),
            Align2::CENTER_CENTER,
            glyph,
            icons::font(t.sizes.icon_md),
            icon_ink,
        );
        x += t.sizes.icon_md + t.spacing.s2_5;
    } else if has_plan {
        #[cfg(feature = "studio")]
        crate::brand::paint_plan_icon(
            ui,
            t,
            row.plan.expect("plan slot"),
            Rect::from_center_size(
                pos2(x + t.sizes.icon_md / 2.0, cy),
                vec2(t.sizes.icon_md, t.sizes.icon_md),
            ),
        );
        x += t.sizes.icon_md + t.spacing.s2_5;
    } else if let Some(initial) = row.mark {
        // The 18 pt mark sits in the same 16 pt slot as an icon, so labels line up.
        paint_org_mark(
            ui,
            t,
            Rect::from_center_size(
                pos2(x + t.sizes.icon_md / 2.0, cy),
                vec2(t.sizes.icon_button, t.sizes.icon_button),
            ),
            &initial_of(initial),
        );
        x += t.sizes.icon_md + t.spacing.s2_5;
    } else if row.indent {
        x += t.sizes.icon_md + t.spacing.s2_5;
    }
    let mut right = rect.right() - t.spacing.s2;
    if row.checked {
        ui.painter().text(
            pos2(right, cy),
            Align2::RIGHT_CENTER,
            icons::ph::CHECK,
            icons::font(t.sizes.icon_md),
            t.colors.primary,
        );
        right -= t.sizes.icon_md + t.spacing.s2_5;
    }
    if let Some(g) = hint_g {
        let w = g.size().x;
        let ink = row.hint_ink.unwrap_or(t.colors.muted_foreground);
        ui.painter()
            .galley(pos2(right - w, cy - g.size().y / 2.0), g, ink);
        right -= w;
        if row.hint_spinner {
            crate::components::paint_spinner(
                ui,
                pos2(right - t.spacing.s1_5 - t.spacing.s1_5, cy),
                t.spacing.s3,
                t.colors.primary,
            );
            right -= spin_w;
        }
        right -= t.spacing.s2_5;
    }
    // The label gets what is left of the row (it ends in "…" when cut).
    let room = right - x;
    let cut = label_g.size().x > room + 0.5;
    let g = if cut {
        elided_weighted_galley(
            ui,
            row.label,
            t.typography.label,
            W_REGULAR,
            Color32::PLACEHOLDER,
            room,
        )
    } else {
        label_g
    };
    ui.painter().galley(pos2(x, cy - g.size().y / 2.0), g, ink);
    if live && response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if cut {
        return response.on_hover_text(row.label);
    }
    response
}

/// A full-bleed 1 px `border` hairline with 4 pt above and below (9 pt in
/// all). It runs into the menu's 4 pt padding, as a separator does in a
/// shadcn/ui dropdown, so it spans the whole card.
pub fn menu_separator(ui: &mut Ui, t: &Tokens) {
    let (rect, _) = ui.allocate_exact_size(
        vec2(ui.available_width(), t.spacing.s2 + t.sizes.stroke),
        Sense::hover(),
    );
    let y = rect.center().y.floor() + 0.5;
    ui.painter().hline(
        (rect.left() - t.spacing.s1)..=(rect.right() + t.spacing.s1),
        y,
        Stroke::new(t.sizes.stroke, t.colors.border),
    );
}

/// A menu section label: sentence case, 11.5 / 500 in `text_3` (6 above,
/// 4 below, 8 in from the left). Not [`caption_label`](crate::components::caption_label),
/// which is the upper-case table-header style.
pub fn menu_label(ui: &mut Ui, t: &Tokens, text: &str) {
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), t.spacing.s5), Sense::hover());
    response.widget_info(|| crate::a11y::labelled(egui::Role::Label, true, text));
    let g = weighted_galley(
        ui,
        text,
        t.typography.detail,
        W_MEDIUM,
        Color32::PLACEHOLDER,
    );
    menu_measure(ui.ctx(), g.size().x + t.spacing.s2 * 2.0);
    ui.painter().galley(
        pos2(rect.left() + t.spacing.s2, rect.top() + t.spacing.s1_5),
        g,
        t.colors.muted_foreground,
    );
}

/// A small rounded square carrying the initial of an organization, `side`
/// pt wide (18 in a menu row): `accent_2_soft` fill with a lightened
/// `accent_2` initial. Public so an org switcher can reuse it.
pub fn org_mark(ui: &mut Ui, t: &Tokens, name: &str, side: f32) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(side, side), Sense::hover());
    paint_org_mark_sized(ui, t, rect, &initial_of(name), side);
    response
}

/// The upper-case first letter of `name`, or `?`.
fn initial_of(name: &str) -> String {
    name.trim()
        .chars()
        .next()
        .map(|c| c.to_uppercase().collect())
        .unwrap_or_else(|| "?".into())
}

fn paint_org_mark(ui: &Ui, t: &Tokens, rect: Rect, initial: &str) {
    paint_org_mark_sized(ui, t, rect, initial, rect.width());
}

fn paint_org_mark_sized(ui: &Ui, t: &Tokens, rect: Rect, initial: &str, side: f32) {
    ui.painter().rect_filled(
        rect,
        CornerRadius::same((side * t.sizes.org_mark_radius_ratio).round() as u8),
        t.colors.accent_soft,
    );
    let ink = t.colors.org_mark;
    let g = weighted_galley(
        ui,
        initial,
        (side * t.sizes.org_mark_text_ratio).round(),
        W_SEMIBOLD,
        ink,
    );
    ui.painter().galley(rect.center() - g.size() / 2.0, g, ink);
}

/// A wrapping note inside a menu: 12 in `text_2`, 8 in from the sides, 4 above
/// and below. For the reason a row is missing or disabled; a [`menu_row`] cuts
/// a long label instead.
pub fn menu_note(ui: &mut Ui, t: &Tokens, text: &str) {
    let width = (ui.available_width() - t.spacing.s2 * 2.0).max(t.spacing.s7);
    let mut job = egui::text::LayoutJob::single_section(
        text.to_owned(),
        text_format(t.typography.small, t.colors.subtle_foreground, W_REGULAR),
    );
    job.wrap.max_width = width;
    let g = ui.fonts_mut(|f| f.layout_job(job));
    let (rect, response) = ui.allocate_exact_size(
        vec2(ui.available_width(), g.size().y + t.spacing.s2),
        Sense::hover(),
    );
    response.widget_info(|| crate::a11y::labelled(egui::Role::Label, true, text));
    ui.painter().galley(
        pos2(rect.left() + t.spacing.s2, rect.top() + t.spacing.s1),
        g,
        t.colors.subtle_foreground,
    );
}

/// How tall a [`menu_scroll`] list is: 7.5 rows, so a half row shows and the
/// list reads as scrollable.
pub const MENU_SCROLL_H: f32 = crate::tokens::metrics::MENU_SCROLL_H;

/// A scrolling list of menu rows, [`MENU_SCROLL_H`] tall at most. Its
/// scrollbar shows at rest (egui's floating bar is invisible until the pointer
/// nears it): a thin `border_strong` handle on the menu's `card`, `text_3` on
/// hover. `id_source` keys the scroll position.
pub fn menu_scroll<R>(
    ui: &mut Ui,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    add_rows: impl FnOnce(&mut Ui) -> R,
) -> R {
    menu_scroll_with(
        ui,
        t,
        id_source,
        egui::scroll_area::ScrollBarVisibility::AlwaysVisible,
        add_rows,
    )
}

/// [`menu_scroll`] whose bar shows only when the rows do not fit, so a short
/// list is as wide as its rows (a [`select`](crate::components::select)).
pub(crate) fn menu_scroll_when_needed<R>(
    ui: &mut Ui,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    add_rows: impl FnOnce(&mut Ui) -> R,
) -> R {
    menu_scroll_with(
        ui,
        t,
        id_source,
        egui::scroll_area::ScrollBarVisibility::VisibleWhenNeeded,
        add_rows,
    )
}

fn menu_scroll_with<R>(
    ui: &mut Ui,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    visibility: egui::scroll_area::ScrollBarVisibility,
    add_rows: impl FnOnce(&mut Ui) -> R,
) -> R {
    ui.scope(|ui| {
        ui.spacing_mut().scroll = egui::style::ScrollStyle {
            dormant_handle_opacity: 0.8,
            dormant_background_opacity: 0.0,
            ..egui::style::ScrollStyle::thin()
        };
        let w = &mut ui.visuals_mut().widgets;
        w.inactive.bg_fill = t.colors.border_strong;
        w.hovered.bg_fill = t.colors.muted_foreground;
        w.active.bg_fill = t.colors.muted_foreground;
        egui::ScrollArea::vertical()
            .id_salt(id_source)
            .max_height(MENU_SCROLL_H)
            .auto_shrink([false, true])
            .scroll_bar_visibility(visibility)
            .show(ui, add_rows)
            .inner
    })
    .inner
}
