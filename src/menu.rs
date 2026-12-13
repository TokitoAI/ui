//! Menu building blocks: rows, separators and section labels for a
//! [`popup_menu`](crate::components::popup_menu), plus the small org mark the
//! account menu uses.
//!
//! A menu row is 30 pt tall with no spacing between rows; a separator is a
//! full-bleed hairline with 4 pt above and below; a section label is sentence
//! case, not the upper-case table-header caption.

use crate::components::hover_t;
use crate::theme::{
    elided_weighted_galley, text_format, weighted_galley, W_MEDIUM, W_REGULAR, W_SEMIBOLD,
};
use crate::{icons, Tokens};
use egui::{pos2, vec2, Align2, Color32, CornerRadius, Rect, Response, Sense, Stroke, Ui};

/// Height of a [`menu_row`].
pub const MENU_ROW_H: f32 = 30.0;
/// Side padding of a [`menu_row`].
const ROW_PAD: f32 = 8.0;
/// Icon size in a [`menu_row`].
const ROW_ICON: f32 = 16.0;
/// Gap between a row's icon (or mark) and its label.
const ROW_GAP: f32 = 10.0;

/// What a [`menu_row`] shows.
#[derive(Clone, Copy, Debug)]
pub struct MenuRow<'a> {
    /// A Phosphor glyph ([`icons::ph`]) in `text_2`.
    pub icon: Option<&'a str>,
    /// An org-style initial drawn as an [`org_mark`] instead of an icon.
    pub mark: Option<&'a str>,
    pub label: &'a str,
    /// A muted keyboard-shortcut hint, right-aligned. Empty paints nothing.
    pub hint: &'a str,
    /// A check mark in `accent` at the right edge (the active choice).
    pub checked: bool,
    /// Whether the row reacts to the pointer. A display-only row (an org that
    /// cannot be switched to yet) has no hover and no click.
    pub interactive: bool,
}

impl Default for MenuRow<'_> {
    fn default() -> Self {
        Self {
            icon: None,
            mark: None,
            label: "",
            hint: "",
            checked: false,
            interactive: true,
        }
    }
}

/// A 30 pt menu row. Rest: no fill. Hover or keyboard focus: `row_hover`.
/// Pressed: `row_selected`. Disabled (inside `add_enabled_ui(false, …)`):
/// `text_disabled` and no hover. Returns the row's [`Response`]; test
/// `.clicked()`.
pub fn menu_row(ui: &mut Ui, t: &Tokens, row: MenuRow<'_>) -> Response {
    let sense = if row.interactive {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), MENU_ROW_H), sense);
    let enabled = ui.is_enabled();
    response.widget_info(|| {
        egui::WidgetInfo::labeled(
            if row.interactive {
                egui::WidgetType::Button
            } else {
                egui::WidgetType::Label
            },
            enabled,
            row.label,
        )
    });
    let live = row.interactive && enabled;
    let hv = hover_t(
        ui,
        response.id,
        live && (response.hovered() || response.has_focus()),
    );
    let fill = if live && response.is_pointer_button_down_on() {
        t.row_selected
    } else {
        t.row_hover.gamma_multiply(hv)
    };
    if fill.a() > 0 {
        ui.painter().rect_filled(rect, t.rounding_sm(), fill);
    }

    let ink = if enabled { t.text } else { t.text_disabled };
    let icon_ink = if enabled { t.text_2 } else { t.text_disabled };
    let cy = rect.center().y;
    let mut x = rect.left() + ROW_PAD;
    if let Some(glyph) = row.icon {
        ui.painter().text(
            pos2(x + ROW_ICON / 2.0, cy),
            Align2::CENTER_CENTER,
            glyph,
            icons::font(ROW_ICON),
            icon_ink,
        );
        x += ROW_ICON + ROW_GAP;
    } else if let Some(initial) = row.mark {
        paint_org_mark(
            ui,
            t,
            Rect::from_center_size(pos2(x + 9.0, cy), vec2(18.0, 18.0)),
            &initial_of(initial),
        );
        x += 18.0 + ROW_GAP;
    }
    let mut right = rect.right() - ROW_PAD;
    if row.checked {
        ui.painter().text(
            pos2(right, cy),
            Align2::RIGHT_CENTER,
            icons::ph::CHECK,
            icons::font(ROW_ICON),
            t.accent,
        );
        right -= ROW_ICON + ROW_GAP;
    }
    if !row.hint.is_empty() {
        let mut fmt = text_format(
            12.0,
            if enabled { t.text_3 } else { t.text_disabled },
            W_REGULAR,
        );
        fmt.extra_letter_spacing = 0.5;
        let g = ui.fonts_mut(|f| {
            f.layout_job(egui::text::LayoutJob::single_section(
                row.hint.to_owned(),
                fmt,
            ))
        });
        let w = g.size().x;
        ui.painter()
            .galley(pos2(right - w, cy - g.size().y / 2.0), g, t.text_3);
        right -= w + ROW_GAP;
    }
    // The label gets what is left of the row (it ends in "…" when cut).
    let g = elided_weighted_galley(
        ui,
        row.label,
        13.0,
        W_REGULAR,
        Color32::PLACEHOLDER,
        right - x,
    );
    ui.painter().galley(pos2(x, cy - g.size().y / 2.0), g, ink);
    if live && response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response
}

