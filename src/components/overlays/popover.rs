use super::*;
use crate::tokens::Tokens;
use egui::{Response, Ui};
use std::hash::Hash;

/// A click-to-toggle popover under `trigger` that **stays open** while its
/// contents are clicked — for a small panel of buttons and text (the save
/// status popover), unlike [`popup_menu`], which closes on any click.
///
/// It closes on a click outside it, on Escape, or when the trigger is
/// clicked again. A popup opened from inside it (a [`select`] or
/// [`menu_button`]) lives in another layer, so using it counts as a click
/// outside and closes the popover; keep nested menus out of it. `width` fixes the panel width; `id_source` keys the open
/// state — stable and unique, as for [`popup_menu`]. It shares
/// [`popup_menu`]'s modal-aware layering, so it works inside a [`modal`].
pub fn popover(
    trigger: &Response,
    id_source: impl Hash + std::fmt::Debug,
    width: f32,
    add_contents: impl FnOnce(&mut Ui),
) {
    toggle_popup(
        trigger,
        egui::Id::unique(id_source),
        egui::PopupCloseBehavior::CloseOnClickOutside,
        None,
        |ui| {
            ui.set_width(width);
            add_contents(ui);
        },
    );
}

/// A [`popover`] dressed as a menu: `card` fill, 1 px `border`, radius 12,
/// 4 pt padding and the popup shadow, `width` wide in all (content gets
/// `width` less the padding and border), right edges aligned with the
/// trigger when it sits in the right half of the window. For a panel that
/// hangs from a header button (the credits ring's summary).
pub fn popover_card(
    trigger: &Response,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    width: f32,
    add_contents: impl FnOnce(&mut Ui),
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
    toggle_popup(
        trigger,
        egui::Id::unique(id_source),
        egui::PopupCloseBehavior::CloseOnClickOutside,
        Some(look),
        |ui| {
            ui.set_width(inner_w);
            ui.spacing_mut().item_spacing.y = 0.0;
            add_contents(ui);
        },
    );
}
