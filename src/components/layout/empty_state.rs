//! Empty states: what to show when there is nothing to show.
//!
//! [`Empty`] is the composable version, with an icon or custom media, a heading, a
//! description and an actions slot, in three framings ([`EmptyVariant`]) and two
//! densities ([`EmptySize`]). [`empty_state`] is a quiet one-line placeholder for
//! inside a list or card. For a full page with icon and buttons you can also use
//! [`empty_panel`](crate::components::empty_panel). Reach for these when a list,
//! table or page has no content yet, and say what to do next.

use crate::components::layout::new_tile::paint_dashed_rect;
use crate::icons;
use crate::tokens::Tokens;
use egui::{
    Align, Align2, Color32, InnerResponse, Layout, Response, RichText, Sense, Stroke, TextStyle,
    Ui, Vec2,
};
use std::hash::Hash;

/// Visual framing variant for [`Empty`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum EmptyVariant {
    /// Clean borderless centred stack (shadcn default).
    #[default]
    Default,
    /// Raised card surface with solid hairline border.
    Card,
    /// Transparent surface framed by a dashed border (`border-dashed`).
    Dashed,
}

/// Visual treatment for [`Empty::media_icon`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum EmptyMediaVariant {
    /// Large circular accent-tinted visual badge.
    #[default]
    Default,
    /// Compact rounded-square muted icon container (shadcn `EmptyMedia variant="icon"`).
    Icon,
}

/// Vertical spacing density for [`Empty`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum EmptySize {
    /// Compact inline empty state.
    Sm,
    /// Full centred panel / page empty state.
    #[default]
    Default,
}

/// Composable empty state with media slot (`Default` / `Icon` / custom),
/// heading, wrapping description, action content slot, and `Role::Region` /
/// `Role::Heading` semantics.
///
/// # Accessibility
///
/// The empty state is a `Role::Region` named by the title, and the title is a
/// heading at the level set by [`heading_level`](Empty::heading_level), level 2 by
/// default. The actions passed to [`show_with_content`](Empty::show_with_content)
/// keep their own roles and keys.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// let _ = tokito_ui::components::Empty::new(ui, "no_boards", "No boards yet")
///     .variant(tokito_ui::components::EmptyVariant::Dashed)
///     .media_icon(
///         tokito_ui::icons::ph::CPU,
///         tokito_ui::components::EmptyMediaVariant::Icon,
///     )
///     .description("Create a schematic first, then sync it to a PCB layout.")
///     .show_with_content(ui, &t, |ui| {
///         let _ = ui.button("New schematic");
///     });
/// # });
/// ```
#[must_use]
#[derive(Clone, Debug)]
pub struct Empty<'a> {
    id: egui::Id,
    variant: EmptyVariant,
    size: EmptySize,
    title: &'a str,
    description: Option<&'a str>,
    media: Option<(&'a str, EmptyMediaVariant)>,
    heading_level: usize,
}

impl<'a> Empty<'a> {
    /// Creates an empty state with a stable `id_source` and `title`. It uses [`EmptyVariant::Default`] and [`EmptySize::Default`], with no description or media and heading level 2.
    pub fn new(ui: &Ui, id_source: impl Hash + std::fmt::Debug, title: &'a str) -> Self {
        Self {
            id: ui.make_persistent_id(id_source),
            variant: EmptyVariant::default(),
            size: EmptySize::default(),
            title,
            description: None,
            media: None,
            heading_level: 2,
        }
    }

