//! Keyboard focus and minimum interactive dimensions.
//!
//! Reach for this module when you build a control or a layer of your own.
//! [`target`] raises a size to the minimum hit target. [`ring`] paints the
//! shared focus ring, and it paints only when the focus came from the keyboard
//! or assistive technology (see [`is_focus_visible`]). [`FocusTrap`] keeps Tab
//! inside an open dialog or sheet, and [`FocusReturn`] sends focus back to the
//! control that opened it.
//!
//! # Which ring to use
//!
//! Focus shows through the ring alone: a focused control keeps its rest or
//! hover border. Ring the visible frame of a control, never the bare editor
//! inside it.
//!
//! - [`ring`] and [`ring_at`] draw the ring outside the control, [`reach`]
//!   points from its edge. Use them for a control with its own border that is
//!   not at a clipped edge.
//! - [`ring_inset`] draws the ring inside a rectangle, so its outer edge is
//!   that rectangle. Use it for a row, cell, segment or trigger inside a
//!   bordered or clipped container, where a ring outside would run into the
//!   border or be cut off.
//! - [`ring_circle`] rings a round control, such as a slider thumb.
//!
//! ```
//! # use tokito_ui::{focus, Tokens};
//! # egui::__run_test_ui(|ui| {
//! let t = Tokens::dark();
//! // Never smaller than the minimum target (24 pt by default).
//! let size = focus::target(&t, egui::vec2(16.0, 16.0));
//! let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
//! // Paints the ring only while the control has keyboard focus.
//! focus::ring(ui, &response);
//! # let _ = rect;
//!
//! // Remember where focus was, open a layer, then put it back.
//! let back = focus::FocusReturn::capture(ui.ctx());
//! back.restore(ui.ctx());
//! # });
//! ```
use crate::Tokens;
use egui::{Rect, Response, Stroke, StrokeKind, Ui, Vec2};

/// Returns `size` with each axis raised to at least the minimum target size.
///
/// The minimum is `t.sizes.target_size`, but never below [`Tokens::MIN_TARGET`]
/// (24 pt). An application can raise `target_size` for touch use.
///
/// ```
/// # use tokito_ui::{focus, Tokens};
/// let t = Tokens::dark();
/// assert_eq!(focus::target(&t, egui::vec2(16.0, 40.0)), egui::vec2(24.0, 40.0));
/// ```
#[must_use]
pub fn target(t: &Tokens, size: Vec2) -> Vec2 {
    size.max(Vec2::splat(t.sizes.target_size.max(Tokens::MIN_TARGET)))
}

/// Whether a control on a notice layer drawn above a modal (a toast or a
/// floating status card) joins the Tab order. While a modal is up it does so
/// only once focus is already on the notice's layer, through the toaster's
/// hotkey, so Tab stays inside the dialog. The notice then keeps Tab inside
/// itself.
pub(crate) fn notice_tab_stop(ui: &Ui) -> bool {
    let ctx = ui.ctx();
    if ctx.memory(|m| m.top_modal_layer()).is_none() {
        return true;
    }
    ctx.memory(|m| m.focused())
        .and_then(|id| ctx.read_response(id))
        .is_some_and(|r| r.layer_id == ui.layer_id())
}

/// Paints the shared focus ring around `response.rect`, but only when
/// [`is_focus_visible`] says so.
///
/// The ring is `sizes.ring_width` wide in `colors.ring`, drawn
/// `sizes.ring_offset` outside the rectangle with the small corner radius.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let response = ui.allocate_response(egui::vec2(80.0, 32.0), egui::Sense::click());
/// tokito_ui::focus::ring(ui, &response);
/// # });
/// ```
pub fn ring(ui: &Ui, response: &Response) {
    ring_at(ui, response, response.rect);
}

/// Like [`ring`], but around `rect` instead of `response.rect`. Use it for a
/// composite field whose focusable editor is smaller than the field.
pub fn ring_at(ui: &Ui, response: &Response, rect: Rect) {
    if is_focus_visible(ui, response) {
        paint_ring(
            ui,
            rect,
            crate::theme::tokens(ui.ctx()).radius.rounding_sm(),
        );
    }
}

/// Returns whether the focus ring should show for `response`.
///
/// False when the response is disabled or does not have focus. Otherwise the
/// newest input event this frame decides: a pointer press hides the ring, and a
/// key press or an AccessKit action request shows it. The choice is
/// remembered, so a click keeps the ring hidden until the next key press or
/// assistive action. With no such event yet, it is true, so a focus request
/// from code shows the ring.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let response = ui.allocate_response(egui::vec2(80.0, 32.0), egui::Sense::click());
/// // No focus yet, so no ring.
/// assert!(!tokito_ui::focus::is_focus_visible(ui, &response));
/// # });
/// ```
pub fn is_focus_visible(ui: &Ui, response: &Response) -> bool {
    if !response.enabled() || !response.has_focus() {
        return false;
    }
    let key = modality_key();
    let modality = ui.input(|i| {
        i.raw.events.iter().rev().find_map(|e| match e {
            egui::Event::PointerButton { pressed: true, .. } => Some(false),
            egui::Event::Key { pressed: true, .. } | egui::Event::AccessKitActionRequest(_) => {
                Some(true)
            }
            _ => None,
        })
    });
    ui.data_mut(|d| {
        if let Some(keyboard) = modality {
            d.insert_temp(key, keyboard);
        }
        d.get_temp::<bool>(key).unwrap_or(true)
    })
}

