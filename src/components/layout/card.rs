//! Card containers for grouping and presenting content.
//!
//! [`Card`] is the slotted card: a header with title, description and action, a
//! content area and a footer, in four [`CardVariant`] looks and two
//! [`CardSize`] densities, optionally clickable. [`card`] is a fixed-size
//! clickable tile, [`content_card`] a padded panel that grows to fit, and
//! [`flush_card`] a framed panel with no padding for full-bleed content. Reach
//! for a card to group related content on a page or to make a whole block
//! a target.

use crate::lerp_color;
use crate::tokens::Tokens;
use egui::{
    Align, Color32, InnerResponse, Layout, Response, RichText, Sense, Stroke, TextStyle, Ui,
    UiBuilder, Vec2,
};
use std::hash::Hash;

/// Visual surface style for a [`Card`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum CardVariant {
    /// Raised card fill (`colors.card`) with a default border.
    #[default]
    Default,
    /// Transparent surface framed by a strong border.
    Outlined,
    /// Quiet muted surface (`colors.muted`) with a hairline border.
    Muted,
    /// Chrome surface (`colors.popover`) with zero inner padding for full-bleed content.
    Flush,
}

/// Padding and vertical rhythm preset for a [`Card`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum CardSize {
    /// Standard padding (`spacing.s4`) and section gap (`spacing.s3`).
    #[default]
    Default,
    /// Compact padding (`spacing.s3`) and section gap (`spacing.s2`).
    Sm,
}

impl CardSize {
    fn padding(self, t: &Tokens) -> f32 {
        match self {
            Self::Default => t.spacing.s4,
            Self::Sm => t.spacing.s3,
        }
    }

    fn gap(self, t: &Tokens) -> f32 {
        match self {
            Self::Default => t.spacing.s3,
            Self::Sm => t.spacing.s2,
        }
    }
}

/// Slotted card container with coordinated header, title, description, action,
/// content and footer regions.
///
/// # Keyboard
///
/// A card that is not [`interactive`](Card::interactive) takes no focus. An
/// interactive, enabled card is a Tab stop with a focus ring, and Enter or Space
/// on it counts as a click on the returned response.
///
/// # Accessibility
///
/// An interactive card is a `Role::Button`. Any other card is a `Role::Region`
/// when it has a name or a title, and a `Role::Article` otherwise. The name is
/// the one given to [`accessible_name`](Card::accessible_name), or else the
/// title drawn by [`CardHeaderSlots::title`], and the description drawn by
/// [`CardHeaderSlots::description`] becomes its accessible description. A
/// disabled interactive card is reported disabled.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// let _ = tokito_ui::components::Card::new()
///     .accessible_name("Power summary")
///     .show(ui, &t, |ui, slots| {
///         slots.header_simple(ui, "Power budget", Some("3.3 V rail"), |_| {});
///         slots.content(ui, |ui| {
///             ui.label("420 mA nominal");
///         });
///         slots.footer(ui, true, |ui| {
///             ui.label("Within thermal limit");
///         });
///     });
/// # });
/// ```
#[must_use]
#[derive(Clone, Debug)]
pub struct Card<'a> {
    id_source: Option<egui::Id>,
    variant: CardVariant,
    size: CardSize,
    interactive: bool,
    disabled: bool,
    accessible_name: Option<&'a str>,
    width: Option<f32>,
    min_height: Option<f32>,
}

impl Default for Card<'_> {
    fn default() -> Self {
        Self::new()
    }
}

impl<'a> Card<'a> {
    /// Creates a card with [`CardVariant::Default`] and [`CardSize::Default`]. It is not interactive, fills the available width and has no accessible name.
    pub fn new() -> Self {
        Self {
            id_source: None,
            variant: CardVariant::Default,
            size: CardSize::Default,
            interactive: false,
            disabled: false,
            accessible_name: None,
            width: None,
            min_height: None,
        }
    }

    /// Supply a stable id source for hover animation and AccessKit grouping.
    pub fn id(mut self, ui: &Ui, id_source: impl Hash + std::fmt::Debug) -> Self {
        self.id_source = Some(ui.make_persistent_id(id_source));
        self
    }

