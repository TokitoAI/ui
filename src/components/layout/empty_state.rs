use crate::tokens::Tokens;
use egui::{RichText, Ui};

/// A muted "nothing to show here" placeholder card.
///
/// Used as the body content of a panel that would otherwise be empty
/// (no search results, no items in the list, no recent files). Centred
/// text, soft card background, no border.
pub fn empty_state(ui: &mut Ui, t: &Tokens, message: &str) {
    egui::Frame::new()
        .fill(t.colors.card)
        .corner_radius(t.radius.rounding_sm())
        .inner_margin(egui::Margin::same((t.spacing.s3_5) as i8))
        .show(ui, |ui| {
            ui.centered_and_justified(|ui| {
                ui.label(
                    RichText::new(message)
                        .size(t.typography.small)
                        .color(t.colors.subtle_foreground),
                );
            });
        });
}
