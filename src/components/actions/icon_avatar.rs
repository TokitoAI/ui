use crate::icons;
use crate::tokens::Tokens;
use egui::{Response, Sense, Ui, Vec2};

/// A Phosphor glyph in a tinted disc for an empty state or greeting.
/// The glyph scales with the diameter and uses the primary ink and wash.
pub fn icon_avatar(ui: &mut Ui, t: &Tokens, glyph: &str, diameter: f32) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(diameter), Sense::hover());
    crate::a11y::describe(&response, egui::Role::Image, icons::accessible_name(glyph));
    ui.painter()
        .circle_filled(rect.center(), diameter * 0.5, t.colors.primary_soft);
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        glyph,
        icons::font(diameter * 0.46),
        t.colors.primary,
    );
    response
}
