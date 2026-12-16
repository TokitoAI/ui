use crate::tokens::Tokens;
use egui::Ui;
use std::hash::Hash;

/// Reserve a bottom footer before laying out a neighbouring scrolling body.
/// Call this before [`scrollable_content`](crate::components::scrollable_content); the footer stays reachable while
/// long inspector content scrolls independently above it.
pub fn docked_footer<R>(
    ui: &mut Ui,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    height: f32,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> R {
    let height = height.clamp(0.0, ui.available_height().max(0.0));
    egui::Panel::bottom(egui::Id::unique(id_source))
        .exact_size(height)
        .resizable(false)
        .show_separator_line(false)
        .frame(
            egui::Frame::new()
                .fill(t.colors.background)
                .inner_margin(egui::Margin {
                    top: t.spacing.s2 as i8,
                    ..Default::default()
                }),
        )
        .show(ui, |ui| {
            egui::ScrollArea::vertical()
                .id_salt("footer_scroll")
                .max_height(ui.available_height().max(0.0))
                .auto_shrink([false, false])
                .show(ui, add_contents)
                .inner
        })
        .inner
}
