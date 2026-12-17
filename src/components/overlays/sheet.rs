//! Sheet: a panel that slides in from a screen edge.
use super::dialog::{body_and_footer, close_button, header, Body, DialogLabels, Slot};
use super::engine::floating::Floating;
use super::engine::modal::{ModalPlacement, ModalSurface};
use super::engine::{
    frame_inset, surface_frame, Align, Dismiss, DismissReason, InitialFocus, Open, Placement, Side,
    Surface,
};
use super::overlay_tokens;
use crate::components::*;
use crate::icons;
use crate::tokens::Tokens;
use egui::{pos2, Context, Id, LayerId, Margin, Rect, Ui};
use std::hash::Hash;

/// The screen edge a [`Sheet`] or [`Drawer`](super::Drawer) slides in from.
/// `Start` and `End` follow the text direction.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum SheetSide {
    /// Along the top edge.
    Top,
    /// Along the right edge.
    Right,
    /// Along the bottom edge.
    Bottom,
    /// Along the left edge.
    Left,
    /// The left edge in left-to-right text, the right edge in right-to-left.
    Start,
    /// The right edge in left-to-right text, the left edge in right-to-left.
    End,
}

impl SheetSide {
    /// The physical side under the context's direction.
    pub(crate) fn physical(self, ctx: &Context) -> Side {
        let side = match self {
            Self::Top => Side::Top,
            Self::Right => Side::Right,
            Self::Bottom => Side::Bottom,
            Self::Left => Side::Left,
            Self::Start => Side::Start,
            Self::End => Side::End,
        };
        side.resolve(crate::theme::direction(ctx))
    }
}

/// How far a [`Sheet`] reaches into the window: its width on the left or
/// right, its height on the top or bottom.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
#[non_exhaustive]
pub enum SheetSize {
    /// A narrow sheet.
    Sm,
    /// The default sheet.
    #[default]
    Md,
    /// A wide sheet.
    Lg,
    /// The whole window.
    Full,
    /// An exact extent in points. A sheet never takes more than
    /// [`OverlayTokens::sheet_max_fraction`](super::OverlayTokens) of the
    /// window, except [`SheetSize::Full`].
    Px(f32),
}

/// What a [`Sheet::show`] pass did.
#[derive(Debug)]
#[must_use]
#[non_exhaustive]
pub struct SheetResponse<R> {
    /// The sheet's rectangle, without the backdrop.
    pub rect: Option<egui::Rect>,
    /// The body's return value while the sheet is on screen.
    pub inner: Option<R>,
    /// The sheet opened in this pass.
    pub opened: bool,
    /// Why the sheet closed in this pass, if it did.
    pub closed: Option<DismissReason>,
}

/// A panel that slides in from a screen edge over a dimmed backdrop: a
/// title, an optional description, a scrolling body and a footer.
///
/// A modal sheet behaves like a [`Dialog`](super::Dialog): inert background,
/// Tab trapped inside, Escape or a backdrop press closes it, focus returns
/// to the trigger, and it reports role `Dialog` with `modal` set. It slides
/// from its edge over [`Tokens::motion`](crate::Tokens) (instantly with
/// reduced motion). `Start` and `End` mirror under right-to-left direction.
///
/// A non-modal sheet ([`modal(false)`](Sheet::modal)) draws no backdrop and
/// leaves the page live. Only Escape and its close button close it. It
/// enters with the same slide as a modal one.
///
/// The docked, layout-taking panel is [`side_sheet`](super::side_sheet).
///
/// ```
/// # egui::__run_test_ctx(|ctx| {
/// use tokito_ui::components::{Sheet, SheetSide, SheetSize};
/// let t = tokito_ui::Tokens::dark();
/// tokito_ui::theme::apply(ctx, &t);
/// let mut open = true;
/// let out = Sheet::new("filters", SheetSide::End)
///     .title("Filters")
///     .description("Narrow the list.")
///     .size(SheetSize::Sm)
///     .open(&mut open)
///     .show(ctx, &t, |ui| {
///         ui.label("Body");
///     });
/// assert!(out.closed.is_none());
/// # });
/// ```
#[must_use]
pub struct Sheet<'a> {
    id: Id,
    side: SheetSide,
    title: Option<String>,
    description: Option<String>,
    size: SheetSize,
    modal: bool,
    close_button: bool,
    open: Option<&'a mut bool>,
    default_open: bool,
    footer: Option<Slot<'a>>,
    labels: DialogLabels,
}