fn modality_key() -> egui::Id {
    egui::Id::unique("tokito_ui.keyboard_focus")
}

/// Records that focus came from the pointer, so a control a click focuses
/// shows no ring until the next key press or assistive action.
pub(crate) fn note_pointer_focus(ctx: &egui::Context) {
    ctx.data_mut(|d| d.insert_temp(modality_key(), false));
}

/// How far the focus ring reaches past a control's edge: `sizes.ring_offset`
/// plus `sizes.ring_width`. A container that clips its children, or a layout
/// that packs controls, keeps this much room around a ringed control.
///
/// ```
/// # use tokito_ui::{focus, Tokens};
/// let t = Tokens::dark();
/// assert_eq!(focus::reach(&t), t.sizes.ring_offset + t.sizes.ring_width);
/// ```
#[must_use]
pub fn reach(t: &Tokens) -> f32 {
    t.sizes.ring_offset + t.sizes.ring_width
}

/// Like [`ring_at`], but the ring goes inside `rect`: its outer edge is
/// `rect`. Pass the rectangle of a row, cell, segment or trigger inside a
/// bordered container, shrunk by the container's stroke, and the ring stays
/// off the border and inside any clip. It paints only when
/// [`is_focus_visible`] says so.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let response = ui.allocate_response(egui::vec2(80.0, 32.0), egui::Sense::click());
/// tokito_ui::focus::ring_inset(ui, &response, response.rect);
/// # });
/// ```
pub fn ring_inset(ui: &Ui, response: &Response, rect: Rect) {
    if is_focus_visible(ui, response) {
        paint_ring_inset(
            ui,
            rect,
            crate::theme::tokens(ui.ctx()).radius.rounding_sm(),
        );
    }
}

/// Paints the focus ring inside `rect` with `radius`, whether or not the
/// control has focus. The ring's outer edge is `rect`. Prefer [`ring_inset`].
///
/// ```
/// let ctx = egui::Context::default();
/// let rect = egui::Rect::from_min_size(egui::pos2(10.0, 10.0), egui::vec2(60.0, 24.0));
/// let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
///     tokito_ui::focus::paint_ring_inset(ui, rect, egui::CornerRadius::same(4));
/// });
/// output.textures_delta.clear();
/// let ring = output
///     .shapes
///     .iter()
///     .find_map(|clipped| match &clipped.shape {
///         egui::Shape::Rect(shape) => Some(shape.clone()),
///         _ => None,
///     })
///     .unwrap();
/// // The stroke sits inside the rectangle: its outer edge is the rectangle.
/// assert_eq!(ring.stroke_kind, egui::StrokeKind::Inside);
/// assert!(rect.contains_rect(ring.rect));
/// ```
pub fn paint_ring_inset(ui: &Ui, rect: Rect, radius: egui::CornerRadius) {
    let t = crate::theme::tokens(ui.ctx());
    ui.painter().rect_stroke(
        rect,
        radius,
        Stroke::new(t.sizes.ring_width, t.colors.ring),
        StrokeKind::Inside,
    );
}

/// Like [`ring`], for a round control: a circle around `center` that clears a
/// circle of `radius` by `sizes.ring_offset`. It paints only when
/// [`is_focus_visible`] says so.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let response = ui.allocate_response(egui::vec2(16.0, 16.0), egui::Sense::click());
/// tokito_ui::focus::ring_circle(ui, &response, response.rect.center(), 8.0);
/// # });
/// ```
pub fn ring_circle(ui: &Ui, response: &Response, center: egui::Pos2, radius: f32) {
    if is_focus_visible(ui, response) {
        paint_ring_circle(ui, center, radius);
    }
}

/// Paints the focus ring around a circle of `radius` at `center`, whether or
/// not the control has focus. Prefer [`ring_circle`].
///
/// ```
/// let ctx = egui::Context::default();
/// let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
///     tokito_ui::focus::paint_ring_circle(ui, egui::pos2(20.0, 20.0), 8.0);
/// });
/// output.textures_delta.clear();
/// assert!(output
///     .shapes
///     .iter()
///     .any(|clipped| matches!(clipped.shape, egui::Shape::Circle(_))));
/// ```
pub fn paint_ring_circle(ui: &Ui, center: egui::Pos2, radius: f32) {
    let t = crate::theme::tokens(ui.ctx());
    ui.painter().circle_stroke(
        center,
        radius + t.sizes.ring_offset + t.sizes.ring_width * 0.5,
        Stroke::new(t.sizes.ring_width, t.colors.ring),
    );
}

