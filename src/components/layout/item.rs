//! A structured list row: media, title, description, actions and footer.
//!
//! [`Item`] is a flexible row for a list of things, such as devices, members or
//! settings. [`ItemVariant`], [`ItemSize`] and [`ItemMediaVariant`] set its look.
//! Put several in an [`item_group`], with [`item_separator`] between them when
//! wanted. Reach for it when a row carries more than one line of text or a trailing
//! control. For a plain one-line row use a list row, and for a navigation entry
//! use a nav item.

use crate::icons;
use crate::lerp_color;
use crate::tokens::Tokens;
use egui::{
    vec2, Align, Align2, Color32, InnerResponse, Layout, Response, RichText, Sense, Stroke, Ui,
    UiBuilder, Vec2,
};
use std::hash::Hash;

/// Surface style for an [`Item`] row (shadcn Item variants).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum ItemVariant {
    /// Transparent at rest; highlights with `row_hover` when interactive.
    #[default]
    Default,
    /// Framed by a 1 pt border and rounded corners.
    Outline,
    /// Quiet muted surface (`colors.muted`).
    Muted,
}

/// Padding and density preset for an [`Item`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum ItemSize {
    /// Extra-compact single-line density.
    Xs,
    /// Compact density.
    Sm,
    /// Standard comfortable density.
    #[default]
    Default,
}

impl ItemSize {
    fn pad(self, t: &Tokens) -> Vec2 {
        match self {
            Self::Xs => vec2(t.spacing.s2, t.spacing.s1),
            Self::Sm => vec2(t.spacing.s3, t.spacing.s2),
            Self::Default => vec2(t.spacing.s4, t.spacing.s3),
        }
    }

    fn min_height(self, t: &Tokens) -> f32 {
        match self {
            Self::Xs => t.sizes.control_compact,
            Self::Sm => t.sizes.control_md,
            Self::Default => t.sizes.control_tall,
        }
    }
}

/// Leading media treatment for [`Item::media_icon`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum ItemMediaVariant {
    /// Bare glyph without a backing container.
    #[default]
    Default,
    /// Rounded square container filled with `colors.muted` and bordered.
    Icon,
    /// Accent-tinted container for featured media.
    Accent,
}

/// Structured list item supporting leading media, title, description, trailing
/// actions, optional footer, `Default` / `Outline` / `Muted` variants,
/// `Xs` / `Sm` / `Default` sizes, interactive/selected/disabled states, and RTL.
///
/// # Keyboard
///
/// A row that is not [`interactive`](Item::interactive) takes no focus. An
/// interactive, enabled row is a focus stop with a focus ring, and Enter or
/// Space on it counts as a click on the returned [`Response`].
///
/// # Accessibility
///
/// Each row is a `Role::ListItem`. An interactive row is also a `Role::Button`
/// named "title, description" (or the title alone), reporting selected when
/// [`selected`](Item::selected) is set and disabled when it is not enabled.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// let _ = tokito_ui::components::item_group(ui, &t, "devices", Some("Devices"), |ui| {
///     let _ = tokito_ui::components::Item::new("Bench supply")
///         .variant(tokito_ui::components::ItemVariant::Outline)
///         .description("USB-C PD 20 V · 5 A")
///         .media_icon(tokito_ui::icons::ph::LIGHTNING, tokito_ui::components::ItemMediaVariant::Icon)
///         .interactive(true)
///         .show(ui, &t);
/// });
/// # });
/// ```
#[must_use]
#[derive(Clone, Debug)]
pub struct Item<'a> {
    id_source: Option<egui::Id>,
    variant: ItemVariant,
    size: ItemSize,
    interactive: bool,
    selected: bool,
    disabled: bool,
    title: &'a str,
    description: Option<&'a str>,
    media: Option<(&'a str, ItemMediaVariant)>,
}

/// Result returned by [`Item::show_with_slots`].
#[must_use]
pub struct ItemResponse<A> {
    /// Interactive or list-item response for the row.
    pub response: Response,
    /// Value returned by the trailing actions closure.
    pub actions: A,
}

