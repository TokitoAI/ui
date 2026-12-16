use crate::tokens::Tokens;
use egui::{vec2, Color32, Response, Sense, Stroke, Ui, Vec2};

/// An accent-tinted indeterminate spinner, `size` px square.
pub fn spinner(ui: &mut Ui, t: &Tokens, size: f32) -> Response {
    let (rect, r) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    paint_spinner(ui, t, rect.center(), size, t.colors.primary);
    crate::a11y::progress(&r, "Loading", None);
    r
}

/// A spinner with an explicit accessible name.
///
/// ```
/// # fn demo(ui: &mut egui::Ui, t: &tokito_ui::Tokens) {
/// let _ = tokito_ui::components::LoadingSpinner::new()
///     .label("Checking")
///     .show(ui, t);
/// # }
/// ```
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct LoadingSpinner<'a> {
    size: f32,
    label: &'a str,
}

impl<'a> LoadingSpinner<'a> {
    pub fn new() -> Self {
        Self {
            size: 0.0,
            label: "Loading",
        }
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    pub fn label(mut self, label: &'a str) -> Self {
        self.label = label;
        self
    }

    #[must_use]
    pub fn show(self, ui: &mut Ui, t: &Tokens) -> Response {
        let size = if self.size > 0.0 {
            self.size
        } else {
            t.sizes.icon_lg
        };
        let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
        paint_spinner(ui, t, rect.center(), size, t.colors.primary);
        crate::a11y::progress(&response, self.label, None);
        response
    }
}

impl Default for LoadingSpinner<'static> {
    fn default() -> Self {
        Self::new()
    }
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