/// A full-bleed 1 px `border` hairline with 4 pt above and below (9 pt in
/// all). It runs into the menu's 4 pt padding, as a separator does in a
/// shadcn/ui dropdown, so it spans the whole card.
pub fn menu_separator(ui: &mut Ui, t: &Tokens) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 9.0), Sense::hover());
    let y = rect.center().y.floor() + 0.5;
    ui.painter().hline(
        (rect.left() - 4.0)..=(rect.right() + 4.0),
        y,
        Stroke::new(1.0, t.border),
    );
}

/// A menu section label: sentence case, 11.5 / 500 in `text_3` (6 above,
/// 4 below, 8 in from the left). Not [`caption_label`](crate::components::caption_label),
/// which is the upper-case table-header style.
pub fn menu_label(ui: &mut Ui, t: &Tokens, text: &str) {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0), Sense::hover());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Label, true, text));
    let g = weighted_galley(ui, text, 11.5, W_MEDIUM, Color32::PLACEHOLDER);
    ui.painter()
        .galley(pos2(rect.left() + ROW_PAD, rect.top() + 6.0), g, t.text_3);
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
        CornerRadius::same((side * 0.28).round() as u8),
        t.accent_2_soft,
    );
    let ink = if t.dark {
        crate::lerp_color(t.accent_2, Color32::WHITE, 0.55)
    } else {
        t.accent_2
    };
    let g = weighted_galley(ui, initial, (side * 0.58).round(), W_SEMIBOLD, ink);
    ui.painter().galley(rect.center() - g.size() / 2.0, g, ink);
}

/// A wrapping note inside a menu: 12 in `text_2`, 8 in from the sides, 4 above
/// and below. For the reason a row is missing or disabled; a [`menu_row`] cuts
/// a long label instead.
pub fn menu_note(ui: &mut Ui, t: &Tokens, text: &str) {
    let width = (ui.available_width() - ROW_PAD * 2.0).max(40.0);
    let mut job = egui::text::LayoutJob::single_section(
        text.to_owned(),
        text_format(12.0, t.text_2, W_REGULAR),
    );
    job.wrap.max_width = width;
    let g = ui.fonts_mut(|f| f.layout_job(job));
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), g.size().y + 8.0), Sense::hover());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Label, true, text));
    ui.painter()
        .galley(pos2(rect.left() + ROW_PAD, rect.top() + 4.0), g, t.text_2);
}