    /// Set the visual surface style.
    pub fn variant(mut self, variant: CardVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Set the padding and spacing density.
    pub fn size(mut self, size: CardSize) -> Self {
        self.size = size;
        self
    }

    /// Make the card body clickable with hover and focus-ring feedback.
    pub fn interactive(mut self, interactive: bool) -> Self {
        self.interactive = interactive;
        self
    }

    /// Dim and ignore interaction on an interactive card.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Explicit accessible name for the card landmark or button.
    pub fn accessible_name(mut self, name: &'a str) -> Self {
        self.accessible_name = Some(name);
        self
    }

    /// Constrain the card width instead of filling the parent's available width.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// Enforce a minimum outer height for equal-height card grids or carousel slides.
    pub fn min_height(mut self, min_height: f32) -> Self {
        self.min_height = Some(min_height.max(0.0));
        self
    }

    /// Draws the card and runs `add_contents` with the [`CardSlots`] to fill in its regions.
    ///
    /// The closure's return value comes back in [`CardResponse::inner`].
    pub fn show<R>(
        self,
        ui: &mut Ui,
        t: &Tokens,
        add_contents: impl FnOnce(&mut Ui, &mut CardSlots<'_>) -> R,
    ) -> CardResponse<R> {
        let enabled = ui.is_enabled() && !self.disabled;
        let id = self.id_source.unwrap_or_else(|| ui.next_auto_id());
        let margin = if self.variant == CardVariant::Flush {
            0.0
        } else {
            self.size.padding(t)
        };
        let rest_fill = match self.variant {
            CardVariant::Default => t.colors.card,
            CardVariant::Outlined => Color32::TRANSPARENT,
            CardVariant::Muted => t.colors.muted,
            CardVariant::Flush => t.colors.popover,
        };
        let rest_border = match self.variant {
            CardVariant::Outlined => t.colors.border_strong,
            _ if self.interactive => t.colors.border,
            CardVariant::Default | CardVariant::Muted | CardVariant::Flush => {
                t.colors.surface_edge()
            }
        };

        let hover_key = id.with("card_hovered");
        let pressed_key = id.with("card_pressed");
        let (prev_hovered, prev_pressed) = if self.interactive && enabled {
            ui.data(|d| {
                (
                    d.get_temp::<bool>(hover_key).unwrap_or(false),
                    d.get_temp::<bool>(pressed_key).unwrap_or(false),
                )
            })
        } else {
            (false, false)
        };
        let hv = if self.interactive && enabled {
            crate::motion::hover(ui, id.with("hv"), prev_hovered)
        } else {
            0.0
        };
        let fill = if !enabled {
            rest_fill.gamma_multiply(t.opacity.disabled)
        } else if self.interactive {
            let target_fill = if self.variant == CardVariant::Outlined {
                t.colors.row_hover
            } else {
                t.colors.card_hover
            };
            let hovered_fill = lerp_color(rest_fill, target_fill, hv);
            if prev_pressed {
                lerp_color(hovered_fill, t.colors.background, t.opacity.stat_dim)
            } else {
                hovered_fill
            }
        } else {
            rest_fill
        };
        let border = if !enabled {
            rest_border.gamma_multiply(t.opacity.disabled)
        } else if self.interactive && prev_pressed {
            t.colors.primary
        } else if self.interactive {
            lerp_color(rest_border, t.colors.border_strong, hv)
        } else {
            rest_border
        };

        let mut slots = CardSlots {
            t,
            size: self.size,
            flush: self.variant == CardVariant::Flush,
            title_id: None,
            description_id: None,
            section_count: 0,
        };

        let frame = egui::Frame::new()
            .fill(fill)
            .corner_radius(t.radius.rounding_md())
            .inner_margin(egui::Margin::same(margin as i8))
            .stroke(Stroke::new(t.sizes.stroke, border));

        let mut inner_opt = None;
        let frame_resp = ui
            .scope_builder(UiBuilder::new().id_salt(id), |ui| {
                if !enabled {
                    ui.disable();
                }
                if let Some(w) = self.width {
                    ui.set_max_width(w);
                    ui.set_min_width(w);
                }
                frame
                    .show(ui, |ui| {
                        ui.with_layout(crate::theme::vertical(ui.ctx()), |ui| {
                            let target_w = self.width.map_or_else(
                                || ui.available_width(),
                                |w| (w - margin * 2.0 - t.sizes.stroke * 2.0).max(0.0),
                            );
                            ui.set_width(target_w);
                            if let Some(mh) = self.min_height {
                                ui.set_min_height(
                                    (mh - margin * 2.0 - t.sizes.stroke * 2.0).max(0.0),
                                );
                            }
                            if self.interactive {
                                ui.style_mut().interaction.selectable_labels = false;
                            }
                            if self.variant == CardVariant::Flush {
                                ui.spacing_mut().item_spacing.y = 0.0;
                            } else {
                                ui.spacing_mut().item_spacing.y = self.size.gap(t);
                            }
                            inner_opt = Some(add_contents(ui, &mut slots));
                        });
                    })
                    .response
            })
            .response;

        let sense = if self.interactive && enabled {
            Sense::click()
        } else {
            Sense::hover()
        };
        let response = ui.interact(frame_resp.rect, id.with("surface"), sense);
        if self.interactive {
            ui.data_mut(|d| {
                d.insert_temp(hover_key, response.hovered() && enabled);
                d.insert_temp(pressed_key, response.is_pointer_button_down_on() && enabled);
            });
            if enabled && response.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            if let Some(name) = self.accessible_name {
                crate::a11y::describe(&response, egui::Role::Button, name);
            } else {
                crate::a11y::node(&response, |n| n.set_role(egui::Role::Button));
                if let Some(title_id) = slots.title_id {
                    crate::a11y::labelled_by(&response, title_id);
                }
            }
            if !enabled {
                crate::a11y::disabled(&response);
            }
            if let Some(desc_id) = slots.description_id {
                crate::a11y::described_by(&response, desc_id);
            }
            crate::focus::ring(ui, &response);
        } else {
            let role = if self.accessible_name.is_some() || slots.title_id.is_some() {
                egui::Role::Region
            } else {
                egui::Role::Article
            };
            if let Some(name) = self.accessible_name {
                crate::a11y::describe(&response, role, name);
            } else {
                crate::a11y::node(&response, |n| n.set_role(role));
                if let Some(title_id) = slots.title_id {
                    crate::a11y::labelled_by(&response, title_id);
                }
            }
            if let Some(desc_id) = slots.description_id {
                crate::a11y::described_by(&response, desc_id);
            }
        }

        CardResponse {
            response,
            inner: inner_opt.expect("card body always runs"),
        }
    }
}

/// Result returned by [`Card::show`].
#[must_use]
pub struct CardResponse<R> {
    /// Interactive or landmark response for the card container.
    pub response: Response,
    /// Value returned by the caller's slot closure.
    pub inner: R,
}

/// Slot helpers passed into [`Card::show`].
pub struct CardSlots<'a> {
    t: &'a Tokens,
    size: CardSize,
    flush: bool,
    title_id: Option<egui::Id>,
    description_id: Option<egui::Id>,
    section_count: usize,
}

impl<'a> CardSlots<'a> {
    /// Header band with title, optional description, and optional trailing action slot.
    pub fn header<R>(
        &mut self,
        ui: &mut Ui,
        add_header: impl FnOnce(&mut Ui, &mut CardHeaderSlots<'_>) -> R,
    ) -> InnerResponse<R> {
        self.section_count += 1;
        let pad = if self.flush {
            self.size.padding(self.t)
        } else {
            0.0
        };
        let t = self.t;
        let mut h_slots = CardHeaderSlots {
            t,
            title_id: None,
            description_id: None,
        };
        let resp = egui::Frame::new()
            .inner_margin(egui::Margin::symmetric(pad as i8, pad as i8))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = t.spacing.s1;
                add_header(ui, &mut h_slots)
            });
        if let Some(id) = h_slots.title_id {
            self.title_id = Some(id);
        }
        if let Some(id) = h_slots.description_id {
            self.description_id = Some(id);
        }
        resp
    }

