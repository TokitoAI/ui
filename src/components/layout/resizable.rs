//! Resizable split panes with draggable and keyboard-operable handles.
//!
//! [`ResizableGroup`] lays out two or more panels side by side or stacked, with
//! a handle between each pair. Describe each panel's initial share, limits and
//! collapse behaviour with a [`PanelSpec`]. Let egui remember the proportions with
//! [`ResizableGroup::show`] or hold them yourself with
//! [`ResizableGroup::show_controlled`]. Reach for it for an editor with a
//! resizable side panel or a split between a canvas and a console.

use crate::tokens::Tokens;
use crate::{icons, lerp_color};
use egui::{pos2, vec2, Align2, Key, Modifiers, Rect, Response, Sense, Stroke, Ui, UiBuilder};
use std::hash::Hash;

/// Split axis of a [`ResizableGroup`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum ResizableDirection {
    /// Panels sit side-by-side separated by vertical splitters.
    #[default]
    Horizontal,
    /// Panels stack top-to-bottom separated by horizontal splitters.
    Vertical,
}

/// Visual handle decoration between resizable panels.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum HandleStyle {
    /// Clean 1 pt border hairline that highlights on hover, drag, or focus.
    #[default]
    Line,
    /// Hairline plus a centred grip pill (shadcn `withHandle`).
    WithGrip,
}

/// Size constraints for one panel in a [`ResizableGroup`].
#[must_use]
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct PanelSpec {
    /// Initial share percentage (`0.0..=100.0`). Normalized across the group.
    pub default_size: f32,
    /// Minimum expanded share percentage (`0.0..=100.0`).
    pub min_size: f32,
    /// Maximum share percentage (`0.0..=100.0`).
    pub max_size: f32,
    /// Snap to `collapsed_size` when dragged past half of `min_size` or toggled with Enter.
    pub collapsible: bool,
    /// Share percentage while collapsed (typically `0.0`).
    pub collapsed_size: f32,
}

impl PanelSpec {
    /// Create a panel spec with `default_size` percent (min 10 %, max 100 %).
    pub fn new(default_size: f32) -> Self {
        Self {
            default_size: default_size.clamp(0.0, 100.0),
            min_size: 10.0,
            max_size: 100.0,
            collapsible: false,
            collapsed_size: 0.0,
        }
    }

    /// Set the minimum expanded share percentage.
    pub fn min_size(mut self, min: f32) -> Self {
        self.min_size = min.clamp(0.0, 100.0);
        self
    }

    /// Set the maximum share percentage.
    pub fn max_size(mut self, max: f32) -> Self {
        self.max_size = max.clamp(0.0, 100.0);
        self
    }

    /// Allow collapsing this panel to `collapsed_size` percent.
    pub fn collapsible(mut self, collapsible: bool, collapsed_size: f32) -> Self {
        self.collapsible = collapsible;
        self.collapsed_size = collapsed_size.clamp(0.0, 100.0);
        self
    }
}

