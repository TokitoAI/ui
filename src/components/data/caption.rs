//! Upper-case, letter-spaced caption text.
//!
//! Use [`caption_label`] for a card's section label. The table headers use the same
//! style, so a caption and a column header line up visually.
use crate::tokens::Tokens;
use egui::{Color32, Response, Ui};

/// Upper-case caption text with a little tracking — table headers and card
/// section labels ("OFFERS · INDIA ₹").
pub fn caption_job(t: &Tokens, text: &str, color: Color32) -> egui::text::LayoutJob {
    let mut job = egui::text::LayoutJob::default();
    job.append(
        &text.to_uppercase(),
        0.0,
        egui::text::TextFormat {
            font_id: egui::FontId::proportional(t.typography.caption),
            color,
            extra_letter_spacing: t.sizes.caption_tracking,
            ..Default::default()
        },
    );
    job
}

/// An upper-case, tracked, muted caption — a card's section label
/// ("PRICE BREAKS · DIGIKEY", "ON THIS BOARD"). Matches [`data_table`](crate::components::data_table)'s
/// header captions.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// # use tokito_ui::{components::*, icons::ph};
/// let t = tokito_ui::theme::tokens(ui.ctx());
/// caption_label(ui,&t,"Parts");
/// # });
/// ```
pub fn caption_label(ui: &mut Ui, t: &Tokens, text: &str) -> Response {
    ui.label(caption_job(t, text, t.colors.subtle_foreground))
}
