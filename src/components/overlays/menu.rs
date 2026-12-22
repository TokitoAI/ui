//! Menu building blocks: rows, separators and section labels for a
//! [`popup_menu`](crate::components::popup_menu), plus the small org mark the
//! account menu uses.
//!
//! A menu row is 30 pt tall with no spacing between rows; a separator is a
//! full-bleed hairline with 4 pt above and below; a section label is sentence
//! case, not the upper-case table-header caption.
//!
//! ```
//! # egui::__run_test_ui(|ui| {
//! use tokito_ui::menu::{menu_row, menu_separator, MenuRow};
//! let t = tokito_ui::Tokens::dark();
//! let row = MenuRow::new("Settings").icon(tokito_ui::icons::ph::GEAR).hint("⌘,");
//! if menu_row(ui, &t, row).clicked() {
//!     // open the settings
//! }
//! menu_separator(ui, &t);
//! # });
//! ```

pub(crate) use super::menu_nav::{
    begin, clear_menu_focus, menu_end, menu_has_focus, open_sub, request_menu_focus, set_open_sub,
    MenuFocus, MenuOptions, SubSlot,
};
use super::menu_nav::{focus_pass_key, menu_measure, with_frame, RowRef};
use super::menu_ui::MenuLabels;
use crate::components::CheckState;
use crate::theme::{elided_weighted_galley, text_format, weighted_galley};
use crate::{icons, Tokens};
use egui::{
    accesskit::Toggled, pos2, vec2, Align2, Color32, CornerRadius, Id, Rect, Response, Sense,
    Stroke, Ui,
};
use std::hash::Hash;

/// A selection mark drawn in a row's leading slot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum RowToggle {
    /// A checkbox item: a tick, a dash when mixed, nothing when off.
    Checkbox(CheckState),
    /// A radio item: a dot when it is the chosen one.
    Radio(bool),
}

/// What a [`menu_row`] shows.
///
/// Build one with [`MenuRow::new`] and the chained setters, for example
/// `MenuRow::new("Rename").icon(ph::PENCIL).hint("F2")`.
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
#[must_use]
pub struct MenuRow<'a> {
    /// A Phosphor glyph ([`icons::ph`]) in `text_2`.
    pub icon: Option<&'a str>,
    /// An org-style initial drawn as an [`org_mark`] instead of an icon.
    pub mark: Option<&'a str>,
    /// A picture painted in the [`MenuRow::mark`] tile in place of the letter,
    /// with the same size and rounded corners.
    pub mark_picture: Option<&'a crate::components::AvatarPicture>,
    /// Leave an empty icon slot, so the label lines up with iconed rows.
    pub indent: bool,
    /// The row's text. It is also the accessible name and, unless
    /// [`MenuRow::typeahead`] is set, what typeahead matches.
    pub label: &'a str,
    /// A muted second line under the label ("Admin · Pro"). A row with a
    /// caption is `sizes.menu_row_caption_height` tall. Empty paints nothing.
    pub caption: &'a str,
    /// A muted keyboard-shortcut hint, right-aligned. Empty paints nothing.
    pub hint: &'a str,
    /// A check mark in `primary` at the right edge (the active choice).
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
    /// Paint the row in the destructive colour.
    pub destructive: bool,
    /// Dim the row and take it out of the keyboard order. It stays visible.
    pub disabled: bool,
    /// Draw a caret at the end: the row opens a submenu.
    pub submenu: bool,
    /// Keep the hover fill while the submenu it opened is showing.
    pub active: bool,
    /// A checkbox or radio mark in the leading slot.
    pub toggle: Option<RowToggle>,
    /// A click does not close the menu (Radix `onSelect` with `preventDefault`).
    pub keep_open: bool,
    /// What typeahead matches instead of the label (Radix `textValue`).
    pub typeahead: Option<&'a str>,
}

