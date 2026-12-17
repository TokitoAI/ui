//! Paint callbacks for glyph-only controls.
use crate::icons;
use egui::{Color32, Rect};

/// Helper closure for a toolbar button that paints a centred Phosphor
/// glyph at a sensible size for the button.
///
/// The returned closure takes the painter, the button's rect and the ink. It
/// draws `glyph` centred in the rect at half the rect's shorter side, kept
/// between `sizes.icon_base` and `sizes.icon_xl`. It allocates nothing and
/// adds no accessibility node, so the caller names the button.
///
/// ```
/// # use tokito_ui::{components::paint_phosphor_glyph, icons::ph, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// let rect = ui.allocate_space(egui::Vec2::splat(t.sizes.control_md)).1;
/// paint_phosphor_glyph(ph::PEN_NIB)(ui.painter(), rect, t.colors.foreground);
/// # });
/// ```
pub fn paint_phosphor_glyph(glyph: &'static str) -> impl FnOnce(&egui::Painter, Rect, Color32) {
    move |painter, rect, ink| {
        let side = rect.width().min(rect.height());
        let t = crate::theme::tokens(painter.ctx());
        let glyph_size = (side * 0.5).clamp(t.sizes.icon_base, t.sizes.icon_xl);
        painter.text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            glyph,
            icons::font(glyph_size),
            ink,
        );
    }
}
