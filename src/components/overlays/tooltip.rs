//! Tooltips: [`Tooltip`] for a short label on hover or focus, and the
//! [`TooltipProvider`] that sets the delays for every tooltip on a context.
//!
//! Reach for [`Tooltip`] to name an icon-only control or to show a shortcut.
//! For content the user reads or interacts with, use a
//! [`HoverCard`](super::HoverCard) or a [`Popover`](super::Popover).
use super::engine::floating::Floating;
use super::engine::{surface_frame, Align, Arrow, Dismiss, Open, Placement, Side, Surface};
use super::{overlay_tokens, OverlayTokens};
use crate::theme::weighted_galley;
use crate::tokens::Tokens;
use egui::{Context, Id, Key, Modifiers, Rect, Response, Sense, Ui, UiKind, WidgetText};

/// Delays shared by every [`Tooltip`] on a context (Radix `TooltipProvider`).
///
/// ```
/// # let ctx = egui::Context::default();
/// use tokito_ui::components::overlays::{set_tooltip_provider, tooltip_provider};
/// let mut provider = tooltip_provider(&ctx);
/// provider.delay = 0.3;
/// set_tooltip_provider(&ctx, provider);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct TooltipProvider {
    /// Hover time before a tooltip opens, in seconds.
    pub delay: f32,
    /// After a tooltip closes, the next opens at once within this window.
    pub skip_delay: f32,
    /// Close a tooltip as soon as the pointer leaves its trigger, even when
    /// the pointer is on its way to the tooltip.
    pub disable_hoverable_content: bool,
}

impl TooltipProvider {
    /// The delays from `o`, with a hoverable tooltip.
    #[must_use]
    pub fn new(o: &OverlayTokens) -> Self {
        Self {
            delay: o.tooltip_delay,
            skip_delay: o.tooltip_skip_delay,
            disable_hoverable_content: false,
        }
    }
}

fn provider_key() -> Id {
    Id::unique("tokito_ui.tooltip_provider")
}

/// The tooltip delays in force on `ctx`: the set from
/// [`set_tooltip_provider`], or the theme's.
///
/// ```
/// # use tokito_ui::components::overlays::tooltip_provider;
/// # egui::__run_test_ctx(|ctx| {
/// let provider = tooltip_provider(ctx);
/// assert!(provider.delay > 0.0);
/// # });
/// ```
#[must_use]
pub fn tooltip_provider(ctx: &Context) -> TooltipProvider {
    ctx.data(|d| d.get_temp(provider_key()))
        .unwrap_or_else(|| TooltipProvider::new(&overlay_tokens(ctx)))
}

/// Set the tooltip delays for every tooltip drawn on `ctx`.
///
/// ```
/// # use tokito_ui::components::overlays::{set_tooltip_provider, tooltip_provider};
/// # egui::__run_test_ctx(|ctx| {
/// let mut provider = tooltip_provider(ctx);
/// provider.skip_delay = 0.0;
/// set_tooltip_provider(ctx, provider);
/// # });
/// ```
pub fn set_tooltip_provider(ctx: &Context, provider: TooltipProvider) {
    ctx.data_mut(|d| d.insert_temp(provider_key(), provider));
}

/// A short label that names or describes a control (shadcn `Tooltip`).
///
/// It opens when the pointer rests on the trigger for the provider's delay,
/// at once inside the skip window after another tooltip closed, and at once
/// when the trigger takes keyboard focus. It also opens on a disabled
/// trigger. It closes when the pointer or focus leaves, on Escape, and on a
/// press on the trigger; moving the pointer onto the tooltip keeps it open
/// unless [`TooltipProvider::disable_hoverable_content`] is set. Focus never
/// moves into it and it takes no keys.
///
/// The tooltip is a `Tooltip` node and the trigger reports it as its
/// description while it is open.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use tokito_ui::components::{Tooltip, TooltipExt};
/// let t = tokito_ui::theme::tokens(ui.ctx());
/// let save = ui.button("Save");
/// Tooltip::new("Save the document").shortcut("Ctrl S").show(&save, &t);
/// let undo = ui.button("Undo");
/// undo.tooltip(&t, "Undo the last change");
/// # });
/// ```
#[must_use]
pub struct Tooltip<'a> {
    text: WidgetText,
    side: Side,
    align: Align,
    arrow: bool,
    delay: Option<f32>,
    shortcut: Option<&'a str>,
}

