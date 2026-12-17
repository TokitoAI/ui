//! Keyboard focus and minimum interactive dimensions.
use crate::Tokens;
use egui::{Rect, Response, Stroke, StrokeKind, Ui, Vec2};

/// Clamp both axes. An application can increase the minimum for touch use.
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

/// Paint the shared focus indicator around a control's interactive bounds.
pub fn ring(ui: &Ui, response: &Response) {
    ring_at(ui, response, response.rect);
}

/// For composite fields with a smaller, inset editor.
pub fn ring_at(ui: &Ui, response: &Response, rect: Rect) {
    if is_focus_visible(ui, response) {
        paint_ring(
            ui,
            rect,
            crate::theme::tokens(ui.ctx()).radius.rounding_sm(),
        );
    }
}

/// A mouse press hides the ring until the next keyboard or assistive
/// navigation event. An explicit focus request defaults to visible.
pub fn is_focus_visible(ui: &Ui, response: &Response) -> bool {
    if !response.enabled() || !response.has_focus() {
        return false;
    }
    let key = egui::Id::unique("tokito_ui.keyboard_focus");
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

/// Paint a visible ring at an arbitrary corner radius.
pub fn paint_ring(ui: &Ui, rect: Rect, radius: egui::CornerRadius) {
    let t = crate::theme::tokens(ui.ctx());
    ui.painter().rect_stroke(
        rect.expand(t.sizes.ring_offset),
        radius,
        Stroke::new(t.sizes.ring_width, t.colors.ring),
        StrokeKind::Outside,
    );
}

/// A return point captured before opening a sheet, dialog or popup.
#[derive(Clone, Copy, Debug, Default)]
#[must_use]
pub struct FocusReturn(Option<egui::Id>);

impl FocusReturn {
    pub fn capture(ctx: &egui::Context) -> Self {
        Self(ctx.memory(|m| m.focused()))
    }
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

/// Keep one of these per open layer. Only the topmost layer should call
/// [`Self::contain`]. Pass its enabled controls in logical tab order.
#[derive(Debug)]
#[must_use]
pub struct FocusTrap {
    trigger: FocusReturn,
    initial: egui::Id,
    opened: bool,
}

impl FocusTrap {
    pub fn open(ctx: &egui::Context, initial: egui::Id) -> Self {
        Self {
            trigger: FocusReturn::capture(ctx),
            initial,
            opened: false,
        }
    }

    /// Call before drawing the controls so egui cannot also advance Tab.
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

    pub fn close(self, ctx: &egui::Context) {
        self.trigger.restore(ctx);
    }
}