impl Default for MenuRow<'_> {
    fn default() -> Self {
        Self {
            icon: None,
            mark: None,
            mark_picture: None,
            indent: false,
            label: "",
            caption: "",
            hint: "",
            checked: false,
            interactive: true,
            #[cfg(feature = "studio")]
            plan: None,
            hint_ink: None,
            hint_spinner: false,
            destructive: false,
            disabled: false,
            submenu: false,
            active: false,
            toggle: None,
            keep_open: false,
            typeahead: None,
        }
    }
}

impl<'a> MenuRow<'a> {
    /// A plain row with `label`.
    pub fn new(label: &'a str) -> Self {
        Self {
            label,
            ..Self::default()
        }
    }
    /// A Phosphor glyph before the label.
    pub fn icon(mut self, glyph: &'a str) -> Self {
        self.icon = Some(glyph);
        self
    }
    /// An [`org_mark`]-style initial instead of an icon.
    pub fn mark(mut self, name: &'a str) -> Self {
        self.mark = Some(name);
        self
    }
    /// A picture in the mark tile instead of the letter. Needs [`MenuRow::mark`].
    pub fn mark_picture(mut self, picture: Option<&'a crate::components::AvatarPicture>) -> Self {
        self.mark_picture = picture;
        self
    }
    /// Leave the icon slot empty so the label lines up with iconed rows.
    pub fn indent(mut self, yes: bool) -> Self {
        self.indent = yes;
        self
    }
    /// A muted second line under the label, in the detail size.
    pub fn caption(mut self, caption: &'a str) -> Self {
        self.caption = caption;
        self
    }
    /// A muted shortcut hint at the end.
    pub fn hint(mut self, hint: &'a str) -> Self {
        self.hint = hint;
        self
    }
    /// Show the tick for the active choice.
    pub fn checked(mut self, yes: bool) -> Self {
        self.checked = yes;
        self
    }
    /// Whether the row reacts to the pointer and keyboard.
    pub fn interactive(mut self, yes: bool) -> Self {
        self.interactive = yes;
        self
    }
    /// The hint as a status in `ink`.
    pub fn hint_ink(mut self, ink: Color32) -> Self {
        self.hint_ink = Some(ink);
        self
    }
    /// A spinner before the hint.
    pub fn hint_spinner(mut self, yes: bool) -> Self {
        self.hint_spinner = yes;
        self
    }
    /// A plan icon in the icon slot.
    #[cfg(feature = "studio")]
    pub fn plan(mut self, plan: crate::brand::PlanIcon) -> Self {
        self.plan = Some(plan);
        self
    }
    /// Paint the row in the destructive colour.
    pub fn destructive(mut self, yes: bool) -> Self {
        self.destructive = yes;
        self
    }
    /// Dim the row and skip it in keyboard navigation.
    pub fn disabled(mut self, yes: bool) -> Self {
        self.disabled = yes;
        self
    }
    /// Draw the submenu caret.
    pub fn submenu(mut self, yes: bool) -> Self {
        self.submenu = yes;
        self
    }
    /// A checkbox or radio mark in the leading slot.
    pub fn toggle(mut self, toggle: RowToggle) -> Self {
        self.toggle = Some(toggle);
        self
    }
    /// A click leaves the menu open.
    pub fn keep_open(mut self, yes: bool) -> Self {
        self.keep_open = yes;
        self
    }
    /// What typeahead matches instead of the label.
    pub fn typeahead_label(mut self, text: &'a str) -> Self {
        self.typeahead = Some(text);
        self
    }
}