impl<'a> Tooltip<'a> {
    /// A tooltip that shows `text`, above its trigger and centred, with an
    /// arrow and the provider's delay.
    pub fn new(text: impl Into<WidgetText>) -> Self {
        Self {
            text: text.into(),
            side: Side::Top,
            align: Align::Center,
            arrow: true,
            delay: None,
            shortcut: None,
        }
    }

    /// The side of the trigger it opens on, [`Side::Top`] unless set.
    pub fn side(mut self, side: Side) -> Self {
        self.side = side;
        self
    }

    /// The alignment along the trigger's edge.
    pub fn align(mut self, align: Align) -> Self {
        self.align = align;
        self
    }

    /// Point an arrow at the trigger. On by default.
    pub fn arrow(mut self, show: bool) -> Self {
        self.arrow = show;
        self
    }

    /// Hover time in seconds before it opens, instead of the provider's.
    pub fn delay(mut self, secs: f32) -> Self {
        self.delay = Some(secs);
        self
    }

    /// A keyboard shortcut drawn as a chip after the text.
    pub fn shortcut(mut self, keys: &'a str) -> Self {
        self.shortcut = Some(keys);
        self
    }

    /// Show it for `trigger`. Call every pass, right after the trigger is
    /// added. Returns the trigger.
    pub fn show(self, trigger: &Response, t: &Tokens) -> Response {
        let ctx = &trigger.ctx;
        let id = trigger.id.with("tokito_ui.tooltip");
        let provider = tooltip_provider(ctx);
        let o = overlay_tokens(ctx);
        let now = ctx.input(|i| i.time);
        let mut state = ctx.data(|d| d.get_temp::<State>(id)).unwrap_or_default();
        let mut global = ctx
            .data(|d| d.get_temp::<Global>(global_key()))
            .unwrap_or_default();
        let pass = ctx.cumulative_pass_nr();

        let on_trigger = trigger.contains_pointer();
        let keyboard = keyboard_focus(ctx, trigger);
        let on_card = !provider.disable_hoverable_content
            && state.rect.is_some_and(|rect| {
                ctx.input(|i| {
                    i.pointer.hover_pos().is_some_and(|p| rect.contains(p))
                        || (i.pointer.is_moving_towards_rect(&rect)
                            && i.pointer
                                .hover_pos()
                                .is_some_and(|p| rect.union(trigger.rect).contains(p)))
                })
            });
        if on_trigger && ctx.input(|i| i.pointer.any_pressed()) {
            state.dismissed = true;
        }
        if !on_trigger && !keyboard && !on_card {
            state.dismissed = false;
        }
        if state.open
            && state.focused
            && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape))
        {
            // egui drops focus on Escape before the engine sees the key.
            state.dismissed = true;
            ctx.memory_mut(|m| m.request_focus(trigger.id));
        }
        state.focused = keyboard;
        let active = (on_trigger || keyboard || on_card) && !state.dismissed;

        let mut want = false;
        if !active {
            state.since = None;
        } else if state.open {
            want = true;
        } else {
            let since = *state.since.get_or_insert(now);
            let other_open = global
                .open
                .is_some_and(|(open, seen)| open != id && pass.saturating_sub(seen) <= 1);
            let skipping = global
                .closed_at
                .is_some_and(|closed| now - closed <= f64::from(provider.skip_delay));
            let delay = f64::from(self.delay.unwrap_or(provider.delay));
            want = keyboard || other_open || skipping || now - since >= delay;
            if !want {
                ctx.request_repaint_after_secs((delay - (now - since)).max(0.0) as f32);
            }
        }

        let mut placement = Placement::new(t, self.side).align(self.align);
        if self.arrow {
            placement = placement.arrow(Some(Arrow::new(t, &o)));
        }
        let frame = surface_frame(t, Surface::Tooltip);
        let name = match self.shortcut {
            Some(keys) => format!("{} ({keys})", self.text.text()),
            None => self.text.text().to_owned(),
        };
        let max_width = (o.tooltip_max_width - super::engine::frame_inset(&frame).x).max(0.0);
        let mut flag = want;
        let out = Floating::from_trigger(id, trigger, placement, frame)
            .toggle(false)
            .kind(UiKind::Tooltip)
            .role(egui::Role::Tooltip)
            .name(Some(name))
            .dismiss(Dismiss::none().escape(true))
            .return_focus(false)
            .owns_keys(false)
            .show(ctx, t, &mut Open::Controlled(&mut flag), |ui, _| {
                ui.set_max_width(max_width);
                content(ui, t, self.text, self.shortcut);
            });
        if let Some(response) = &out.response {
            state.rect = Some(response.rect);
        }
        if let Some(reason) = out.closed {
            state.dismissed = true;
            if reason == super::DismissReason::Escape && trigger.enabled() {
                // egui drops focus on Escape before any widget sees it.
                ctx.memory_mut(|m| m.request_focus(trigger.id));
            }
        }
        if out.open {
            global.open = Some((id, pass));
            crate::a11y::set_described_by(ctx, trigger.id, id);
        } else {
            state.rect = None;
        }
        if state.open && !out.open {
            global.closed_at = Some(now);
            if global.open.is_some_and(|(open, _)| open == id) {
                global.open = None;
            }
        }
        state.open = out.open;
        ctx.data_mut(|d| {
            d.insert_temp(id, state);
            d.insert_temp(global_key(), global);
        });
        trigger.clone()
    }
}

