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
/// ```
/// # fn demo(ui: &mut egui::Ui, t: &tokito_ui::Tokens) {
/// use tokito_ui::components::{Button, ButtonGroup};
/// let _ = ButtonGroup::new().show(ui, t, |ui| {
///     let _ = Button::new("Day").show(ui, t);
///     let _ = Button::new("Week").show(ui, t);
/// });
/// # }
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
    pub fn new() -> Self {
        Self {
            orientation: super::Orientation::Horizontal,
        }
    }

    pub fn orientation(mut self, orientation: super::Orientation) -> Self {
        self.orientation = orientation;
        self
    }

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
                    ui.vertical(|ui| {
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
            egui::Stroke::new(t.sizes.stroke, t.colors.border),
        );
    } else {
        let y = rect.center().y;
        ui.painter().hline(
            rect.x_range(),
            y,
            egui::Stroke::new(t.sizes.stroke, t.colors.border),
        );
    }
    response
}

/// Focus ring on the foreground layer so a joined neighbour cannot cover it.
pub(crate) fn ring_above(ui: &Ui, response: &Response, rect: Rect) {
    if !crate::focus::is_focus_visible(ui, response) {
        return;
    }
    let t = crate::theme::tokens(ui.ctx());
    let mut layer = response.layer_id;
    layer.order = egui::Order::Foreground;
    let painter = ui.ctx().layer_painter(layer);
    painter.rect_stroke(
        rect.expand(t.sizes.ring_offset),
        t.radius.rounding_sm(),
        Stroke::new(t.sizes.ring_width, t.colors.ring),
        StrokeKind::Outside,
    );
}
