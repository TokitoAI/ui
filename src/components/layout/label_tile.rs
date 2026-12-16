use crate::components::*;
use crate::icons;
use crate::tokens::Tokens;
use egui::{Response, Sense, Stroke, Ui, Vec2};

/// A rounded square tile with a short centred caption (a package name,
/// `"LQFP-48"`) or, when `text` is empty, a centred Phosphor `glyph` — the
/// visual anchor at the head of a detail view.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// let _ = tokito_ui::components::label_tile(
///     ui,
///     &t,
///     "LQFP-48",
///     tokito_ui::icons::ph::CPU,
///     44.0,
/// );
/// # });
/// ```
pub fn label_tile(ui: &mut Ui, t: &Tokens, text: &str, glyph: &str, side: f32) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(side), Sense::hover());
    ui.painter()
        .rect_filled(rect, t.radius.rounding_md(), t.colors.card_hover);
    ui.painter().rect_stroke(
        rect.shrink(t.sizes.stroke * 0.5),
        t.radius.rounding_md(),
        Stroke::new(t.sizes.stroke, t.colors.border),
        egui::StrokeKind::Inside,
    );
    if text.is_empty() {
        crate::a11y::describe(&response, egui::Role::Image, icons::accessible_name(glyph));
        ui.painter().text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            glyph,
            icons::font(side * 0.4),
            t.colors.subtle_foreground,
        );
    } else {
        crate::a11y::describe(&response, egui::Role::Label, text);
        let g = elided(
            ui,
            text,
            egui::FontId::proportional(t.typography.caption),
            t.colors.subtle_foreground,
            side - t.spacing.s2,
        );
        ui.painter().galley(
            rect.center() - g.size() / 2.0,
            g,
            t.colors.subtle_foreground,
        );
    }
    response
}