impl<'a> Sheet<'a> {
    /// A sheet keyed by `id` (stable and unique) on `side`.
    pub fn new(id: impl Hash + std::fmt::Debug, side: SheetSide) -> Self {
        Self {
            id: Id::unique(id),
            side,
            title: None,
            description: None,
            size: SheetSize::Md,
            modal: true,
            close_button: true,
            open: None,
            default_open: false,
            footer: None,
            labels: DialogLabels::default(),
        }
    }

    /// The words the sheet announces. Defaults to English.
    pub fn labels(mut self, labels: DialogLabels) -> Self {
        self.labels = labels;
        self
    }

    /// The title, also the sheet's accessible name.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// A line of supporting text under the title; the sheet's accessible
    /// description.
    pub fn description(mut self, text: impl Into<String>) -> Self {
        self.description = Some(text.into());
        self
    }

    /// How far the sheet reaches. Defaults to [`SheetSize::Md`].
    pub fn size(mut self, size: SheetSize) -> Self {
        self.size = size;
        self
    }

    /// With `modal` false there is no backdrop and the page stays live.
    /// Defaults to true.
    pub fn modal(mut self, modal: bool) -> Self {
        self.modal = modal;
        self
    }

    /// Show the close button. Defaults to true.
    pub fn close_button(mut self, show: bool) -> Self {
        self.close_button = show;
        self
    }

