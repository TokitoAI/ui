//! Tabs that switch between panels, and a flat tab strip for page-level views.
//!
//! [`Tabs`] is the full widget: a tab list plus the panel of the active tab,
//! in a horizontal or vertical layout and three looks ([`TabsVariant`]). Describe
//! each tab with a [`TabDef`], then either own the active id yourself with
//! [`Tabs::show`] or let egui remember it with [`Tabs::show_uncontrolled`].
//! [`tab_bar`] is the lighter strip with no panel: it returns the index of the
//! clicked entry and you draw the content. Reach for tabs when several views
//! share one place on the page and only one is wanted at a time.

use crate::tokens::Tokens;
use crate::{icons, lerp_color};
use egui::{
    pos2, vec2, Align, Color32, InnerResponse, Layout, Response, Sense, Stroke, TextStyle, Ui,
    UiBuilder,
};
use std::hash::Hash;

/// Orientation of a [`Tabs`] strip and its keyboard navigation axis.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum TabsOrientation {
    /// Horizontal tab list above the active panel.
    #[default]
    Horizontal,
    /// Vertical tab list beside the active panel.
    Vertical,
}

/// Visual treatment of a [`Tabs`] list.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum TabsVariant {
    /// Muted track with an elevated card pill for the active tab (shadcn default).
    #[default]
    Default,
    /// Transparent triggers with a primary accent bar along the active edge (shadcn line).
    Line,
    /// Soft accent-tinted pill with primary border (matching [`tab_bar`]).
    Pill,
}

/// How arrow-key navigation updates the active tab in [`Tabs`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum TabsActivation {
    /// Moving focus with Arrow / Home / End activates the tab immediately.
    #[default]
    Automatic,
    /// Arrow / Home / End move focus; Enter or Space activates the focused tab.
    Manual,
}

/// Density preset for [`Tabs`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum TabsSize {
    /// Compact (`sizes.control_sm`).
    Sm,
    /// Standard (`sizes.control_md`).
    #[default]
    Default,
    /// Spacious (`sizes.control_lg`).
    Lg,
}

impl TabsSize {
    fn height(self, t: &Tokens) -> f32 {
        match self {
            Self::Sm => t.sizes.control_sm,
            Self::Default => t.sizes.control_md,
            Self::Lg => t.sizes.control_lg,
        }
    }

    fn pad_x(self, t: &Tokens) -> f32 {
        match self {
            Self::Sm => t.spacing.s2_5,
            Self::Default => t.spacing.s3,
            Self::Lg => t.spacing.s4,
        }
    }
}

/// Descriptor for one tab in [`Tabs`].
#[must_use]
#[derive(Clone, Copy, Debug)]
pub struct TabDef<'a> {
    /// Stable identifier for selection state.
    pub id: &'a str,
    /// Human-readable tab label.
    pub label: &'a str,
    /// Optional leading Phosphor icon glyph.
    pub icon: Option<&'a str>,
    /// Optional trailing counter or badge text.
    pub badge: Option<&'a str>,
    /// Prevent focus and activation when `true`.
    pub disabled: bool,
}

impl<'a> TabDef<'a> {
    /// Create a tab with a stable `id` and visible `label`.
    pub fn new(id: &'a str, label: &'a str) -> Self {
        Self {
            id,
            label,
            icon: None,
            badge: None,
            disabled: false,
        }
    }

    /// Add a leading Phosphor glyph.
    pub fn icon(mut self, glyph: &'a str) -> Self {
        self.icon = Some(glyph);
        self
    }

    /// Add a trailing badge label (for example `"3"`).
    pub fn badge(mut self, text: &'a str) -> Self {
        self.badge = Some(text);
        self
    }

