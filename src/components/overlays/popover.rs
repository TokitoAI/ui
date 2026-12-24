//! Popovers: [`Popover`] for a panel of rich content anchored to a trigger,
//! and [`PopoverWidth`] for how wide it is.
//!
//! Reach for [`Popover`] when a click should open a small panel the user can
//! work in: a form, a settings group, a status summary. For a list of
//! commands use [`DropdownMenu`](super::DropdownMenu). The legacy
//! [`popover()`] and [`popover_card`] functions remain for existing callers;
//! the builder is the recommended API.
use super::engine::floating::{Floating, FloatingOutput};
use super::engine::trigger::wire_trigger;
use super::engine::{
    frame_inset, surface_frame, Align, Arrow, Dismiss, DismissReason, InitialFocus, MatchWidth,
    Open, Placed, Placement, Side, Surface,
};
use super::*;
use crate::tokens::Tokens;
use egui::{Context, Frame, LayerId, Rect, Response, Ui};
use std::hash::Hash;

/// How wide a [`Popover`] (or a hover card) is.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub enum PopoverWidth {
    /// The theme's width for the surface (`OverlayTokens::popover_width`,
    /// shadcn `w-72`), padding included.
    Default,
    /// This content width. The surface is wider by its padding and border.
    Px(f32),
    /// Exactly as wide as the trigger.
    MatchAnchor,
    /// As wide as the content.
    Fit,
}

impl PopoverWidth {
    /// The surface width the engine should force, and the anchor width rule.
    pub(super) fn resolve(self, token: f32, frame: &Frame) -> (Option<f32>, MatchWidth) {
        match self {
            Self::Default => (Some(token), MatchWidth::No),
            Self::Px(w) => (Some(w + frame_inset(frame).x), MatchWidth::No),
            Self::MatchAnchor => (None, MatchWidth::Exactly),
            Self::Fit => (None, MatchWidth::No),
        }
    }
}

/// A panel of rich content anchored to a trigger (shadcn `Popover`).
///
/// A click on the trigger toggles it. The panel is a non-modal dialog: focus
/// moves to its first control, Escape closes it and hands focus back to the
/// trigger, a press outside closes it, and Tab out of it closes it. With
/// [`Popover::modal`] everything behind it is inert and Tab stays inside.
/// A [`select`] or [`menu_button`] opened from inside it is its child, so
/// using the child keeps the popover open.
///
/// The trigger reports `expanded` and `has_popup = dialog`; the panel is a
/// `Dialog` named by [`Popover::accessible_name`], or by the trigger's own
/// name when none is given.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use tokito_ui::components::Popover;
/// let t = tokito_ui::theme::tokens(ui.ctx());
/// let trigger = ui.button("Dimensions");
/// let shown = Popover::new("dimensions")
///     .arrow(true)
///     .accessible_name("Dimensions")
///     .show(&trigger, &t, |ui| {
///         ui.label("Set the dimensions for the layer.");
///     });
/// assert!(!shown.open);
/// # });
/// ```
#[must_use]
pub struct Popover<'a> {
    id: egui::Id,
    placement: Option<Placement>,
    side: Option<Side>,
    align: Option<Align>,
    width: PopoverWidth,
    modal: bool,
    arrow: bool,
    initial_focus: InitialFocus,
    dismiss: Dismiss,
    open: Option<&'a mut bool>,
    default_open: bool,
    name: Option<String>,
    frame: Option<Frame>,
    owns_keys: bool,
}

/// What a [`Popover`] did this pass.
#[derive(Debug)]
#[must_use]
#[non_exhaustive]
pub struct PopoverResponse<R> {
    /// What the content returned, while it was drawn.
    pub inner: Option<R>,
    /// Open at the end of this pass.
    pub open: bool,
    /// Opened this pass.
    pub opened: bool,
    /// Why it closed this pass, if it did.
    pub closed: Option<DismissReason>,
    /// Where the engine put it, after flip and shift.
    pub placed: Option<Placed>,
}

impl<R> From<FloatingOutput<R>> for PopoverResponse<R> {
    fn from(out: FloatingOutput<R>) -> Self {
        Self {
            inner: out.inner,
            open: out.open,
            opened: out.opened,
            closed: out.closed,
            placed: out.placed,
        }
    }
}

impl<'a> Popover<'a> {
    /// A popover keyed by `id`, which must be stable and unique.
    pub fn new(id: impl Hash + std::fmt::Debug) -> Self {
        Self {
            id: egui::Id::unique(id),
            placement: None,
            side: None,
            align: None,
            width: PopoverWidth::Default,
            modal: false,
            arrow: false,
            initial_focus: InitialFocus::FirstFocusable,
            dismiss: Dismiss::default().focus_outside(true),
            open: None,
            default_open: false,
            name: None,
            frame: None,
            owns_keys: true,
        }
    }

