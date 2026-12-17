//! One-line transcript notes: finished tool steps and system events, and the
//! live version with a spinner.
//!
//! Reach for these between chat bubbles when something happened that is not a
//! message, such as "Searched the parts catalog".

use crate::components::*;
use crate::icons;
use crate::tokens::Tokens;
use egui::{RichText, Sense, Ui, Vec2};

/// Draw a quiet, readable transcript note for tool activity and system
/// events: an icon `glyph` and one wrapped line of `text`. Unlike a chat
/// bubble this is low-chrome, but it keeps the same avatar gutter so the
/// transcript reads as one aligned conversation.
///
/// # Accessibility
///
/// The line is a `Role::Label` whose accessible name is `text` with any
/// icon-font glyphs removed, so a screen reader hears the words and not the
/// icon.
///
/// ```
/// # use tokito_ui::{icons, studio::chat_event, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// chat_event(ui, &t, icons::ph::MAGNIFYING_GLASS, "Searched the parts catalog");
/// # });
/// ```
pub fn chat_event(ui: &mut Ui, t: &Tokens, glyph: &str, text: &str) {
    crate::theme::row(ui, |ui| {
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

/// Draw in-flight tool progress. It uses the same gutter as [`chat_event`],
/// but an accent spinner replaces the static glyph so a long catalog search
/// cannot look identical to finished history. `elapsed` (`"47s"`,
/// `"1m 12s"`) trails the text in the muted foreground colour; pass `None` or
/// a blank string to leave it out.
///
/// The spinner schedules its own repaints, so the host needs no new events to
/// keep it moving; under reduced motion it holds still.
///
/// # Accessibility
///
/// The line is a `Role::Status` marked busy. Its name is the text plus the
/// elapsed time, for example "Searching parts · 47s".
///
/// ```
/// # use tokito_ui::{studio::chat_live_event, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// chat_live_event(ui, &t, "Searching parts", Some("47s"));
/// # });
/// ```
pub fn chat_live_event(ui: &mut Ui, t: &Tokens, text: &str, elapsed: Option<&str>) {
    crate::theme::row(ui, |ui| {
        ui.add_space(t.spacing.s7);
        // Same 13 pt box as chat_event's glyph so live and finished rows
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