    /// Convenience header with title, optional description, and trailing action closure.
    pub fn header_simple<R>(
        &mut self,
        ui: &mut Ui,
        title: &str,
        description: Option<&str>,
        add_action: impl FnOnce(&mut Ui) -> R,
    ) -> InnerResponse<R> {
        let t = self.t;
        self.header(ui, |ui, h| {
            let mut action_out = None;
            ui.with_layout(crate::theme::horizontal(ui.ctx(), Align::Min), |ui| {
                ui.with_layout(crate::theme::vertical(ui.ctx()), |ui| {
                    ui.spacing_mut().item_spacing.y = t.spacing.s1;
                    h.title(ui, title);
                    if let Some(desc) = description {
                        h.description(ui, desc);
                    }
                });
                let opposite = if crate::theme::is_rtl(ui.ctx()) {
                    Layout::left_to_right(Align::Min)
                } else {
                    Layout::right_to_left(Align::Min)
                };
                ui.with_layout(opposite, |ui| {
                    action_out = Some(add_action(ui));
                });
            });
            action_out.expect("action closure always executes")
        })
    }

    /// Main body content slot.
    pub fn content<R>(
        &mut self,
        ui: &mut Ui,
        add_content: impl FnOnce(&mut Ui) -> R,
    ) -> InnerResponse<R> {
        self.section_count += 1;
        let pad = if self.flush {
            self.size.padding(self.t)
        } else {
            0.0
        };
        let t = self.t;
        egui::Frame::new()
            .inner_margin(egui::Margin::symmetric(pad as i8, 0))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = t.spacing.s2;
                add_content(ui)
            })
    }

    /// Footer band with an optional top divider and inline action row.
    pub fn footer<R>(
        &mut self,
        ui: &mut Ui,
        bordered: bool,
        add_footer: impl FnOnce(&mut Ui) -> R,
    ) -> InnerResponse<R> {
        self.section_count += 1;
        let t = self.t;
        let pad = if self.flush {
            self.size.padding(t)
        } else {
            0.0
        };
        if bordered {
            // The divider has the same gap on both sides: the card's item spacing, or its
            // padding when it has none.
            if self.flush {
                ui.add_space(pad);
            }
            let (sep_rect, _) = ui.allocate_exact_size(
                egui::vec2(ui.available_width(), t.sizes.stroke),
                Sense::hover(),
            );
            ui.painter().line_segment(
                [sep_rect.left_center(), sep_rect.right_center()],
                Stroke::new(t.sizes.stroke, t.colors.surface_edge()),
            );
        }
        egui::Frame::new()
            .inner_margin(egui::Margin::symmetric(pad as i8, pad as i8))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.allocate_ui_with_layout(
                    egui::vec2(ui.available_width(), t.sizes.control_sm),
                    crate::theme::horizontal(ui.ctx(), Align::Center),
                    |ui| {
                        ui.spacing_mut().item_spacing.x = t.spacing.s2;
                        add_footer(ui)
                    },
                )
                .inner
            })
    }
}

