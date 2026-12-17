//! The pre-1.0 popup menu: [`menu_button`], [`popup_menu`] and
//! [`popup_menu_w`], with the [`menu_item`] row they were built around.
//!
//! These stay for existing callers. [`DropdownMenu`](super::DropdownMenu) is
//! the recommended API: it adds checkbox and radio items, groups, submenus
//! and a response that says why the menu closed. The popup draws on the
//! overlay engine, so it layers correctly inside a dialog or another menu.
use super::engine::floating::Floating;
use super::engine::{Align, Open, Placement};
use super::menu_surface::{self, MenuWidth};
use super::*;
use crate::components::*;
use crate::tokens::Tokens;
use egui::{Response, Stroke, Ui};
use std::hash::Hash;

/// A kebab / dropdown menu: an [`icon_button`] trigger that opens a popup of
/// [`menu_item`]s below it.
///
/// `id_source` must be stable and unique (the popup's open state is keyed off
/// it, pass e.g. `("design_kebab", design_id)`). The popup closes when an
/// item is clicked or the user clicks away. Returns the trigger's [`Response`].
///
/// This is the legacy API. [`DropdownMenu`](super::DropdownMenu) is the
/// recommended one. The keyboard and accessibility behaviour is that of
/// [`popup_menu`].
///
/// ```
/// # use tokito_ui::{components::overlays::{menu_button, menu_item}, icons::ph, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// menu_button(ui, &t, "design_kebab", ph::DOTS_THREE, 28.0, |ui| {
///     if menu_item(ui, &t, ph::PENCIL, "Rename") {
///         // rename the design
///     }
/// });
/// # });
/// ```
pub fn menu_button(
    ui: &mut Ui,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    glyph: &str,
    side: f32,
    add_items: impl FnOnce(&mut Ui),
) -> Response {
    let trigger = icon_button(ui, t, glyph, side, t.colors.subtle_foreground);
    popup_menu(&trigger, t, id_source, add_items);
    trigger
}

/// Attach a [`menu_button`]-style popup of [`menu_item`]s to any `trigger`
/// (e.g. a bordered square [`icon_text_button`] with an empty label in a
/// toolbar): clicking the trigger toggles the popup below it, and it closes
/// when an item is clicked or the user clicks away. `id_source` keys the
/// open state, stable and unique, as for [`menu_button`].
///
/// The menu is at least `sizes.menu_width` wide (wider only when a row's label needs it,
/// up to `sizes.menu_max_width` (430 pt)), on a `card` fill with a hairline border, a
/// shadow and 4 pt of padding, and its rows sit flush (no item spacing). Build
/// it from [`menu_row`], [`menu_separator`] and [`menu_label`]. It opens
/// below the trigger, right-aligned when the trigger is in the right half of
/// the window. Use [`popup_menu_w`] for a different width.
///
/// This is the legacy API. [`DropdownMenu`](super::DropdownMenu) is the
/// recommended one.
///
/// # Keyboard
///
/// - Clicking the trigger toggles the menu. Escape closes it and returns
///   focus to the trigger, as does a click on a row. A press outside closes
///   it without moving focus.
/// - With the trigger focused and the menu open, Down focuses the first row
///   and Up the last.
/// - Inside, Up and Down move between rows and wrap. Home and End jump to the
///   first and last row, Page Up and Page Down move by a page.
/// - Typing a letter focuses the next row whose label starts with what was
///   typed. A disabled row is skipped.
///
/// # Accessibility
///
/// The trigger reports a menu popup, whether it is expanded, and the menu it
/// controls. The menu has role `Menu`. A row has role `MenuItem`, or
/// `MenuItemRadio` when it is checked (see [`MenuRow`]), named by its label.
///
/// ```
/// # use tokito_ui::{components::overlays::{popup_menu, menu_row, menu_separator, MenuRow}, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// let trigger = ui.button("Actions");
/// popup_menu(&trigger, &t, "actions", |ui| {
///     if menu_row(ui, &t, MenuRow::new("Duplicate").hint("⌘D")).clicked() {
///         // duplicate
///     }
///     menu_separator(ui, &t);
///     menu_row(ui, &t, MenuRow::new("Delete").destructive(true));
/// });
/// # });
/// ```
pub fn popup_menu(
    trigger: &Response,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    add_items: impl FnOnce(&mut Ui),
) {
    popup_menu_w(trigger, t, t.sizes.menu_width, id_source, add_items);
}

