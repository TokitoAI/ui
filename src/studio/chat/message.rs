use super::*;
use crate::tokens::Tokens;
use egui::{Align, Layout, TextStyle, Ui};

/// A right-anchored user message that hugs short text and wraps long text.
///
/// Unlike the generic [`chat_bubble`] composition surface, this primitive
/// owns text measurement so a short prompt does not expand to the desktop
/// width. It grows with its content until the smaller of 72% of the host row
/// or 880 px, then wraps. The user avatar stays on the trailing edge.
pub fn chat_user_message(ui: &mut Ui, t: &Tokens, text: &str) {
    ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
        chat_avatar(ui, t, BubbleKind::User);
        ui.add_space(t.spacing.s3);

        let horizontal_margin = t.spacing.s4;
        let max_outer_width = (ui.available_width() * 0.72).min(t.sizes.content_width);
        let max_text_width = (max_outer_width - horizontal_margin * 2.0).max(1.0);
        let font_id = TextStyle::Body.resolve(ui.style());
        let galley = ui.fonts_mut(|fonts| {
            fonts.layout(
                text.to_owned(),
                font_id,
                t.colors.foreground,
                max_text_width,
            )
        });

        egui::Frame::new()
            .fill(t.studio.chat.bubble_bg_user)
            .corner_radius(egui::CornerRadius::same((t.radius.lg) as u8))
            .inner_margin(egui::Margin::symmetric(
                horizontal_margin as i8,
                t.spacing.s3 as i8,
            ))
            .show(ui, |ui| {
                ui.add(egui::Label::new(galley).selectable(true));
            });
    });
}
