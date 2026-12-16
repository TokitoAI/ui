use super::engine::floating::Floating;
use super::engine::trigger::wire_trigger;
use super::engine::{surface_frame, Align, Open, Placement, Surface};
use super::*;
use crate::tokens::Tokens;
use egui::{Response, Ui};
use std::hash::Hash;

/// A click-to-toggle popover under `trigger` that **stays open** while its
/// contents are clicked: for a small panel of buttons and text (the save
/// status popover), unlike [`popup_menu`], which closes on any click.
///
/// It closes on a press outside it, on Escape, or when the trigger is
/// clicked again, and hands focus back to the trigger. A popup opened from
/// inside it (a [`select`] or [`menu_button`]) is its child: using the child
/// keeps the popover open. `width` fixes the content width; `id_source` keys
/// the open state, stable and unique, as for [`popup_menu`]. Opened from a
/// [`modal`], it draws above the dialog.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let trigger = ui.button("Status");
/// tokito_ui::components::popover(&trigger, "status_popover", 220.0, |ui| {
///     ui.label("All changes saved");
/// });
/// # });
/// ```
pub fn popover(
    trigger: &Response,
    id_source: impl Hash + std::fmt::Debug,
    width: f32,
    add_contents: impl FnOnce(&mut Ui),
) {
    let t = crate::theme::tokens(&trigger.ctx);
    let frame = surface_frame(&t, Surface::Popover);
    show(
        trigger,
        &t,
        egui::Id::unique(id_source),
        frame,
        Placement::below(&t),
        width,
        add_contents,
    );
}

/// A [`popover`] dressed as a menu: `popover` fill, 1 px `border`, radius
/// 12, 4 pt padding and the popup shadow, `width` wide in all (content gets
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
    let in_right_half = trigger.rect.center().x > trigger.ctx.content_rect().center().x;
    let align = if in_right_half {
        Align::End
    } else {
        Align::Start
    };
    let placement = Placement::below(t).align(align);
    let inner_w = menu_inner_width(width, t);
    show(
        trigger,
        t,
        egui::Id::unique(id_source),
        menu_frame(t),
        placement,
        inner_w,
        |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            add_contents(ui);
        },
    );
}

fn show(
    trigger: &Response,
    t: &Tokens,
    id: egui::Id,
    frame: egui::Frame,
    placement: Placement,
    content_width: f32,
    add_contents: impl FnOnce(&mut Ui),
) {
    let width = content_width + super::engine::frame_inset(&frame).x;
    let out = Floating::from_trigger(id, trigger, placement, frame)
        .role(egui::Role::Dialog)
        .width(Some(width))
        .show(
            &trigger.ctx,
            t,
            &mut Open::Uncontrolled { default: false },
            |ui, _| {
                add_contents(ui);
            },
        );
    wire_trigger(trigger, id, egui::accesskit::HasPopup::Dialog, out.open);
}