    /// Choose `Default`, `Card`, or `Dashed` framing.
    pub fn variant(mut self, variant: EmptyVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Choose `Sm` or `Default` density.
    pub fn size(mut self, size: EmptySize) -> Self {
        self.size = size;
        self
    }

    /// Add explanatory muted copy below the title.
    pub fn description(mut self, description: &'a str) -> Self {
        if !description.is_empty() {
            self.description = Some(description);
        }
        self
    }

    /// Add a leading Phosphor glyph styled as `Default` (circular) or `Icon` (rounded square).
    pub fn media_icon(mut self, glyph: &'a str, variant: EmptyMediaVariant) -> Self {
        self.media = Some((glyph, variant));
        self
    }

    /// Override the AccessKit heading level (`1..=6`, default `2`).
    pub fn heading_level(mut self, level: usize) -> Self {
        self.heading_level = level.clamp(1, 6);
        self
    }

    /// Draws the empty state with no actions and returns the response of the whole region.
    pub fn show(self, ui: &mut Ui, t: &Tokens) -> Response {
        self.show_with_content(ui, t, |_| {}).response
    }

    /// Draws the empty state with `add_content` centred below the description, for buttons or other content.
    ///
    /// The value `add_content` returns comes back in the [`InnerResponse`].
    pub fn show_with_content<R>(
        self,
        ui: &mut Ui,
        t: &Tokens,
        add_content: impl FnOnce(&mut Ui) -> R,
    ) -> InnerResponse<R> {
        let media = self.media;
        let size = self.size;
        self.show_custom(
            ui,
            t,
            |ui| {
                if let Some((glyph, mvar)) = media {
                    draw_empty_media(ui, t, glyph, mvar, size);
                }
            },
            add_content,
        )
    }

    /// Draws the empty state with `add_media` in place of the built-in icon and `add_content` below the description.
    ///
    /// Use it when [`media_icon`](Empty::media_icon) is not enough, for example for an illustration.
    pub fn show_custom<M, R>(
        self,
        ui: &mut Ui,
        t: &Tokens,
        add_media: impl FnOnce(&mut Ui) -> M,
        add_content: impl FnOnce(&mut Ui) -> R,
    ) -> InnerResponse<R> {
        let pad = match self.size {
            EmptySize::Sm => t.spacing.s4,
            EmptySize::Default => t.spacing.s6,
        };
        let (fill, stroke) = match self.variant {
            EmptyVariant::Default => (Color32::TRANSPARENT, Stroke::NONE),
            EmptyVariant::Card => (
                t.colors.card,
                Stroke::new(t.sizes.stroke, t.colors.surface_edge()),
            ),
            EmptyVariant::Dashed => (Color32::TRANSPARENT, Stroke::NONE),
        };
        let width_id = self.id.with("content_w");
        let mut out = None;

        let region = crate::a11y::group(ui, self.id, egui::Role::Region, self.title, |ui| {
            let frame_resp = egui::Frame::new()
                .fill(fill)
                .corner_radius(t.radius.rounding_md())
                .stroke(stroke)
                .inner_margin(egui::Margin::same(pad as i8))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.with_layout(Layout::top_down(Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.y = match self.size {
                            EmptySize::Sm => t.spacing.s2,
                            EmptySize::Default => t.spacing.s3,
                        };
                        let _ = add_media(ui);
                        let h2 = TextStyle::Name("h2".into());
                        let title_rich = match self.size {
                            EmptySize::Sm if ui.style().text_styles.contains_key(&h2) => {
                                RichText::new(self.title).text_style(h2)
                            }
                            EmptySize::Sm => RichText::new(self.title).size(t.typography.subtitle),
                            EmptySize::Default => {
                                RichText::new(self.title).text_style(TextStyle::Heading)
                            }
                        };
                        let heading = ui.label(crate::theme::weight(
                            title_rich.color(t.colors.foreground),
                            t.typography.weight_semibold,
                        ));
                        crate::a11y::heading(&heading, self.title, self.heading_level);
                        if let Some(desc) = self.description {
                            let max_text_w = ui.available_width().min(t.sizes.panel_width);
                            ui.allocate_ui_with_layout(
                                egui::vec2(max_text_w, 0.0),
                                Layout::top_down(Align::Center),
                                |ui| {
                                    ui.add(
                                        egui::Label::new(
                                            RichText::new(desc)
                                                .size(t.typography.body)
                                                .color(t.colors.subtle_foreground),
                                        )
                                        .wrap_mode(egui::TextWrapMode::Wrap),
                                    );
                                },
                            );
                        }
                        let prev_w: f32 = ui.data(|d| d.get_temp(width_id)).unwrap_or(0.0);
                        let row = ui.horizontal(|ui| {
                            ui.add_space(((ui.available_width() - prev_w) * 0.5).max(0.0));
                            let start = ui.cursor().left();
                            ui.spacing_mut().item_spacing.x = t.spacing.s2;
                            out = Some(add_content(ui));
                            ui.min_rect().right() - start
                        });
                        let w = row.inner;
                        if (w - prev_w).abs() > 0.5 {
                            ui.data_mut(|d| d.insert_temp(width_id, w));
                            ui.ctx().request_repaint();
                        }
                    });
                });
            if self.variant == EmptyVariant::Dashed {
                paint_dashed_rect(
                    ui.painter(),
                    frame_resp.response.rect,
                    t.radius.md,
                    t.colors.border_strong,
                    t.sizes.stroke,
                    t.spacing.s1_5,
                    t.spacing.s1,
                );
            }
        });