impl<'a> Item<'a> {
    /// Creates an item headed by `title`. It uses [`ItemVariant::Default`] and [`ItemSize::Default`], is not interactive, selected or disabled, and has no description or media.
    pub fn new(title: &'a str) -> Self {
        Self {
            id_source: None,
            variant: ItemVariant::default(),
            size: ItemSize::default(),
            interactive: false,
            selected: false,
            disabled: false,
            title,
            description: None,
            media: None,
        }
    }

    /// Supply a stable id source for animation and AccessKit identity.
    pub fn id(mut self, ui: &Ui, id_source: impl Hash + std::fmt::Debug) -> Self {
        self.id_source = Some(ui.make_persistent_id(id_source));
        self
    }

    /// Choose `Default`, `Outline`, or `Muted` surface styling.
    pub fn variant(mut self, variant: ItemVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Choose `Xs`, `Sm`, or `Default` density.
    pub fn size(mut self, size: ItemSize) -> Self {
        self.size = size;
        self
    }

    /// Make the row clickable with hover animation and focus ring.
    pub fn interactive(mut self, interactive: bool) -> Self {
        self.interactive = interactive;
        self
    }

    /// Mark the item selected (`colors.primary_soft` wash + AccessKit `selected`).
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// Disable interaction and dim content.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Add secondary description text below the title.
    pub fn description(mut self, description: &'a str) -> Self {
        if !description.is_empty() {
            self.description = Some(description);
        }
        self
    }

    /// Add a leading Phosphor glyph with `variant` framing.
    pub fn media_icon(mut self, glyph: &'a str, variant: ItemMediaVariant) -> Self {
        self.media = Some((glyph, variant));
        self
    }

    /// Draws the item without custom slots and returns the row's response. Check `clicked()` on it for an [`interactive`](Item::interactive) row.
    pub fn show(self, ui: &mut Ui, t: &Tokens) -> Response {
        self.show_with_slots(ui, t, |_| {}, |_| {}, |_| {}).response
    }

    /// Draws the item with closures for custom media, trailing actions and a footer.
    ///
    /// The value `add_actions` returns comes back in [`ItemResponse::actions`].
    pub fn show_with_slots<A>(
        self,
        ui: &mut Ui,
        t: &Tokens,
        add_media: impl FnOnce(&mut Ui),
        add_actions: impl FnOnce(&mut Ui) -> A,
        add_footer: impl FnOnce(&mut Ui),
    ) -> ItemResponse<A> {
        let enabled = ui.is_enabled() && !self.disabled;
        let id = self.id_source.unwrap_or_else(|| ui.next_auto_id());
        let hover_key = id.with("hovered");
        let pressed_key = id.with("pressed");
        let (prev_hv, prev_pressed) = if self.interactive && enabled {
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
            crate::motion::hover(ui, id.with("hv"), prev_hv)
        } else {
            0.0
        };

        let rest_fill = if self.selected {
            t.colors.primary_soft
        } else {
            match self.variant {
                ItemVariant::Default | ItemVariant::Outline => Color32::TRANSPARENT,
                ItemVariant::Muted => t.colors.muted,
            }
        };
        let fill = if !enabled {
            rest_fill.gamma_multiply(t.opacity.disabled)
        } else if self.interactive && !self.selected && prev_pressed {
            t.colors.row_selected
        } else if self.interactive && !self.selected {
            lerp_color(rest_fill, t.colors.row_hover, hv)
        } else {
            rest_fill
        };
        let stroke = match (self.variant, self.selected) {
            (_, true) if enabled => Stroke::new(t.sizes.stroke, t.colors.primary),
            (ItemVariant::Outline, _) => Stroke::new(
                t.sizes.stroke,
                if !enabled {
                    t.colors.surface_edge().gamma_multiply(t.opacity.disabled)
                } else if self.interactive {
                    lerp_color(t.colors.border, t.colors.border_strong, hv)
                } else {
                    t.colors.surface_edge()
                },
            ),
            _ => Stroke::new(t.sizes.stroke, Color32::TRANSPARENT),
        };

        // Every state reserves the stroke, so selecting an item does not move its text.
        // The outline variant already keeps its padding outside the border.
        let pad = self.size.pad(t);
        let frame_pad = match self.variant {
            ItemVariant::Outline => pad,
            _ => pad - Vec2::splat(t.sizes.stroke),
        };
        let rtl = crate::theme::is_rtl(ui.ctx());
        let mut actions_out = None;

        let frame_resp = ui
            .scope_builder(
                UiBuilder::new()
                    .id_salt(id)
                    .accessibility_role(egui::Role::ListItem),
                |ui| {
                    egui::Frame::new()
                        .fill(fill)
                        .corner_radius(t.radius.rounding_sm())
                        .stroke(stroke)
                        .inner_margin(egui::Margin::symmetric(
                            frame_pad.x as i8,
                            frame_pad.y as i8,
                        ))
                        .show(ui, |ui| {
                            ui.vertical(|ui| {
                                let inner_w = ui.available_width().max(0.0);
                                let min_h = (self.size.min_height(t) - pad.y * 2.0)
                                    .max(t.sizes.target_size);
                                ui.set_width(inner_w);
                                if self.interactive {
                                    ui.style_mut().interaction.selectable_labels = false;
                                }
                                ui.allocate_ui_with_layout(
                                    vec2(inner_w, min_h),
                                    crate::theme::horizontal(ui.ctx(), Align::Center),
                                    |ui| {
                                        ui.spacing_mut().item_spacing.x = t.spacing.s3;
                                        if let Some((glyph, mvar)) = self.media {
                                            draw_item_media(ui, t, glyph, mvar, enabled);
                                        }
                                        slot(ui, enabled, add_media);
                                        let text_align = if rtl { Align::Max } else { Align::Min };
                                        ui.with_layout(Layout::top_down(text_align), |ui| {
                                            ui.spacing_mut().item_spacing.y = t.spacing.half;
                                            let title_ink = if enabled {
                                                t.colors.foreground
                                            } else {
                                                t.colors.disabled_foreground
                                            };
                                            ui.add(
                                                egui::Label::new(crate::theme::weight(
                                                    RichText::new(self.title)
                                                        .size(t.typography.body)
                                                        .color(title_ink),
                                                    t.typography.weight_medium,
                                                ))
                                                .wrap(),
                                            );
                                            if let Some(desc) = self.description {
                                                let desc_ink = if enabled {
                                                    t.colors.subtle_foreground
                                                } else {
                                                    t.colors.disabled_foreground
                                                };
                                                ui.add(
                                                    egui::Label::new(
                                                        RichText::new(desc)
                                                            .size(t.typography.small)
                                                            .color(desc_ink),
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
                                            actions_out = Some(slot(ui, enabled, add_actions));
                                        });
                                    },
                                );
                                slot(ui, enabled, add_footer);
                            });
                        })
                        .response
                },
            )
            .response;

        let sense = if self.interactive && enabled {
            Sense::click()
        } else {
            Sense::hover()
        };
        let response = ui.interact(frame_resp.rect, id.with("row"), sense);
        if self.interactive {
            ui.data_mut(|d| {
                d.insert_temp(hover_key, response.hovered() && enabled);
                d.insert_temp(pressed_key, response.is_pointer_button_down_on() && enabled);
            });
            if enabled && response.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            let a11y_label = match self.description {
                Some(d) => format!("{}, {d}", self.title),
                None => self.title.to_owned(),
            };
            response.widget_info(|| {
                egui::WidgetInfo::selected(
                    egui::Role::Button,
                    enabled,
                    self.selected,
                    crate::a11y::name(&a11y_label),
                )
            });
            crate::a11y::selected(&response, self.selected);
            if !enabled {
                crate::a11y::disabled(&response);
            }
            crate::focus::ring(ui, &response);
        }

        ItemResponse {
            response,
            actions: actions_out.expect("actions slot ran"),
        }
    }
}

/// Runs a caller's slot. A disabled item disables the slot, so the caller's widgets fade and stop
/// answering. The item's own ink is already the `disabled_foreground` token, so it is not faded
/// a second time.
fn slot<R>(ui: &mut Ui, enabled: bool, add: impl FnOnce(&mut Ui) -> R) -> R {
    ui.scope(|ui| {
        if !enabled {
            ui.disable();
        }
        add(ui)
    })
    .inner
}

fn draw_item_media(ui: &mut Ui, t: &Tokens, glyph: &str, variant: ItemMediaVariant, enabled: bool) {
    let side = match variant {
        ItemMediaVariant::Default => t.sizes.icon_lg,
        ItemMediaVariant::Icon | ItemMediaVariant::Accent => t.sizes.control_md,
    };
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(side), Sense::hover());
    match variant {
        ItemMediaVariant::Default => {
            ui.painter().text(
                rect.center(),
                Align2::CENTER_CENTER,
                glyph,
                icons::font(t.sizes.icon_md),
                if enabled {
                    t.colors.subtle_foreground
                } else {
                    t.colors.disabled_foreground
                },
            );
        }
        ItemMediaVariant::Icon => {
            ui.painter()
                .rect_filled(rect, t.radius.rounding_sm(), t.colors.muted);
            ui.painter().rect_stroke(
                rect.shrink(t.sizes.stroke * 0.5),
                t.radius.rounding_sm(),
                Stroke::new(t.sizes.stroke, t.colors.icon_edge()),
                egui::StrokeKind::Inside,
            );
            ui.painter().text(
                rect.center(),
                Align2::CENTER_CENTER,
                glyph,
                icons::font(t.sizes.icon_md),
                if enabled {
                    t.colors.foreground
                } else {
                    t.colors.disabled_foreground
                },
            );
        }
        ItemMediaVariant::Accent => {
            ui.painter()
                .rect_filled(rect, t.radius.rounding_sm(), t.colors.primary_soft);
            ui.painter().text(
                rect.center(),
                Align2::CENTER_CENTER,
                glyph,
                icons::font(t.sizes.icon_md),
                if enabled {
                    t.colors.primary
                } else {
                    t.colors.disabled_foreground
                },
            );
        }
    }
}

/// Groups multiple [`Item`] rows inside a semantic `Role::List`.
///
/// `accessible_label` names the list for assistive tech and falls back to
/// "Items". Rows are spaced by `spacing.s1`.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// let _ = tokito_ui::components::item_group(ui, &t, "members", Some("Members"), |ui| {
///     let _ = tokito_ui::components::Item::new("Afnan").show(ui, &t);
///     tokito_ui::components::item_separator(ui, &t);
///     let _ = tokito_ui::components::Item::new("Joel").show(ui, &t);
/// });
/// # });
/// ```
pub fn item_group<R>(
    ui: &mut Ui,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    accessible_label: Option<&str>,
    add_items: impl FnOnce(&mut Ui) -> R,
) -> InnerResponse<R> {
    let id = ui.make_persistent_id(id_source);
    crate::a11y::group(
        ui,
        id,
        egui::Role::List,
        accessible_label.unwrap_or("Items"),
        |ui| {
            ui.spacing_mut().item_spacing.y = t.spacing.s1;
            add_items(ui)
        },
    )
}

/// Draws a thin hairline divider between items inside [`item_group`].
///
/// It spans the available width and is one `sizes.stroke` thick, in the `border`
/// colour.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// tokito_ui::components::item_separator(ui, &t);
/// # });
/// ```
pub fn item_separator(ui: &mut Ui, t: &Tokens) {
    let (rect, _) =
        ui.allocate_exact_size(vec2(ui.available_width(), t.sizes.stroke), Sense::hover());
    ui.painter().line_segment(
        [rect.left_center(), rect.right_center()],
        Stroke::new(t.sizes.stroke, t.colors.surface_edge()),
    );
}
