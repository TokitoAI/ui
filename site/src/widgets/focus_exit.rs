//! A focus stop at each end of the page, so Tab can leave the canvas.
//!
//! eframe keeps Tab inside the canvas and cycles it. A stop that takes focus from the way the reader
//! was already travelling would trap them, so each stop hands focus back to the page instead: forward
//! past the end stop to the "Text version" link that follows the canvas, backward past the start stop
//! to the one before it. Arriving from the other side just passes through.
use egui::{vec2, Id, Sense, Ui};

use crate::host;

/// Which end of the page a stop sits at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    /// Before the header.
    Start,
    /// After the footer.
    End,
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
