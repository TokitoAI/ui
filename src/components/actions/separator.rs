//! A hairline divider. Decorative separators are hidden from the accessibility tree.
use super::Orientation;
use crate::tokens::Tokens;
use egui::{Response, Sense, Stroke, Ui};

/// ```
/// # fn demo(ui: &mut egui::Ui, t: &tokito_ui::Tokens) {
/// let _ = tokito_ui::components::Separator::new()
///     .decorative(false)
///     .label("Details")
///     .show(ui, t);
/// # }
/// ```
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct Separator<'a> {
    orientation: Orientation,
    decorative: bool,
    label: &'a str,
}

impl Default for Separator<'static> {
    fn default() -> Self {
        Self::new()
    }
}

impl<'a> Separator<'a> {
    pub fn new() -> Self {
        Self {
            orientation: Orientation::Horizontal,
            decorative: true,
            label: "",
        }
    }

    pub fn orientation(mut self, orientation: Orientation) -> Self {
        self.orientation = orientation;
        self
    }

    pub fn decorative(mut self, decorative: bool) -> Self {
        self.decorative = decorative;
        self
    }

    pub fn label(mut self, label: &'a str) -> Self {
        self.label = label;
        self
    }

    #[must_use]
    pub fn show(self, ui: &mut Ui, t: &Tokens) -> Response {
        let decorative = self.decorative || self.label.is_empty();
        let horizontal = self.orientation.horizontal();
        let span = if horizontal {
            egui::vec2(ui.available_width(), t.sizes.stroke)
        } else {
            egui::vec2(
                t.sizes.stroke,
                ui.available_height().max(t.sizes.control_md),
            )
        };
        let (rect, response) = ui.allocate_exact_size(span, Sense::hover());
        if decorative {
            crate::a11y::node(&response, |node| node.set_hidden());
        } else {
            let orientation = if horizontal {
                egui::accesskit::Orientation::Horizontal
            } else {
                egui::accesskit::Orientation::Vertical
            };
            crate::a11y::separator(&response, self.label, orientation);
        }
        if horizontal {
            ui.painter().hline(
                rect.x_range(),
                rect.center().y,
                Stroke::new(t.sizes.stroke, t.colors.border),
            );
        } else {
            ui.painter().vline(
                rect.center().x,
                rect.y_range(),
                Stroke::new(t.sizes.stroke, t.colors.border),
            );
        }
        response
    }
}
