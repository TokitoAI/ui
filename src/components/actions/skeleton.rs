//! Pulsing placeholders for content that is still loading.
//!
//! [`skeleton`] is the quick rectangle. [`SkeletonView`] adds a shape and an
//! accessible label.
use crate::lerp_color;
use crate::tokens::Tokens;
use egui::{Response, Sense, Ui, Vec2};

/// The placeholder fill at `pulse` (0 to 1): the `muted` surface, drifting toward
/// a darker edge by at most `opacity.skeleton_pulse`, so a loading bar reads as
/// a placeholder and not as content in either palette.
pub(crate) fn skeleton_fill(t: &Tokens, pulse: f32) -> egui::Color32 {
    let peak = if t.colors.dark {
        t.colors.border_strong
    } else {
        t.colors.border
    };
    lerp_color(t.colors.muted, peak, pulse * t.opacity.skeleton_pulse)
}
/// A pulsing loading placeholder of `size`, stands in for a value that is
/// being fetched (a price cell while pricing refreshes). Animates by itself
/// (schedules its own repaints while visible).
///
/// The fill pulses from `muted` towards a darker edge, with a
/// sine wave of `motion.pulse_rate` radians per second. Under reduced motion it stays
/// still and schedules no repaints. It reports a busy progress indicator
/// named "Loading"; the placeholder is not focusable.
///
/// ```
/// # use tokito_ui::{components::skeleton, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// skeleton(ui, &t, egui::vec2(80.0, 14.0));
/// # });
/// ```
pub fn skeleton(ui: &mut Ui, t: &Tokens, size: Vec2) -> Response {
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
    crate::a11y::progress(&response, "Loading", None);
    let time = crate::motion::time(ui);
    let pulse = 0.5 + 0.5 * (time * t.motion.pulse_rate).sin();
    let fill = skeleton_fill(t, pulse);
    ui.painter().rect_filled(rect, t.radius.rounding_xs(), fill);

    response
}

/// A placeholder with a shape. Without a label it is hidden from the accessibility tree.
///
/// It pulses like [`skeleton`]. With a label it reports a busy progress
/// indicator named by the label. The placeholder is not focusable.
///
/// ```
/// # use tokito_ui::{components::{SkeletonShape, SkeletonView}, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// SkeletonView::new(egui::vec2(80.0, 12.0))
///     .shape(SkeletonShape::Text)
///     .label("Loading price")
///     .show(ui, &t);
/// # });
/// ```
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct SkeletonView<'a> {
    size: Vec2,
    shape: super::SkeletonShape,
    label: Option<&'a str>,
}

impl<'a> SkeletonView<'a> {
    /// A [`SkeletonShape::Rectangle`](super::SkeletonShape::Rectangle) of `size` points, with no label.
    pub fn new(size: Vec2) -> Self {
        Self {
            size,
            shape: super::SkeletonShape::Rectangle,
            label: None,
        }
    }

    /// Choose the outline. The default is a rectangle.
    pub fn shape(mut self, shape: super::SkeletonShape) -> Self {
        self.shape = shape;
        self
    }

    /// Set the accessible name, such as "Loading price". The placeholder is
    /// hidden from assistive technology without one.
    pub fn label(mut self, label: &'a str) -> Self {
        self.label = Some(label);
        self
    }

    /// Allocate `size` and paint the placeholder in it. The [`Response`] senses hover only.
    #[must_use]
    pub fn show(self, ui: &mut Ui, t: &Tokens) -> Response {
        let (rect, response) = ui.allocate_exact_size(self.size, Sense::hover());
        if let Some(label) = self.label {
            crate::a11y::progress(&response, label, None);
        } else {
            crate::a11y::node(&response, |node| node.set_hidden());
        }
        let time = crate::motion::time(ui);
        let pulse = 0.5 + 0.5 * (time * t.motion.pulse_rate).sin();
        let fill = skeleton_fill(t, pulse);
        match self.shape {
            super::SkeletonShape::Circle => {
                ui.painter().circle_filled(
                    rect.center(),
                    rect.width().min(rect.height()) * 0.5,
                    fill,
                );
            }
            super::SkeletonShape::Text => {
                let row = rect.height().min(t.typography.small);
                ui.painter().rect_filled(
                    egui::Rect::from_min_size(rect.min, egui::vec2(rect.width(), row)),
                    t.radius.rounding_xs(),
                    fill,
                );
            }
            super::SkeletonShape::Rectangle => {
                ui.painter().rect_filled(rect, t.radius.rounding_xs(), fill);
            }
        }
        response
    }
}
