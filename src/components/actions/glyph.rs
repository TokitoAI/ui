use crate::icons;
use egui::{Color32, Rect};

/// Helper closure for a toolbar button that paints a centred Phosphor
/// glyph at a sensible size for the button.
///
/// ```
/// # fn toolbar(ui: &mut egui::Ui, t: &tokito_ui::Tokens) {
/// use tokito_ui::{components::paint_phosphor_glyph, icons::ph};
/// let rect = ui.allocate_space(egui::Vec2::splat(t.sizes.control_md)).1;
/// paint_phosphor_glyph(ph::PEN_NIB)(ui.painter(), rect, t.colors.foreground);
/// # }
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
