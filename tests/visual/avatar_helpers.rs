use egui::*;
use tokito_ui::{testing, Tokens};
pub(super) fn paint_frame(
    ctx: &egui::Context,
    mut add: impl FnMut(&mut Ui) -> Rect,
) -> (Vec<Shape>, Rect) {
    let mut rect = Rect::NOTHING;
    let output = testing::measure(ctx, egui::RawInput::default(), |ui| {
        rect = add(ui);
    });
    let mut shapes = Vec::new();
    testing::visit_shapes(&output, |shape| shapes.push(shape.clone()));
    (shapes, rect)
}

pub(super) fn test_ctx(palette: Tokens) -> (egui::Context, Tokens) {
    let ctx = egui::Context::default();
    let t = palette;
    tokito_ui::theme::apply(&ctx, &t);
    (ctx, t)
}

pub(super) fn test_texture(ctx: &egui::Context, w: usize, h: usize) -> TextureHandle {
    ctx.load_texture(
        "test-avatar",
        egui::ColorImage::filled([w, h], Color32::from_rgb(200, 30, 30)),
        egui::TextureOptions::LINEAR,
    )
}
pub(super) fn has_texture_mesh(shapes: &[Shape], id: TextureId) -> bool {
    shapes
        .iter()
        .any(|s| matches!(s, Shape::Mesh(m) if m.texture_id == id))
}