/// Multi-pane resizable split group with draggable handles, collapsible panels,
/// RTL mirroring, and WAI-ARIA Window Splitter keyboard & AccessKit semantics.
///
/// Sizes are percentages of the group that sum to 100. The group fills the
/// available space unless [`size`](ResizableGroup::size) is set. The closure draws
/// panel `index` and is told whether the panel is collapsed.
///
/// # Keyboard
///
/// Each enabled handle is a Tab stop. With the handle focused, the arrow keys
/// along the split axis move it by [`step_percent`](ResizableGroup::step_percent),
/// 2 % by default: Left and Right for side-by-side panels (mirrored in RTL), Up and
/// Down for stacked ones. Shift with an arrow key, PageUp and PageDown move it by
/// [`jump_percent`](ResizableGroup::jump_percent), 10 % by default. Home and End
/// move it to the smallest and largest size the neighbouring panels allow. Enter
/// collapses or restores the panel before the handle if it is collapsible, else the
/// panel after it, and otherwise resets the split to the default sizes.
///
/// # Accessibility
///
/// Each panel is a `Role::Pane` named "Panel n". Each handle is a `Role::Splitter`
/// named "Resize panels n and m", with an orientation, a numeric value that is the
/// share of the panel before it in percent, the minimum and maximum it may take,
/// and the step and jump sizes. A disabled handle is reported disabled.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// let specs = [
///     tokito_ui::components::PanelSpec::new(35.0).min_size(15.0).collapsible(true, 0.0),
///     tokito_ui::components::PanelSpec::new(65.0).min_size(25.0),
/// ];
/// let _ = tokito_ui::components::ResizableGroup::new(ui, "editor_split")
///     .handle_style(tokito_ui::components::HandleStyle::WithGrip)
///     .show(ui, &t, &specs, |ui, idx, collapsed| {
///         if !collapsed {
///             ui.label(format!("Pane {idx}"));
///         }
///     });
/// # });
/// ```
#[must_use]
#[derive(Clone, Debug)]
pub struct ResizableGroup {
    id: egui::Id,
    direction: ResizableDirection,
    handle_style: HandleStyle,
    step_percent: f32,
    jump_percent: f32,
    disabled: bool,
    size: Option<egui::Vec2>,
}

/// Result returned by [`ResizableGroup::show`] and [`ResizableGroup::show_controlled`].
#[must_use]
pub struct ResizableGroupResponse {
    /// Outer group rect response.
    pub response: Response,
    /// Current panel percentages (summing to 100.0).
    pub sizes: Vec<f32>,
    /// `true` if any split proportion changed this frame.
    pub changed: bool,
}

impl ResizableGroup {
    /// Creates a group with a stable `id_source`. It splits side by side with line handles, a 2 % arrow step and a 10 % jump, and fills the available space.
    pub fn new(ui: &Ui, id_source: impl Hash + std::fmt::Debug) -> Self {
        Self {
            id: ui.make_persistent_id(id_source),
            direction: ResizableDirection::default(),
            handle_style: HandleStyle::default(),
            step_percent: 2.0,
            jump_percent: 10.0,
            disabled: false,
            size: None,
        }
    }

    /// Choose horizontal (side-by-side) or vertical (top-to-bottom) splitting.
    pub fn direction(mut self, direction: ResizableDirection) -> Self {
        self.direction = direction;
        self
    }

    /// Choose plain hairline or centred grip handle.
    pub fn handle_style(mut self, style: HandleStyle) -> Self {
        self.handle_style = style;
        self
    }

    /// Override the arrow-key adjustment step in percent (default `2.0`).
    pub fn step_percent(mut self, step: f32) -> Self {
        self.step_percent = step.max(0.5);
        self
    }

    /// Override the Shift+Arrow / PageUp / PageDown adjustment step in percent (default `10.0`).
    pub fn jump_percent(mut self, jump: f32) -> Self {
        self.jump_percent = jump.max(1.0);
        self
    }

    /// Disable resizing across all handles in this group.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Give the group an explicit size instead of consuming `ui.available_size()`.
    pub fn size(mut self, size: egui::Vec2) -> Self {
        self.size = Some(size);
        self
    }

    /// Draws the group with proportions that egui remembers under this group's id. Panels start at their [`PanelSpec::default_size`], normalised to 100 %.
    pub fn show(
        self,
        ui: &mut Ui,
        t: &Tokens,
        specs: &[PanelSpec],
        add_panel: impl FnMut(&mut Ui, usize, bool),
    ) -> ResizableGroupResponse {
        let state_id = self.id.with("sizes");
        let mut sizes = ui.data(|d| {
            d.get_temp::<Vec<f32>>(state_id)
                .filter(|v| v.len() == specs.len())
                .unwrap_or_else(|| normalize_defaults(specs))
        });
        let resp = self.show_controlled(ui, t, specs, &mut sizes, add_panel);
        ui.data_mut(|d| d.insert_temp(state_id, sizes));
        resp
    }