/// A 30 pt menu row. Rest: no fill. Hover or keyboard focus: `row_hover`.
/// Pressed: `row_selected`. Disabled (inside `add_enabled_ui(false, …)` or
/// [`MenuRow::disabled`]): `text_disabled`, no hover, and out of the keyboard
/// order. Returns the row's [`Response`]; test `.clicked()`.
///
/// A row reports its natural width to the popup around it, which is that
/// wide from the next frame (up to its cap); past the cap a label is cut with
/// "…" and shown in full on hover.
///
/// # Keyboard
///
/// Inside a menu a row joins the menu's keyboard order unless it is
/// [`MenuRow::disabled`], not [`MenuRow::interactive`] or inside a disabled
/// `Ui`. Up and Down, Home, End, Page Up, Page Down and typeahead move focus
/// between rows (see [`popup_menu`](crate::components::popup_menu)). A row
/// that takes focus scrolls into view. A click, or Enter or Space while the
/// row is focused, activates it and closes the menu unless the row is
/// [`MenuRow::keep_open`] or a [`MenuRow::submenu`] row.
///
/// # Accessibility
///
/// The role is `MenuItemCheckBox` for a checkbox toggle, `MenuItemRadio` for a
/// radio toggle or a [`MenuRow::checked`] row, `Label` for a row that is not
/// interactive, else `MenuItem`. The name is the label, followed by
/// `, caption` when there is a caption. Checkbox, radio and checked rows
/// report their toggled state (`Mixed` for a mixed checkbox). A submenu row
/// reports a menu popup, a disabled row reports disabled and a row with a
/// spinner reports busy.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use tokito_ui::menu::{menu_row, MenuRow};
/// use tokito_ui::icons::ph;
/// let t = tokito_ui::Tokens::dark();
/// let r = menu_row(ui, &t, MenuRow::new("Rename").icon(ph::PENCIL).hint("F2"));
/// if r.clicked() {
///     // rename
/// }
/// # });
/// ```
pub fn menu_row(ui: &mut Ui, t: &Tokens, row: MenuRow<'_>) -> Response {
    let ctx = ui.ctx().clone();
    let enabled = ui.is_enabled() && !row.disabled;
    let live = row.interactive && enabled;
    let sense = if row.interactive {
        Sense::click()
    } else {
        Sense::hover()
    };
    let label_g = weighted_galley(
        ui,
        row.label,
        t.typography.label,
        t.typography.weight_regular,
        Color32::PLACEHOLDER,
    );
    let caption_g = (!row.caption.is_empty()).then(|| {
        weighted_galley(
            ui,
            row.caption,
            t.typography.detail,
            t.typography.weight_regular,
            Color32::PLACEHOLDER,
        )
    });
    let text_w = caption_g
        .as_ref()
        .map_or(label_g.size().x, |c| label_g.size().x.max(c.size().x));
    let hint_g = (!row.hint.is_empty()).then(|| {
        let mut fmt = text_format(
            t.typography.small,
            match (enabled, row.hint_ink) {
                (false, _) => t.colors.disabled_foreground,
                (true, Some(ink)) => ink,
                (true, None) => t.colors.muted_foreground,
            },
            t.typography.weight_regular,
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
    let slot = t.sizes.icon_md + t.spacing.s2_5;
    let toggle_w = if row.toggle.is_some() { slot } else { 0.0 };
    let lead_w = toggle_w
        + if row.icon.is_some() || row.mark.is_some() || has_plan || row.indent {
            slot
        } else {
            0.0
        };
    let spin_w = if row.hint_spinner {
        t.spacing.s3 + t.spacing.s1_5
    } else {
        0.0
    };
    let tick_w = if row.checked { slot } else { 0.0 };
    let caret_w = if row.submenu { slot } else { 0.0 };
    let natural = t.spacing.s2 * 2.0
        + lead_w
        + text_w
        + hint_g
            .as_ref()
            .map_or(0.0, |g| t.spacing.s2_5 + g.size().x + spin_w)
        + tick_w
        + caret_w;
    menu_measure(&ctx, natural);
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(
        crate::focus::target(
            t,
            vec2(
                width,
                if caption_g.is_some() {
                    t.sizes.menu_row_caption_height
                } else {
                    t.sizes.menu_row_height
                },
            ),
        ),
        sense,
    );
    describe_row(&response, &row, enabled);
    if row.hint_spinner {
        crate::a11y::busy(&response);
    }
    let hover_moved =
        live && response.hovered() && ctx.input(|i| i.pointer.delta() != vec2(0.0, 0.0));
    let hover_focus = with_frame(&ctx, |f| {
        if live {
            f.rows.push(RowRef {
                id: response.id,
                label: row.typeahead.unwrap_or(row.label).to_owned(),
            });
        }
        if hover_moved {
            f.hovered = Some(response.id);
        }
        f.options.hover_focus
    })
    .unwrap_or(false);
    if live && response.has_focus() {
        let pass = ctx.cumulative_pass_nr();
        ctx.data_mut(|d| d.insert_temp(focus_pass_key(), pass));
    }
    if hover_focus && hover_moved && !response.has_focus() {
        response.request_focus();
    }
    // A row reached by the keyboard scrolls into view.
    if live && response.has_focus() {
        let key = Id::unique("tokito_ui_menu_row_focus_scrolled");
        let now = ctx.cumulative_pass_nr();
        let last = ui.data(|d| d.get_temp::<(Id, u64)>(key));
        if last.is_none_or(|(id, pass)| id != response.id || now.saturating_sub(pass) > 2) {
            response.scroll_to_me(None);
        }
        ui.data_mut(|d| d.insert_temp(key, (response.id, now)));
    }
    let hv = crate::motion::hover(
        ui,
        response.id,
        live && (response.hovered() || response.has_focus() || row.active),
    );
    let hover_fill = if row.destructive {
        t.colors.destructive_soft
    } else {
        t.colors.row_hover
    };
    let fill = if live && response.is_pointer_button_down_on() {
        if row.destructive {
            t.colors.destructive_soft
        } else {
            t.colors.row_selected
        }
    } else {
        hover_fill.gamma_multiply(hv)
    };
    if fill.a() > 0 {
        ui.painter().rect_filled(rect, t.radius.rounding_sm(), fill);
    }
    // Inside the row, so it never crosses the surface border or a separator.
    crate::focus::ring_inset(ui, &response, rect);

    let ink = if !enabled {
        t.colors.disabled_foreground
    } else if row.destructive {
        t.colors.destructive
    } else {
        t.colors.foreground
    };
    let icon_ink = if !enabled {
        t.colors.disabled_foreground
    } else if row.destructive {
        t.colors.destructive
    } else {
        t.colors.subtle_foreground
    };
    let flow = Flow {
        rtl: crate::theme::is_rtl(&ctx),
        rect,
    };
    let cy = rect.center().y;
    let isz = t.sizes.icon_md;
    let mut lead = t.spacing.s2;
    if let Some(toggle) = row.toggle {
        paint_toggle(ui, t, &flow, lead, toggle, ink);
        lead += slot;
    }
    if let Some(glyph) = row.icon {
        ui.painter().text(
            pos2(flow.start(lead, isz) + isz / 2.0, cy),
            Align2::CENTER_CENTER,
            glyph,
            icons::font(isz),
            icon_ink,
        );
        lead += slot;
    } else if has_plan {
        #[cfg(feature = "studio")]
        crate::brand::paint_plan_icon(
            ui,
            t,
            row.plan.expect("plan slot"),
            Rect::from_center_size(pos2(flow.start(lead, isz) + isz / 2.0, cy), vec2(isz, isz)),
        );
        lead += slot;
    } else if let Some(initial) = row.mark {
        // The 18 pt mark sits in the same 16 pt slot as an icon, so labels line up.
        let tile = Rect::from_center_size(
            pos2(flow.start(lead, isz) + isz / 2.0, cy),
            vec2(t.sizes.icon_button, t.sizes.icon_button),
        );
        if let Some(pic) = row.mark_picture {
            paint_org_picture(ui, t, tile, pic);
        } else {
            paint_org_mark(ui, t, tile, &initial_of(initial));
        }
        lead += slot;
    } else if row.indent {
        lead += slot;
    }
    let mut trail = t.spacing.s2;
    if row.submenu {
        let caret = crate::theme::directional_icon(&ctx, icons::ph::CARET_RIGHT);
        // The chevron's ink ends where a shortcut's ink ends, so the two share a
        // column: the glyph's empty advance beyond its ink goes past the edge.
        let galley =
            ui.fonts_mut(|f| f.layout_no_wrap(caret.to_owned(), icons::font(isz), icon_ink));
        let (bearing, anchor) = if flow.rtl {
            (
                galley.rect.left() - galley.mesh_bounds.left(),
                Align2::LEFT_CENTER,
            )
        } else {
            (
                galley.rect.right() - galley.mesh_bounds.right(),
                Align2::RIGHT_CENTER,
            )
        };
        let end = flow.end(trail, 0.0);
        ui.painter().text(
            pos2(end + bearing, cy),
            anchor,
            caret,
            icons::font(isz),
            icon_ink,
        );
        trail += slot;
    }
    if row.checked {
        ui.painter().text(
            pos2(flow.end(trail, isz) + isz / 2.0, cy),
            Align2::CENTER_CENTER,
            icons::ph::CHECK,
            icons::font(isz),
            t.colors.primary,
        );
        trail += slot;
    }
    if let Some(g) = hint_g {
        let w = g.size().x;
        let hint_ink = if enabled {
            row.hint_ink.unwrap_or(t.colors.muted_foreground)
        } else {
            t.colors.disabled_foreground
        };
        ui.painter()
            .galley(pos2(flow.end(trail, w), cy - g.size().y / 2.0), g, hint_ink);
        trail += w;
        if row.hint_spinner {
            let cx = flow.end(trail + t.spacing.s3, t.spacing.s3) + t.spacing.s3 / 2.0;
            crate::components::paint_spinner(ui, t, pos2(cx, cy), t.spacing.s3, t.colors.primary);
            trail += spin_w;
        }
        trail += t.spacing.s2_5;
    }
    // The label gets what is left of the row (it ends in "…" when cut).
    let room = rect.width() - lead - trail;
    let cut = label_g.size().x > room + 0.5;
    let g = if cut {
        elided_weighted_galley(
            ui,
            row.label,
            t.typography.label,
            t.typography.weight_regular,
            Color32::PLACEHOLDER,
            room,
        )
    } else {
        label_g
    };
    let gw = g.size().x;
    if let Some(cg) = caption_g {
        let cg = if cg.size().x > room + 0.5 {
            elided_weighted_galley(
                ui,
                row.caption,
                t.typography.detail,
                t.typography.weight_regular,
                Color32::PLACEHOLDER,
                room,
            )
        } else {
            cg
        };
        let top = cy - (g.size().y + t.spacing.half + cg.size().y) / 2.0;
        let caption_y = top + g.size().y + t.spacing.half;
        let caption_ink = if enabled {
            t.colors.muted_foreground
        } else {
            t.colors.disabled_foreground
        };
        let cw = cg.size().x;
        ui.painter().galley(pos2(flow.start(lead, gw), top), g, ink);
        ui.painter()
            .galley(pos2(flow.start(lead, cw), caption_y), cg, caption_ink);
    } else {
        ui.painter()
            .galley(pos2(flow.start(lead, gw), cy - g.size().y / 2.0), g, ink);
    }
    if live && response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if live
        && response.clicked()
        && !row.keep_open
        && !row.submenu
        && with_frame(&ctx, |f| f.options.close_on_click).unwrap_or(false)
    {
        ui.close();
    }
    if cut {
        return response.on_hover_text(row.label);
    }
    response
}

/// The AccessKit role, name and state of a row.
fn describe_row(response: &Response, row: &MenuRow<'_>, enabled: bool) {
    use egui::Role;
    let role = match (row.interactive, row.toggle, row.checked) {
        (false, ..) => Role::Label,
        (_, Some(RowToggle::Checkbox(_)), _) => Role::MenuItemCheckBox,
        (_, Some(RowToggle::Radio(_)), _) | (_, None, true) => Role::MenuItemRadio,
        _ => Role::MenuItem,
    };
    // The caption is part of the accessible name: AccessKit has no helper
    // here that sets a description.
    if row.caption.is_empty() {
        crate::a11y::describe(response, role, row.label);
    } else {
        crate::a11y::describe(response, role, &format!("{}, {}", row.label, row.caption));
    }
    let toggled = match row.toggle {
        Some(RowToggle::Checkbox(CheckState::On)) | Some(RowToggle::Radio(true)) => {
            Some(Toggled::True)
        }
        Some(RowToggle::Checkbox(CheckState::Mixed)) => Some(Toggled::Mixed),
        Some(_) => Some(Toggled::False),
        None => row.checked.then_some(Toggled::True),
    };
    if let Some(toggled) = toggled {
        crate::a11y::node(response, |n| n.set_toggled(toggled));
    }
    if row.submenu {
        crate::a11y::set_has_popup(&response.ctx, response.id, egui::accesskit::HasPopup::Menu);
    }
    if row.disabled || !enabled {
        crate::a11y::disabled(response);
    }
}

/// Horizontal placement from the start edge of a row, mirrored under RTL.
struct Flow {
    rtl: bool,
    rect: Rect,
}

impl Flow {
    /// Left x of an item `w` wide that sits `off` in from the start edge.
    fn start(&self, off: f32, w: f32) -> f32 {
        if self.rtl {
            self.rect.right() - off - w
        } else {
            self.rect.left() + off
        }
    }
    /// Left x of an item `w` wide that sits `off` in from the end edge.
    fn end(&self, off: f32, w: f32) -> f32 {
        if self.rtl {
            self.rect.left() + off
        } else {
            self.rect.right() - off - w
        }
    }
}

/// The tick, dot or dash of a checkbox or radio item, in the leading slot.
fn paint_toggle(ui: &Ui, t: &Tokens, flow: &Flow, lead: f32, toggle: RowToggle, ink: Color32) {
    let isz = t.sizes.icon_md;
    let centre = pos2(flow.start(lead, isz) + isz / 2.0, flow.rect.center().y);
    let painter = ui.painter();
    match toggle {
        RowToggle::Checkbox(CheckState::On) => {
            painter.text(
                centre,
                Align2::CENTER_CENTER,
                icons::ph::CHECK,
                icons::font(isz),
                ink,
            );
        }
        RowToggle::Checkbox(CheckState::Mixed) => {
            let half = isz / 4.0;
            painter.hline(
                (centre.x - half)..=(centre.x + half),
                centre.y,
                Stroke::new(t.sizes.stroke_heavy, ink),
            );
        }
        RowToggle::Radio(true) => {
            painter.circle_filled(centre, isz / 5.0, ink);
        }
        _ => {}
    }
}

/// A full-bleed 1 pt `border` hairline with 4 pt above and below (9 pt in
/// all). It runs into the menu's 4 pt padding, as a separator does in a
/// shadcn/ui dropdown, so it spans the whole card. It is a non-focusable
/// separator to assistive technology, with a horizontal orientation and the
/// accessible name "Separator" (`MenuLabels::separator`'s default).
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use tokito_ui::menu::{menu_row, menu_separator, MenuRow};
/// let t = tokito_ui::Tokens::dark();
/// menu_row(ui, &t, MenuRow::new("Copy"));
/// menu_separator(ui, &t);
/// menu_row(ui, &t, MenuRow::new("Delete").destructive(true));
/// # });
/// ```
pub fn menu_separator(ui: &mut Ui, t: &Tokens) {
    menu_separator_named(ui, t, &MenuLabels::default().separator);
}

/// [`menu_separator`] with the accessible name `name`.
pub(super) fn menu_separator_named(ui: &mut Ui, t: &Tokens, name: &str) {
    let (rect, response) = ui.allocate_exact_size(
        vec2(ui.available_width(), t.spacing.s2 + t.sizes.stroke),
        Sense::hover(),
    );
    crate::a11y::separator(&response, name, egui::accesskit::Orientation::Horizontal);
    let y = rect.center().y.floor() + 0.5;
    // The line runs out to the surface's padding, but never past the clip the
    // rows live in (a scroll viewport, or a surface with no padding).
    let clip = ui.clip_rect().x_range();
    let from = (rect.left() - t.spacing.s1).max(clip.min);
    let to = (rect.right() + t.spacing.s1).min(clip.max);
    ui.painter().hline(
        from..=to,
        y,
        Stroke::new(t.sizes.stroke, t.colors.surface_edge()),
    );
}

/// A menu section label: sentence case, 11.5 / 500 in `text_3` (6 above,
/// 4 below, 8 in from the start). Not [`caption_label`](crate::components::caption_label),
/// which is the upper-case table-header style.
///
/// It is a label to assistive technology and is not focusable, so arrow keys
/// skip it.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use tokito_ui::menu::{menu_label, menu_row, MenuRow};
/// let t = tokito_ui::Tokens::dark();
/// menu_label(ui, &t, "Workspace");
/// menu_row(ui, &t, MenuRow::new("Invite people"));
/// # });
/// ```
pub fn menu_label(ui: &mut Ui, t: &Tokens, text: &str) {
    label_row(ui, t, text, "", false);
}

/// A [`menu_label`] with a muted, right-aligned keyboard-shortcut `hint`
/// (the shortcut that opens the section). Empty paints nothing. The hint
/// mirrors under RTL.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use tokito_ui::menu::{menu_label_with_hint, menu_row, MenuRow};
/// let t = tokito_ui::Tokens::dark();
/// menu_label_with_hint(ui, &t, "Recent", "⌘R");
/// menu_row(ui, &t, MenuRow::new("design-v2"));
/// # });
/// ```
pub fn menu_label_with_hint(ui: &mut Ui, t: &Tokens, text: &str, hint: &str) {
    label_row(ui, t, text, hint, false);
}

/// A [`menu_label`], optionally inset to line up with rows that have an icon
/// or a check slot, with an optional end-aligned `hint`.
pub(crate) fn label_row(ui: &mut Ui, t: &Tokens, text: &str, hint: &str, inset: bool) {
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), t.spacing.s5), Sense::hover());
    response.widget_info(|| crate::a11y::labelled(egui::Role::Label, true, text));
    let g = weighted_galley(
        ui,
        text,
        t.typography.detail,
        t.typography.weight_medium,
        Color32::PLACEHOLDER,
    );
    let hint_g = (!hint.is_empty()).then(|| {
        weighted_galley(
            ui,
            hint,
            t.typography.detail,
            t.typography.weight_regular,
            Color32::PLACEHOLDER,
        )
    });
    let slot = if inset {
        t.sizes.icon_md + t.spacing.s2_5
    } else {
        0.0
    };
    let hint_w = hint_g.as_ref().map_or(0.0, |h| h.size().x + t.spacing.s2_5);
    menu_measure(ui.ctx(), g.size().x + hint_w + slot + t.spacing.s2 * 2.0);
    let flow = Flow {
        rtl: crate::theme::is_rtl(ui.ctx()),
        rect,
    };
    let top = rect.top() + t.spacing.s1_5;
    ui.painter().galley(
        pos2(flow.start(t.spacing.s2 + slot, g.size().x), top),
        g,
        t.colors.muted_foreground,
    );
    if let Some(h) = hint_g {
        ui.painter().galley(
            pos2(flow.end(t.spacing.s2, h.size().x), top),
            h,
            t.colors.muted_foreground,
        );
    }
}

