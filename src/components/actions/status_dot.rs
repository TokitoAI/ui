use crate::components::*;
use crate::tokens::Tokens;
use egui::{Response, Sense, Ui, Vec2};

/// A small filled status dot (`diameter` px) in a [`BannerKind`] tone — the
/// at-a-glance "fine / needs attention" marker leading a table row.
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