/// [`popup_menu`] with an explicit outer `width`.
///
/// egui sizes a popup's `Area` at `Spacing::default_area_size` (600 x 400)
/// unless told otherwise, so every row that fills `available_width()` would
/// stretch across the window; the width is therefore always set.
///
/// The width is the menu's least outer width in points; a row that needs more
/// widens it, up to `sizes.menu_max_width`. The keyboard and accessibility
/// behaviour is that of [`popup_menu`].
///
/// ```
/// # use tokito_ui::{components::overlays::{popup_menu_w, menu_row, MenuRow}, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// let trigger = ui.button("Sort");
/// popup_menu_w(&trigger, &t, 260.0, "sort", |ui| {
///     menu_row(ui, &t, MenuRow::new("Newest first").checked(true));
///     menu_row(ui, &t, MenuRow::new("Oldest first"));
/// });
/// # });
/// ```
pub fn popup_menu_w(
    trigger: &Response,
    t: &Tokens,
    width: f32,
    id_source: impl Hash + std::fmt::Debug,
    add_items: impl FnOnce(&mut Ui),
) {
    crate::a11y::set_has_popup(&trigger.ctx, trigger.id, egui::accesskit::HasPopup::Menu);
    let in_right_half = trigger.rect.center().x > trigger.ctx.content_rect().center().x;
    let look = MenuLook {
        width,
        frame: menu_frame(t),
        align: if in_right_half {
            egui::RectAlign::BOTTOM_END
        } else {
            egui::RectAlign::BOTTOM_START
        },
    };
    let popup_id = egui::Id::unique(id_source);
    toggle_popup(
        trigger,
        popup_id,
        egui::PopupCloseBehavior::CloseOnClick,
        Some(look),
        add_items,
    );
}

/// The frame of a popup menu: `card` fill, 1 pt `border`, `radius_md`, 4 pt
/// padding and the popup shadow.
pub(super) fn menu_frame(t: &Tokens) -> egui::Frame {
    egui::Frame::new()
        .fill(t.colors.popover)
        .stroke(Stroke::new(t.sizes.stroke, t.colors.border))
        .corner_radius(t.radius.rounding_md())
        .inner_margin(egui::Margin::same(t.spacing.s1 as i8))
        .shadow(t.elevation.md)
}

/// Content width of a menu `width` wide overall: its padding and stroke come off.
pub(super) fn menu_inner_width(width: f32, t: &Tokens) -> f32 {
    width - (t.spacing.s1 + t.sizes.stroke) * 2.0
}

/// How a popup is sized and placed, for [`toggle_popup`].
pub(super) struct MenuLook {
    pub(super) width: f32,
    pub(super) frame: egui::Frame,
    pub(super) align: egui::RectAlign,
}

/// A click-to-toggle popup under `trigger`, closing per `close` (and on
/// Escape, or when an item asks to close). With a `look` it gets that width,
/// frame and alignment.
///
/// The popup is a menu surface on the overlay engine
/// ([`Floating`]): opened from inside a dialog it draws above the dialog, and a
/// menu opened from inside another menu or popover keeps its parent open.
pub(super) fn toggle_popup(
    trigger: &Response,
    popup_id: egui::Id,
    close: egui::PopupCloseBehavior,
    look: Option<MenuLook>,
    add_contents: impl FnOnce(&mut Ui),
) {
    let ctx = &trigger.ctx;
    let t = crate::theme::tokens(ctx);
    let look = look.unwrap_or_else(|| MenuLook {
        width: t.sizes.menu_width,
        frame: menu_frame(&t),
        align: egui::RectAlign::BOTTOM_START,
    });
    let align = if look.align == egui::RectAlign::BOTTOM_END {
        Align::End
    } else {
        Align::Start
    };
    let placement = Placement::below(&t)
        .align(align)
        .side_offset(t.spacing.s1_5);
    let style = menu_surface::Style {
        width: MenuWidth::Auto,
        min_width: look.width,
        close_on_click: close == egui::PopupCloseBehavior::CloseOnClick,
        modal: false,
        name: None,
        hover_focus: false,
        trigger: Some(trigger.id),
    };
    let floating = Floating::from_trigger(popup_id, trigger, placement, look.frame);
    let out = menu_surface::show(
        floating,
        ctx,
        &t,
        popup_id,
        &style,
        &mut Open::Uncontrolled { default: false },
        |ui, _| add_contents(ui),
    );
    crate::a11y::expanded(trigger, out.open);
    if out.open {
        crate::a11y::set_controls(ctx, trigger.id, &[popup_id]);
    }
}

/// One row of a [`menu_button`] popup: a leading icon + a label, as a
/// [`menu_row`].
///
/// Returns `true` on the frame it is clicked (which also closes the menu).
/// Its keyboard and accessibility behaviour is that of [`menu_row`].
///
/// ```
/// # use tokito_ui::{components::overlays::{popup_menu, menu_item}, icons::ph, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// let trigger = ui.button("File");
/// popup_menu(&trigger, &t, "file", |ui| {
///     if menu_item(ui, &t, ph::FLOPPY_DISK, "Save") {
///         // save
///     }
/// });
/// # });
/// ```
pub fn menu_item(ui: &mut Ui, t: &Tokens, glyph: &str, label: &str) -> bool {
    menu_row(
        ui,
        t,
        MenuRow {
            icon: Some(glyph),
            label,
            ..Default::default()
        },
    )
    .clicked()
}