    /// Where it goes. The default is below the trigger, centred.
    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = Some(placement);
        self
    }

    /// The side of the trigger, on top of [`Popover::placement`].
    pub fn side(mut self, side: Side) -> Self {
        self.side = Some(side);
        self
    }

    /// The alignment along the trigger's edge, on top of [`Popover::placement`].
    pub fn align(mut self, align: Align) -> Self {
        self.align = Some(align);
        self
    }

    /// The width, [`PopoverWidth::Default`] unless set.
    pub fn width(mut self, width: PopoverWidth) -> Self {
        self.width = width;
        self
    }

    /// Make everything outside inert and keep Tab inside. Off by default.
    pub fn modal(mut self, modal: bool) -> Self {
        self.modal = modal;
        self
    }

    /// Point an arrow at the trigger.
    pub fn arrow(mut self, show: bool) -> Self {
        self.arrow = show;
        self
    }

    /// Where focus goes on open. The default is the first control.
    pub fn initial_focus(mut self, focus: InitialFocus) -> Self {
        self.initial_focus = focus;
        self
    }

    /// Which outside events close it.
    pub fn dismiss(mut self, dismiss: Dismiss) -> Self {
        self.dismiss = dismiss;
        self
    }

    /// Own the open state. The popover writes `false` when it closes itself.
    pub fn open(mut self, open: &'a mut bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Open on first sight when the caller does not own the state.
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    /// The panel's accessible name. Without one it takes the trigger's.
    pub fn accessible_name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// Whether the open popover owns the keyboard, so `any_open` reports it and hosts leave keys to it. Default `true`; set `false` for passive cards that only read a press, like the canvas hint.
    pub fn owns_keys(mut self, yes: bool) -> Self {
        self.owns_keys = yes;
        self
    }

    pub(crate) fn frame(mut self, frame: Frame) -> Self {
        self.frame = Some(frame);
        self
    }

    /// Show it under `trigger`, toggling on a click.
    pub fn show<R>(
        self,
        trigger: &Response,
        t: &Tokens,
        add: impl FnOnce(&mut Ui) -> R,
    ) -> PopoverResponse<R> {
        let ctx = trigger.ctx.clone();
        let id = self.id;
        let labelled = self.name.is_none();
        let modal = self.modal;
        let (placement, frame) = self.look(&ctx, t);
        let floating =
            Floating::from_trigger(id, trigger, placement, frame).owns_keys(self.owns_keys);
        let out = self.run(&ctx, t, floating, Some(trigger.id), add);
        wire_trigger(trigger, id, egui::accesskit::HasPopup::Dialog, out.open);
        if out.open && labelled {
            crate::a11y::set_labelled_by(&ctx, id, trigger.id);
        }
        if out.open && modal {
            crate::a11y::set_modal(&ctx, id, true);
        }
        out.into()
    }

    /// Show it against a rect with no trigger widget: a point on a canvas, a
    /// cell in a grid. There is nothing to click, so open it through
    /// [`Popover::open`] or [`set_open`].
    pub fn show_at<R>(
        self,
        ctx: &Context,
        anchor: Rect,
        t: &Tokens,
        add: impl FnOnce(&mut Ui) -> R,
    ) -> PopoverResponse<R> {
        let id = self.id;
        let modal = self.modal;
        let (placement, frame) = self.look(ctx, t);
        let floating = Floating::at(
            id,
            ctx,
            anchor,
            egui::LayerId::background(),
            placement,
            frame,
        )
        .owns_keys(self.owns_keys);
        let out = self.run(ctx, t, floating, None, add);
        if out.open && modal {
            crate::a11y::set_modal(ctx, id, true);
        }
        out.into()
    }

    fn look(&self, ctx: &Context, t: &Tokens) -> (Placement, Frame) {
        let o = overlay_tokens(ctx);
        let mut placement = self.placement.unwrap_or_else(|| Placement::below(t));
        if let Some(side) = self.side {
            placement = placement.side(side);
        }
        if let Some(align) = self.align {
            placement = placement.align(align);
        }
        if self.arrow {
            placement = placement.arrow(Some(Arrow::new(t, &o)));
        }
        let frame = self
            .frame
            .unwrap_or_else(|| surface_frame(t, Surface::Popover));
        let (_, anchor_width) = self.width.resolve(o.popover_width, &frame);
        (placement.match_anchor_width(anchor_width), frame)
    }

    fn run<R>(
        self,
        ctx: &Context,
        t: &Tokens,
        floating: Floating,
        trigger: Option<egui::Id>,
        add: impl FnOnce(&mut Ui) -> R,
    ) -> FloatingOutput<R> {
        let o = overlay_tokens(ctx);
        let frame = self
            .frame
            .unwrap_or_else(|| surface_frame(t, Surface::Popover));
        let (width, _) = self.width.resolve(o.popover_width, &frame);
        let mut uncontrolled = Open::Uncontrolled {
            default: self.default_open,
        };
        let mut controlled;
        let open = match self.open {
            Some(flag) => {
                controlled = Open::Controlled(flag);
                &mut controlled
            }
            None => &mut uncontrolled,
        };
        floating
            .trigger(trigger)
            .role(egui::Role::Dialog)
            .name(self.name)
            .width(width)
            .modal(self.modal)
            .dismiss(self.dismiss)
            .initial_focus(self.initial_focus)
            .show(ctx, t, open, |ui, _| add(ui))
    }
}