    /// Mark this tab disabled.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// Tabbed view with bound panels, roving focus, Home/End, orientation, and
/// `Default` / `Line` / `Pill` variants (WAI-ARIA Tabs pattern).
///
/// # Keyboard
///
/// The tab list is one Tab stop, and it lands on the active tab. The arrow keys
/// along the orientation move focus to the previous and next enabled tab and
/// wrap at the ends (Left and Right when horizontal, mirrored in RTL; Up and
/// Down when vertical). Home and End jump to the first and last, and typing the
/// start of a label jumps to the next tab with that prefix. With
/// [`TabsActivation::Automatic`], the default, the focused tab becomes active as
/// focus moves. With [`TabsActivation::Manual`], Enter or Space activates it.
/// Disabled tabs are skipped.
///
/// # Accessibility
///
/// The list is a `Role::TabList` named by
/// [`accessible_label`](Tabs::accessible_label) with its orientation. Each tab is a
/// `Role::Tab`, named by its label (a badge is appended as "Label (badge)"),
/// reporting selected or not, its position and the size of the set, and the
/// panel it controls. The panel is a `Role::TabPanel` labelled by the active tab.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// let mut active = "account".to_owned();
/// let tabs = [
///     tokito_ui::components::TabDef::new("account", "Account"),
///     tokito_ui::components::TabDef::new("security", "Security"),
/// ];
/// let _ = tokito_ui::components::Tabs::new(ui, "settings_tabs")
///     .show(ui, &t, &tabs, &mut active, |ui, id| {
///         ui.label(format!("Panel: {id}"));
///     });
/// # });
/// ```
#[must_use]
#[derive(Clone, Debug)]
pub struct Tabs<'a> {
    id: egui::Id,
    orientation: TabsOrientation,
    variant: TabsVariant,
    activation: TabsActivation,
    size: TabsSize,
    accessible_label: &'a str,
}

/// Result returned by [`Tabs::show`] and [`Tabs::show_uncontrolled`].
#[must_use]
pub struct TabsResponse<R> {
    /// Response covering the tab list container.
    pub list_response: Response,
    /// Response for the rendered active panel, if any tab matched.
    pub panel_response: Option<InnerResponse<R>>,
    /// Active tab id after processing interaction this frame.
    pub active: String,
    /// `true` when the active tab changed this frame.
    pub changed: bool,
}

impl<'a> Tabs<'a> {
    /// Create a tabbed container scoped to `ui` with a stable `id_source`.
    pub fn new(ui: &Ui, id_source: impl Hash + std::fmt::Debug) -> Self {
        Self {
            id: ui.make_persistent_id(id_source),
            orientation: TabsOrientation::default(),
            variant: TabsVariant::default(),
            activation: TabsActivation::default(),
            size: TabsSize::default(),
            accessible_label: "Tabs",
        }
    }