    /// Draws the group with proportions the caller owns in `sizes`, one percentage per panel, which the group updates when a handle moves.
    ///
    /// When `sizes` and `specs` differ in length, nothing is drawn but the empty group area.
    pub fn show_controlled(
        self,
        ui: &mut Ui,
        t: &Tokens,
        specs: &[PanelSpec],
        sizes: &mut [f32],
        mut add_panel: impl FnMut(&mut Ui, usize, bool),
    ) -> ResizableGroupResponse {
        let alloc_size = self.size.unwrap_or_else(|| ui.available_size());
        let (outer_rect, response) = ui.allocate_exact_size(alloc_size, Sense::hover());
        if specs.is_empty() || sizes.len() != specs.len() {
            return ResizableGroupResponse {
                response,
                sizes: sizes.to_vec(),
                changed: false,
            };
        }

        let enabled = ui.is_enabled() && !self.disabled;
        let rtl = crate::theme::is_rtl(ui.ctx());
        let handle_count = specs.len().saturating_sub(1);
        let handle_thickness = t.sizes.resize_handle_hit;
        let total_axis = match self.direction {
            ResizableDirection::Horizontal => {
                (outer_rect.width() - handle_thickness * handle_count as f32).max(1.0)
            }
            ResizableDirection::Vertical => {
                (outer_rect.height() - handle_thickness * handle_count as f32).max(1.0)
            }
        };

        let mut changed = false;
        let defaults = normalize_defaults(specs);

        // Compute panel and handle rects.
        let mut panel_rects = Vec::with_capacity(specs.len());
        let mut handle_rects = Vec::with_capacity(handle_count);
        let mut cursor = match (self.direction, rtl) {
            (ResizableDirection::Horizontal, true) => outer_rect.right(),
            (ResizableDirection::Horizontal, false) => outer_rect.left(),
            (ResizableDirection::Vertical, _) => outer_rect.top(),
        };

        for (i, &pct) in sizes.iter().enumerate() {
            let px = (pct / 100.0) * total_axis;
            let prect = match (self.direction, rtl) {
                (ResizableDirection::Horizontal, true) => {
                    let left = (cursor - px).max(outer_rect.left());
                    let r = Rect::from_min_max(
                        pos2(left, outer_rect.top()),
                        pos2(cursor, outer_rect.bottom()),
                    );
                    cursor = left;
                    r
                }
                (ResizableDirection::Horizontal, false) => {
                    let right = (cursor + px).min(outer_rect.right());
                    let r = Rect::from_min_max(
                        pos2(cursor, outer_rect.top()),
                        pos2(right, outer_rect.bottom()),
                    );
                    cursor = right;
                    r
                }
                (ResizableDirection::Vertical, _) => {
                    let bottom = (cursor + px).min(outer_rect.bottom());
                    let r = Rect::from_min_max(
                        pos2(outer_rect.left(), cursor),
                        pos2(outer_rect.right(), bottom),
                    );
                    cursor = bottom;
                    r
                }
            };
            panel_rects.push(prect);

            if i < handle_count {
                let hrect = match (self.direction, rtl) {
                    (ResizableDirection::Horizontal, true) => {
                        let left = cursor - handle_thickness;
                        let r = Rect::from_min_max(
                            pos2(left, outer_rect.top()),
                            pos2(cursor, outer_rect.bottom()),
                        );
                        cursor = left;
                        r
                    }
                    (ResizableDirection::Horizontal, false) => {
                        let right = cursor + handle_thickness;
                        let r = Rect::from_min_max(
                            pos2(cursor, outer_rect.top()),
                            pos2(right, outer_rect.bottom()),
                        );
                        cursor = right;
                        r
                    }
                    (ResizableDirection::Vertical, _) => {
                        let bottom = cursor + handle_thickness;
                        let r = Rect::from_min_max(
                            pos2(outer_rect.left(), cursor),
                            pos2(outer_rect.right(), bottom),
                        );
                        cursor = bottom;
                        r
                    }
                };
                handle_rects.push(hrect);
            }
        }

        // Render panels first, then interactive handles on top.
        for (i, prect) in panel_rects.iter().enumerate() {
            let collapsed = specs[i].collapsible && sizes[i] <= specs[i].collapsed_size + 0.1;
            let pid = self.id.with(("pane", i));
            let mut child = ui.new_child(
                UiBuilder::new()
                    .id_salt(pid)
                    .max_rect(*prect)
                    .layout(crate::theme::vertical(ui.ctx()))
                    .accessibility_role(egui::Role::Pane),
            );
            child.set_clip_rect(prect.intersect(ui.clip_rect()));
            crate::a11y::set_name(ui.ctx(), child.unique_id(), &format!("Panel {}", i + 1));
            if prect.width() > 0.5 && prect.height() > 0.5 {
                add_panel(&mut child, i, collapsed);
            }
        }

        let prev_size_key_base = self.id.with("restore_pct");
        for (h_idx, hrect) in handle_rects.into_iter().enumerate() {
            let hid = self.id.with(("handle", h_idx));
            let sense = if enabled {
                Sense::click_and_drag()
            } else {
                Sense::hover()
            };
            let hresp = ui.interact(hrect, hid, sense);
            let orientation = match self.direction {
                ResizableDirection::Horizontal => egui::accesskit::Orientation::Vertical,
                ResizableDirection::Vertical => egui::accesskit::Orientation::Horizontal,
            };
            let a_spec = specs[h_idx];
            let b_spec = specs[h_idx + 1];
            let pair_total = sizes[h_idx] + sizes[h_idx + 1];
            let (min_a, max_a) = pair_accessible_bounds(pair_total, a_spec, b_spec);

            let label = format!("Resize panels {} and {}", h_idx + 1, h_idx + 2);
            crate::a11y::splitter(
                &hresp,
                &label,
                orientation,
                f64::from(min_a)..=f64::from(max_a),
                f64::from(sizes[h_idx]),
            );
            crate::a11y::node(&hresp, |n| {
                n.set_numeric_value_step(f64::from(self.step_percent));
                n.set_numeric_value_jump(f64::from(self.jump_percent));
            });
            if !enabled {
                crate::a11y::disabled(&hresp);
            }

            let drag_virtual_key = hid.with("drag_virtual_a");
            let mut delta_pct = 0.0f32;
            let mut explicit_target: Option<f32> = None;
            let mut drag_target: Option<f32> = None;

            if enabled {
                if hresp.dragged() {
                    let d = hresp.drag_delta();
                    let axis_px = match (self.direction, rtl) {
                        (ResizableDirection::Horizontal, true) => -d.x,
                        (ResizableDirection::Horizontal, false) => d.x,
                        (ResizableDirection::Vertical, _) => d.y,
                    };
                    let step = (axis_px / total_axis) * 100.0;
                    let base = if hresp.drag_started() {
                        sizes[h_idx]
                    } else {
                        ui.data(|data| data.get_temp::<f32>(drag_virtual_key))
                            .unwrap_or(sizes[h_idx])
                    };
                    let next_virtual = (base + step).clamp(min_a, max_a);
                    ui.data_mut(|data| data.insert_temp(drag_virtual_key, next_virtual));
                    drag_target = Some(next_virtual);
                } else {
                    ui.data_mut(|data| data.remove::<f32>(drag_virtual_key));
                }
                if hresp.double_clicked() {
                    explicit_target = Some(defaults[h_idx]);
                }

                // AccessKit actions (Increment / Decrement / SetValue) work even when unfocused.
                ui.input(|i| {
                    for ev in &i.events {
                        if let egui::Event::AccessKitActionRequest(req) = ev {
                            if req.target_node == hresp.id.accesskit_id() {
                                match req.action {
                                    egui::accesskit::Action::Increment => {
                                        delta_pct += self.step_percent;
                                    }
                                    egui::accesskit::Action::Decrement => {
                                        delta_pct -= self.step_percent;
                                    }
                                    egui::accesskit::Action::SetValue => {
                                        if let Some(egui::accesskit::ActionData::NumericValue(v)) =
                                            req.data
                                        {
                                            explicit_target = Some(v as f32);
                                        }
                                    }
                                    _ => {}
                                }
                            }
                        }
                    }
                });

                // Keyboard control when handle is focused (WAI-ARIA Window Splitter APG).
                if hresp.has_focus() && !crate::keyboard::composing(ui.ctx()) {
                    // The arrows resize the pane: without this egui moves focus to the
                    // next widget after the first press.
                    let horizontal = matches!(self.direction, ResizableDirection::Horizontal);
                    ui.memory_mut(|m| {
                        m.set_focus_lock_filter(
                            hresp.id,
                            egui::EventFilter {
                                horizontal_arrows: horizontal,
                                vertical_arrows: !horizontal,
                                ..Default::default()
                            },
                        );
                    });
                    let (dec_key, inc_key) = match (self.direction, rtl) {
                        (ResizableDirection::Horizontal, true) => (Key::ArrowRight, Key::ArrowLeft),
                        (ResizableDirection::Horizontal, false) => {
                            (Key::ArrowLeft, Key::ArrowRight)
                        }
                        (ResizableDirection::Vertical, _) => (Key::ArrowUp, Key::ArrowDown),
                    };
                    let mut enter_pressed = false;
                    ui.input_mut(|i| {
                        if i.consume_key(Modifiers::SHIFT, inc_key)
                            || i.consume_key(Modifiers::NONE, Key::PageUp)
                        {
                            delta_pct += self.jump_percent;
                        } else if i.consume_key(Modifiers::SHIFT, dec_key)
                            || i.consume_key(Modifiers::NONE, Key::PageDown)
                        {
                            delta_pct -= self.jump_percent;
                        } else if i.consume_key(Modifiers::NONE, inc_key) {
                            delta_pct += self.step_percent;
                        } else if i.consume_key(Modifiers::NONE, dec_key) {
                            delta_pct -= self.step_percent;
                        } else if i.consume_key(Modifiers::NONE, Key::Home) {
                            explicit_target = Some(min_a);
                        } else if i.consume_key(Modifiers::NONE, Key::End) {
                            explicit_target = Some(max_a);
                        } else if i.consume_key(Modifiers::NONE, Key::Enter) {
                            enter_pressed = true;
                        }
                    });
                    if enter_pressed {
                        if a_spec.collapsible {
                            let collapsed = sizes[h_idx] <= a_spec.collapsed_size + 0.1;
                            if collapsed {
                                let restored = ui
                                    .data(|d| d.get_temp::<f32>(prev_size_key_base.with(h_idx)))
                                    .unwrap_or(defaults[h_idx])
                                    .max(a_spec.min_size);
                                explicit_target = Some(restored);
                            } else {
                                ui.data_mut(|d| {
                                    d.insert_temp(prev_size_key_base.with(h_idx), sizes[h_idx]);
                                });
                                explicit_target = Some(a_spec.collapsed_size);
                            }
                        } else if b_spec.collapsible {
                            let collapsed = sizes[h_idx + 1] <= b_spec.collapsed_size + 0.1;
                            if collapsed {
                                let restored = ui
                                    .data(|d| d.get_temp::<f32>(prev_size_key_base.with(h_idx)))
                                    .unwrap_or(defaults[h_idx]);
                                explicit_target = Some(restored);
                            } else {
                                ui.data_mut(|d| {
                                    d.insert_temp(prev_size_key_base.with(h_idx), sizes[h_idx]);
                                });
                                explicit_target = Some(pair_total - b_spec.collapsed_size);
                            }
                        } else {
                            explicit_target = Some(defaults[h_idx]);
                        }
                    }
                }

                let resolved = if let Some(target_a) = explicit_target {
                    Some(resolve_pair_size(
                        target_a,
                        sizes[h_idx],
                        0,
                        pair_total,
                        a_spec,
                        b_spec,
                    ))
                } else if let Some(virtual_a) = drag_target {
                    Some(resolve_pair_size(
                        virtual_a,
                        sizes[h_idx],
                        0,
                        pair_total,
                        a_spec,
                        b_spec,
                    ))
                } else if delta_pct.abs() > 0.001 {
                    let dir = if delta_pct > 0.0 { 1 } else { -1 };
                    Some(resolve_pair_size(
                        sizes[h_idx] + delta_pct,
                        sizes[h_idx],
                        dir,
                        pair_total,
                        a_spec,
                        b_spec,
                    ))
                } else {
                    None
                };

                if let Some(final_a) = resolved {
                    if (final_a - sizes[h_idx]).abs() > 0.01 {
                        sizes[h_idx] = final_a;
                        sizes[h_idx + 1] = (pair_total - final_a).max(0.0);
                        changed = true;
                    }
                }
            }

            // Paint handle visual.
            let active = hresp.dragged() || hresp.has_focus();
            let hv = if enabled {
                crate::motion::hover(ui, hresp.id, hresp.hovered() || active)
            } else {
                0.0
            };
            let line_color = if !enabled {
                t.colors.border.gamma_multiply(t.opacity.disabled)
            } else if active {
                t.colors.primary
            } else {
                lerp_color(t.colors.border, t.colors.border_strong, hv)
            };
            let line_w = if active || hv > 0.5 {
                t.sizes.stroke_heavy
            } else {
                t.sizes.stroke
            };
            match self.direction {
                ResizableDirection::Horizontal => {
                    let cx = hrect.center().x;
                    ui.painter().line_segment(
                        [pos2(cx, hrect.top()), pos2(cx, hrect.bottom())],
                        Stroke::new(line_w, line_color),
                    );
                }
                ResizableDirection::Vertical => {
                    let cy = hrect.center().y;
                    ui.painter().line_segment(
                        [pos2(hrect.left(), cy), pos2(hrect.right(), cy)],
                        Stroke::new(line_w, line_color),
                    );
                }
            }

            if self.handle_style == HandleStyle::WithGrip {
                let pill_size = match self.direction {
                    ResizableDirection::Horizontal => vec2(t.spacing.s3, t.sizes.target_size),
                    ResizableDirection::Vertical => vec2(t.sizes.target_size, t.spacing.s3),
                };
                let pill_rect = Rect::from_center_size(hrect.center(), pill_size);
                ui.painter()
                    .rect_filled(pill_rect, t.radius.rounding_xs(), t.colors.card);
                ui.painter().rect_stroke(
                    pill_rect,
                    t.radius.rounding_xs(),
                    Stroke::new(t.sizes.stroke, line_color),
                    egui::StrokeKind::Inside,
                );
                let grip_glyph = match self.direction {
                    ResizableDirection::Horizontal => icons::ph::DOTS_SIX_VERTICAL,
                    ResizableDirection::Vertical => icons::ph::DOTS_SIX,
                };
                ui.painter().text(
                    pill_rect.center(),
                    Align2::CENTER_CENTER,
                    grip_glyph,
                    icons::font(t.sizes.icon_xs),
                    if enabled {
                        t.colors.muted_foreground
                    } else {
                        t.colors.disabled_foreground
                    },
                );
            }

            crate::focus::ring_inset(ui, &hresp, hrect);
            if enabled && (hresp.hovered() || hresp.dragged()) {
                ui.ctx().set_cursor_icon(match self.direction {
                    ResizableDirection::Horizontal => egui::CursorIcon::ResizeHorizontal,
                    ResizableDirection::Vertical => egui::CursorIcon::ResizeVertical,
                });
            }
        }

        ResizableGroupResponse {
            response,
            sizes: sizes.to_vec(),
            changed,
        }
    }
}

