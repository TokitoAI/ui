//! A window: a title strip with a "Live" badge over a body.
use egui::{Align, Layout, Ui};
use tokito_ui::{components as c, icons::ph};

use crate::layout::Cx;

/// A card with a title strip one `s6` step and one `s1` step high (36 points by default). `body`
/// fills the rest and gets the library's own item spacing, `spacing.s3`, as the gallery has.
pub fn window_frame(ui: &mut Ui, cx: &Cx, title: &str, body: impl FnOnce(&mut Ui)) {
    let t = cx.t;
    egui::Frame::new()
        .fill(t.colors.card)
        .stroke((t.sizes.stroke, t.colors.border_strong))
        .corner_radius(t.radius.rounding_lg())
        .shadow(t.elevation.lg)
        .show(ui, |ui| {
            // The strip and its rule touch; the body below has its own spacing.
            ui.spacing_mut().item_spacing.y = 0.0;
            ui.set_width(ui.available_width());
            let strip_height = t.spacing.s6 + t.spacing.s1;
            let (strip, _) = ui.allocate_exact_size(
                egui::vec2(ui.available_width(), strip_height),
                egui::Sense::hover(),
            );
            let mut row = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(strip.shrink2(egui::vec2(t.spacing.s3_5, 0.0)))
                    .layout(Layout::left_to_right(Align::Center)),
            );
            row.label(
                egui::RichText::new(ph::SQUARES_FOUR)
                    .color(t.colors.subtle_foreground)
                    .size(t.sizes.icon_sm),
            );
            row.label(
                egui::RichText::new(title)
                    .size(t.typography.label)
                    .color(t.colors.muted_foreground),
            );
            row.with_layout(Layout::right_to_left(Align::Center), |ui| {
                c::badge(ui, t, "Live")
            });
            let line = egui::Rect::from_min_size(
                strip.left_bottom(),
                egui::vec2(strip.width(), t.sizes.stroke),
            );
            ui.painter().rect_filled(line, 0.0, t.colors.border);
            ui.add_space(t.sizes.stroke);
            ui.spacing_mut().item_spacing = egui::vec2(t.spacing.s3, t.spacing.s3);
            body(ui);
        });
}
