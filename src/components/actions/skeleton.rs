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

/// A placeholder with a shape. Without a label it is hidden from the accessibility tree.
///
/// ```
/// # fn demo(ui: &mut egui::Ui, t: &tokito_ui::Tokens) {
/// let _ = tokito_ui::components::SkeletonView::new(egui::vec2(80.0, 12.0))
///     .shape(tokito_ui::components::SkeletonShape::Text)
///     .label("Loading price")
///     .show(ui, t);
/// # }
/// ```
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct SkeletonView<'a> {
    size: Vec2,
    shape: super::SkeletonShape,
    label: Option<&'a str>,
}

impl<'a> SkeletonView<'a> {
    pub fn new(size: Vec2) -> Self {
        Self {
            size,
            shape: super::SkeletonShape::Rectangle,
            label: None,
        }
    }

    pub fn shape(mut self, shape: super::SkeletonShape) -> Self {
        self.shape = shape;
        self
    }

    pub fn label(mut self, label: &'a str) -> Self {
        self.label = Some(label);
        self
    }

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
