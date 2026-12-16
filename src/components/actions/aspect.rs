//! A frame whose height follows the available width.
use crate::tokens::Tokens;
use egui::Ui;

/// `width_over_height` is the caller's ratio. A ratio that is not finite and
/// greater than zero allocates nothing and does not run `contents`.
///
/// ```
/// # fn demo(ui: &mut egui::Ui, t: &tokito_ui::Tokens) {
/// let _ = tokito_ui::components::AspectRatio::new(16.0 / 9.0).show(ui, t, |ui| {
///     ui.label("Frame");
/// });
/// # }
/// ```
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct AspectRatio {
    width_over_height: f32,
}

impl AspectRatio {
    pub fn new(width_over_height: f32) -> Self {
        Self { width_over_height }
    }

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
        Some(
            ui.allocate_ui_with_layout(
                egui::vec2(width, height),
                egui::Layout::top_down(egui::Align::Min),
                contents,
            )
            .inner,
        )
    }
}