/// Slot helpers inside [`CardSlots::header`].
pub struct CardHeaderSlots<'a> {
    t: &'a Tokens,
    title_id: Option<egui::Id>,
    description_id: Option<egui::Id>,
}

impl<'a> CardHeaderSlots<'a> {
    /// Card heading (`Role::Heading`, level 3).
    pub fn title(&mut self, ui: &mut Ui, text: &str) -> Response {
        let h2 = TextStyle::Name("h2".into());
        let rich = if ui.style().text_styles.contains_key(&h2) {
            RichText::new(text).text_style(h2)
        } else {
            RichText::new(text).size(self.t.typography.subtitle)
        };
        let resp = ui.label(crate::theme::weight(
            rich.color(self.t.colors.foreground),
            self.t.typography.weight_semibold,
        ));
        crate::a11y::heading(&resp, text, 3);
        self.title_id = Some(resp.id);
        resp
    }

    /// Muted card subtitle / description.
    pub fn description(&mut self, ui: &mut Ui, text: &str) -> Response {
        let resp = ui.add(
            egui::Label::new(
                RichText::new(text)
                    .size(self.t.typography.small)
                    .color(self.t.colors.subtle_foreground),
            )
            .wrap(),
        );
        self.description_id = Some(resp.id);
        resp
    }

    /// Trailing action region aligned to the opposite inline edge.
    pub fn action<R>(
        &mut self,
        ui: &mut Ui,
        add_action: impl FnOnce(&mut Ui) -> R,
    ) -> InnerResponse<R> {
        let opposite = if crate::theme::is_rtl(ui.ctx()) {
            Layout::left_to_right(Align::Center)
        } else {
            Layout::right_to_left(Align::Center)
        };
        ui.with_layout(opposite, |ui| {
            ui.spacing_mut().item_spacing.x = self.t.spacing.s2;
            add_action(ui)
        })
    }
}

