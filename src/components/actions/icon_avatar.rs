//! A glyph on a tinted disc.
use crate::icons;
use crate::tokens::Tokens;
use egui::{Response, Sense, Ui, Vec2};

/// A Phosphor glyph in a tinted disc for an empty state or greeting.
/// The glyph scales with the diameter and uses the primary ink and wash.
///
/// `glyph` is a [`crate::icons::ph`] constant and `diameter` is the disc's
/// width and height in points. The glyph is 46% of the diameter. The disc is
/// not focusable. It reports an image named by [`crate::icons::accessible_name`]
/// for the glyph.
///
/// ```
/// # use tokito_ui::{components::icon_avatar, icons::ph, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// icon_avatar(ui, &t, ph::FOLDER, 48.0);
/// # });
/// ```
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
