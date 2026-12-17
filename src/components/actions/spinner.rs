//! Indeterminate spinners.
//!
//! [`spinner`] is the quick form and [`LoadingSpinner`] adds a default size
//! and an accessible label. Both turn a quarter arc around a faint ring and
//! schedule their own repaints.
use crate::tokens::Tokens;
use egui::{vec2, Color32, Response, Sense, Stroke, Ui, Vec2};

/// An accent-tinted indeterminate spinner, `size` points square.
///
/// The arc turns at `motion.spin_rate` revolutions per second; under reduced
/// motion it stays still and schedules no repaints. It reports a busy
/// progress indicator named "Loading". Use [`LoadingSpinner`] to name it.
///
/// ```
/// # use tokito_ui::{components::spinner, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// spinner(ui, &t, 20.0);
/// # });
/// ```
pub fn spinner(ui: &mut Ui, t: &Tokens, size: f32) -> Response {
    let (rect, r) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    paint_spinner(ui, t, rect.center(), size, t.colors.primary);
    crate::a11y::progress(&r, "Loading", None);
    r
}

/// A spinner with an explicit accessible name.
///
/// It is `sizes.icon_lg` square (20 pt by default) unless [`LoadingSpinner::size`]
/// says otherwise, and reports a busy progress indicator named by the label.
/// It is not focusable.
///
/// ```
/// # use tokito_ui::{components::LoadingSpinner, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// LoadingSpinner::new().label("Checking").show(ui, &t);
/// # });
/// ```
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct LoadingSpinner<'a> {
    size: f32,
    label: &'a str,
}

impl<'a> LoadingSpinner<'a> {
    /// A spinner at the default size, named "Loading".
    pub fn new() -> Self {
        Self {
            size: 0.0,
            label: "Loading",
        }
    }

    /// Set the width and height in points. Zero or less means `sizes.icon_lg`.
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// Set the accessible name. The default is "Loading".
    pub fn label(mut self, label: &'a str) -> Self {
        self.label = label;
        self
    }

    /// Allocate the spinner and paint it. The [`Response`] senses hover only.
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
