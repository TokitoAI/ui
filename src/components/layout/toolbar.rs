//! A row or column of actions with one Tab stop and arrow-key navigation.
//!
//! [`Toolbar`] is the full widget: a start slot and an end slot, optional
//! border, horizontal or vertical layout, and WAI-ARIA toolbar keyboard
//! behaviour across the controls registered through [`ToolbarSlot`].
//! [`toolbar`] and [`toolbar_labeled`] are the lighter functions for a single
//! row with a left and a right closure and no roving focus. Reach for a toolbar
//! when several related buttons or toggles sit together, such as the actions
//! above a table.

use crate::tokens::Tokens;
use egui::{pos2, vec2, Align, Layout, Rect, Response, Sense, Stroke, Ui, UiBuilder};
use std::hash::Hash;

const DEFAULT_TOOLBAR_LABEL: &str = "Toolbar";

/// Orientation of a [`Toolbar`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum ToolbarOrientation {
    /// Horizontal toolbar strip (default).
    #[default]
    Horizontal,
    /// Vertical toolbar column.
    Vertical,
}

/// Slot builder passed to [`Toolbar::show`] closures so focusable controls
/// participate in the toolbar's single-Tab-stop WAI-ARIA roving keyboard order.
///
/// Make one with [`Toolbar::show`], which hands it to each slot closure. Add a
/// control with [`ToolbarSlot::add`], register one drawn elsewhere with
/// [`ToolbarSlot::item`], and reach the plain [`Ui`] with [`ToolbarSlot::ui`].
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use tokito_ui::components::Toolbar;
/// let t = tokito_ui::Tokens::dark();
/// let _ = Toolbar::new(ui, "editor_tools").show(
///     ui,
///     &t,
///     |slot| {
///         // A label is chrome, not a control: draw it on the plain `Ui`.
///         slot.ui().label("Tools");
///         // A button joins the roving focus order.
///         let _ = slot.add(|ui| ui.button("Bold"));
///         // A control drawn elsewhere can be registered by its response.
///         let r = slot.ui().button("Italic");
///         let _ = slot.item(r);
///     },
///     |_slot| {},
/// );
/// # });
/// ```
pub struct ToolbarSlot<'a> {
    ui: &'a mut Ui,
    items: &'a mut Vec<(egui::Id, bool, bool)>,
    expected_active: Option<egui::Id>,
    was_in_toolbar: bool,
}

impl<'a> ToolbarSlot<'a> {
    /// Access the underlying [`Ui`] for non-focusable chrome (labels, dividers, spacers).
    pub fn ui(&mut self) -> &mut Ui {
        self.ui
    }

    /// Register a focusable toolbar control's [`Response`] with the toolbar's
    /// APG roving focus order and return it unchanged.
    pub fn item(&mut self, response: Response) -> Response {
        let id = response.id;
        let enabled = response.enabled();
        let clicked = response.clicked();
        self.items.push((id, enabled, clicked));

        // Keep the toolbar a single Tab stop: if an inactive control caught Tab
        // while leaving the toolbar, forward Tab past the toolbar; if entering
        // from outside, redirect to the remembered active stop.
        if enabled && self.expected_active.is_some_and(|active| active != id) {
            let via = self.ui.memory(|m| {
                if m.focused() == Some(id) {
                    m.focused_via()
                } else {
                    None
                }
            });
            match via {
                Some(egui::FocusDirection::Next) if self.was_in_toolbar => {
                    self.ui.memory_mut(|m| {
                        m.ignore_focus(id);
                        m.move_focus(egui::FocusDirection::Next);
                    });
                }
                Some(egui::FocusDirection::Previous) if self.was_in_toolbar => {
                    self.ui.memory_mut(|m| {
                        m.ignore_focus(id);
                        m.move_focus(egui::FocusDirection::Previous);
                    });
                }
                Some(egui::FocusDirection::Next | egui::FocusDirection::Previous) => {
                    if let Some(active) = self.expected_active {
                        self.ui.memory_mut(|m| {
                            m.ignore_focus(id);
                            m.request_focus(active);
                        });
                    }
                }
                _ => {}
            }
        }
        response
    }

