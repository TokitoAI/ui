//! The heading at the top of a page.
//!
//! [`PageHeader`] draws a large title with an optional muted subtitle and, with
//! [`PageHeader::show_with_actions`], buttons on the opposite edge. [`page_header`]
//! is the short form for a title and a subtitle. Reach for it once at the top of a
//! page. For a heading inside a page use a section header, and for a studio tab use
//! a tab header.

use crate::tokens::Tokens;
use egui::{Align, InnerResponse, Layout, Response, RichText, TextStyle, Ui};

/// Builder for a structured page heading with optional subtitle, configurable
/// heading level, RTL support, and optional trailing actions.
///
/// # Accessibility
///
/// The title is a heading at the level set by
/// [`heading_level`](PageHeader::heading_level), level 1 by default.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// let _ = tokito_ui::components::PageHeader::new("Projects")
///     .subtitle("Manage your schematics and boards")
///     .show(ui, &t);
/// # });
/// ```
#[must_use]
#[derive(Clone, Debug)]
pub struct PageHeader<'a> {
    title: &'a str,
    subtitle: Option<&'a str>,
    heading_level: usize,
}

impl<'a> PageHeader<'a> {
    /// Creates a page header with `title`, no subtitle and heading level 1.
    pub fn new(title: &'a str) -> Self {
        Self {
            title,
            subtitle: None,
            heading_level: 1,
        }
    }

    /// Adds a muted subtitle below the title. An empty string adds none.
    pub fn subtitle(mut self, subtitle: &'a str) -> Self {
        if !subtitle.is_empty() {
            self.subtitle = Some(subtitle);
        }
        self
    }

    /// Override the AccessKit heading level (`1..=6`, default `1`).
    pub fn heading_level(mut self, level: usize) -> Self {
        self.heading_level = level.clamp(1, 6);
        self
    }

    /// Draws the title and subtitle and returns the response of the whole header.
    pub fn show(self, ui: &mut Ui, t: &Tokens) -> Response {
        let align = if crate::theme::is_rtl(ui.ctx()) {
            Align::Max
        } else {
            Align::Min
        };
        ui.with_layout(Layout::top_down(align), |ui| {
            let heading = ui.label(crate::theme::weight(
                RichText::new(self.title)
                    .text_style(TextStyle::Heading)
                    .color(t.colors.foreground),
                t.typography.weight_semibold,
            ));
            crate::a11y::heading(&heading, self.title, self.heading_level);
            if let Some(sub) = self.subtitle {
                ui.add_space(t.spacing.s1_5);
                ui.add(
                    egui::Label::new(
                        RichText::new(sub)
                            .size(t.typography.body)
                            .color(t.colors.subtle_foreground),
                    )
                    .wrap(),
                );
            }
        })
        .response
    }

    /// Draws the header with `add_actions` laid out against the opposite inline edge, `sizes.control_md` tall.
    ///
    /// The value `add_actions` returns comes back in the [`InnerResponse`].
    pub fn show_with_actions<R>(
        self,
        ui: &mut Ui,
        t: &Tokens,
        add_actions: impl FnOnce(&mut Ui) -> R,
    ) -> InnerResponse<R> {
        let rtl = crate::theme::is_rtl(ui.ctx());
        let mut out = None;
        let resp = ui
            .allocate_ui_with_layout(
                egui::vec2(ui.available_width(), t.sizes.control_md),
                crate::theme::horizontal(ui.ctx(), Align::Center),
                |ui| {
                    ui.with_layout(crate::theme::vertical(ui.ctx()), |ui| {
                        let heading = ui.label(crate::theme::weight(
                            RichText::new(self.title)
                                .text_style(TextStyle::Heading)
                                .color(t.colors.foreground),
                            t.typography.weight_semibold,
                        ));
                        crate::a11y::heading(&heading, self.title, self.heading_level);
                        if let Some(sub) = self.subtitle {
                            ui.add_space(t.spacing.s1_5);
                            ui.add(
                                egui::Label::new(
                                    RichText::new(sub)
                                        .size(t.typography.body)
                                        .color(t.colors.subtle_foreground),
                                )
                                .wrap(),
                            );
                        }
                    });
                    let opposite = if rtl {
                        Layout::left_to_right(Align::Center)
                    } else {
                        Layout::right_to_left(Align::Center)
                    };
                    ui.with_layout(opposite, |ui| {
                        ui.spacing_mut().item_spacing.x = t.spacing.s2;
                        out = Some(add_actions(ui));
                    });
                },
            )
            .response;
        InnerResponse::new(out.expect("actions ran"), resp)
    }
}

/// A page header: a large title over a muted subtitle.
///
/// The title is a level 1 heading. For another level, or for actions beside the
/// title, use [`PageHeader`].
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// tokito_ui::components::page_header(ui, &t, "Projects", "Recent schematics");
/// # });
/// ```
pub fn page_header(ui: &mut Ui, t: &Tokens, title: &str, subtitle: &str) {
    ui.with_layout(crate::theme::vertical(ui.ctx()), |ui| {
        let heading = ui.label(crate::theme::weight(
            RichText::new(title)
                .text_style(TextStyle::Heading)
                .color(t.colors.foreground),
            t.typography.weight_semibold,
        ));
        crate::a11y::heading(&heading, title, 1);
        ui.add_space(t.spacing.s1_5);
        ui.label(
            RichText::new(subtitle)
                .size(t.typography.body)
                .color(t.colors.subtle_foreground),
        );
    });
}
