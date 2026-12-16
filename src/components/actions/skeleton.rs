use crate::lerp_color;
use crate::tokens::Tokens;
use egui::{Response, Sense, Ui, Vec2};

/// A pulsing loading placeholder of `size` — stands in for a value that is
/// being fetched (a price cell while pricing refreshes). Animates by itself
/// (schedules its own repaints while visible).
pub fn skeleton(ui: &mut Ui, t: &Tokens, size: Vec2) -> Response {
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
    crate::a11y::progress(&response, "Loading", None);
    let time = crate::motion::time(ui);
    let pulse = 0.5 + 0.5 * (time * t.motion.pulse_rate).sin();
    let base = if t.colors.dark {
        t.colors.card_hover
    } else {
        t.colors.border
    };
    let fill = lerp_color(
        base,
        t.colors.border_strong,
        pulse * t.opacity.skeleton_pulse,
    );
    ui.painter().rect_filled(rect, t.radius.rounding_xs(), fill);

    response
}
