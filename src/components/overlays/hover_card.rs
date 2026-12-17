//! Hover cards: [`HoverCard`], a card of preview content that opens when the
//! pointer rests on a link or the link takes keyboard focus.
//!
//! Reach for it to preview what a link points to. For a one-line label use a
//! [`Tooltip`](super::Tooltip); for a panel opened by a click use a
//! [`Popover`](super::Popover).
use super::engine::floating::Floating;
use super::engine::{surface_frame, Arrow, Dismiss, Open, Placement, Surface};
use super::overlay_tokens;
use super::popover::{focus_in_layer, PopoverWidth};
use super::tooltip::keyboard_focus;
use crate::tokens::Tokens;
use egui::{Id, LayerId, Rect, Response, Ui, UiKind};
use std::hash::Hash;

/// A card of preview content that appears when the pointer rests on a link
/// or the link takes keyboard focus (shadcn `HoverCard`).
///
/// It opens after [`HoverCard::open_delay`] of hover or visible keyboard
/// focus, and closes [`HoverCard::close_delay`] after the pointer and focus
/// have both left the trigger and the card. The pointer may cross the gap to
/// the card, and the card's content is interactive. Escape closes it. Focus
/// never moves into the card on its own: Tab from the trigger goes on to the
/// next control, which is the card's first control when it has one.
///
/// The trigger reports the card as its description. The card is a `Tooltip`
/// node while it has no focusable content and a non-modal `Dialog` when it
/// does. Keyboard opening goes beyond Radix, which leaves the card to
/// pointer users.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use tokito_ui::components::HoverCard;
/// let t = tokito_ui::theme::tokens(ui.ctx());
/// let link = ui.link("@tokito");
/// let card = HoverCard::new("tokito_card").show(&link, &t, |ui| {
///     ui.strong("Tokito");
///     ui.label("Tools for people who build software.");
/// });
/// assert!(!card.open);
/// # });
/// ```
#[must_use]
pub struct HoverCard {
    id: Id,
    open_delay: Option<f32>,
    close_delay: Option<f32>,
    placement: Option<Placement>,
    width: PopoverWidth,
    arrow: bool,
}

/// What a [`HoverCard`] did this pass.
#[derive(Debug)]
#[must_use]
#[non_exhaustive]
pub struct HoverCardResponse<R> {
    /// What the content returned, while it was drawn.
    pub inner: Option<R>,
    /// Open at the end of this pass.
    pub open: bool,
}

impl HoverCard {
    /// A hover card keyed by `id`, which must be stable and unique.
    pub fn new(id: impl Hash + std::fmt::Debug) -> Self {
        Self {
            id: Id::unique(id),
            open_delay: None,
            close_delay: None,
            placement: None,
            width: PopoverWidth::Default,
            arrow: false,
        }
    }

    /// Seconds of hover or focus before it opens.
    pub fn open_delay(mut self, secs: f32) -> Self {
        self.open_delay = Some(secs);
        self
    }

    /// Seconds after the pointer and focus leave before it closes.
    pub fn close_delay(mut self, secs: f32) -> Self {
        self.close_delay = Some(secs);
        self
    }

