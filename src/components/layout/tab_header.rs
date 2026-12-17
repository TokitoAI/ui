//! The heading at the top of a studio tab.
//!
//! [`TabHeader`] draws a prominent title, an optional line of muted metadata and
//! a row of actions at the opposite edge. [`tab_header`] is the short form. Reach
//! for it at the top of a tab's content, such as a table with its export button.
//! For a page heading use a page header.

use crate::tokens::Tokens;
use egui::{Align, InnerResponse, Layout, RichText, Ui};

/// Builder for a studio-tab heading (`Role::Heading`, default level 1) with an
/// optional muted metadata line and trailing actions aligned to the opposite
/// inline edge.
///
/// # Accessibility
///
/// The title is a heading at the level set by
/// [`heading_level`](TabHeader::heading_level), level 1 by default.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// let _ = tokito_ui::components::TabHeader::new("Bill of materials")
///     .meta("7 lines · 15 parts per board")
///     .show(ui, &t, |ui| {
///         let _ = ui.button("Export CSV");
///     });
/// # });
/// ```
#[must_use]
#[derive(Clone, Debug)]
pub struct TabHeader<'a> {
    title: &'a str,
    meta: Option<&'a str>,
    heading_level: usize,
}

impl<'a> TabHeader<'a> {
    /// Creates a tab header with `title`, no metadata and heading level 1.
    pub fn new(title: &'a str) -> Self {
        Self {
            title,
            meta: None,
            heading_level: 1,
        }
    }

    /// Adds a muted summary line below the title. An empty string adds none.
    pub fn meta(mut self, meta: &'a str) -> Self {
        if !meta.is_empty() {
            self.meta = Some(meta);
        }
        self
    }

    /// Override the AccessKit heading level (`1..=6`, default `1`).
    pub fn heading_level(mut self, level: usize) -> Self {
        self.heading_level = level.clamp(1, 6);
        self
    }

    /// Draws the title, the metadata and `add_actions` on the opposite inline edge, `sizes.control_md` tall.
    ///
    /// The value `add_actions` returns comes back in the [`InnerResponse`].
    pub fn show<R>(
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
                crate::theme::horizontal(ui.ctx(), Align::Max),
                |ui| {
                    ui.with_layout(crate::theme::vertical(ui.ctx()), |ui| {
                        ui.spacing_mut().item_spacing.y = t.spacing.s1;
                        let heading = ui.label(crate::theme::weight(
                            RichText::new(self.title)
                                .size(t.typography.title + t.spacing.half)
                                .color(t.colors.foreground),
                            t.typography.weight_semibold,
                        ));
                        crate::a11y::heading(&heading, self.title, self.heading_level);
                        if let Some(meta) = self.meta {
                            ui.label(
                                RichText::new(meta)
                                    .size(t.typography.compact)
                                    .color(t.colors.subtle_foreground),
                            );
                        }
                    });
                    let opposite = if rtl {
                        Layout::left_to_right(Align::Max)
                    } else {
                        Layout::right_to_left(Align::Max)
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

/// A studio-tab heading: a prominent title over one muted meta line
/// ("7 lines · 15 parts per board"), with `add_actions` laid out on the
/// opposite inline edge.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// tokito_ui::components::tab_header(ui, &t, "Bill of materials", "7 lines", |_| {});
/// # });
/// ```
pub fn tab_header(
    ui: &mut Ui,
    t: &Tokens,
    title: &str,
    meta: &str,
    add_actions: impl FnOnce(&mut Ui),
) {
    let _ = TabHeader::new(title).meta(meta).show(ui, t, add_actions);
}
