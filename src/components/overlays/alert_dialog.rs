//! Alert dialog: a modal that interrupts for one decision.
use super::dialog::{footer_block, settle_focus_reset, settle_focus_start, Body};
use super::engine::modal::{ModalPlacement, ModalSurface};
use super::engine::{
    frame_inset, surface_frame, Dismiss, DismissReason, InitialFocus, Open, Surface,
};
use super::overlay_tokens;
use crate::components::*;
use crate::tokens::Tokens;
use egui::{vec2, Align, Context, Id, Layout, Margin, RichText, Role, Sense, TextStyle, Ui};
use std::cell::Cell;
use std::hash::Hash;

/// How wide an [`AlertDialog`] is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum AlertDialogSize {
    /// A compact alert with centred text.
    Sm,
    /// The default alert.
    #[default]
    Default,
}

/// The look of the confirming action of an [`AlertDialog`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum ActionTone {
    /// The primary action.
    #[default]
    Default,
    /// An action that removes or overwrites data.
    Destructive,
}

/// What an [`AlertDialog::show`] pass did.
#[derive(Clone, Copy, Debug, PartialEq)]
#[must_use]
#[non_exhaustive]
pub struct AlertDialogResponse {
    /// The alert's rectangle, without the backdrop.
    pub rect: Option<egui::Rect>,
    /// The action was pressed in this pass.
    pub confirmed: bool,
    /// The cancel button or Escape dismissed the alert in this pass.
    pub cancelled: bool,
    /// Why the alert closed in this pass, if it did. An action reports
    /// [`DismissReason::ItemSelected`].
    pub closed: Option<DismissReason>,
}

/// A modal that interrupts the user for one decision (the APG alert
/// dialog). It has an action and a cancel button, no close button and no
/// backdrop dismissal. Focus starts on Cancel, the least destructive
/// choice, and Escape cancels.
///
/// The surface reports role `AlertDialog`, `modal`, the title as its name
/// and the description as its accessible description. While [`busy`]
/// (AlertDialog::busy) the action shows a spinner, both buttons are
/// disabled, and nothing closes the alert.
///
/// ```
/// # egui::__run_test_ctx(|ctx| {
/// use tokito_ui::components::{ActionTone, AlertDialog};
/// let t = tokito_ui::Tokens::dark();
/// tokito_ui::theme::apply(ctx, &t);
/// let mut open = true;
/// let out = AlertDialog::new("delete", "Delete project?")
///     .description("This cannot be undone.")
///     .action("Delete", ActionTone::Destructive)
///     .open(&mut open)
///     .show(ctx, &t);
/// if out.confirmed {
///     // Delete it.
/// }
/// # });
/// ```
#[must_use]
pub struct AlertDialog<'a> {
    id: Id,
    title: String,
    description: Option<String>,
    media: Option<&'a str>,
    size: AlertDialogSize,
    action: (&'a str, ActionTone),
    cancel: &'a str,
    busy: bool,
    close_on_confirm: bool,
    open: Option<&'a mut bool>,
    default_open: bool,
}

impl<'a> AlertDialog<'a> {
    /// An alert keyed by `id` (stable and unique), titled `title`.
    pub fn new(id: impl Hash + std::fmt::Debug, title: impl Into<String>) -> Self {
        Self {
            id: Id::unique(id),
            title: title.into(),
            description: None,
            media: None,
            size: AlertDialogSize::Default,
            action: ("Continue", ActionTone::Default),
            cancel: "Cancel",
            busy: false,
            close_on_confirm: true,
            open: None,
            default_open: false,
        }
    }

    /// What the action does, and why the user should care.
    pub fn description(mut self, text: impl Into<String>) -> Self {
        self.description = Some(text.into());
        self
    }

    /// An icon tile above the title; `glyph` is an [`icons::ph`](crate::icons::ph) constant.
    pub fn media(mut self, glyph: &'a str) -> Self {
        self.media = Some(glyph);
        self
    }

    /// The alert's width. Defaults to [`AlertDialogSize::Default`].
    pub fn size(mut self, size: AlertDialogSize) -> Self {
        self.size = size;
        self
    }

    /// The confirming button's label and look. Defaults to "Continue".
    pub fn action(mut self, label: &'a str, tone: ActionTone) -> Self {
        self.action = (label, tone);
        self
    }

    /// The cancel button's label. Defaults to "Cancel".
    pub fn cancel(mut self, label: &'a str) -> Self {
        self.cancel = label;
        self
    }

    /// While busy the action shows a spinner and the alert cannot close.
    pub fn busy(mut self, busy: bool) -> Self {
        self.busy = busy;
        self
    }

    /// Whether pressing the action closes the alert. Pass false to keep it
    /// open while the work runs, show it [`busy`](Self::busy), and close it
    /// through the open flag when the work ends. Defaults to true.
    pub fn close_on_confirm(mut self, close: bool) -> Self {
        self.close_on_confirm = close;
        self
    }

