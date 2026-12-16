use crate::tokens::Tokens;
use egui::{Align, InnerResponse, Layout, Response, RichText, TextStyle, Ui};

/// Builder for a structured page heading with optional subtitle, configurable
/// heading level, RTL support, and optional trailing actions.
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
    /// Create a page header with `title` (default heading level 1).
    pub fn new(title: &'a str) -> Self {
        Self {
            title,
            subtitle: None,
            heading_level: 1,
        }
    }

    /// Add a muted subtitle below the title.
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

    /// Render the page header without trailing actions.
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

    /// Render the page header with trailing actions aligned to the opposite inline edge.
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
                    ui.vertical(|ui| {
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
/// ```
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// tokito_ui::components::page_header(ui, &t, "Projects", "Recent schematics");
/// # });
/// ```
pub fn page_header(ui: &mut Ui, t: &Tokens, title: &str, subtitle: &str) {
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
}
