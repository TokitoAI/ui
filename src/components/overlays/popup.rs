use super::*;
use crate::components::*;
use crate::tokens::Tokens;
use egui::{Response, Stroke, Ui};
use std::hash::Hash;

/// A kebab / dropdown menu: an [`icon_button`] trigger that opens a popup of
/// [`menu_item`]s below it.
///
/// `id_source` must be stable and unique (the popup's open state is keyed off
/// it — pass e.g. `("design_kebab", design_id)`). The popup closes when an
/// item is clicked or the user clicks away. Returns the trigger's [`Response`].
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

/// The least outer width of a menu opened by [`popup_menu`].
pub const MENU_W: f32 = crate::tokens::metrics::MENU_W;

/// The widest outer width a menu grows to for a long label (a 420 pt row plus
/// the menu's padding and border); past it a label is cut with "…".
pub const MENU_MAX_W: f32 = crate::tokens::metrics::MENU_MAX_W;

/// Attach a [`menu_button`]-style popup of [`menu_item`]s to any `trigger`
/// (e.g. a bordered square [`icon_text_button`] with an empty label in a
/// toolbar): clicking the trigger toggles the popup below it, and it closes
/// when an item is clicked or the user clicks away. `id_source` keys the
/// open state — stable and unique, as for [`menu_button`].
///
/// The menu is at least [`MENU_W`] wide (wider only when a row's label needs it,
/// up to [`MENU_MAX_W`] (430 pt)), on a `card` fill with a hairline border, a
/// shadow and 4 pt of padding, and its rows sit flush (no item spacing). Build
/// it from [`menu_row`], [`menu_separator`] and [`menu_label`]. It opens
/// below the trigger, right-aligned when the trigger is in the right half of
/// the window. Use [`popup_menu_w`] for a different width.
pub fn popup_menu(
    trigger: &Response,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    add_items: impl FnOnce(&mut Ui),
) {
    popup_menu_w(trigger, t, MENU_W, id_source, add_items);
}

/// [`popup_menu`] with an explicit outer `width`.
///
/// egui sizes a popup's `Area` at `Spacing::default_area_size` (600 x 400)
/// unless told otherwise, so every row that fills `available_width()` would
/// stretch across the window; the width is therefore always set.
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
    let inner_w = menu_inner_width(width, t);
    let popup_id = egui::Id::unique(id_source);
    toggle_popup(
        trigger,
        popup_id,
        egui::PopupCloseBehavior::CloseOnClick,
        Some(look),
        |ui| {
            // `width` is the least width: a row wider than it makes the menu
            // that wide (up to a cap) instead of cutting its label.
            crate::menu::menu_begin(ui, popup_id, inner_w);
            ui.spacing_mut().item_spacing.y = 0.0;
            add_items(ui);
            crate::menu::menu_end(ui, popup_id, inner_w);
        },
    );
}

/// The frame of a popup menu: `card` fill, 1 px `border`, `radius_md`, 4 pt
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
/// egui opens popups in `Order::Foreground`, which loses to a [`modal`]
/// (`Order::Tooltip`): the dialog would paint over the menu and swallow
/// clicks on its rows. When the trigger lives in a `Tooltip` layer, open the
/// popup in that order too and pin it as a sublayer of the trigger's layer, so
/// it always sits directly above the dialog that owns it.
pub(super) fn toggle_popup(
    trigger: &Response,
    popup_id: egui::Id,
    close: egui::PopupCloseBehavior,
    look: Option<MenuLook>,
    add_contents: impl FnOnce(&mut Ui),
) {
    // Multiple anchors can share a popup. Render one Area per pass, or
    // egui sees duplicate widget ids and the accessibility tree loses rows.
    let pass = trigger.ctx.cumulative_pass_nr();
    let shown_at = popup_id.with("shown_at");
    if trigger.ctx.data(|d| d.get_temp::<u64>(shown_at)) == Some(pass) {
        return;
    }
    let parent = trigger.layer_id;
    let above_modal = parent.order == crate::tokens::Layers::MODAL;
    let mut popup = egui::Popup::from_toggle_button_response(trigger)
        .id(popup_id)
        .close_behavior(close);
    if let Some(look) = look {
        popup = popup
            .width(look.width)
            .frame(look.frame)
            .align(look.align)
            .gap(crate::theme::tokens(&trigger.ctx).spacing.s1_5);
    }
    if above_modal {
        popup = popup.kind(egui::PopupKind::Tooltip).info(
            egui::UiStackInfo::new(egui::UiKind::Popup).with_tag_value(
                egui::containers::menu::MenuConfig::MENU_CONFIG_TAG,
                egui::containers::menu::MenuConfig::new().close_behavior(close),
            ),
        );
    }
    let shown = popup.show(|ui| {
        ui.data_mut(|d| d.insert_temp(shown_at, pass));
        if ui.is_sizing_pass() {
            ui.ctx().request_discard("size popup before displaying it");
        }
        add_contents(ui);
    });
    crate::a11y::expanded(trigger, shown.is_some());
    if above_modal && shown.is_some() {
        trigger.ctx.set_sublayer(
            parent,
            egui::LayerId::new(crate::tokens::Layers::MODAL, popup_id),
        );
    }
}

/// One row of a [`menu_button`] popup: a leading icon + a label, as a
/// [`menu_row`].
///
/// Returns `true` on the frame it is clicked (which also closes the menu).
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