fn pane_accepts(spec: PanelSpec, size: f32) -> bool {
    (size >= spec.min_size - 0.01 && size <= spec.max_size + 0.01)
        || (spec.collapsible && (size - spec.collapsed_size).abs() <= 0.05)
}

fn pair_collapse_targets(
    pair_total: f32,
    a_spec: PanelSpec,
    b_spec: PanelSpec,
) -> (Option<f32>, Option<f32>, f32, f32) {
    let exp_min_a = a_spec
        .min_size
        .max(pair_total - b_spec.max_size)
        .clamp(0.0, pair_total);
    let exp_max_a = a_spec
        .max_size
        .min(pair_total - b_spec.min_size)
        .clamp(0.0, pair_total);
    let a_coll = a_spec
        .collapsible
        .then(|| a_spec.collapsed_size.clamp(0.0, pair_total))
        .filter(|&cand| pane_accepts(b_spec, (pair_total - cand).max(0.0)));
    let b_coll = b_spec
        .collapsible
        .then(|| (pair_total - b_spec.collapsed_size).clamp(0.0, pair_total))
        .filter(|&cand| pane_accepts(a_spec, cand));
    (a_coll, b_coll, exp_min_a, exp_max_a)
}

fn pair_accessible_bounds(pair_total: f32, a_spec: PanelSpec, b_spec: PanelSpec) -> (f32, f32) {
    let (a_coll, b_coll, exp_min_a, exp_max_a) = pair_collapse_targets(pair_total, a_spec, b_spec);
    let min_a = a_coll.unwrap_or(exp_min_a).min(exp_min_a);
    let max_a = b_coll.unwrap_or(exp_max_a).max(exp_max_a).max(min_a);
    (min_a, max_a)
}

