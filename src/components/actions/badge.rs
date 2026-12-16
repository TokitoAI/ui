use crate::tokens::Tokens;
use egui::{vec2, Response, Sense, Stroke, TextStyle, Ui};

/// A small bordered pill — a count or status chip, e.g. next to a heading.
pub fn badge(ui: &mut Ui, t: &Tokens, text: &str) -> Response {
    let galley = ui.painter().layout_no_wrap(
        text.to_owned(),
        TextStyle::Small.resolve(ui.style()),
        t.colors.muted_foreground,
    );
    let pad = vec2(t.spacing.s2 + t.sizes.stroke, t.spacing.s1);
    let (rect, response) = ui.allocate_exact_size(galley.size() + pad * 2.0, Sense::hover());
    crate::a11y::describe(&response, egui::Role::Label, text);
    ui.painter()
        .rect_filled(rect, t.radius.rounding_sm(), t.colors.card);
    ui.painter().rect_stroke(
        rect.shrink(t.sizes.stroke * 0.5),
        t.radius.rounding_sm(),
        Stroke::new(t.sizes.stroke, t.colors.border),
        egui::StrokeKind::Outside,
    );
    ui.painter().galley(
        rect.center() - galley.size() / 2.0,
        galley,
        t.colors.muted_foreground,
    );
    response
}

/// A solid accent pill with accent ink — marks the one recommended item in a
/// list ("Best"). Tone washes for states belong in [`status_badge`](crate::components::status_badge).
pub fn accent_badge(ui: &mut Ui, t: &Tokens, text: &str) -> Response {
    let galley = ui.painter().layout_no_wrap(
        text.to_owned(),
        TextStyle::Small.resolve(ui.style()),
        t.colors.primary_foreground,
    );
    let pad = vec2(t.spacing.s2, t.spacing.s1 - t.sizes.stroke);
    let (rect, response) = ui.allocate_exact_size(galley.size() + pad * 2.0, Sense::hover());
    crate::a11y::describe(&response, egui::Role::Label, text);
    ui.painter()
        .rect_filled(rect, rect.height() * 0.5, t.colors.primary);
    ui.painter().galley(
        rect.center() - galley.size() / 2.0,
        galley,
        t.colors.primary_foreground,
    );
    response
}