/// A small rounded square carrying the initial of an organization, `side`
/// pt wide (18 in a menu row): `accent_2_soft` fill with a lightened
/// `accent_2` initial. Public so an org switcher can reuse it. The initial is
/// the first character of `name`, upper-cased, or `?` for an empty name. The
/// mark is decorative: it has no accessible name of its own.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use tokito_ui::menu::org_mark;
/// let t = tokito_ui::Tokens::dark();
/// org_mark(ui, &t, "Acme", 18.0);
/// # });
/// ```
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

/// The picture in an org-mark tile: the same rounded square, the texture
/// cropped to a centred square.
fn paint_org_picture(ui: &Ui, t: &Tokens, rect: Rect, pic: &crate::components::AvatarPicture) {
    let (tw, th) = (pic.size.x.max(1.0), pic.size.y.max(1.0));
    let (half_u, half_v) = if tw > th {
        (th / tw / 2.0, 0.5)
    } else {
        (0.5, tw / th / 2.0)
    };
    let uv = Rect::from_min_max(
        pos2(0.5 - half_u, 0.5 - half_v),
        pos2(0.5 + half_u, 0.5 + half_v),
    );
    let radius = CornerRadius::same((rect.width() * t.sizes.org_mark_radius_ratio).round() as u8);
    ui.painter().add(
        egui::epaint::RectShape::filled(rect, radius, crate::tokens::TEXTURE_TINT)
            .with_texture(pic.id, uv),
    );
    // A hairline so a pale logo does not dissolve into a light surface.
    let ppp = ui.ctx().pixels_per_point().max(1.0);
    ui.painter().rect_stroke(
        rect,
        radius,
        egui::Stroke::new(
            t.sizes.stroke / ppp,
            t.colors.border.gamma_multiply(t.opacity.avatar_border),
        ),
        egui::StrokeKind::Inside,
    );
}

