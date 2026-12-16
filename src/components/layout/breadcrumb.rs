use crate::tokens::Tokens;
use crate::{icons, lerp_color};
use egui::{
    pos2, vec2, Align, Popup, PopupCloseBehavior, Response, Sense, Stroke, TextStyle, Ui, Vec2,
};
use std::hash::Hash;

/// Separator rendered between [`Breadcrumb`] items.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum BreadcrumbSeparator<'a> {
    /// Directional caret (`CARET_RIGHT`, mirrored to `CARET_LEFT` under RTL).
    #[default]
    Chevron,
    /// Forward slash (`"/"`).
    Slash,
    /// Caller-supplied separator string.
    Custom(&'a str),
}

/// One segment in a [`Breadcrumb`] trail.
#[must_use]
#[derive(Clone, Copy, Debug)]
pub struct BreadcrumbItem<'a> {
    /// Visible segment text (and full accessible name even when elided).
    pub label: &'a str,
    /// Optional leading Phosphor icon glyph.
    pub icon: Option<&'a str>,
    /// Disable clicking and focus when `true`.
    pub disabled: bool,
}

impl<'a> BreadcrumbItem<'a> {
    /// Create a breadcrumb item with `label`.
    pub fn new(label: &'a str) -> Self {
        Self {
            label,
            icon: None,
            disabled: false,
        }
    }

    /// Attach a leading Phosphor glyph.
    pub fn icon(mut self, glyph: &'a str) -> Self {
        self.icon = Some(glyph);
        self
    }

    /// Disable this segment.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// Configurable navigation trail with optional middle-item ellipsis popup,
/// custom separator, RTL mirroring, and WAI-ARIA Breadcrumb semantics.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// let items = [
///     tokito_ui::components::BreadcrumbItem::new("Projects"),
///     tokito_ui::components::BreadcrumbItem::new("Hardware"),
///     tokito_ui::components::BreadcrumbItem::new("Power"),
///     tokito_ui::components::BreadcrumbItem::new("Buck rev C"),
/// ];
/// let resp = tokito_ui::components::Breadcrumb::new(ui, "nav_crumbs")
///     .max_items(3)
///     .show(ui, &t, &items);
/// let _ = resp.clicked;
/// # });
/// ```
#[must_use]
#[derive(Clone, Debug)]
pub struct Breadcrumb<'a> {
    id: egui::Id,
    separator: BreadcrumbSeparator<'a>,
    max_items: Option<usize>,
    accessible_label: &'a str,
}

/// Result returned by [`Breadcrumb::show`].
#[must_use]
pub struct BreadcrumbResponse {
    /// Outer navigation landmark response.
    pub response: Response,
    /// Index into the original `items` slice that was activated (including via ellipsis popup).
    pub clicked: Option<usize>,
    /// Visible segment responses paired with their original index (for drag-and-drop targets).
    pub segment_responses: Vec<(usize, Response)>,
    /// Response of the ellipsis trigger when middle items are collapsed.
    pub ellipsis_response: Option<Response>,
}

impl<'a> Breadcrumb<'a> {
    /// Create a breadcrumb trail scoped to `ui` with a stable `id_source`.
    pub fn new(ui: &Ui, id_source: impl Hash + std::fmt::Debug) -> Self {
        Self {
            id: ui.make_persistent_id(id_source),
            separator: BreadcrumbSeparator::default(),
            max_items: None,
            accessible_label: "Breadcrumb",
        }
    }

    /// Select the separator between segments.
    pub fn separator(mut self, separator: BreadcrumbSeparator<'a>) -> Self {
        self.separator = separator;
        self
    }

    /// Collapse middle segments behind an interactive ellipsis when `items.len() > max`.
    /// Values below `2` are clamped to `2` so the root and current page stay visible.
    pub fn max_items(mut self, max: usize) -> Self {
        self.max_items = Some(max.max(2));
        self
    }

    /// Set the accessible name of the `Navigation` landmark (default `"Breadcrumb"`).
    pub fn accessible_label(mut self, label: &'a str) -> Self {
        self.accessible_label = label;
        self
    }