    /// Render a focusable toolbar control via `add_widget` and register it with
    /// the toolbar's APG roving focus order.
    pub fn add(&mut self, add_widget: impl FnOnce(&mut Ui) -> Response) -> Response {
        let response = add_widget(self.ui);
        self.item(response)
    }
}

/// Accessible toolbar container (`Role::Toolbar`) with guaranteed logical order
/// (`start` before `end`, both reading inline-start to inline-end), shrink-start
/// sizing, RTL mirroring, and WAI-ARIA Toolbar APG single-Tab-stop roving
/// keyboard navigation (`ArrowLeft`/`ArrowRight` in horizontal mode, mirrored
/// in RTL; `ArrowUp`/`ArrowDown` in vertical mode; plus `Home`/`End`).
///
/// # Keyboard
///
/// Tab enters the toolbar on its active control and leaves it on the next Tab,
/// so the whole toolbar is one Tab stop. The arrow keys for the orientation
/// move to the previous or next enabled control and wrap at the ends. Home and
/// End jump to the first and last, and PageUp and PageDown move by the
/// `keyboard.page_size` token. Clicking a control makes it the active one. The
/// keys do nothing while a text field has focus.
///
/// # Accessibility
///
/// The toolbar is a group with `Role::Toolbar`, named by
/// [`accessible_label`](Toolbar::accessible_label) (default "Toolbar"), and it
/// reports its orientation.
///
/// # Migration
///
/// [`Toolbar::show`] passes `&mut `[`ToolbarSlot`] (rather than `&mut Ui`) to
/// `add_start` and `add_end`. Only controls registered via [`ToolbarSlot::add`]
/// or [`ToolbarSlot::item`] join the toolbar's single-Tab-stop roving focus
/// order; use [`ToolbarSlot::ui`] only for non-focusable chrome such as labels
/// or spacers. Legacy callers that do not yet need roving focus can stay on
/// [`toolbar`] or [`toolbar_labeled`].
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// let _ = tokito_ui::components::Toolbar::new(ui, "bom_toolbar")
///     .accessible_label("BOM actions")
///     .show(
///         ui,
///         &t,
///         |slot| { let _ = slot.add(|ui| ui.button("Filter")); },
///         |slot| { let _ = slot.add(|ui| ui.button("Export")); },
///     );
/// # });
/// ```
#[must_use]
#[derive(Clone, Debug)]
pub struct Toolbar<'a> {
    id: egui::Id,
    orientation: ToolbarOrientation,
    height: Option<f32>,
    bordered: bool,
    accessible_label: &'a str,
}

/// Result returned by [`Toolbar::show`].
#[must_use]
pub struct ToolbarResponse<S, E> {
    /// Outer toolbar container response.
    pub response: Response,
    /// Value returned by the start-aligned slot.
    pub start: S,
    /// Value returned by the end-aligned slot.
    pub end: E,
}

impl<'a> Toolbar<'a> {
    /// Create a toolbar scoped to `ui` with a stable `id_source`.
    pub fn new(ui: &Ui, id_source: impl Hash + std::fmt::Debug) -> Self {
        Self {
            id: ui.make_persistent_id(id_source),
            orientation: ToolbarOrientation::default(),
            height: None,
            bordered: false,
            accessible_label: DEFAULT_TOOLBAR_LABEL,
        }
    }