/// An animated, clickable card of fixed `size`. Give each card an accessible
/// `label` that identifies its destination.
///
/// On hover it eases fill `card` → `card_hover` and border `border` →
/// `border_strong`. `add_contents` runs inside the card with a uniform `spacing.s4`
/// inner margin, clipped to the card bounds.
///
/// # Keyboard
///
/// When enabled the card is a Tab stop with a focus ring, and Enter or Space
/// counts as a click on the returned response.
///
/// # Accessibility
///
/// The card is a `Role::Button` named by `label`, reported disabled when the `Ui`
/// is disabled.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// let resp = tokito_ui::components::card(ui, &t, "Open power supply", egui::vec2(200.0, 100.0), |ui| {
///     ui.label("Power supply");
/// });
/// let _ = resp.clicked();
/// # });
/// ```
pub fn card(
    ui: &mut Ui,
    t: &Tokens,
    label: &str,
    size: Vec2,
    add_contents: impl FnOnce(&mut Ui),
) -> Response {
    let enabled = ui.is_enabled();
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(crate::focus::target(t, size), sense);
    crate::focus::ring(ui, &response);
    crate::a11y::describe(&response, egui::Role::Button, label);
    if !enabled {
        crate::a11y::disabled(&response);
    }
    let hv = if enabled {
        crate::motion::hover(ui, response.id, response.hovered())
    } else {
        0.0
    };

    let fill = if enabled {
        lerp_color(t.colors.card, t.colors.card_hover, hv)
    } else {
        t.colors.card.gamma_multiply(t.opacity.disabled)
    };
    let border = if enabled {
        lerp_color(t.colors.border, t.colors.border_strong, hv)
    } else {
        t.colors.border.gamma_multiply(t.opacity.disabled)
    };
    let painter = ui.painter();
    painter.rect_filled(rect, t.radius.rounding_md(), fill);
    painter.rect_stroke(
        rect,
        t.radius.rounding_md(),
        Stroke::new(t.sizes.stroke, border),
        egui::StrokeKind::Inside,
    );

    let align = if crate::theme::is_rtl(ui.ctx()) {
        Align::Max
    } else {
        Align::Min
    };
    let mut content = ui.new_child(
        UiBuilder::new()
            .max_rect(rect.shrink(t.spacing.s4))
            .layout(Layout::top_down(align)),
    );
    content.set_clip_rect(rect.intersect(ui.clip_rect()));
    // Card captions are navigation labels, not selectable document text.
    // Selectable egui labels otherwise take the click from this card.
    // Real child buttons/menus retain their own independent click targets.
    content.style_mut().interaction.selectable_labels = false;
    add_contents(&mut content);
    response
}

/// A bordered, rounded card with **no** inner padding, clipping its
/// children to the rounded rect, for full-bleed content (a caption strip +
/// a nested unframed [`data_table`](crate::components::data_table)). Padded content belongs in
/// [`content_card`].
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// tokito_ui::components::flush_card(ui, &t, |ui| {
///     ui.label("Full-bleed body");
/// });
/// # });
/// ```
pub fn flush_card<R>(ui: &mut Ui, t: &Tokens, add_contents: impl FnOnce(&mut Ui) -> R) -> R {
    egui::Frame::new()
        .fill(t.colors.popover)
        .corner_radius(t.radius.rounding_md())
        .stroke(Stroke::new(t.sizes.stroke, t.colors.surface_edge()))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 0.0;
            add_contents(ui)
        })
        .inner
}

/// A bordered, padded panel for grouping content, the typical "section in a
/// settings page" or "block in a side panel" container.
///
/// Unlike [`card`], `content_card` is **not** click-able and **not** fixed
/// size: it grows to fit `add_contents`. Width is whatever the parent layout
/// gives it. Padding is `spacing.s4` on all sides.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// tokito_ui::components::content_card(ui, &t, |ui| {
///     ui.label("Grouped settings");
/// });
/// # });
/// ```
pub fn content_card(ui: &mut Ui, t: &Tokens, add_contents: impl FnOnce(&mut Ui)) {
    egui::Frame::new()
        .fill(t.colors.card)
        .corner_radius(t.radius.rounding_md())
        .inner_margin(egui::Margin::same((t.spacing.s4) as i8))
        .stroke(Stroke::new(t.sizes.stroke, t.colors.surface_edge()))
        .show(ui, |ui| {
            add_contents(ui);
        });
}