    /// The caller's open flag. The alert writes `false` when it closes.
    pub fn open(mut self, open: &'a mut bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Let the alert keep its own open state, starting as `open`. Ignored
    /// when [`open`](Self::open) is set.
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    /// Draw the alert while it is open or animating out.
    pub fn show(self, ctx: &Context, t: &Tokens) -> AlertDialogResponse {
        let o = overlay_tokens(ctx);
        let frame = surface_frame(t, Surface::Dialog);
        let inset = frame_inset(&frame);
        let max_w = (ctx.content_rect().width() - t.spacing.s4 * 2.0).max(0.0);
        let total = match self.size {
            AlertDialogSize::Sm => o.alert_dialog_widths[0],
            AlertDialogSize::Default => o.alert_dialog_widths[1],
        }
        .min(max_w);
        let max_h = (ctx.content_rect().height() - t.spacing.s4 * 2.0 - inset.y).max(0.0);
        let narrow = ctx.content_rect().width() < o.alert_dialog_widths[0] + t.spacing.s4 * 2.0;
        let centred = self.size == AlertDialogSize::Sm;
        let Self {
            id,
            title,
            description,
            media,
            action,
            cancel,
            busy,
            close_on_confirm,
            open,
            default_open,
            ..
        } = self;
        let mut state = match open {
            Some(flag) => Open::Controlled(flag),
            None => Open::Uncontrolled {
                default: default_open,
            },
        };
        let confirmed = Cell::new(false);
        let cancelled = Cell::new(false);
        let out = ModalSurface::new(
            id,
            title.clone(),
            frame,
            ModalPlacement::Center { width: total },
        )
        .role(Role::AlertDialog)
        .closable(!busy)
        .dismiss(Dismiss::default().pointer_outside(false))
        .initial_focus(InitialFocus::None)
        .close_reason(DismissReason::CloseButton)
        .show(ctx, t, &mut state, |ui| {
            let node = ui.unique_id();
            let pending = settle_focus_start(ui, id, false);
            if let Some(glyph) = media {
                media_tile(ui, t, glyph, centred);
                ui.add_space(t.spacing.s3);
            }
            let align = if centred { Align::Center } else { Align::Min };
            let mut desc = None;
            ui.with_layout(Layout::top_down(align).with_cross_justify(false), |ui| {
                let r = ui.label(crate::theme::weight(
                    RichText::new(&title)
                        .text_style(TextStyle::Name("h2".into()))
                        .color(t.colors.foreground),
                    t.typography.weight_semibold,
                ));
                crate::a11y::heading(&r, &title, 2);
                if let Some(text) = description.as_deref() {
                    ui.add_space(t.spacing.s1);
                    let r = ui.label(
                        RichText::new(text)
                            .size(t.typography.label)
                            .color(t.colors.muted_foreground),
                    );
                    desc = Some(r.id);
                }
            });
            if let Some(d) = desc {
                crate::a11y::set_described_by(ui.ctx(), node, d);
            }
            ui.add_space(t.spacing.s4);
            let spec = Body {
                id,
                height: max_h,
                fill: false,
                narrow,
                inset: Margin::ZERO,
            };
            footer_block(
                ui,
                t,
                &spec,
                Box::new(|ui| {
                    let cancel_response = ui
                        .add_enabled_ui(!busy, |ui| {
                            text_button_sized(ui, t, ButtonKind::Secondary, ButtonSize::Md, cancel)
                        })
                        .inner;
                    if pending && !busy {
                        cancel_response.request_focus();
                    }
                    if cancel_response.clicked() {
                        cancelled.set(true);
                        ui.close();
                    }
                    let kind = match action.1 {
                        ActionTone::Default => ButtonKind::Primary,
                        ActionTone::Destructive => ButtonKind::Danger,
                    };
                    let pressed = ui
                        .add_enabled_ui(!busy, |ui| {
                            text_button_sized(ui, t, kind, ButtonSize::Md, action.0)
                        })
                        .inner
                        .clicked();
                    if busy {
                        let (rect, _) = ui.allocate_exact_size(
                            vec2(t.sizes.icon_md, t.sizes.icon_md),
                            Sense::hover(),
                        );
                        paint_spinner(ui, t, rect.center(), t.sizes.icon_md, t.colors.primary);
                    }
                    if pressed {
                        confirmed.set(true);
                        if close_on_confirm {
                            ui.close();
                        }
                    }
                }),
            );
        });
        if !out.open {
            settle_focus_reset(ctx, id);
        }
        let confirmed = confirmed.get();
        let cancelled = cancelled.get() || out.closed == Some(DismissReason::Escape);
        AlertDialogResponse {
            rect: out.rect,
            confirmed,
            cancelled,
            closed: out.closed.map(|reason| {
                if confirmed {
                    DismissReason::ItemSelected
                } else {
                    reason
                }
            }),
        }
    }
}

/// The icon tile above an alert's title.
fn media_tile(ui: &mut Ui, t: &Tokens, glyph: &str, centred: bool) {
    let side = t.sizes.empty_icon;
    let layout = Layout::top_down(if centred { Align::Center } else { Align::Min });
    ui.with_layout(layout, |ui| {
        let (rect, _) = ui.allocate_exact_size(egui::Vec2::splat(side), Sense::hover());
        ui.painter()
            .rect_filled(rect, t.radius.rounding_md(), t.colors.muted);
        ui.painter().text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            glyph,
            crate::icons::font(t.sizes.icon_xl),
            t.colors.foreground,
        );
    });
}