    /// Select horizontal or vertical orientation.
    pub fn orientation(mut self, orientation: ToolbarOrientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// Override row height in horizontal mode (defaults to `tokens.sizes.control_md`).
    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height.max(1.0));
        self
    }

    /// Frame the toolbar with a card fill and border.
    pub fn bordered(mut self, bordered: bool) -> Self {
        self.bordered = bordered;
        self
    }

    /// Set the accessible name for the `Toolbar` role (default `"Toolbar"`).
    pub fn accessible_label(mut self, label: &'a str) -> Self {
        self.accessible_label = label;
        self
    }

    /// Render the `start` slot first and the `end` slot second so logical order
    /// always matches visual reading order, with single-Tab-stop APG roving
    /// arrow/Home/End navigation across every item registered via [`ToolbarSlot`].
    ///
    /// **Note:** Only controls added through [`ToolbarSlot::add`] or registered
    /// with [`ToolbarSlot::item`] participate in roving focus; widgets drawn
    /// directly onto [`ToolbarSlot::ui`] remain outside the toolbar's single Tab
    /// stop. See the migration note on [`Toolbar`].
    pub fn show<S, E>(
        self,
        ui: &mut Ui,
        t: &Tokens,
        add_start: impl FnOnce(&mut ToolbarSlot<'_>) -> S,
        add_end: impl FnOnce(&mut ToolbarSlot<'_>) -> E,
    ) -> ToolbarResponse<S, E> {
        let items_key = self.id.with("roving_items");
        let active_key = self.id.with("roving_active");

        // Process APG roving keys before drawing so egui cannot also shift focus.
        let prev_items: Vec<(egui::Id, bool)> =
            ui.data(|d| d.get_temp(items_key).unwrap_or_default());
        let mut active_id: Option<egui::Id> = ui.data(|d| d.get_temp(active_key));
        let prev_enabled: Vec<egui::Id> = prev_items
            .iter()
            .filter_map(|&(id, en)| en.then_some(id))
            .collect();
        let (focused, was_in_toolbar) = ui.memory(|m| {
            (
                m.focused(),
                prev_enabled.iter().any(|&id| m.had_focus_last_frame(id)),
            )
        });
        let axis = match self.orientation {
            ToolbarOrientation::Horizontal => crate::keyboard::Axis::Horizontal,
            ToolbarOrientation::Vertical => crate::keyboard::Axis::Vertical,
        };
        if let Some(fid) = focused {
            if let Some(cur_pos) = prev_enabled.iter().position(|&id| id == fid) {
                active_id = Some(fid);
                if !ui.ctx().text_edit_focused() {
                    if let Some(next_pos) = crate::keyboard::Roving::new(axis).navigate(
                        ui.ctx(),
                        prev_enabled.len(),
                        cur_pos,
                    ) {
                        let target = prev_enabled[next_pos];
                        active_id = Some(target);
                        ui.memory_mut(|m| m.request_focus(target));
                    }
                }
            }
        }
        let expected_active = active_id
            .filter(|id| prev_enabled.contains(id))
            .or_else(|| prev_enabled.first().copied());

        let mut start_out = None;
        let mut end_out = None;
        let mut collected: Vec<(egui::Id, bool, bool)> = Vec::new();

        let group_resp = crate::a11y::group(
            ui,
            self.id,
            egui::Role::Toolbar,
            self.accessible_label,
            |ui| {
                let uid = ui.unique_id();
                crate::a11y::node_by_id(ui.ctx(), uid, |n| {
                    n.set_orientation(match self.orientation {
                        ToolbarOrientation::Horizontal => egui::accesskit::Orientation::Horizontal,
                        ToolbarOrientation::Vertical => egui::accesskit::Orientation::Vertical,
                    });
                });

                let frame = if self.bordered {
                    egui::Frame::new()
                        .fill(t.colors.popover)
                        .corner_radius(t.radius.rounding_sm())
                        .stroke(Stroke::new(t.sizes.stroke, t.colors.surface_edge()))
                        .inner_margin(egui::Margin::symmetric(
                            t.spacing.s2 as i8,
                            t.spacing.s1 as i8,
                        ))
                } else {
                    egui::Frame::NONE
                };

                frame.show(ui, |ui| match self.orientation {
                    ToolbarOrientation::Horizontal => {
                        let row_h_key = self.id.with("row_h");
                        let tallest_before =
                            ui.data(|d| d.get_temp::<f32>(row_h_key).unwrap_or(0.0));
                        let row_h = self
                            .height
                            .unwrap_or(t.sizes.control_md)
                            .max(t.sizes.target_size)
                            .max(tallest_before);
                        let (row, _) = ui
                            .allocate_exact_size(vec2(ui.available_width(), row_h), Sense::hover());
                        let clip = ring_clip(ui, t, row);
                        let rtl = crate::theme::is_rtl(ui.ctx());
                        let end_w_key = self.id.with("end_w");
                        let prev_end_w = ui.data(|d| d.get_temp::<f32>(end_w_key).unwrap_or(0.0));
                        let gap = if prev_end_w > 0.0 { t.spacing.s4 } else { 0.0 };
                        let start_w = (row.width() - prev_end_w - gap).max(0.0);

                        // 1. Lay out `start` FIRST so logical order visits start controls first.
                        let start_rect = if rtl {
                            Rect::from_min_max(pos2(row.right() - start_w, row.top()), row.max)
                        } else {
                            Rect::from_min_max(row.min, pos2(row.left() + start_w, row.bottom()))
                        };
                        let mut start_ui = ui.new_child(
                            UiBuilder::new()
                                .id_salt(self.id.with("start"))
                                .max_rect(start_rect)
                                .layout(crate::theme::horizontal(ui.ctx(), Align::Center)),
                        );
                        start_ui.set_clip_rect(ring_clip(ui, t, start_rect).intersect(clip));
                        start_ui.spacing_mut().item_spacing.x = t.spacing.s2;
                        {
                            let mut slot = ToolbarSlot {
                                ui: &mut start_ui,
                                items: &mut collected,
                                expected_active,
                                was_in_toolbar,
                            };
                            start_out = Some(add_start(&mut slot));
                        }

                        // 2. Lay out `end` SECOND in natural reading order aligned to the trailing edge.
                        let end_rect = if rtl {
                            let w = prev_end_w.min(row.width());
                            Rect::from_min_max(
                                row.min,
                                pos2(
                                    if w > 0.0 { row.left() + w } else { row.right() },
                                    row.bottom(),
                                ),
                            )
                        } else {
                            let left = if prev_end_w > 0.0 {
                                (row.right() - prev_end_w).max(row.left())
                            } else {
                                row.left()
                            };
                            Rect::from_min_max(pos2(left, row.top()), row.max)
                        };
                        let mut end_ui = ui.new_child(
                            UiBuilder::new()
                                .id_salt(self.id.with("end"))
                                .max_rect(end_rect)
                                .layout(crate::theme::horizontal(ui.ctx(), Align::Center)),
                        );
                        end_ui.set_clip_rect(clip);
                        end_ui.spacing_mut().item_spacing.x = t.spacing.s2;
                        {
                            let mut slot = ToolbarSlot {
                                ui: &mut end_ui,
                                items: &mut collected,
                                expected_active,
                                was_in_toolbar,
                            };
                            end_out = Some(add_end(&mut slot));
                        }

                        let measured_end_w = end_ui.min_rect().width();
                        let tallest = start_ui.min_rect().height().max(end_ui.min_rect().height());
                        if (measured_end_w - prev_end_w).abs() > 0.5
                            || (tallest - tallest_before).abs() > 0.5
                        {
                            ui.data_mut(|d| {
                                d.insert_temp(end_w_key, measured_end_w);
                                d.insert_temp(row_h_key, tallest);
                            });
                            ui.ctx().request_repaint();
                        }
                    }
                    ToolbarOrientation::Vertical => {
                        ui.with_layout(crate::theme::vertical(ui.ctx()), |ui| {
                            ui.spacing_mut().item_spacing.y = t.spacing.s2;
                            {
                                let mut slot = ToolbarSlot {
                                    ui,
                                    items: &mut collected,
                                    expected_active,
                                    was_in_toolbar,
                                };
                                start_out = Some(add_start(&mut slot));
                            }
                            ui.add_space(t.spacing.s2);
                            {
                                let mut slot = ToolbarSlot {
                                    ui,
                                    items: &mut collected,
                                    expected_active,
                                    was_in_toolbar,
                                };
                                end_out = Some(add_end(&mut slot));
                            }
                        });
                    }
                });
            },
        );

        // Maintain single Tab stop across registered controls.
        if !collected.is_empty() {
            let enabled_now: Vec<egui::Id> = collected
                .iter()
                .filter_map(|&(id, en, _)| en.then_some(id))
                .collect();
            if let Some((clicked_id, _, _)) = collected.iter().find(|&&(_, en, ck)| en && ck) {
                active_id = Some(*clicked_id);
            }
            let resolved_active = active_id
                .filter(|id| enabled_now.contains(id))
                .or_else(|| enabled_now.first().copied());
            ui.memory_mut(|m| {
                for &(id, _, _) in &collected {
                    if Some(id) != resolved_active {
                        m.ignore_focus(id);
                    }
                }
            });
            let stored: Vec<(egui::Id, bool)> =
                collected.iter().map(|&(id, en, _)| (id, en)).collect();
            ui.data_mut(|d| {
                d.insert_temp(items_key, stored);
                if let Some(aid) = resolved_active {
                    d.insert_temp(active_key, aid);
                } else {
                    d.remove::<egui::Id>(active_key);
                }
            });
        }

        ToolbarResponse {
            response: group_resp.response,
            start: start_out.expect("start slot ran"),
            end: end_out.expect("end slot ran"),
        }
    }
}

/// One full-width toolbar row, `height` tall, with a caller-provided accessible
/// name (`None` falls back to `"Toolbar"`): `add_left` lays out from the
/// inline-start edge and is visited **first** in Tab order; `add_right` lays
/// out against the opposite edge and is visited **second**.
///
/// The row is a group with `Role::Toolbar` and horizontal orientation. It has no
/// roving focus: every control keeps its own Tab stop. Use [`Toolbar`] for the
/// single-Tab-stop arrow-key behaviour.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// let _ = tokito_ui::components::toolbar_labeled(
///     ui,
///     &t,
///     Some("Part list actions"),
///     t.sizes.control_md,
///     |ui| { let _ = ui.button("Filter"); },
///     |ui| { let _ = ui.button("Add part"); },
/// );
/// # });
/// ```
pub fn toolbar_labeled(
    ui: &mut Ui,
    t: &Tokens,
    accessible_label: Option<&str>,
    height: f32,
    add_left: impl FnOnce(&mut Ui),
    add_right: impl FnOnce(&mut Ui),
) -> Response {
    let id = ui.next_auto_id();
    let label = accessible_label.unwrap_or(DEFAULT_TOOLBAR_LABEL);
    crate::a11y::group(ui, id, egui::Role::Toolbar, label, |ui| {
        let uid = ui.unique_id();
        crate::a11y::node_by_id(ui.ctx(), uid, |n| {
            n.set_orientation(egui::accesskit::Orientation::Horizontal);
        });
        let row_h_key = id.with("row_h");
        let tallest_before = ui.data(|d| d.get_temp::<f32>(row_h_key).unwrap_or(0.0));
        let row_h = height.max(t.sizes.target_size).max(tallest_before);
        let (row, response) =
            ui.allocate_exact_size(vec2(ui.available_width(), row_h), Sense::hover());
        let clip = ring_clip(ui, t, row);
        let rtl = crate::theme::is_rtl(ui.ctx());
        let right_w_key = id.with("right_w");
        let prev_right_w = ui.data(|d| d.get_temp::<f32>(right_w_key).unwrap_or(0.0));
        let gap = if prev_right_w > 0.0 {
            t.spacing.s4
        } else {
            0.0
        };

        // Lay out `add_left` FIRST so keyboard Tab order visits left controls before right controls.
        let left_rect = if rtl {
            let left_edge = (row.left() + prev_right_w + gap).min(row.right());
            Rect::from_min_max(pos2(left_edge, row.top()), row.max)
        } else {
            let right_edge = (row.right() - prev_right_w - gap).max(row.left());
            Rect::from_min_max(row.min, pos2(right_edge, row.bottom()))
        };
        let mut left = ui.new_child(
            UiBuilder::new()
                .id_salt(id.with("left"))
                .max_rect(left_rect)
                .layout(crate::theme::horizontal(ui.ctx(), Align::Center)),
        );
        left.set_clip_rect(ring_clip(ui, t, left_rect).intersect(clip));
        left.spacing_mut().item_spacing.x = t.spacing.s2;
        add_left(&mut left);

        // Lay out `add_right` SECOND against the opposite edge.
        let opposite = if rtl {
            Layout::left_to_right(Align::Center)
        } else {
            Layout::right_to_left(Align::Center)
        };
        let mut right = ui.new_child(
            UiBuilder::new()
                .id_salt(id.with("right"))
                .max_rect(row)
                .layout(opposite),
        );
        right.set_clip_rect(clip);
        right.spacing_mut().item_spacing.x = t.spacing.s2;
        add_right(&mut right);

        let measured_right_w = right.min_rect().width();
        let tallest = left.min_rect().height().max(right.min_rect().height());
        if (measured_right_w - prev_right_w).abs() > 0.5 || (tallest - tallest_before).abs() > 0.5 {
            ui.data_mut(|d| {
                d.insert_temp(right_w_key, measured_right_w);
                d.insert_temp(row_h_key, tallest);
            });
            ui.ctx().request_repaint();
        }
        // A hover-only response reports no bounds of its own, so the group node
        // takes the row's rect: a screen reader and a test can then locate it.
        crate::a11y::node_by_id(ui.ctx(), uid, |n| {
            n.set_bounds(egui::accesskit::Rect {
                x0: row.min.x.into(),
                y0: row.min.y.into(),
                x1: row.max.x.into(),
                y1: row.max.y.into(),
            });
        });
        response
    })
    .inner
}

/// One full-width toolbar row, `height` tall, every control on one vertical
/// centre line: `add_left` lays out from the inline-start edge and is visited
/// **first** in Tab order; `add_right` lays out against the opposite edge and
/// is visited **second** (fixing WCAG 2.4.3 focus order while preserving
/// shrink-left sizing via one-frame remembered trailing width).
///
/// For a custom accessible label or APG roving focus, prefer [`toolbar_labeled`]
/// or [`Toolbar`].
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// let _ = tokito_ui::components::toolbar(
///     ui,
///     &t,
///     t.sizes.control_md,
///     |ui| { let _ = ui.button("Filter"); },
///     |ui| { let _ = ui.button("Add part"); },
/// );
/// # });
/// ```
pub fn toolbar(
    ui: &mut Ui,
    t: &Tokens,
    height: f32,
    add_left: impl FnOnce(&mut Ui),
    add_right: impl FnOnce(&mut Ui),
) -> Response {
    toolbar_labeled(ui, t, None, height, add_left, add_right)
}

/// The clip for the controls in `area`: the area grown by the focus ring's reach, so a ring or a
/// trigger at the edge of the row is not cut, and held inside the clip of the enclosing ui.
fn ring_clip(ui: &Ui, t: &Tokens, area: Rect) -> Rect {
    area.expand(crate::focus::reach(t))
        .intersect(ui.clip_rect())
}
