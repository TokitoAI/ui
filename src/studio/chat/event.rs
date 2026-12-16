use crate::components::*;
use crate::icons;
use crate::tokens::Tokens;
use egui::{RichText, Sense, Ui, Vec2};

/// Quiet, readable transcript metadata for tool activity and system events.
/// Unlike a chat bubble this is deliberately low-chrome, but it keeps the
/// same avatar gutter so the transcript reads as one aligned conversation.
/// Named for accessibility / kittest so screen readers hear the real brief
/// (including collapsed “{brief} · N steps” and empty-end system notes).
pub fn chat_event(ui: &mut Ui, t: &Tokens, glyph: &str, text: &str) {
    ui.horizontal(|ui| {
        ui.add_space(t.spacing.s7);
        let (r, _) = ui.allocate_exact_size(Vec2::splat(t.typography.label), Sense::hover());
        ui.painter().text(
            r.center(),
            egui::Align2::CENTER_CENTER,
            glyph,
            icons::font(t.typography.label),
            t.colors.muted_foreground,
        );
        ui.add_space(t.spacing.s1);
        let response = ui.add(
            egui::Label::new(
                RichText::new(text)
                    .size(t.typography.label)
                    .color(t.colors.subtle_foreground),
            )
            .wrap()
            .selectable(false),
        );
        response.widget_info(|| crate::a11y::labelled(egui::Role::Label, true, text));
    });
}

/// In-flight tool progress — same gutter as [`chat_event`], but an accent
/// spinner replaces the static glyph so a long catalog search cannot look
/// identical to finished history. `elapsed` (`47s`, `1m 12s`) trails in the
/// quieter `text_3` ink: the label says what, the clock proves it is alive.
///
/// Requests a short repaint so the spinner and the clock keep moving even
/// when the host receives no new events.
pub fn chat_live_event(ui: &mut Ui, t: &Tokens, text: &str, elapsed: Option<&str>) {
    ui.horizontal(|ui| {
        ui.add_space(t.spacing.s7);
        // Same 13 px box as chat_event's glyph so live and finished rows
        // share one text column.
        spinner(ui, t, t.typography.label);
        ui.add_space(t.spacing.s1);
        let font = egui::FontId::proportional(t.typography.label);
        let mut job = egui::text::LayoutJob::default();
        job.append(
            text,
            0.0,
            egui::TextFormat {
                font_id: font.clone(),
                color: t.colors.subtle_foreground,
                ..Default::default()
            },
        );
        if let Some(elapsed) = elapsed.filter(|e| !e.trim().is_empty()) {
            job.append(
                &format!(" · {elapsed}"),
                0.0,
                egui::TextFormat {
                    font_id: font,
                    color: t.colors.muted_foreground,
                    ..Default::default()
                },
            );
        }
        let label = job.text.clone();
        let r = ui.add(egui::Label::new(job).wrap().selectable(false));
        crate::a11y::describe(&r, egui::Role::Status, &label);
        crate::a11y::busy(&r);
    });
}