/// Resolve a candidate share for panel A so neither panel can ever land inside
/// the illegal `(collapsed_size, min_size)` dead-zone.
fn resolve_pair_size(
    raw_a: f32,
    current_a: f32,
    step_dir: i8,
    pair_total: f32,
    a_spec: PanelSpec,
    b_spec: PanelSpec,
) -> f32 {
    let (a_coll, b_coll, exp_min_a, exp_max_a) = pair_collapse_targets(pair_total, a_spec, b_spec);
    let exp_hi = exp_max_a.max(exp_min_a);

    if step_dir > 0
        && a_spec.collapsible
        && current_a <= a_spec.collapsed_size + 0.1
        && exp_min_a <= exp_hi
    {
        return raw_a.max(exp_min_a).min(exp_hi);
    }
    if step_dir < 0
        && b_spec.collapsible
        && (pair_total - current_a) <= b_spec.collapsed_size + 0.1
        && exp_min_a <= exp_hi
    {
        return raw_a.min(exp_hi).max(exp_min_a);
    }

    if raw_a < exp_min_a {
        if let Some(ac) = a_coll {
            let snap = a_spec.collapsed_size + (a_spec.min_size - a_spec.collapsed_size) * 0.5;
            if raw_a <= snap {
                return ac;
            }
        }
        return exp_min_a.min(exp_hi);
    }
    if raw_a > exp_hi {
        if let Some(bc) = b_coll {
            let raw_b = (pair_total - raw_a).max(0.0);
            let snap = b_spec.collapsed_size + (b_spec.min_size - b_spec.collapsed_size) * 0.5;
            if raw_b <= snap {
                return bc;
            }
        }
        return exp_hi;
    }
    raw_a.clamp(exp_min_a, exp_hi)
}

fn normalize_defaults(specs: &[PanelSpec]) -> Vec<f32> {
    let sum: f32 = specs.iter().map(|s| s.default_size.max(0.0)).sum();
    if sum <= 0.0 {
        let even = 100.0 / specs.len().max(1) as f32;
        return vec![even; specs.len()];
    }
    specs
        .iter()
        .map(|s| (s.default_size.max(0.0) / sum) * 100.0)
        .collect()
}