/// Paints the focus ring around `rect` with `radius`, whether or not the
/// control has focus. Prefer [`ring`] unless you already decided the ring shows
/// or need a corner radius other than the small one.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let rect = egui::Rect::from_min_size(egui::pos2(10.0, 10.0), egui::vec2(60.0, 24.0));
/// tokito_ui::focus::paint_ring(ui, rect, egui::CornerRadius::same(12));
/// # });
/// ```
pub fn paint_ring(ui: &Ui, rect: Rect, radius: egui::CornerRadius) {
    let t = crate::theme::tokens(ui.ctx());
    ui.painter().rect_stroke(
        rect.expand(t.sizes.ring_offset),
        radius,
        Stroke::new(t.sizes.ring_width, t.colors.ring),
        StrokeKind::Outside,
    );
}

/// A saved focus position to return to when a sheet, dialog or popup closes.
///
/// Capture it before the layer opens and restore it when the layer closes.
/// [`FocusTrap`] does this for you.
///
/// ```
/// # use tokito_ui::focus::FocusReturn;
/// # egui::__run_test_ctx(|ctx| {
/// let back = FocusReturn::capture(ctx);
/// // ... the layer opens, the user works, the layer closes ...
/// back.restore(ctx);
/// # });
/// ```
#[derive(Clone, Copy, Debug, Default)]
#[must_use]
pub struct FocusReturn(Option<egui::Id>);

impl FocusReturn {
    /// Records which widget has keyboard focus now, or that none has.
    pub fn capture(ctx: &egui::Context) -> Self {
        Self(ctx.memory(|m| m.focused()))
    }
    /// Moves focus back to the recorded widget. If none was recorded, it gives
    /// up whatever widget has focus now.
    pub fn restore(self, ctx: &egui::Context) {
        ctx.memory_mut(|m| {
            if let Some(id) = self.0 {
                m.request_focus(id);
            } else if let Some(id) = m.focused() {
                m.surrender_focus(id);
            }
        });
    }
}

/// A Tab trap for one open layer, such as a dialog or a sheet.
///
/// Keep one per open layer, and let only the topmost layer call
/// [`contain`](Self::contain), each frame, before it draws its controls. It
/// moves focus to the first control (or the one named at [`open`](Self::open)),
/// then keeps Tab and Shift+Tab cycling through the controls you list, wrapping
/// at both ends. [`close`](Self::close) returns focus to where it was when the
/// layer opened.
///
/// ```
/// use tokito_ui::focus::FocusTrap;
/// # egui::__run_test_ctx(|ctx| {
/// let (name, ok, cancel) = (
///     egui::Id::unique("name"),
///     egui::Id::unique("ok"),
///     egui::Id::unique("cancel"),
/// );
/// // On open: remember the current focus and pick the first control.
/// let mut trap = FocusTrap::open(ctx, name);
/// // Every frame while open, before drawing: controls in tab order.
/// trap.contain(ctx, &[name, ok, cancel]);
/// // On close: focus goes back to the control that opened the layer.
/// trap.close(ctx);
/// # });
/// ```
#[derive(Debug)]
#[must_use]
pub struct FocusTrap {
    trigger: FocusReturn,
    initial: egui::Id,
    opened: bool,
}

impl FocusTrap {
    /// Starts a trap and records the control that has focus now, so
    /// [`close`](Self::close) can return to it. `initial` is the control that
    /// takes focus first.
    pub fn open(ctx: &egui::Context, initial: egui::Id) -> Self {
        Self {
            trigger: FocusReturn::capture(ctx),
            initial,
            opened: false,
        }
    }

    /// Keeps keyboard focus on the controls in `order`, which must be the
    /// layer's enabled controls in tab order. Does nothing if `order` is empty.
    ///
    /// Call it before drawing the controls, so egui cannot also advance Tab.
    /// It consumes Tab and Shift+Tab. On the first call, and whenever focus is
    /// outside `order`, it moves focus to the `initial` control if it is in
    /// `order` and to the first control otherwise. After that, Tab moves to the
    /// next control and Shift+Tab to the previous one, wrapping at both ends.
    pub fn contain(&mut self, ctx: &egui::Context, order: &[egui::Id]) {
        if order.is_empty() {
            return;
        }
        let backwards = ctx.input_mut(|i| {
            if i.consume_key(egui::Modifiers::SHIFT, egui::Key::Tab) {
                Some(true)
            } else if i.consume_key(egui::Modifiers::NONE, egui::Key::Tab) {
                Some(false)
            } else {
                None
            }
        });
        ctx.memory_mut(|m| {
            let current = order.iter().position(|id| Some(*id) == m.focused());
            if backwards.is_some() {
                m.move_focus(egui::FocusDirection::None);
            }
            let next = match (self.opened, current, backwards) {
                (true, Some(_), None) => return,
                (true, Some(i), Some(true)) => order[(i + order.len() - 1) % order.len()],
                (true, Some(i), Some(false)) => order[(i + 1) % order.len()],
                _ if order.contains(&self.initial) => self.initial,
                _ => order[0],
            };
            m.request_focus(next);
            self.opened = true;
        });
    }

    /// Ends the trap and gives focus back to the control that had it at
    /// [`open`](Self::open).
    pub fn close(self, ctx: &egui::Context) {
        self.trigger.restore(ctx);
    }
}