    /// Render the breadcrumb trail.
    pub fn show(self, ui: &mut Ui, t: &Tokens, items: &[BreadcrumbItem<'_>]) -> BreadcrumbResponse {
        let font = TextStyle::Body.resolve(ui.style());
        let mut clicked = None;
        let mut segment_responses = Vec::with_capacity(items.len());
        let mut ellipsis_response = None;

        let collapse = self.max_items.filter(|&max| items.len() > max).map(|max| {
            let tail_count = (max - 1).max(1);
            let hidden_end = items.len().saturating_sub(tail_count);
            (1usize..hidden_end, hidden_end)
        });

        let nav_resp = crate::a11y::group(
            ui,
            self.id,
            egui::Role::Navigation,
            self.accessible_label,
            |ui| {
                let row_h = (font.size + t.spacing.s2).max(t.sizes.target_size);
                ui.allocate_ui_with_layout(
                    vec2(ui.available_width(), row_h),
                    crate::theme::horizontal(ui.ctx(), Align::Center),
                    |ui| {
                        ui.spacing_mut().item_spacing.x = t.spacing.s1;
                        let total_slots = match &collapse {
                            Some((hidden, _)) => items.len() - hidden.len() + 1,
                            None => items.len(),
                        };
                        let mut slot_idx = 0usize;

                        let draw_sep = |ui: &mut Ui| match self.separator {
                            BreadcrumbSeparator::Chevron => {
                                let glyph = crate::theme::directional_icon(
                                    ui.ctx(),
                                    icons::ph::CARET_RIGHT,
                                );
                                let (rect, _) = ui.allocate_exact_size(
                                    Vec2::splat(t.sizes.icon_sm),
                                    Sense::hover(),
                                );
                                ui.painter().text(
                                    rect.center(),
                                    egui::Align2::CENTER_CENTER,
                                    glyph,
                                    icons::font(t.sizes.icon_sm),
                                    t.colors.muted_foreground,
                                );
                            }
                            BreadcrumbSeparator::Slash => {
                                let g = ui.painter().layout_no_wrap(
                                    "/".to_owned(),
                                    font.clone(),
                                    t.colors.muted_foreground,
                                );
                                let (rect, _) = ui.allocate_exact_size(g.size(), Sense::hover());
                                ui.painter().galley(rect.min, g, t.colors.muted_foreground);
                            }
                            BreadcrumbSeparator::Custom(sep) => {
                                let g = ui.painter().layout_no_wrap(
                                    sep.to_owned(),
                                    font.clone(),
                                    t.colors.muted_foreground,
                                );
                                let (rect, _) = ui.allocate_exact_size(g.size(), Sense::hover());
                                ui.painter().galley(rect.min, g, t.colors.muted_foreground);
                            }
                        };

                        let mut draw_segment =
                            |ui: &mut Ui,
                             index: usize,
                             item: &BreadcrumbItem<'_>,
                             rem: usize,
                             clicked: &mut Option<usize>| {
                                let last = index + 1 == items.len();
                                let enabled = ui.is_enabled() && !item.disabled;
                                let room =
                                    (ui.available_width() / rem.max(1) as f32).max(t.spacing.s7);
                                let icon_w = if item.icon.is_some() {
                                    t.sizes.icon_sm + t.spacing.s1
                                } else {
                                    0.0
                                };
                                let galley = crate::components::elided(
                                    ui,
                                    item.label,
                                    font.clone(),
                                    t.colors.foreground,
                                    (room - icon_w).max(t.spacing.s5),
                                );
                                let pad = vec2(t.spacing.s1, t.spacing.half);
                                let desired =
                                    vec2(galley.size().x + icon_w, galley.size().y) + pad * 2.0;
                                let (rect, _) = ui.allocate_exact_size(
                                    crate::focus::target(t, desired),
                                    Sense::hover(),
                                );
                                let sense = if !last && enabled {
                                    Sense::click()
                                } else {
                                    Sense::hover()
                                };
                                let response = ui.interact(rect, self.id.with(index), sense);
                                crate::a11y::describe(&response, egui::Role::Link, item.label);
                                if last {
                                    crate::a11y::node(&response, |n| {
                                        n.set_aria_current(egui::accesskit::AriaCurrent::Page);
                                    });
                                }
                                if !enabled {
                                    crate::a11y::disabled(&response);
                                }
                                crate::focus::ring(ui, &response);
                                let hv = if last || !enabled {
                                    0.0
                                } else {
                                    crate::motion::hover(ui, response.id, response.hovered())
                                };
                                if hv > 0.0 {
                                    ui.painter().rect_filled(
                                        rect,
                                        t.radius.rounding_xs(),
                                        t.colors.card_hover.gamma_multiply(hv),
                                    );
                                }
                                let ink = if !enabled {
                                    t.colors.disabled_foreground
                                } else if last {
                                    t.colors.foreground
                                } else {
                                    lerp_color(t.colors.subtle_foreground, t.colors.foreground, hv)
                                };
                                let rtl = crate::theme::is_rtl(ui.ctx());
                                let cy = rect.center().y;
                                if rtl {
                                    let mut x = rect.right() - pad.x;
                                    if let Some(glyph) = item.icon {
                                        ui.painter().text(
                                            pos2(x - t.sizes.icon_sm * 0.5, cy),
                                            egui::Align2::CENTER_CENTER,
                                            glyph,
                                            icons::font(t.sizes.icon_sm),
                                            ink,
                                        );
                                        x -= t.sizes.icon_sm + t.spacing.s1;
                                    }
                                    ui.painter().galley(
                                        pos2(x - galley.size().x, cy - galley.size().y * 0.5),
                                        galley,
                                        ink,
                                    );
                                } else {
                                    let mut x = rect.left() + pad.x;
                                    if let Some(glyph) = item.icon {
                                        ui.painter().text(
                                            pos2(x + t.sizes.icon_sm * 0.5, cy),
                                            egui::Align2::CENTER_CENTER,
                                            glyph,
                                            icons::font(t.sizes.icon_sm),
                                            ink,
                                        );
                                        x += t.sizes.icon_sm + t.spacing.s1;
                                    }
                                    ui.painter().galley(
                                        pos2(x, cy - galley.size().y * 0.5),
                                        galley,
                                        ink,
                                    );
                                }
                                if !last && enabled && response.hovered() {
                                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                                }
                                if !last && enabled && response.clicked() {
                                    *clicked = Some(index);
                                }
                                segment_responses.push((index, response.on_hover_text(item.label)));
                            };

                        if let Some((hidden_range, tail_start)) = collapse {
                            if let Some(first) = items.first() {
                                draw_segment(ui, 0, first, total_slots - slot_idx, &mut clicked);
                                slot_idx += 1;
                            }
                            draw_sep(ui);
                            let ellip_id = self.id.with("ellipsis");
                            let popup_id = self.id.with("ellipsis_popup");
                            let enabled = ui.is_enabled();
                            let (ellip_rect, _) = ui.allocate_exact_size(
                                crate::focus::target(
                                    t,
                                    vec2(t.sizes.target_size, t.sizes.target_size),
                                ),
                                Sense::hover(),
                            );
                            let ellip_resp = ui.interact(
                                ellip_rect,
                                ellip_id,
                                if enabled {
                                    Sense::click()
                                } else {
                                    Sense::hover()
                                },
                            );
                            let is_open = Popup::is_id_open(ui.ctx(), popup_id);
                            crate::a11y::describe(
                                &ellip_resp,
                                egui::Role::Button,
                                "More breadcrumb items",
                            );
                            crate::a11y::expanded(&ellip_resp, is_open);
                            crate::a11y::set_has_popup(
                                ui.ctx(),
                                ellip_resp.id,
                                egui::accesskit::HasPopup::Menu,
                            );
                            if !enabled {
                                crate::a11y::disabled(&ellip_resp);
                            }
                            let hv = if enabled {
                                crate::motion::hover(ui, ellip_resp.id, ellip_resp.hovered())
                            } else {
                                0.0
                            };
                            if hv > 0.0 || is_open {
                                ui.painter().rect_filled(
                                    ellip_rect,
                                    t.radius.rounding_xs(),
                                    if is_open {
                                        t.colors.row_selected
                                    } else {
                                        t.colors.card_hover.gamma_multiply(hv)
                                    },
                                );
                            }
                            ui.painter().text(
                                ellip_rect.center(),
                                egui::Align2::CENTER_CENTER,
                                icons::ph::DOTS_THREE,
                                icons::font(t.sizes.icon_base),
                                if enabled {
                                    lerp_color(t.colors.subtle_foreground, t.colors.foreground, hv)
                                } else {
                                    t.colors.disabled_foreground
                                },
                            );
                            crate::focus::ring(ui, &ellip_resp);
                            if enabled && ellip_resp.hovered() {
                                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                            }

                            let prev_open_key = self.id.with("ellipsis_was_open");
                            let return_key = self.id.with("ellipsis_return");
                            let was_open =
                                ui.data(|d| d.get_temp::<bool>(prev_open_key).unwrap_or(false));
                            if is_open && !was_open {
                                let ret = crate::focus::FocusReturn::capture(ui.ctx());
                                ui.data_mut(|d| {
                                    d.insert_temp(return_key, ret);
                                });
                            }
                            if is_open {
                                crate::keyboard::claim_escape(ui.ctx(), popup_id);
                            }

                            let mut picked_hidden = None;
                            Popup::from_toggle_button_response(&ellip_resp)
                                .id(popup_id)
                                .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
                                .width(t.sizes.menu_min_width + t.spacing.s8)
                                .frame(
                                    egui::Frame::new()
                                        .fill(t.colors.popover)
                                        .corner_radius(t.radius.rounding_sm())
                                        .stroke(Stroke::new(t.sizes.stroke, t.colors.border))
                                        .shadow(t.elevation.md)
                                        .inner_margin(egui::Margin::same(t.spacing.s1 as i8)),
                                )
                                .show(|ui| {
                                    ui.spacing_mut().item_spacing.y = t.spacing.half;
                                    for h_idx in hidden_range.clone() {
                                        let h_item = &items[h_idx];
                                        let h_enabled = ui.is_enabled() && !h_item.disabled;
                                        let (r_rect, _) = ui.allocate_exact_size(
                                            crate::focus::target(
                                                t,
                                                vec2(ui.available_width(), t.sizes.control_sm),
                                            ),
                                            Sense::hover(),
                                        );
                                        let r = ui.interact(
                                            r_rect,
                                            popup_id.with(h_idx),
                                            if h_enabled {
                                                Sense::click()
                                            } else {
                                                Sense::hover()
                                            },
                                        );
                                        crate::a11y::describe(
                                            &r,
                                            egui::Role::MenuItem,
                                            h_item.label,
                                        );
                                        if !h_enabled {
                                            crate::a11y::disabled(&r);
                                        }
                                        let rhv = if h_enabled {
                                            crate::motion::hover(ui, r.id, r.hovered())
                                        } else {
                                            0.0
                                        };
                                        if rhv > 0.0 {
                                            ui.painter().rect_filled(
                                                r_rect,
                                                t.radius.rounding_xs(),
                                                t.colors.row_hover.gamma_multiply(rhv),
                                            );
                                        }
                                        let g = crate::components::elided(
                                            ui,
                                            h_item.label,
                                            font.clone(),
                                            if h_enabled {
                                                t.colors.foreground
                                            } else {
                                                t.colors.disabled_foreground
                                            },
                                            (r_rect.width() - t.spacing.s4).max(t.spacing.s5),
                                        );
                                        ui.painter().galley(
                                            pos2(
                                                r_rect.left() + t.spacing.s2,
                                                r_rect.center().y - g.size().y * 0.5,
                                            ),
                                            g,
                                            if h_enabled {
                                                t.colors.foreground
                                            } else {
                                                t.colors.disabled_foreground
                                            },
                                        );
                                        crate::focus::ring(ui, &r);
                                        if h_enabled && r.clicked() {
                                            picked_hidden = Some(h_idx);
                                        }
                                    }
                                });

                            if let Some(h_idx) = picked_hidden {
                                clicked = Some(h_idx);
                                Popup::close_id(ui.ctx(), popup_id);
                            }
                            if is_open && crate::keyboard::take_escape(ui.ctx(), popup_id) {
                                Popup::close_id(ui.ctx(), popup_id);
                            }
                            let now_open = Popup::is_id_open(ui.ctx(), popup_id);
                            if was_open && !now_open {
                                if let Some(ret) =
                                    ui.data(|d| d.get_temp::<crate::focus::FocusReturn>(return_key))
                                {
                                    ret.restore(ui.ctx());
                                }
                            }
                            ui.data_mut(|d| d.insert_temp(prev_open_key, now_open));

                            ellipsis_response = Some(ellip_resp);
                            slot_idx += 1;

                            for (index, item) in items.iter().enumerate().skip(tail_start) {
                                draw_sep(ui);
                                draw_segment(ui, index, item, total_slots - slot_idx, &mut clicked);
                                slot_idx += 1;
                            }
                        } else {
                            for (index, item) in items.iter().enumerate() {
                                if index > 0 {
                                    draw_sep(ui);
                                }
                                draw_segment(ui, index, item, total_slots - slot_idx, &mut clicked);
                                slot_idx += 1;
                            }
                        }
                    },
                );
            },
        )
        .response;

        BreadcrumbResponse {
            response: nav_resp,
            clicked,
            segment_responses,
            ellipsis_response,
        }
    }
}

/// A trail like "Projects › Hardware › Power". Every segment but the last is
/// a link back up; the last is where you are. Returns one [`Response`] per
/// segment, in order, so each can also take a drop.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// let crumbs = tokito_ui::components::breadcrumb(
///     ui,
///     &t,
///     "crumbs",
///     &["Projects", "Hardware", "Power"],
/// );
/// assert_eq!(crumbs.len(), 3);
/// # });
/// ```
pub fn breadcrumb(
    ui: &mut Ui,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    segments: &[&str],
) -> Vec<Response> {
    let id = ui.make_persistent_id(id_source);
    let font = TextStyle::Body.resolve(ui.style());
    let mut responses = Vec::with_capacity(segments.len());
    crate::a11y::group(ui, id, egui::Role::Navigation, "Breadcrumb", |ui| {
        ui.allocate_ui_with_layout(
            vec2(ui.available_width(), t.sizes.target_size),
            crate::theme::horizontal(ui.ctx(), Align::Center),
            |ui| {
                ui.spacing_mut().item_spacing.x = t.spacing.s1;
                for (index, segment) in segments.iter().enumerate() {
                    let last = index + 1 == segments.len();
                    if index > 0 {
                        let glyph =
                            crate::theme::directional_icon(ui.ctx(), icons::ph::CARET_RIGHT);
                        let (rect, _) =
                            ui.allocate_exact_size(Vec2::splat(t.sizes.icon_sm), Sense::hover());
                        ui.painter().text(
                            rect.center(),
                            egui::Align2::CENTER_CENTER,
                            glyph,
                            icons::font(t.sizes.icon_sm),
                            t.colors.muted_foreground,
                        );
                    }
                    // A long name never pushes the trail off: each segment gets at
                    // most a share of the row.
                    let room =
                        (ui.available_width() / (segments.len() - index) as f32).max(t.spacing.s7);
                    let galley = crate::components::elided(
                        ui,
                        segment,
                        font.clone(),
                        t.colors.foreground,
                        room,
                    );
                    let pad = vec2(t.spacing.s1, t.spacing.half);
                    let (rect, _) = ui.allocate_exact_size(
                        crate::focus::target(t, galley.size() + pad * 2.0),
                        Sense::hover(),
                    );
                    let response = ui.interact(rect, id.with(index), Sense::click());
                    crate::a11y::describe(&response, egui::Role::Link, segment);
                    if last {
                        crate::a11y::node(&response, |n| {
                            n.set_aria_current(egui::accesskit::AriaCurrent::Page)
                        });
                    }
                    crate::focus::ring(ui, &response);
                    let hv = if last {
                        0.0
                    } else {
                        crate::motion::hover(ui, response.id, response.hovered())
                    };
                    if hv > 0.0 {
                        ui.painter().rect_filled(
                            rect,
                            t.radius.rounding_xs(),
                            t.colors.card_hover.gamma_multiply(hv),
                        );
                    }
                    let ink = if last {
                        t.colors.foreground
                    } else {
                        lerp_color(t.colors.subtle_foreground, t.colors.foreground, hv)
                    };
                    ui.painter().galley(rect.min + pad, galley, ink);
                    if !last && response.hovered() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    responses.push(response.on_hover_text(*segment));
                }
            },
        );
    });
    responses
}