fn paint_org_mark(ui: &Ui, t: &Tokens, rect: Rect, initial: &str) {
    paint_org_mark_sized(ui, t, rect, initial, rect.width());
}

fn paint_org_mark_sized(ui: &Ui, t: &Tokens, rect: Rect, initial: &str, side: f32) {
    ui.painter().rect_filled(
        rect,
        CornerRadius::same((side * t.sizes.org_mark_radius_ratio).round() as u8),
        t.colors.violet_soft,
    );
    let ink = t.colors.org_mark;
    let g = weighted_galley(
        ui,
        initial,
        (side * t.sizes.org_mark_text_ratio).round(),
        t.typography.weight_semibold,
        ink,
    );
    ui.painter().galley(rect.center() - g.size() / 2.0, g, ink);
}

/// A wrapping note inside a menu: 12 in `text_2`, 8 in from the sides, 4 above
/// and below. For the reason a row is missing or disabled; a [`menu_row`] cuts
/// a long label instead. It is a label to assistive technology and is not
/// focusable.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use tokito_ui::menu::{menu_note, menu_row, MenuRow};
/// let t = tokito_ui::Tokens::dark();
/// menu_row(ui, &t, MenuRow::new("Export").disabled(true));
/// menu_note(ui, &t, "Export needs a saved design.");
/// # });
/// ```
pub fn menu_note(ui: &mut Ui, t: &Tokens, text: &str) {
    let width = (ui.available_width() - t.spacing.s2 * 2.0).max(t.spacing.s7);
    let mut job = egui::text::LayoutJob::single_section(
        text.to_owned(),
        text_format(
            t.typography.small,
            t.colors.subtle_foreground,
            t.typography.weight_regular,
        ),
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

/// A scrolling list of menu rows, `sizes.menu_scroll_height` tall at most. Its
/// scrollbar shows at rest (egui's floating bar is invisible until the pointer
/// nears it): a thin `border_strong` handle on the menu's `card`, `text_3` on
/// hover. `id_source` keys the scroll position.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use tokito_ui::menu::{menu_row, menu_scroll, MenuRow};
/// let t = tokito_ui::Tokens::dark();
/// menu_scroll(ui, &t, "projects", |ui| {
///     for name in ["Alpha", "Beta", "Gamma"] {
///         menu_row(ui, &t, MenuRow::new(name));
///     }
/// });
/// # });
/// ```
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

fn menu_scroll_with<R>(
    ui: &mut Ui,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    visibility: egui::scroll_area::ScrollBarVisibility,
    add_rows: impl FnOnce(&mut Ui) -> R,
) -> R {
    ui.scope(|ui| {
        ui.spacing_mut().scroll = egui::style::ScrollStyle {
            bar_width: t.sizes.scrollbar_width,
            dormant_handle_opacity: t.opacity.scroll_handle,
            dormant_background_opacity: 0.0,
            ..egui::style::ScrollStyle::thin()
        };
        let w = &mut ui.visuals_mut().widgets;
        w.inactive.bg_fill = t.colors.border_strong;
        w.hovered.bg_fill = t.colors.muted_foreground;
        w.active.bg_fill = t.colors.muted_foreground;
        egui::ScrollArea::vertical()
            .id_salt(id_source)
            .max_height(t.sizes.menu_scroll_height)
            .auto_shrink([false, true])
            .scroll_bar_visibility(visibility)
            .show(ui, add_rows)
            .inner
    })
    .inner
}
