use crate::lerp_color;
use crate::tokens::Tokens;
use egui::{Response, Sense, Stroke, TextStyle, Ui, Vec2};

/// The bottom-right circular `?` affordance that opens a help overlay.
///
/// Render this in an [`egui::Area`] anchored to the bottom-right of the
/// surface — the primitive itself just paints the button.
pub fn floating_help_button(ui: &mut Ui, t: &Tokens) -> Response {
    let side = t.spacing.s6;
    let (rect, response) =
        ui.allocate_exact_size(crate::focus::target(t, Vec2::splat(side)), Sense::click());
    crate::focus::ring(ui, &response);
    crate::a11y::describe(&response, egui::Role::Button, "Help");
    let hv = crate::motion::hover(ui, response.id, response.hovered());
    let fill = lerp_color(t.colors.card, t.colors.card_hover, hv);
    let border = lerp_color(t.colors.border, t.colors.border_strong, hv);
    ui.painter().circle_filled(rect.center(), side * 0.5, fill);
    ui.painter().circle_stroke(
        rect.center(),
        side * 0.5 - 0.5,
        Stroke::new(t.sizes.stroke, border),
    );
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        "?",
        TextStyle::Body.resolve(ui.style()),
        t.colors.subtle_foreground,
    );
    response
}
