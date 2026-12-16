use crate::tokens::Tokens;
use egui::{vec2, Color32, Response, Sense, Stroke, Ui, Vec2};

/// An accent-tinted indeterminate spinner, `size` px square.
pub fn spinner(ui: &mut Ui, t: &Tokens, size: f32) -> Response {
    let (rect, r) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    paint_spinner(ui, t, rect.center(), size, t.colors.primary);
    crate::a11y::progress(&r, "Loading", None);
    r
}

/// A small inline spinner painted at `center`: a faint ring with a turning
/// quarter in `ink`. For a spinner inside another primitive (a pill, a
/// button, a meter's status), where [`spinner`]'s own allocation doesn't fit.
/// Schedules its own repaints.
pub(crate) fn paint_spinner(ui: &Ui, t: &Tokens, center: egui::Pos2, size: f32, ink: Color32) {
    let stroke_w = if size <= t.sizes.icon_sm {
        t.sizes.spinner_stroke
    } else {
        t.sizes.stroke_heavy
    };
    let r = (size - stroke_w) / 2.0;
    ui.painter().circle_stroke(
        center,
        r,
        Stroke::new(stroke_w, ink.gamma_multiply(t.opacity.spinner_track)),
    );
    let start = crate::motion::spin(ui, t.motion.spin_rate);
    let n = 12;
    let pts: Vec<egui::Pos2> = (0..=n)
        .map(|i| {
            let a = start + (i as f32 / n as f32) * std::f32::consts::FRAC_PI_2;
            center + vec2(a.cos(), a.sin()) * r
        })
        .collect();
    ui.painter()
        .add(egui::Shape::line(pts, Stroke::new(stroke_w, ink)));
}
