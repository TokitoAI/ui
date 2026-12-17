//! A frame whose height follows the available width.
use crate::tokens::Tokens;
use egui::Ui;

/// A frame as wide as the space left in the row and `width / ratio` tall.
///
/// Use it for media or a preview that must keep its proportions as the window
/// resizes. The ratio is width over height, so `16.0 / 9.0` is landscape. A
/// ratio that is not finite and greater than zero allocates nothing and does
/// not run the contents.
///
/// ```
/// # use tokito_ui::{components::AspectRatio, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// let shown = AspectRatio::new(16.0 / 9.0).show(ui, &t, |ui| {
///     ui.label("Frame");
/// });
/// assert!(shown.is_some());
/// # });
/// ```
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct AspectRatio {
    width_over_height: f32,
}

impl AspectRatio {
    /// Create a frame with `width_over_height` as its ratio (width divided by height).
    pub fn new(width_over_height: f32) -> Self {
        Self { width_over_height }
    }

    /// Reserve the frame and run `contents` in a child [`Ui`] limited to it.
    ///
    /// Returns what `contents` returns, or `None` when the ratio is invalid.
    /// The frame draws nothing itself, so `contents` paints the background.
    #[must_use]
    pub fn show<R>(
        self,
        ui: &mut Ui,
        _t: &Tokens,
        contents: impl FnOnce(&mut Ui) -> R,
    ) -> Option<R> {
        if !self.width_over_height.is_finite() || self.width_over_height <= 0.0 {
            return None;
        }
        let width = ui.available_width();
        let height = width / self.width_over_height;
        let (rect, _) = ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::hover());
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect));
        Some(contents(&mut child))
    }
}
