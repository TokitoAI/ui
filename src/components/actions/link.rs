use crate::tokens::Tokens;
use egui::{Response, RichText, Sense, Ui};

/// An inline text link in the accent colour.
pub fn link(ui: &mut Ui, t: &Tokens, label: &str) -> Response {
    let resp = ui.add(
        egui::Label::new(
            RichText::new(label)
                .color(t.colors.primary)
                .size(t.typography.label),
        )
        .sense(Sense::click()),
    );
    crate::a11y::link(&resp, label);
    crate::focus::ring(ui, &resp);
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}
