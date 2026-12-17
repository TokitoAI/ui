//! The heading of a section inside a page.
//!
//! [`SectionHeader`] draws a title with an optional description and a trailing
//! action link. [`section_header`] is the short form for a title and an action.
//! Reach for it to name a group of settings or content on a page. For the top of a
//! page use a page header.

use crate::components::*;
use crate::tokens::Tokens;
use egui::{Align, Layout, Response, RichText, TextStyle, Ui};

/// Builder for a section heading (`Role::Heading`, default level 2) with
/// optional description and trailing action link.
///
/// # Accessibility
///
/// The title is a heading at the level set by
/// [`heading_level`](SectionHeader::heading_level), level 2 by default. The action
/// is a link with its own focus and keys.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// let resp = tokito_ui::components::SectionHeader::new("Net classes")
///     .description("Track widths and clearances per net class")
///     .action("Add class")
///     .show(ui, &t);
/// let _ = resp.is_some_and(|r| r.clicked());
/// # });
/// ```
#[must_use]
#[derive(Clone, Debug)]
pub struct SectionHeader<'a> {
    title: &'a str,
    description: Option<&'a str>,
    action: Option<&'a str>,
    heading_level: usize,
}

impl<'a> SectionHeader<'a> {
    /// Creates a section header with `title`, no description or action and heading level 2.
    pub fn new(title: &'a str) -> Self {
        Self {
            title,
            description: None,
            action: None,
            heading_level: 2,
        }
    }

    /// Adds a muted description below the title. An empty string adds none.
    pub fn description(mut self, description: &'a str) -> Self {
        if !description.is_empty() {
            self.description = Some(description);
        }
        self
    }

    /// Adds a link with this label at the opposite edge of the title. Read its click from the response of [`show`](SectionHeader::show).
    pub fn action(mut self, label: &'a str) -> Self {
        self.action = Some(label);
        self
    }

    /// Override the AccessKit heading level (`1..=6`, default `2`).
    pub fn heading_level(mut self, level: usize) -> Self {
        self.heading_level = level.clamp(1, 6);
        self
    }

    /// Draws the header and returns the action link's [`Response`], or `None` when there is no action.
    pub fn show(self, ui: &mut Ui, t: &Tokens) -> Option<Response> {
        let rtl = crate::theme::is_rtl(ui.ctx());
        let mut action_resp = None;
        ui.allocate_ui_with_layout(
            egui::vec2(ui.available_width(), ui.spacing().interact_size.y),
            crate::theme::horizontal(ui.ctx(), Align::Center),
            |ui| {
                let h2 = TextStyle::Name("h2".into());
                let rich = if ui.style().text_styles.contains_key(&h2) {
                    RichText::new(self.title).text_style(h2)
                } else {
                    RichText::new(self.title).size(t.typography.subtitle)
                };
                let heading = ui.label(crate::theme::weight(
                    rich.color(t.colors.foreground),
                    t.typography.weight_semibold,
                ));
                crate::a11y::heading(&heading, self.title, self.heading_level);
                if let Some(action) = self.action {
                    let opposite = if rtl {
                        Layout::left_to_right(Align::Center)
                    } else {
                        Layout::right_to_left(Align::Center)
                    };
                    ui.with_layout(opposite, |ui| {
                        action_resp = Some(link(ui, t, action));
                    });
                }
            },
        );
        if let Some(desc) = self.description {
            ui.add_space(t.spacing.s1);
            ui.add(
                egui::Label::new(
                    RichText::new(desc)
                        .size(t.typography.small)
                        .color(t.colors.subtle_foreground),
                )
                .wrap(),
            );
        }
        action_resp
    }
}

/// A section header: an `h2` title with an optional trailing action link.
///
/// Returns `Some(response)` for the action link when `action` is given, so the
/// caller can test `.clicked()` (and anything else a [`Response`] carries).
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// if let Some(resp) = tokito_ui::components::section_header(ui, &t, "Defaults", Some("Save")) {
///     let _ = resp.clicked();
/// }
/// # });
/// ```
pub fn section_header(
    ui: &mut Ui,
    t: &Tokens,
    title: &str,
    action: Option<&str>,
) -> Option<Response> {
    let mut builder = SectionHeader::new(title);
    if let Some(a) = action {
        builder = builder.action(a);
    }
    builder.show(ui, t)
}
