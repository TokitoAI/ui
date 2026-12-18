//! A glyph painted mirrored left to right.
use egui::epaint::{Mesh, TessellationOptions, Tessellator, TextShape};
use egui::{Color32, FontId, Painter, Pos2, Shape};

/// Paint `glyph` in `font` and `color` with its centre at `centre`, flipped
/// left to right about that centre.
///
/// Some icons point somewhere: the door and arrow of "sign out" leave to the
/// right. In a right-to-left layout they must leave to the left, and the icon
/// font has no mirrored copy of them, so the glyph is laid out as text,
/// tessellated, and its vertices are reflected about the centre. The mesh
/// covers the same area as the unmirrored glyph would, reflected.
///
/// ```
/// # use tokito_ui::{icons, studio::paint_mirrored};
/// # egui::__run_test_ui(|ui| {
/// paint_mirrored(
///     ui.painter(),
///     egui::pos2(20.0, 20.0),
///     icons::ph::SIGN_OUT,
///     icons::font(16.0),
///     egui::Color32::WHITE,
/// );
/// # });
/// ```
pub fn paint_mirrored(painter: &Painter, centre: Pos2, glyph: &str, font: FontId, color: Color32) {
    let galley = painter.layout_no_wrap(glyph.to_owned(), font, color);
    let at = centre - galley.size() / 2.0;
    let ctx = painter.ctx();
    let font_texture = ctx.fonts_mut(|fonts| fonts.font_image_resolution());
    let mut tessellator = Tessellator::new(
        ctx.pixels_per_point(),
        TessellationOptions::default(),
        font_texture,
        Vec::new(),
    );
    let mut mesh = Mesh::default();
    tessellator.tessellate_text(&TextShape::new(at, galley, color), &mut mesh);
    for vertex in &mut mesh.vertices {
        vertex.pos.x = 2.0 * centre.x - vertex.pos.x;
    }
    painter.add(Shape::mesh(mesh));
}
