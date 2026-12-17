//! A filled status dot.
use crate::components::*;
use crate::tokens::Tokens;
use egui::{Response, Sense, Ui, Vec2};

/// A small filled status dot (`diameter` points) in a [`BannerKind`] tone, the
/// at-a-glance "fine / needs attention" marker leading a table row.
///
/// The dot is not focusable. It reports an image named by the tone:
/// "Information", "Success", "Warning", "Error" or "Highlight".
///
/// ```
/// # use tokito_ui::{components::{status_dot, BannerKind}, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// status_dot(ui, &t, BannerKind::Warning, 8.0);
/// # });
/// ```
pub fn status_dot(ui: &mut Ui, t: &Tokens, kind: BannerKind, diameter: f32) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(diameter), Sense::hover());
    crate::a11y::describe(
        &response,
        egui::Role::Image,
        match kind {
            BannerKind::Info => "Information",
            BannerKind::Success => "Success",
            BannerKind::Warning => "Warning",
            BannerKind::Danger => "Error",
            BannerKind::Accent => "Highlight",
        },
    );
    ui.painter()
        .circle_filled(rect.center(), diameter * 0.5, kind_accent(t, kind));
    response
}