        InnerResponse::new(out.expect("content closure ran"), region.response)
    }
}

fn draw_empty_media(
    ui: &mut Ui,
    t: &Tokens,
    glyph: &str,
    variant: EmptyMediaVariant,
    size: EmptySize,
) {
    match variant {
        EmptyMediaVariant::Default => {
            let side = match size {
                EmptySize::Sm => t.sizes.control_tall,
                EmptySize::Default => t.sizes.empty_icon,
            };
            let (rect, _) = ui.allocate_exact_size(Vec2::splat(side), Sense::hover());
            ui.painter()
                .circle_filled(rect.center(), side * 0.5, t.colors.primary_soft);
            let glyph_size = match size {
                EmptySize::Sm => t.sizes.icon_lg,
                EmptySize::Default => t.sizes.icon_xl,
            };
            ui.painter().text(
                rect.center(),
                Align2::CENTER_CENTER,
                glyph,
                icons::font(glyph_size),
                t.colors.primary,
            );
        }
        EmptyMediaVariant::Icon => {
            let side = match size {
                EmptySize::Sm => t.sizes.control_lg,
                EmptySize::Default => t.sizes.control_tall,
            };
            let (rect, _) = ui.allocate_exact_size(Vec2::splat(side), Sense::hover());
            ui.painter()
                .rect_filled(rect, t.radius.rounding_md(), t.colors.muted);
            ui.painter().rect_stroke(
                rect.shrink(t.sizes.stroke * 0.5),
                t.radius.rounding_md(),
                Stroke::new(t.sizes.stroke, t.colors.surface_edge()),
                egui::StrokeKind::Inside,
            );
            ui.painter().text(
                rect.center(),
                Align2::CENTER_CENTER,
                glyph,
                icons::font(t.sizes.icon_lg),
                t.colors.foreground,
            );
        }
    }
}

/// A muted "nothing to show here" placeholder card (`Role::Status`).
///
/// Used as the body content of a panel that would otherwise be empty
/// (no search results, no items in the list, no recent files). Centred
/// text, soft card background, no border.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// tokito_ui::components::empty_state(ui, &t, "No matching symbols");
/// # });
/// ```
pub fn empty_state(ui: &mut Ui, t: &Tokens, message: &str) {
    let resp = egui::Frame::new()
        .fill(t.colors.card)
        .corner_radius(t.radius.rounding_sm())
        .inner_margin(egui::Margin::same((t.spacing.s3_5) as i8))
        .show(ui, |ui| {
            ui.centered_and_justified(|ui| {
                ui.label(
                    RichText::new(message)
                        .size(t.typography.small)
                        .color(t.colors.subtle_foreground),
                );
            });
        })
        .response;
    crate::a11y::describe(&resp, egui::Role::Status, message);
}
