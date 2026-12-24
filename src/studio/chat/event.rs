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
        event_glyph(ui, t, glyph);
        ui.add_space(t.spacing.s1);
        let _ = event_line(ui, t, text);
    });
}

fn event_glyph(ui: &mut Ui, t: &Tokens, glyph: &str) {
    let (r, _) = ui.allocate_exact_size(Vec2::splat(t.typography.label), Sense::hover());
    ui.painter().text(
        r.center(),
        egui::Align2::CENTER_CENTER,
        glyph,
        icons::font(t.sizes.icon_base),
        t.colors.subtle_foreground,
    );
}

fn event_line(ui: &mut Ui, t: &Tokens, text: &str) -> egui::Response {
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
    response
}

/// Draw a [`chat_event`] row with one small trailing action, such as Retry
/// on a failed run. The glyph and the line sit where `chat_event` puts
/// them, so action rows and plain rows share one text column. The action
/// is a small ghost button that follows the line on the same row, one item
/// gap after it; a long line wraps before the action so it stays on screen.
/// Returns `true` on the frame the action is clicked.
///
/// # Accessibility
///
/// The line is a `Role::Label` named by `text`, as in [`chat_event`]. The
/// action is its own button named by `action`, and the line describes it,
/// so a screen reader on the button hears the action and then the line.
///
/// ```
/// # use tokito_ui::{icons, studio::chat_event_action, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// if chat_event_action(ui, &t, icons::ph::WARNING_CIRCLE, "Connection lost.", "Retry") {
///     // start the run again
/// }
/// # });
/// ```
pub fn chat_event_action(ui: &mut Ui, t: &Tokens, glyph: &str, text: &str, action: &str) -> bool {
    crate::theme::row(ui, |ui| {
        ui.add_space(t.spacing.s7);
        event_glyph(ui, t, glyph);
        ui.add_space(t.spacing.s1);
        let action_width = crate::theme::weighted_galley(
            ui,
            action,
            t.typography.label,
            t.typography.weight_medium,
            egui::Color32::PLACEHOLDER,
        )
        .size()
        .x + ActionSize::Sm.pad(t) * 2.0;
        let text_width =
            (ui.available_width() - ui.spacing().item_spacing.x - action_width).max(t.spacing.s7);
        let line = ui
            .scope(|ui| {
                ui.set_max_width(text_width);
                event_line(ui, t, text)
            })
            .inner;
        let button = Button::new(action)
            .variant(ActionVariant::Ghost)
            .size(ActionSize::Sm)
            .height(t.sizes.control_xs)
            .label_font(t.typography.label, t.typography.weight_medium)
            .show(ui, t);
        crate::a11y::described_by(&button, line.id);
        button.clicked()
    })
    .inner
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
