//! A focus stop at each end of the page, so Tab can leave the canvas.
//!
//! eframe keeps Tab inside the canvas and cycles it. A stop that takes focus from the way the reader
//! was already travelling would trap them, so each stop hands focus back to the page instead: forward
//! past the end stop to the "Text version" link that follows the canvas, backward past the start stop
//! to the one before it. Arriving from the other side just passes through.
use egui::{vec2, Id, Sense, Ui};

use tokito_ui::tokens::Layers;

use crate::host;

/// Which end of the page a stop sits at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    /// Before the header.
    Start,
    /// After the footer.
    End,
}

/// Adds the end stop above everything else on the page. egui walks Tab through the layers from the
/// lowest to the highest, and toasts sit in the topmost one, so a stop drawn in the page itself would
/// be passed before the toasts and the reader could never reach them. This one is moved to the top of
/// that layer each frame, after the toasts are drawn. While the menu sheet is open it is left out, so
/// Tab stays in the sheet.
pub fn end_stop(ctx: &egui::Context, menu_open: bool) {
    if menu_open {
        return;
    }
    let layer = egui::LayerId::new(Layers::NOTICE, Id::unique("tokito-ui-site-end-stop"));
    egui::Area::new(layer.id)
        .order(layer.order)
        .fixed_pos(egui::Pos2::ZERO)
        .show(ctx, |ui| focus_exit(ui, End::End));
    ctx.move_to_top(layer);
}

/// Adds the stop. When it gains focus travelling outwards it leaves the canvas; travelling inwards it
/// moves on to the next widget.
pub fn focus_exit(ui: &mut Ui, end: End) {
    let id = Id::unique(("tokito-ui-site-focus-exit", end as u8));
    let (rect, _) = ui.allocate_exact_size(vec2(1.0, 1.0), Sense::hover());
    let response = ui.interact(rect, id, Sense::focusable_noninteractive());
    if !response.gained_focus() {
        return;
    }
    let backwards = ui.input(|i| i.modifiers.shift);
    let outwards = (end == End::End) != backwards;
    ui.memory_mut(|m| m.surrender_focus(id));
    if outwards {
        host::leave_canvas(ui.ctx(), end == End::End);
    } else if backwards {
        ui.memory_mut(|m| m.move_focus(egui::FocusDirection::Previous));
    } else {
        ui.memory_mut(|m| m.move_focus(egui::FocusDirection::Next));
    }
}