fn content(ui: &mut Ui, t: &Tokens, text: WidgetText, shortcut: Option<&str>) {
    let ink = t.colors.background;
    ui.spacing_mut().item_spacing.x = t.spacing.s2;
    let layout = crate::theme::horizontal(ui.ctx(), egui::Align::Center);
    let chip = shortcut.map(|keys| {
        weighted_galley(
            ui,
            keys,
            t.typography.caption,
            t.typography.weight_medium,
            ink,
        )
    });
    let pad = egui::vec2(t.spacing.s1, t.spacing.half);
    let chip_width = chip
        .as_ref()
        .map_or(0.0, |galley| galley.size().x + pad.x * 2.0 + t.spacing.s2);
    // A right-to-left row is anchored to the right of the room it is given,
    // so a row given all the room reads as a box that wide. Measure the text
    // and give the row exactly that much.
    let text = text.size(t.typography.small).color(ink);
    let label = text.clone().into_galley(
        ui,
        Some(egui::TextWrapMode::Wrap),
        (ui.available_width() - chip_width).max(0.0),
        egui::TextStyle::Body,
    );
    let width = label.size().x + chip_width;
    // A centred row spans all the height it is given, and a tooltip is
    // given the room up to the window edge. Start the row at no height so
    // it is as tall as its text.
    ui.allocate_ui_with_layout(egui::vec2(width.ceil(), 0.0), layout, |ui| {
        ui.add(egui::Label::new(text).selectable(false).wrap());
        if let Some(galley) = chip {
            let (rect, _) = ui.allocate_exact_size(galley.size() + pad * 2.0, Sense::hover());
            ui.painter().rect_filled(
                rect,
                t.radius.rounding_sm(),
                ink.gamma_multiply(t.opacity.badge),
            );
            ui.painter().galley(rect.min + pad, galley, ink);
        }
    });
}

/// Tooltips from a [`Response`].
pub trait TooltipExt {
    /// A default [`Tooltip`] with `text` for this trigger.
    fn tooltip(self, t: &Tokens, text: impl Into<WidgetText>) -> Response;
}

impl TooltipExt for Response {
    fn tooltip(self, t: &Tokens, text: impl Into<WidgetText>) -> Response {
        Tooltip::new(text).show(&self, t)
    }
}

#[derive(Clone, Copy, Default)]
struct State {
    open: bool,
    focused: bool,
    dismissed: bool,
    since: Option<f64>,
    rect: Option<Rect>,
}

/// What every tooltip shares: which is open, and when the last one closed.
#[derive(Clone, Copy, Default)]
struct Global {
    open: Option<(Id, u64)>,
    closed_at: Option<f64>,
}

fn global_key() -> Id {
    Id::unique("tokito_ui.tooltip_global")
}

/// Whether `trigger` holds focus that arrived from the keyboard or from
/// assistive technology, not from a pointer press. A mouse press hides the
/// ring and, with it, any tooltip or hover card a focus would open.
pub(super) fn keyboard_focus(ctx: &Context, trigger: &Response) -> bool {
    if !trigger.has_focus() || !trigger.enabled() {
        return false;
    }
    let key = Id::unique("tokito_ui.overlay_keyboard_modality");
    let seen = ctx.input(|i| {
        i.raw.events.iter().rev().find_map(|e| match e {
            egui::Event::PointerButton { pressed: true, .. } => Some(false),
            egui::Event::Key { pressed: true, .. } | egui::Event::AccessKitActionRequest(_) => {
                Some(true)
            }
            _ => None,
        })
    });
    ctx.data_mut(|d| {
        if let Some(keyboard) = seen {
            d.insert_temp(key, keyboard);
        }
        d.get_temp::<bool>(key).unwrap_or(true)
    })
}
