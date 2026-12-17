//! A hairline divider. Decorative separators are hidden from the accessibility tree.
use super::Orientation;
use crate::tokens::Tokens;
use egui::{Response, Sense, Stroke, Ui};

/// A hairline rule in the `border` colour.
///
/// A horizontal rule spans the available width and is `sizes.stroke` thick. A
/// vertical rule is `sizes.stroke` wide and as tall as the space left, but at
/// least `sizes.control_md`.
///
/// # Accessibility
///
/// By default the rule is decorative and hidden from the accessibility tree.
/// A rule that is not decorative and has a label reports a separator (AccessKit
/// splitter) named by that label, with its orientation. A rule with no label
/// is always decorative, whatever [`Separator::decorative`] says.
///
/// ```
/// # use tokito_ui::{components::Separator, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// Separator::new().decorative(false).label("Details").show(ui, &t);
/// # });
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
    /// A decorative horizontal rule with no label.
    pub fn new() -> Self {
        Self {
            orientation: Orientation::Horizontal,
            decorative: true,
            label: "",
        }
    }

    /// Draw the rule across (horizontal, the default) or down (vertical).
    pub fn orientation(mut self, orientation: Orientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// Say whether the rule is only decoration. Pass `false` and a label to
    /// expose it to assistive technology. The default is `true`.
    pub fn decorative(mut self, decorative: bool) -> Self {
        self.decorative = decorative;
        self
    }

    /// Set the accessible name. It has an effect only when [`Separator::decorative`] is `false`.
    pub fn label(mut self, label: &'a str) -> Self {
        self.label = label;
        self
    }

    /// Allocate the rule and paint it. The [`Response`] senses hover only.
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
