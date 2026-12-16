use crate::tokens::Tokens;
use egui::{pos2, vec2, Align, Layout, Rect, Response, Sense, Stroke, Ui, UiBuilder};
use std::hash::Hash;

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

/// Accessible toolbar container (`Role::Toolbar`) with guaranteed logical Tab
/// order (`start` before `end`, both reading inline-start to inline-end),
/// shrink-start sizing, RTL mirroring, and optional WAI-ARIA Toolbar roving
/// arrow navigation.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// let _ = tokito_ui::components::Toolbar::new(ui, "bom_toolbar")
///     .accessible_label("BOM actions")
///     .show(
///         ui,
///         &t,
///         |ui| { let _ = ui.button("Filter"); },
///         |ui| { let _ = ui.button("Export"); },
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
            accessible_label: "Toolbar",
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

    /// Render the `start` slot first and the `end` slot second so Tab order
    /// always matches visual reading order (`start` shrinks to fit remaining width).
    pub fn show<S, E>(
        self,
        ui: &mut Ui,
        t: &Tokens,
        add_start: impl FnOnce(&mut Ui) -> S,
        add_end: impl FnOnce(&mut Ui) -> E,
    ) -> ToolbarResponse<S, E> {
        let mut start_out = None;
        let mut end_out = None;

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
                        .stroke(Stroke::new(t.sizes.stroke, t.colors.border))
                        .inner_margin(egui::Margin::symmetric(
                            t.spacing.s2 as i8,
                            t.spacing.s1 as i8,
                        ))
                } else {
                    egui::Frame::NONE
                };

                frame.show(ui, |ui| match self.orientation {
                    ToolbarOrientation::Horizontal => {
                        let row_h = self
                            .height
                            .unwrap_or(t.sizes.control_md)
                            .max(t.sizes.target_size);
                        let (row, _) = ui
                            .allocate_exact_size(vec2(ui.available_width(), row_h), Sense::hover());
                        let clip = row.intersect(ui.clip_rect());
                        let rtl = crate::theme::is_rtl(ui.ctx());
                        let end_w_key = self.id.with("end_w");
                        let prev_end_w = ui.data(|d| d.get_temp::<f32>(end_w_key).unwrap_or(0.0));
                        let gap = if prev_end_w > 0.0 { t.spacing.s4 } else { 0.0 };
                        let start_w = (row.width() - prev_end_w - gap).max(0.0);

                        // 1. Lay out `start` FIRST so Tab order visits start controls first.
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
                        start_ui.set_clip_rect(start_rect.intersect(clip));
                        start_ui.spacing_mut().item_spacing.x = t.spacing.s2;
                        start_out = Some(add_start(&mut start_ui));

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
                        end_out = Some(add_end(&mut end_ui));

                        let measured_end_w = end_ui.min_rect().width();
                        if (measured_end_w - prev_end_w).abs() > 0.5 {
                            ui.data_mut(|d| d.insert_temp(end_w_key, measured_end_w));
                            ui.ctx().request_repaint();
                        }
                    }
                    ToolbarOrientation::Vertical => {
                        ui.with_layout(Layout::top_down(Align::Center), |ui| {
                            ui.spacing_mut().item_spacing.y = t.spacing.s2;
                            start_out = Some(add_start(ui));
                            ui.add_space(t.spacing.s2);
                            end_out = Some(add_end(ui));
                        });
                    }
                });
            },
        );

        ToolbarResponse {
            response: group_resp.response,
            start: start_out.expect("start slot ran"),
            end: end_out.expect("end slot ran"),
        }
    }
}

/// One full-width toolbar row, `height` tall, every control on one vertical
/// centre line: `add_left` lays out from the inline-start edge and is visited
/// **first** in Tab order; `add_right` lays out against the opposite edge and
/// is visited **second** (fixing WCAG 2.4.3 focus order while preserving
/// shrink-left sizing via one-frame remembered trailing width).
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
    let id = ui.next_auto_id();
    crate::a11y::group(ui, id, egui::Role::Toolbar, "Toolbar", |ui| {
        let uid = ui.unique_id();
        crate::a11y::node_by_id(ui.ctx(), uid, |n| {
            n.set_orientation(egui::accesskit::Orientation::Horizontal);
        });
        let row_h = height.max(t.sizes.target_size);
        let (row, response) =
            ui.allocate_exact_size(vec2(ui.available_width(), row_h), Sense::hover());
        let clip = row.intersect(ui.clip_rect());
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
        left.set_clip_rect(left_rect.intersect(clip));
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
        if (measured_right_w - prev_right_w).abs() > 0.5 {
            ui.data_mut(|d| d.insert_temp(right_w_key, measured_right_w));
            ui.ctx().request_repaint();
        }
        response
    })
    .inner
}