    /// Where it goes. The default is below the trigger, centred.
    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = Some(placement);
        self
    }

    /// The width. The default is the theme's hover-card width.
    pub fn width(mut self, width: PopoverWidth) -> Self {
        self.width = width;
        self
    }

    /// Point an arrow at the trigger.
    pub fn arrow(mut self, show: bool) -> Self {
        self.arrow = show;
        self
    }

    /// Show it for `trigger`. Call every pass, right after the trigger is
    /// added.
    pub fn show<R>(
        self,
        trigger: &Response,
        t: &Tokens,
        add: impl FnOnce(&mut Ui) -> R,
    ) -> HoverCardResponse<R> {
        let ctx = &trigger.ctx;
        let o = overlay_tokens(ctx);
        let now = ctx.input(|i| i.time);
        let mut state = ctx
            .data(|d| d.get_temp::<State>(self.id))
            .unwrap_or_default();
        let open_delay = f64::from(self.open_delay.unwrap_or(o.hover_card_open_delay));
        let close_delay = f64::from(self.close_delay.unwrap_or(o.hover_card_close_delay));

        let on_trigger = trigger.contains_pointer();
        let keyboard = keyboard_focus(ctx, trigger);
        let on_card = state.rect.is_some_and(|rect| {
            ctx.input(|i| {
                let pointer = i.pointer.hover_pos();
                pointer.is_some_and(|p| rect.contains(p))
                    || (i.pointer.is_moving_towards_rect(&rect)
                        && pointer.is_some_and(|p| rect.union(trigger.rect).contains(p)))
            })
        });
        let in_card = state.layer.is_some_and(|layer| focus_in_layer(ctx, layer));
        let near = on_trigger || on_card;
        if !near && !keyboard && !in_card {
            state.dismissed = false;
        }
        let active = (near || keyboard || in_card) && !state.dismissed;

        let mut want = state.open;
        if active {
            state.left = None;
            if !state.open {
                let since = *state.since.get_or_insert(now);
                want = now - since >= open_delay;
                if !want {
                    ctx.request_repaint_after_secs((open_delay - (now - since)).max(0.0) as f32);
                }
            }
        } else {
            state.since = None;
            if state.open {
                let left = *state.left.get_or_insert(now);
                want = now - left < close_delay;
                if want {
                    ctx.request_repaint_after_secs((close_delay - (now - left)).max(0.0) as f32);
                }
            }
        }

        let mut placement = self.placement.unwrap_or_else(|| Placement::below(t));
        if self.arrow {
            placement = placement.arrow(Some(Arrow::new(t, &o)));
        }
        let frame = surface_frame(t, Surface::Popover);
        let (width, anchor_width) = self.width.resolve(o.hover_card_width, &frame);
        let placement = placement.match_anchor_width(anchor_width);
        let role = if state.interactive {
            egui::Role::Dialog
        } else {
            egui::Role::Tooltip
        };
        let mut flag = want;
        let out = Floating::from_trigger(self.id, trigger, placement, frame)
            .toggle(false)
            .kind(UiKind::Popup)
            .role(role)
            .dismiss(Dismiss::default())
            .return_focus(false)
            .owns_keys(false)
            .width(width)
            .show(ctx, t, &mut Open::Controlled(&mut flag), |ui, _| add(ui));
        if let Some(reason) = out.closed {
            state.dismissed = true;
            if reason == super::DismissReason::Escape && trigger.enabled() {
                // egui drops focus on Escape before any widget sees it.
                ctx.memory_mut(|m| m.request_focus(trigger.id));
            }
        }
        match &out.response {
            Some(response) => {
                state.rect = Some(response.rect);
                state.layer = Some(response.layer_id);
                state.interactive = has_focusable(ctx, response.layer_id);
            }
            None => {
                state.rect = None;
                state.layer = None;
            }
        }
        if out.open {
            crate::a11y::set_described_by(ctx, trigger.id, self.id);
        } else {
            state.left = None;
        }
        state.open = out.open;
        ctx.data_mut(|d| d.insert_temp(self.id, state));
        HoverCardResponse {
            inner: out.inner,
            open: out.open,
        }
    }
}

#[derive(Clone, Copy, Default)]
struct State {
    open: bool,
    dismissed: bool,
    interactive: bool,
    since: Option<f64>,
    left: Option<f64>,
    rect: Option<Rect>,
    layer: Option<LayerId>,
}

/// Whether `layer` drew a widget that can take keyboard focus this pass.
fn has_focusable(ctx: &egui::Context, layer: LayerId) -> bool {
    ctx.viewport(|v| {
        v.this_pass
            .widgets
            .get_layer(layer)
            .any(|w| w.sense.is_focusable())
    })
}
