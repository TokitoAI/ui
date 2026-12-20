//! Joined button groups. Children claim a slot so the first and last keep the outer radius.
use egui::{Context, CornerRadius, Id, Rect, Response, Stroke, StrokeKind, Ui};

#[derive(Clone)]
struct Frame {
    horizontal: bool,
    next: usize,
    total: usize,
    rtl: bool,
}

fn stack_id() -> Id {
    Id::unique("tokito_actions.button_group_stack")
}

pub(crate) fn begin(ctx: &Context, horizontal: bool, total: usize, rtl: bool) {
    let mut stack = ctx
        .data(|d| d.get_temp::<Vec<Frame>>(stack_id()))
        .unwrap_or_default();
    stack.push(Frame {
        horizontal,
        next: 0,
        total,
        rtl,
    });
    ctx.data_mut(|d| d.insert_temp(stack_id(), stack));
}

/// Radius for the next child. Outside a group every corner uses `radius`.
pub(crate) fn claim(ctx: &Context, radius: u8) -> CornerRadius {
    let mut stack = ctx
        .data(|d| d.get_temp::<Vec<Frame>>(stack_id()))
        .unwrap_or_default();
    let Some(frame) = stack.last_mut() else {
        return CornerRadius::same(radius);
    };
    let index = frame.next;
    frame.next += 1;
    let joined = joined(radius, index, frame.total, frame.horizontal, frame.rtl);
    ctx.data_mut(|d| d.insert_temp(stack_id(), stack));
    joined
}

pub(crate) fn end(ctx: &Context) -> usize {
    let mut stack = ctx
        .data(|d| d.get_temp::<Vec<Frame>>(stack_id()))
        .unwrap_or_default();
    let used = stack.pop().map(|frame| frame.next).unwrap_or(0);
    ctx.data_mut(|d| d.insert_temp(stack_id(), stack));
    used
}

fn joined(radius: u8, index: usize, total: usize, horizontal: bool, rtl: bool) -> CornerRadius {
    if total == 0 {
        return CornerRadius::same(radius);
    }
    let first = index == 0;
    let last = index + 1 == total;
    let (left, right) = if horizontal && rtl {
        (last, first)
    } else {
        (first, last)
    };
    let r = |on| if on { radius } else { 0 };
    if horizontal {
        CornerRadius {
            nw: r(left),
            sw: r(left),
            ne: r(right),
            se: r(right),
        }
    } else {
        CornerRadius {
            nw: r(first),
            ne: r(first),
            sw: r(last),
            se: r(last),
        }
    }
}

/// A row or column of [`Button`](super::Button) and [`ToggleButton`](super::ToggleButton)
/// children that share a border and keep the outer radius.
///
/// Inside the group the buttons sit edge to edge with no gap. The first and
/// last keep the rounded outer corners and the corners between them are square.
/// A [`button_group_separator`] counts as a child too.
///
/// The group learns how many children it holds from the previous frame. On
/// the very first frame every child still has four rounded corners.
///
/// The group adds no keyboard or accessibility behaviour of its own: each
/// button keeps its own tab stop and role.
///
/// ```
/// # use tokito_ui::{components::{Button, ButtonGroup}, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// ButtonGroup::new().show(ui, &t, |ui| {
///     Button::new("Day").show(ui, &t);
///     Button::new("Week").show(ui, &t);
/// });
/// # });
/// ```
#[derive(Clone, Copy, Debug)]
#[must_use]
#[non_exhaustive]
pub struct ButtonGroup {
    orientation: super::Orientation,
}

impl Default for ButtonGroup {
    fn default() -> Self {
        Self::new()
    }
}

impl ButtonGroup {
    /// A horizontal group.
    pub fn new() -> Self {
        Self {
            orientation: super::Orientation::Horizontal,
        }
    }

    /// Lay the children out in a row (the default) or a column.
    pub fn orientation(mut self, orientation: super::Orientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// Run `contents` with item spacing removed and the buttons joined, and
    /// return what it returns. A horizontal group runs right to left when
    /// the theme direction is RTL.
    pub fn show<R>(
        self,
        ui: &mut Ui,
        _t: &crate::Tokens,
        contents: impl FnOnce(&mut Ui) -> R,
    ) -> R {
        let id = ui.next_auto_id().with("button_group_count");
        let previous = ui.data(|d| d.get_temp::<usize>(id)).unwrap_or(0);
        let horizontal = self.orientation.horizontal();
        let rtl = crate::theme::is_rtl(ui.ctx());
        begin(ui.ctx(), horizontal, previous, rtl);
        let inner = ui
            .scope(|ui| {
                if horizontal {
                    ui.with_layout(
                        crate::theme::horizontal(ui.ctx(), egui::Align::Center),
                        |ui| {
                            ui.spacing_mut().item_spacing = egui::Vec2::ZERO;
                            contents(ui)
                        },
                    )
                    .inner
                } else {
                    ui.with_layout(crate::theme::vertical(ui.ctx()), |ui| {
                        ui.spacing_mut().item_spacing = egui::Vec2::ZERO;
                        contents(ui)
                    })
                    .inner
                }
            })
            .inner;
        let used = end(ui.ctx());
        ui.data_mut(|d| d.insert_temp(id, used));
        inner
    }
}

/// A hairline between joined buttons. It takes a slot so the buttons on
/// either side keep a square inner edge.
///
/// Call it inside [`ButtonGroup::show`]. It is `sizes.stroke` wide and
/// `sizes.control_md` long, across the group's direction, in the `border`
/// colour. Outside a group it draws a vertical line. It is hidden from the
/// accessibility tree.
///
/// ```
/// # use tokito_ui::{components::{button_group_separator, Button, ButtonGroup}, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// ButtonGroup::new().show(ui, &t, |ui| {
///     Button::new("Copy").show(ui, &t);
///     button_group_separator(ui, &t);
///     Button::new("Paste").show(ui, &t);
/// });
/// # });
/// ```
#[must_use]
pub fn button_group_separator(ui: &mut Ui, t: &crate::Tokens) -> egui::Response {
    let _ = claim(ui.ctx(), t.radius.sm as u8);
    let horizontal = ui
        .ctx()
        .data(|d| d.get_temp::<Vec<Frame>>(stack_id()))
        .and_then(|stack| stack.last().map(|frame| frame.horizontal))
        .unwrap_or(true);
    let span = if horizontal {
        egui::vec2(t.sizes.stroke, t.sizes.control_md)
    } else {
        egui::vec2(t.sizes.control_md, t.sizes.stroke)
    };
    let (rect, response) = ui.allocate_exact_size(span, egui::Sense::hover());
    crate::a11y::node(&response, |node| node.set_hidden());
    if horizontal {
        let x = rect.center().x;
        ui.painter().vline(
            x,
            rect.y_range(),
            egui::Stroke::new(t.sizes.stroke, t.colors.surface_edge()),
        );
    } else {
        let y = rect.center().y;
        ui.painter().hline(
            rect.x_range(),
            y,
            egui::Stroke::new(t.sizes.stroke, t.colors.surface_edge()),
        );
    }
    response
}

/// Focus ring on the widget's own layer, so a scroll view clips it.
pub(crate) fn ring_above(ui: &Ui, response: &Response, rect: Rect) {
    if !crate::focus::is_focus_visible(ui, response) {
        return;
    }
    let t = crate::theme::tokens(ui.ctx());
    let painter = ui.painter();
    painter.rect_stroke(
        rect.expand(t.sizes.ring_offset),
        t.radius.rounding_sm(),
        Stroke::new(t.sizes.ring_width, t.colors.ring),
        StrokeKind::Outside,
    );
}
