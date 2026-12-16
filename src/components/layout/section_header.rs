use crate::components::*;
use crate::tokens::Tokens;
use egui::{Align, Layout, Response, RichText, TextStyle, Ui};

/// A section header: an `h2` title with an optional right-aligned action link.
///
/// Returns `Some(response)` for the action link when `action` is given, so the
/// caller can test `.clicked()` (and anything else a [`Response`] carries).
pub fn section_header(
    ui: &mut Ui,
    t: &Tokens,
    title: &str,
    action: Option<&str>,
) -> Option<Response> {
    let mut action_resp = None;
    ui.horizontal(|ui| {
        let heading = ui.label(crate::theme::weight(
            RichText::new(title)
                .text_style(TextStyle::Name("h2".into()))
                .color(t.colors.foreground),
            t.typography.weight_semibold,
        ));
        crate::a11y::heading(&heading, title, 2);
        if let Some(action) = action {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                action_resp = Some(link(ui, t, action));
            });
        }
    });
    action_resp
}