    /// The caller's open flag. The sheet writes `false` when it closes.
    pub fn open(mut self, open: &'a mut bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Let the sheet keep its own open state, starting as `open`. Ignored
    /// when [`open`](Self::open) is set.
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    /// The footer: actions, end-aligned, pinned to the bottom of the sheet.
    pub fn footer(mut self, add: impl FnOnce(&mut Ui) + 'a) -> Self {
        self.footer = Some(Box::new(add));
        self
    }

    /// Draw the sheet while it is open or animating out. Call it at the top
    /// level of a frame, not inside a panel.
    pub fn show<R>(
        self,
        ctx: &Context,
        t: &Tokens,
        add: impl FnOnce(&mut Ui) -> R,
    ) -> SheetResponse<R> {
        let o = overlay_tokens(ctx);
        let screen = ctx.content_rect();
        let side = self.side.physical(ctx);
        let vertical = matches!(side, Side::Top | Side::Bottom);
        let axis = if vertical {
            screen.height()
        } else {
            screen.width()
        };
        let extent = match self.size {
            SheetSize::Sm => o.sheet_sizes[0],
            SheetSize::Md => o.sheet_sizes[1],
            SheetSize::Lg => o.sheet_sizes[2],
            SheetSize::Px(px) => px,
            SheetSize::Full => axis,
        }
        .min(if self.size == SheetSize::Full {
            axis
        } else {
            axis * o.sheet_max_fraction
        })
        .max(0.0);
        let frame = surface_frame(t, Surface::Sheet);
        let inset = frame_inset(&frame);
        let narrow = screen.width() < o.dialog_widths[0] + t.spacing.s4 * 2.0;
        let Self {
            id,
            title,
            description,
            modal,
            close_button: show_x,
            open,
            default_open,
            footer,
            labels,
            ..
        } = self;
        let name = title.clone().unwrap_or_else(|| labels.sheet.clone());
        let mut state = match open {
            Some(flag) => Open::Controlled(flag),
            None => Open::Uncontrolled {
                default: default_open,
            },
        };
        let content = |ui: &mut Ui| {
            let node = ui.unique_id();
            let titled = title.is_some() || show_x;
            let head = titled.then(|| {
                header(
                    ui,
                    t,
                    title.as_deref().unwrap_or(""),
                    description.as_deref(),
                    show_x,
                )
            });
            if let Some(d) = head.as_ref().and_then(|h| h.description) {
                crate::a11y::set_described_by(ui.ctx(), node, d);
            }
            // `body_and_footer` takes the content's `min_rect` as the room the
            // header used, but the engine pads it to the sheet's full extent.
            // Add that padding back so the body keeps the rest of the sheet.
            let header_used =
                (ui.cursor().min.y - ui.spacing().item_spacing.y - ui.min_rect().min.y).max(0.0);
            let padding = (ui.min_rect().height() - header_used).max(0.0);
            let spec = Body {
                id,
                height: ui.max_rect().height() + padding,
                fill: true,
                narrow,
                inset: Margin::ZERO,
            };
            let r = body_and_footer(ui, t, &spec, add, footer);
            if let Some(slot) = head.and_then(|h| h.x_slot) {
                close_button(ui, slot, &labels.close, |ui| {
                    icon_button(
                        ui,
                        t,
                        icons::ph::X,
                        t.spacing.s5 + t.spacing.half,
                        t.colors.subtle_foreground,
                    )
                });
            }
            r
        };
        if modal {
            let out =
                ModalSurface::new(id, name, frame, ModalPlacement::Edge { side, size: extent })
                    .dismiss(Dismiss::default())
                    .initial_focus(InitialFocus::FirstFocusable)
                    .close_reason(DismissReason::CloseButton)
                    .show(ctx, t, &mut state, content);
            return SheetResponse {
                rect: out.rect,
                inner: out.inner,
                opened: out.opened,
                closed: out.closed,
            };
        }
        let shown = state.get(ctx, id);
        let slide =
            crate::motion::animate(ctx, id.with("tokito_ui.sheet_slide"), shown, t.motion.fast);
        let hidden = (1.0 - slide) * extent;
        let (anchor, towards, width, height) = match side {
            Side::Right => (
                Rect::from_min_max(
                    pos2(screen.right() + hidden, screen.top()),
                    pos2(screen.right() + hidden, screen.bottom()),
                ),
                Side::Left,
                extent,
                screen.height() - inset.y,
            ),
            Side::Left => (
                Rect::from_min_max(
                    pos2(screen.left() - hidden, screen.top()),
                    pos2(screen.left() - hidden, screen.bottom()),
                ),
                Side::Right,
                extent,
                screen.height() - inset.y,
            ),
            Side::Top => (
                Rect::from_min_max(
                    pos2(screen.left(), screen.top() - hidden),
                    pos2(screen.right(), screen.top() - hidden),
                ),
                Side::Bottom,
                screen.width(),
                extent - inset.y,
            ),
            _ => (
                Rect::from_min_max(
                    pos2(screen.left(), screen.bottom() + hidden),
                    pos2(screen.right(), screen.bottom() + hidden),
                ),
                Side::Top,
                screen.width(),
                extent - inset.y,
            ),
        };
        let placement = Placement::new(t, towards)
            .align(Align::Start)
            .side_offset(0.0)
            .avoid_collisions(false);
        let height = height.max(0.0);
        let out = Floating::at(id, ctx, anchor, LayerId::background(), placement, frame)
            .role(egui::Role::Dialog)
            .name(Some(name))
            .width(Some(width))
            .dismiss(Dismiss::default().pointer_outside(false))
            .initial_focus(InitialFocus::FirstFocusable)
            .return_focus(false)
            .close_reason(DismissReason::CloseButton)
            .show(ctx, t, &mut state, |ui, _| {
                ui.set_min_height(height);
                ui.set_max_height(height);
                content(ui)
            });
        SheetResponse {
            rect: out.response.map(|r| r.rect),
            inner: out.inner,
            opened: out.opened,
            closed: out.closed,
        }
    }
}