    /// Choose horizontal or vertical layout and keyboard axis.
    pub fn orientation(mut self, orientation: TabsOrientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// Choose the visual style (`Default`, `Line`, or `Pill`).
    pub fn variant(mut self, variant: TabsVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Choose automatic or manual activation on arrow-key movement.
    pub fn activation(mut self, activation: TabsActivation) -> Self {
        self.activation = activation;
        self
    }

    /// Choose the tab trigger density.
    pub fn size(mut self, size: TabsSize) -> Self {
        self.size = size;
        self
    }

    /// Set the accessible name of the `TabList` landmark.
    pub fn accessible_label(mut self, label: &'a str) -> Self {
        self.accessible_label = label;
        self
    }

    /// Controlled tabs backed by caller-owned `active` id.
    pub fn show<R>(
        self,
        ui: &mut Ui,
        t: &Tokens,
        tabs: &[TabDef<'_>],
        active: &mut String,
        add_panel: impl FnOnce(&mut Ui, &str) -> R,
    ) -> TabsResponse<R> {
        let root_enabled = ui.is_enabled();
        let selected_idx = tabs
            .iter()
            .position(|tab| tab.id == active.as_str())
            .or_else(|| tabs.iter().position(|tab| !tab.disabled))
            .unwrap_or(0);

        let tab_ids: Vec<(egui::Id, &str, bool)> = tabs
            .iter()
            .map(|tab| {
                (
                    self.id.with(("tab", tab.id)),
                    tab.label,
                    root_enabled && !tab.disabled,
                )
            })
            .collect();

        let axis = match self.orientation {
            TabsOrientation::Horizontal => crate::keyboard::Axis::Horizontal,
            TabsOrientation::Vertical => crate::keyboard::Axis::Vertical,
        };
        // One tab is a Tab stop; the rest are drawn without `FOCUSABLE` and reached by arrow keys.
        let tab_stop = crate::keyboard::RovingFocus::tab_stop(ui.ctx(), &tab_ids, selected_idx);
        let settle_focus = |ui: &Ui, next_active: &mut Option<usize>| {
            let roving_next = crate::keyboard::RovingFocus::new(self.id.with("roving"), axis)
                .update(ui.ctx(), &tab_ids, selected_idx);
            if let Some(idx) = roving_next {
                ui.ctx().request_repaint();
                if self.activation == TabsActivation::Automatic {
                    *next_active = Some(idx);
                }
            }
        };

        let mut next_active: Option<usize> = None;

        let panel_id = self.id.with("panel");
        let draw_list = |ui: &mut Ui, next_active: &mut Option<usize>| -> Response {
            let group_resp = crate::a11y::group(
                ui,
                self.id.with("list"),
                egui::Role::TabList,
                self.accessible_label,
                |ui| {
                    let list_uid = ui.unique_id();
                    crate::a11y::node_by_id(ui.ctx(), list_uid, |n| {
                        n.set_orientation(match self.orientation {
                            TabsOrientation::Horizontal => egui::accesskit::Orientation::Horizontal,
                            TabsOrientation::Vertical => egui::accesskit::Orientation::Vertical,
                        });
                    });

                    let draw_triggers = |ui: &mut Ui, next_active: &mut Option<usize>| {
                        let count = tabs.len();
                        for (idx, tab) in tabs.iter().enumerate() {
                            let is_selected = idx == selected_idx && !tabs.is_empty();
                            let enabled = root_enabled && !tab.disabled;
                            let tid = self.id.with(("tab", tab.id));
                            let clicked = draw_tabs_trigger(
                                ui,
                                t,
                                tid,
                                panel_id,
                                tab,
                                is_selected,
                                enabled,
                                idx + 1,
                                count,
                                self.variant,
                                self.size,
                                self.orientation,
                                tab_stop == Some(idx),
                            );
                            if clicked && enabled {
                                *next_active = Some(idx);
                            }
                        }
                    };

                    let inner_frame = match self.variant {
                        TabsVariant::Default => egui::Frame::new()
                            .fill(t.colors.muted)
                            .corner_radius(t.radius.rounding_sm())
                            .inner_margin(egui::Margin::same(t.spacing.s1 as i8)),
                        TabsVariant::Line | TabsVariant::Pill => egui::Frame::NONE,
                    };

                    let frame_resp = inner_frame.show(ui, |ui| match self.orientation {
                        TabsOrientation::Horizontal => {
                            // The strip starts at the inline-start edge of the full width, so a
                            // right-to-left strip grows leftwards from the container's right.
                            ui.allocate_ui_with_layout(
                                vec2(ui.available_width(), self.size.height(t)),
                                crate::theme::horizontal(ui.ctx(), Align::Center),
                                |ui| {
                                    ui.spacing_mut().item_spacing.x = t.spacing.s1;
                                    draw_triggers(ui, next_active);
                                },
                            );
                        }
                        TabsOrientation::Vertical => {
                            ui.with_layout(
                                Layout::top_down(Align::Min).with_cross_justify(true),
                                |ui| {
                                    ui.spacing_mut().item_spacing.y = t.spacing.s1;
                                    draw_triggers(ui, next_active);
                                },
                            );
                        }
                    });

                    if self.variant == TabsVariant::Line {
                        let rect = frame_resp.response.rect;
                        match self.orientation {
                            TabsOrientation::Horizontal => {
                                ui.painter().line_segment(
                                    [rect.left_bottom(), rect.right_bottom()],
                                    Stroke::new(t.sizes.stroke, t.colors.border),
                                );
                            }
                            TabsOrientation::Vertical => {
                                let x = if crate::theme::is_rtl(ui.ctx()) {
                                    rect.left()
                                } else {
                                    rect.right()
                                };
                                ui.painter().line_segment(
                                    [pos2(x, rect.top()), pos2(x, rect.bottom())],
                                    Stroke::new(t.sizes.stroke, t.colors.border),
                                );
                            }
                        }
                    }
                },
            );
            group_resp.response
        };

        let mut list_response = None;
        let mut panel_response = None;

        match self.orientation {
            TabsOrientation::Horizontal => {
                list_response = Some(draw_list(ui, &mut next_active));
                settle_focus(ui, &mut next_active);
                let mut changed = false;
                if let Some(idx) = next_active {
                    if let Some(tab) = tabs.get(idx) {
                        if active.as_str() != tab.id {
                            *active = tab.id.to_owned();
                            changed = true;
                        }
                    }
                }
                let active_tab = tabs
                    .iter()
                    .find(|tab| tab.id == active.as_str())
                    .or_else(|| tabs.get(selected_idx));
                if let Some(tab) = active_tab {
                    let active_tab_id = self.id.with(("tab", tab.id));
                    ui.add_space(t.spacing.s3);
                    panel_response = Some(draw_tab_panel(
                        ui,
                        panel_id,
                        active_tab_id,
                        tab.label,
                        |ui| add_panel(ui, tab.id),
                    ));
                }
                TabsResponse {
                    list_response: list_response.expect("tab list always rendered"),
                    panel_response,
                    active: active.clone(),
                    changed,
                }
            }
            TabsOrientation::Vertical => {
                let mut changed = false;
                ui.with_layout(crate::theme::horizontal(ui.ctx(), Align::Min), |ui| {
                    ui.spacing_mut().item_spacing.x = t.spacing.s4;
                    let font = TextStyle::Body.resolve(ui.style());
                    let small_font = TextStyle::Small.resolve(ui.style());
                    let pad_x = self.size.pad_x(t);
                    let widest_tab = tabs
                        .iter()
                        .map(|tab| {
                            let label_w = ui
                                .painter()
                                .layout_no_wrap(
                                    tab.label.to_owned(),
                                    font.clone(),
                                    t.colors.foreground,
                                )
                                .size()
                                .x;
                            let icon_w = if tab.icon.is_some() {
                                t.sizes.icon_md + t.spacing.s1_5
                            } else {
                                0.0
                            };
                            let badge_w = tab.badge.map_or(0.0, |b| {
                                ui.painter()
                                    .layout_no_wrap(
                                        b.to_owned(),
                                        small_font.clone(),
                                        t.colors.muted_foreground,
                                    )
                                    .size()
                                    .x
                                    + t.spacing.s4
                            });
                            pad_x * 2.0 + icon_w + label_w + badge_w + t.spacing.s2
                        })
                        .fold(0.0f32, f32::max);
                    let max_list_w = (ui.available_width() - t.sizes.menu_min_width)
                        .clamp(t.sizes.menu_min_width, t.sizes.sidebar_width);
                    let list_w = widest_tab.clamp(t.sizes.menu_min_width, max_list_w);
                    let list_r = ui
                        .allocate_ui_with_layout(
                            vec2(list_w, 0.0),
                            Layout::top_down(Align::Min).with_cross_justify(true),
                            |ui| draw_list(ui, &mut next_active),
                        )
                        .inner;
                    list_response = Some(list_r);
                    settle_focus(ui, &mut next_active);

                    if let Some(idx) = next_active {
                        if let Some(tab) = tabs.get(idx) {
                            if active.as_str() != tab.id {
                                *active = tab.id.to_owned();
                                changed = true;
                            }
                        }
                    }
                    let active_tab = tabs
                        .iter()
                        .find(|tab| tab.id == active.as_str())
                        .or_else(|| tabs.get(selected_idx));
                    if let Some(tab) = active_tab {
                        let active_tab_id = self.id.with(("tab", tab.id));
                        panel_response = Some(ui.vertical(|ui| {
                            ui.set_width(ui.available_width());
                            draw_tab_panel(ui, panel_id, active_tab_id, tab.label, |ui| {
                                add_panel(ui, tab.id)
                            })
                            .inner
                        }));
                    }
                });
                TabsResponse {
                    list_response: list_response.expect("tab list always rendered"),
                    panel_response,
                    active: active.clone(),
                    changed,
                }
            }
        }
    }

    /// Uncontrolled tabs whose active id persists in egui memory under `id`.
    pub fn show_uncontrolled<R>(
        self,
        ui: &mut Ui,
        t: &Tokens,
        tabs: &[TabDef<'_>],
        default_active: &str,
        add_panel: impl FnOnce(&mut Ui, &str) -> R,
    ) -> TabsResponse<R> {
        let state_id = self.id.with("active");
        let mut active = ui.data(|d| {
            d.get_temp::<String>(state_id)
                .unwrap_or_else(|| default_active.to_owned())
        });
        let resp = self.show(ui, t, tabs, &mut active, add_panel);
        ui.data_mut(|d| d.insert_temp(state_id, active));
        resp
    }
}

fn draw_tab_panel<R>(
    ui: &mut Ui,
    panel_id: egui::Id,
    active_tab_id: egui::Id,
    label: &str,
    add_panel: impl FnOnce(&mut Ui) -> R,
) -> InnerResponse<R> {
    ui.scope_builder(
        UiBuilder::new()
            .id_salt(panel_id)
            .accessibility_role(egui::Role::TabPanel),
        |ui| {
            let uid = ui.unique_id();
            crate::a11y::set_name(ui.ctx(), uid, label);
            crate::a11y::set_labelled_by(ui.ctx(), uid, active_tab_id);
            add_panel(ui)
        },
    )
}

#[allow(clippy::too_many_arguments)]
fn draw_tabs_trigger(
    ui: &mut Ui,
    t: &Tokens,
    id: egui::Id,
    panel_id: egui::Id,
    tab: &TabDef<'_>,
    selected: bool,
    enabled: bool,
    pos_in_set: usize,
    set_size: usize,
    variant: TabsVariant,
    size: TabsSize,
    orientation: TabsOrientation,
    tab_stop: bool,
) -> bool {
    let font = TextStyle::Body.resolve(ui.style());
    let pad_x = size.pad_x(t);
    let label_galley =
        ui.painter()
            .layout_no_wrap(tab.label.to_owned(), font.clone(), t.colors.foreground);
    let badge_galley = tab.badge.map(|b| {
        ui.painter().layout_no_wrap(
            b.to_owned(),
            TextStyle::Small.resolve(ui.style()),
            t.colors.muted_foreground,
        )
    });
    let icon_w = if tab.icon.is_some() {
        t.sizes.icon_md + t.spacing.s1_5
    } else {
        0.0
    };
    let badge_w = badge_galley
        .as_ref()
        .map_or(0.0, |g| g.size().x + t.spacing.s2 + t.spacing.s2);
    let content_w = pad_x * 2.0 + icon_w + label_galley.size().x + badge_w;
    let h = (label_galley.size().y + t.spacing.s2).max(size.height(t));
    let desired = match orientation {
        TabsOrientation::Horizontal => vec2(content_w, h),
        TabsOrientation::Vertical => vec2(ui.available_width().max(content_w), h),
    };
    let sense = match (enabled, tab_stop) {
        (false, _) => Sense::hover(),
        (true, true) => Sense::click(),
        (true, false) => Sense::CLICK,
    };
    let (rect, _) = ui.allocate_exact_size(crate::focus::target(t, desired), Sense::hover());
    let response = ui.interact(rect, id, sense);
    if response.clicked() {
        ui.memory_mut(|m| m.request_focus(id));
    }

    let full_name = match tab.badge {
        Some(b) => format!("{} ({b})", tab.label),
        None => tab.label.to_owned(),
    };
    response.widget_info(|| {
        egui::WidgetInfo::selected(
            egui::Role::Tab,
            enabled,
            selected,
            crate::a11y::name(&full_name),
        )
    });
    crate::a11y::selected(&response, selected);
    crate::a11y::set_controls(ui.ctx(), response.id, &[panel_id]);
    crate::a11y::node(&response, |n| {
        n.set_position_in_set(pos_in_set);
        n.set_size_of_set(set_size);
    });
    if !enabled {
        crate::a11y::disabled(&response);
    }

    let pressed = enabled && response.is_pointer_button_down_on();
    let hv = if enabled {
        crate::motion::hover(ui, response.id, response.hovered())
    } else {
        0.0
    };
    if enabled && response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }

    let (fill, stroke, ink) = if !enabled {
        (Color32::TRANSPARENT, None, t.colors.disabled_foreground)
    } else {
        match variant {
            TabsVariant::Default => {
                let fill = if selected {
                    t.colors.card
                } else if pressed {
                    t.colors.row_selected
                } else {
                    t.colors.row_hover.gamma_multiply(hv)
                };
                let stroke = selected.then(|| Stroke::new(t.sizes.stroke, t.colors.border));
                let ink = if selected || pressed {
                    t.colors.foreground
                } else {
                    lerp_color(t.colors.subtle_foreground, t.colors.foreground, hv)
                };
                (fill, stroke, ink)
            }
            TabsVariant::Line => {
                let fill = if pressed {
                    t.colors.row_selected
                } else {
                    t.colors.row_hover.gamma_multiply(hv)
                };
                let ink = if selected || pressed {
                    t.colors.foreground
                } else {
                    lerp_color(t.colors.subtle_foreground, t.colors.foreground, hv)
                };
                (fill, None, ink)
            }
            TabsVariant::Pill => {
                let fill = if selected {
                    t.colors.primary_soft
                } else if pressed {
                    t.colors.row_selected
                } else {
                    t.colors.card_hover.gamma_multiply(hv)
                };
                let stroke = selected.then(|| Stroke::new(t.sizes.stroke, t.colors.primary));
                let ink = if selected {
                    t.colors.primary
                } else if pressed {
                    t.colors.foreground
                } else {
                    lerp_color(t.colors.subtle_foreground, t.colors.foreground, hv)
                };
                (fill, stroke, ink)
            }
        }
    };

    if fill.a() > 0 {
        ui.painter().rect_filled(rect, t.radius.rounding_sm(), fill);
    }
    if let Some(st) = stroke {
        ui.painter()
            .rect_stroke(rect, t.radius.rounding_sm(), st, egui::StrokeKind::Inside);
    }
    if variant == TabsVariant::Line && selected && enabled {
        let bar = Stroke::new(t.sizes.stroke_heavy, t.colors.primary);
        match orientation {
            TabsOrientation::Horizontal => {
                ui.painter().line_segment(
                    [
                        pos2(rect.left(), rect.bottom() - t.sizes.stroke),
                        pos2(rect.right(), rect.bottom() - t.sizes.stroke),
                    ],
                    bar,
                );
            }
            TabsOrientation::Vertical => {
                let x = if crate::theme::is_rtl(ui.ctx()) {
                    rect.left() + t.sizes.stroke
                } else {
                    rect.right() - t.sizes.stroke
                };
                ui.painter()
                    .line_segment([pos2(x, rect.top()), pos2(x, rect.bottom())], bar);
            }
        }
    }

    let rtl = crate::theme::is_rtl(ui.ctx());
    let cy = rect.center().y;
    if rtl {
        let mut x = rect.right() - pad_x;
        if let Some(glyph) = tab.icon {
            ui.painter().text(
                pos2(x - t.sizes.icon_md * 0.5, cy),
                egui::Align2::CENTER_CENTER,
                glyph,
                icons::font(t.sizes.icon_base),
                ink,
            );
            x -= t.sizes.icon_md + t.spacing.s1_5;
        }
        let g = crate::theme::weighted_galley(
            ui,
            tab.label,
            font.size,
            if selected {
                t.typography.weight_medium
            } else {
                t.typography.weight_regular
            },
            ink,
        );
        ui.painter()
            .galley(pos2(x - g.size().x, cy - g.size().y * 0.5), g.clone(), ink);
        if let Some(bg) = badge_galley {
            let bx = x - g.size().x - t.spacing.s2 - bg.size().x - t.spacing.s1;
            let badge_rect = egui::Rect::from_min_size(
                pos2(bx - t.spacing.s1, cy - bg.size().y * 0.5 - t.spacing.half),
                vec2(bg.size().x + t.spacing.s2, bg.size().y + t.spacing.s1),
            );
            ui.painter()
                .rect_filled(badge_rect, t.radius.rounding_xs(), t.colors.row_selected);
            ui.painter().galley(
                pos2(bx, cy - bg.size().y * 0.5),
                bg,
                if enabled {
                    t.colors.subtle_foreground
                } else {
                    t.colors.disabled_foreground
                },
            );
        }
    } else {
        let mut x = rect.left() + pad_x;
        if let Some(glyph) = tab.icon {
            ui.painter().text(
                pos2(x + t.sizes.icon_md * 0.5, cy),
                egui::Align2::CENTER_CENTER,
                glyph,
                icons::font(t.sizes.icon_base),
                ink,
            );
            x += t.sizes.icon_md + t.spacing.s1_5;
        }
        let g = crate::theme::weighted_galley(
            ui,
            tab.label,
            font.size,
            if selected {
                t.typography.weight_medium
            } else {
                t.typography.weight_regular
            },
            ink,
        );
        ui.painter()
            .galley(pos2(x, cy - g.size().y * 0.5), g.clone(), ink);
        if let Some(bg) = badge_galley {
            let bx = x + g.size().x + t.spacing.s2;
            let badge_rect = egui::Rect::from_min_size(
                pos2(bx, cy - bg.size().y * 0.5 - t.spacing.half),
                vec2(bg.size().x + t.spacing.s2, bg.size().y + t.spacing.s1),
            );
            ui.painter()
                .rect_filled(badge_rect, t.radius.rounding_xs(), t.colors.row_selected);
            ui.painter().galley(
                pos2(bx + t.spacing.s1, cy - bg.size().y * 0.5),
                bg,
                if enabled {
                    t.colors.subtle_foreground
                } else {
                    t.colors.disabled_foreground
                },
            );
        }
    }

    crate::focus::ring(ui, &response);
    enabled && response.clicked()
}

/// One entry in a [`tab_bar`]: either a tab with an icon + label, a disabled
/// tab, or a vertical divider for visual grouping.
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
pub enum TabItem<'a> {
    /// Interactive tab entry.
    Tab {
        /// The Phosphor glyph drawn before the label.
        icon: &'a str,
        /// The tab's text, also its accessible name and its typeahead key.
        label: &'a str,
    },
    /// Disabled tab entry (visible, non-activatable).
    DisabledTab {
        /// The Phosphor glyph drawn before the label.
        icon: &'a str,
        /// The tab's text. A disabled tab is not reachable by keyboard.
        label: &'a str,
    },
    /// A thin vertical separator. Visually groups tabs (e.g.
    /// `Chat | Schematic · PCB · BOM · Export`).
    Divider,
}

/// Flat top-of-page tab strip.
///
/// `items` is the ordered slice of tabs / dividers. `selected` is the **index
/// into `items`** of the active tab (dividers count as positions for
/// counting purposes; they're never selected).
///
/// Returns the clicked tab's index in `items`, or `None` if no tab was
/// clicked this frame. Moving focus with the keyboard also counts as a click,
/// so the caller switches the view as the user arrows along the strip.
///
/// # Keyboard
///
/// The strip keeps one Tab stop, on the selected tab. Left and Right (mirrored in RTL) move to the
/// previous and next enabled tab and wrap, Home and End jump to the ends, and
/// typing the start of a label jumps to the next tab with that prefix. Disabled
/// tabs and dividers are skipped.
///
/// # Accessibility
///
/// The strip is a `Role::TabList` named by `label`. Each tab is a `Role::Tab`
/// named by its label and reports whether it is selected, and a disabled tab is
/// reported disabled.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// let items = [
///     tokito_ui::components::TabItem::Tab {
///         icon: tokito_ui::icons::ph::CHAT_CIRCLE,
///         label: "Chat",
///     },
///     tokito_ui::components::TabItem::Divider,
///     tokito_ui::components::TabItem::Tab {
///         icon: tokito_ui::icons::ph::CPU,
///         label: "PCB",
///     },
/// ];
/// let _ = tokito_ui::components::tab_bar(ui, &t, "Studio views", &items, 0);
/// # });
/// ```
pub fn tab_bar(
    ui: &mut Ui,
    t: &Tokens,
    label: &str,
    items: &[TabItem<'_>],
    selected: usize,
) -> Option<usize> {
    let mut clicked = None;
    let group = ui.next_auto_id();
    let tabs: Vec<_> = items
        .iter()
        .enumerate()
        .filter_map(|(i, item)| match item {
            TabItem::Tab { label, .. } => Some((i, *label)),
            TabItem::DisabledTab { .. } | TabItem::Divider => None,
        })
        .collect();
    if let Some(active) = ui
        .memory(|m| m.focused())
        .and_then(|id| tabs.iter().position(|(index, _)| group.with(*index) == id))
    {
        let labels: Vec<_> = tabs.iter().map(|(_, s)| *s).collect();
        if let Some(next) = crate::keyboard::Roving::new(crate::keyboard::Axis::Horizontal)
            .navigate_labels(ui.ctx(), group, &labels, active)
        {
            clicked = Some(tabs[next].0);
            ui.memory_mut(|m| m.request_focus(group.with(tabs[next].0)));
        }
    }
    crate::a11y::group(ui, group, egui::Role::TabList, label, |ui| {
        egui::Frame::new()
            .fill(t.colors.popover)
            .stroke(Stroke::new(t.sizes.stroke, t.colors.border))
            .inner_margin(egui::Margin::symmetric(
                (t.spacing.s3) as i8,
                (t.spacing.s1) as i8,
            ))
            .show(ui, |ui| {
                let full_width = items
                    .iter()
                    .map(|item| match item {
                        TabItem::Tab { label, .. } | TabItem::DisabledTab { label, .. } => {
                            tab_pill_width(ui, t, label, true)
                        }
                        TabItem::Divider => t.spacing.s2 * 2.0 + 1.0,
                    })
                    .sum::<f32>()
                    + items.len().saturating_sub(1) as f32 * t.spacing.s1;
                let compact = full_width > ui.available_width();
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = t.spacing.s1;
                    for (i, item) in items.iter().enumerate() {
                        match item {
                            TabItem::Tab { icon, label } => {
                                if tab_pill(
                                    ui,
                                    t,
                                    group.with(i),
                                    (!compact).then_some(*icon),
                                    label,
                                    selected == i,
                                    ui.is_enabled(),
                                ) {
                                    clicked = Some(i);
                                }
                            }
                            TabItem::DisabledTab { icon, label } => {
                                let _ = tab_pill(
                                    ui,
                                    t,
                                    group.with(i),
                                    (!compact).then_some(*icon),
                                    label,
                                    false,
                                    false,
                                );
                            }
                            TabItem::Divider if !compact => {
                                ui.add_space(t.spacing.s2);
                                let (rect, _) = ui.allocate_exact_size(
                                    vec2(t.sizes.stroke, t.sizes.icon_button),
                                    Sense::hover(),
                                );
                                ui.painter().line_segment(
                                    [rect.center_top(), rect.center_bottom()],
                                    Stroke::new(t.sizes.stroke, t.colors.border),
                                );
                                ui.add_space(t.spacing.s2);
                            }
                            // Keep the tab IDs (and keyboard focus) unchanged
                            // when crossing the compact breakpoint.
                            TabItem::Divider => ui.skip_ahead_auto_ids(1),
                        }
                    }
                });
            });
    });
    clicked
}

fn tab_pill_width(ui: &Ui, t: &Tokens, label: &str, with_icon: bool) -> f32 {
    let text = ui
        .painter()
        .layout_no_wrap(
            label.to_owned(),
            TextStyle::Body.resolve(ui.style()),
            crate::tokens::TEXTURE_TINT,
        )
        .size()
        .x;
    2.0 * t.spacing.s3
        + text
        + if with_icon {
            t.sizes.icon_button + t.spacing.s1_5
        } else {
            0.0
        }
}

fn tab_pill(
    ui: &mut Ui,
    t: &Tokens,
    id: egui::Id,
    icon: Option<&str>,
    label: &str,
    selected: bool,
    enabled: bool,
) -> bool {
    let h = t.sizes.control_sm;
    let w = tab_pill_width(ui, t, label, icon.is_some());

    let (rect, _) = ui.allocate_exact_size(crate::focus::target(t, vec2(w, h)), Sense::hover());
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let response = ui.interact(rect, id, sense);
    if !enabled || (!selected && !response.has_focus()) {
        ui.memory_mut(|m| m.ignore_focus(id));
    }
    crate::a11y::selected(&response, selected);
    if !enabled {
        crate::a11y::disabled(&response);
    }
    crate::focus::ring(ui, &response);
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Tab, enabled, selected, label));
    let hv = if enabled {
        crate::motion::hover(ui, response.id, response.hovered())
    } else {
        0.0
    };

    // Active tab reads as a *defined* tinted pill (soft accent wash + 1 point
    // accent border + accent ink), not a solid-mint slab. Keeps mint as a
    // hierarchy signal instead of flooding it across the chrome, the same
    // "soft tint + border" language the active thread row uses.
    let fill = if !enabled {
        Color32::TRANSPARENT
    } else if selected {
        t.colors.primary_soft
    } else {
        lerp_color(Color32::TRANSPARENT, t.colors.card_hover, hv)
    };
    let ink = if !enabled {
        t.colors.disabled_foreground
    } else if selected {
        t.colors.primary
    } else {
        lerp_color(t.colors.subtle_foreground, t.colors.foreground, hv)
    };

    ui.painter().rect_filled(rect, t.radius.rounding_sm(), fill);
    if selected && enabled {
        ui.painter().rect_stroke(
            rect,
            t.radius.rounding_sm(),
            Stroke::new(t.sizes.stroke, t.colors.primary),
            egui::StrokeKind::Inside,
        );
    }

    let mut x = rect.left() + t.spacing.s3;
    let center_y = rect.center().y;
    if let Some(icon) = icon {
        ui.painter().text(
            pos2(x + t.sizes.icon_button * 0.5, center_y),
            egui::Align2::CENTER_CENTER,
            icon,
            icons::font(t.typography.lead),
            ink,
        );
        x += t.sizes.icon_button + t.spacing.s1_5;
    }
    ui.painter().text(
        pos2(x, center_y),
        egui::Align2::LEFT_CENTER,
        label,
        TextStyle::Body.resolve(ui.style()),
        ink,
    );

    enabled && response.clicked()
}