/// Whether keyboard focus sits on a widget drawn in `layer`.
pub(super) fn focus_in_layer(ctx: &Context, layer: LayerId) -> bool {
    ctx.memory(|m| m.focused())
        .and_then(|focused| ctx.read_response(focused))
        .is_some_and(|r| r.layer_id == layer)
}

/// A click-to-toggle popover under `trigger` that **stays open** while its
/// contents are clicked: for a small panel of buttons and text (the save
/// status popover), unlike [`popup_menu`], which closes on any click.
///
/// A thin call into [`Popover`] with a content width of `width`. It closes
/// on a press outside it, on Escape, or when the trigger is clicked again,
/// and hands focus back to the trigger. A popup opened from inside it (a
/// [`select`] or [`menu_button`]) is its child: using the child keeps the
/// popover open. `id_source` keys the open state, stable and unique, as for
/// [`popup_menu`]. Opened from a [`modal`], it draws above the dialog.
///
/// This is the legacy function. The [`Popover`] builder is the recommended
/// API: it adds sides, alignment, an arrow, modal mode and a response that
/// says why it closed. The keyboard and accessibility behaviour is that of
/// [`Popover`].
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let trigger = ui.button("Status");
/// tokito_ui::components::popover(&trigger, "status_popover", 220.0, |ui| {
///     ui.label("All changes saved");
/// });
/// # });
/// ```
pub fn popover(
    trigger: &Response,
    id_source: impl Hash + std::fmt::Debug,
    width: f32,
    add_contents: impl FnOnce(&mut Ui),
) {
    let t = crate::theme::tokens(&trigger.ctx);
    let _ = Popover::new(id_source)
        .width(PopoverWidth::Px(width))
        .initial_focus(InitialFocus::None)
        .dismiss(Dismiss::default())
        .show(trigger, &t, add_contents);
}

/// A [`popover`] dressed as a menu: `popover` fill, 1 pt `border`, radius
/// 12, 12 pt of padding along the sides, 4 pt above and below and the popup
/// shadow, `width` wide in all (content gets `width` less the padding and
/// border), right edges aligned with the trigger when it sits in the right
/// half of the window. For a panel that hangs from a header button (the
/// credits ring's summary).
///
/// This is the legacy function. The [`Popover`] builder is the recommended
/// API. The keyboard and accessibility behaviour is that of [`Popover`].
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::theme::tokens(ui.ctx());
/// let trigger = ui.button("Credits");
/// tokito_ui::components::popover_card(&trigger, &t, "credits", 280.0, |ui| {
///     ui.label("412 credits left");
/// });
/// # });
/// ```
pub fn popover_card(
    trigger: &Response,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    width: f32,
    add_contents: impl FnOnce(&mut Ui),
) {
    let in_right_half = trigger.rect.center().x > trigger.ctx.content_rect().center().x;
    let align = if in_right_half {
        Align::End
    } else {
        Align::Start
    };
    let pad_x = t.spacing.s3;
    let card = menu_frame(t).inner_margin(egui::Margin::symmetric(pad_x as i8, t.spacing.s1 as i8));
    let _ = Popover::new(id_source)
        .frame(card)
        .placement(Placement::below(t).align(align))
        .width(PopoverWidth::Px(width - (pad_x + t.sizes.stroke) * 2.0))
        .initial_focus(InitialFocus::None)
        .dismiss(Dismiss::default())
        .show(trigger, t, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            add_contents(ui);
        });
}
