//! Dialog: a centred modal over a dimmed backdrop, plus the pieces the sheet
//! and drawer share (header, scrolling body, footer, close button).
use super::engine::modal::{ModalPlacement, ModalSurface};
use super::engine::{
    frame_inset, surface_frame, Dismiss, DismissReason, InitialFocus, Open, Surface,
};
use super::overlay_tokens;
use crate::components::*;
use crate::icons;
use crate::tokens::Tokens;
use egui::{
    pos2, vec2, Align, Context, Frame, Id, Layout, Margin, Rect, RichText, Sense, Stroke,
    TextStyle, Ui, UiBuilder, Vec2,
};
use std::hash::Hash;

/// How wide a [`Dialog`] is. Widths come from
/// [`OverlayTokens::dialog_widths`](super::OverlayTokens), and no dialog is
/// ever wider than the window less a margin on each side.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum DialogSize {
    /// The narrowest dialog.
    Sm,
    /// The default dialog.
    #[default]
    Md,
    /// A wide dialog.
    Lg,
    /// The widest fixed dialog.
    Xl,
    /// The whole window less a margin on each side, in both directions.
    Full,
}

/// How a [`Dialog`] frames its content.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum DialogChrome {
    /// The title, an optional description and a close button inside the
    /// frame's padding. The default.
    #[default]
    Padded,
    /// A title bar over a hairline, then a body with no padding, so content
    /// such as a sidebar can run the full height. The content places its own
    /// margins.
    Bar,
}

/// What a [`Dialog::show`] pass did.
#[derive(Debug)]
#[must_use]
#[non_exhaustive]
pub struct DialogResponse<R> {
    /// The body's return value while the dialog is on screen.
    pub inner: Option<R>,
    /// The dialog's rectangle, without the backdrop.
    pub rect: Option<Rect>,
    /// The dialog opened in this pass.
    pub opened: bool,
    /// Why the dialog closed in this pass, if it did.
    pub closed: Option<DismissReason>,
}

pub(crate) type Slot<'a> = Box<dyn FnOnce(&mut Ui) + 'a>;

/// A centred modal dialog: a title, an optional description, a scrolling
/// body and a footer of actions, over a dimmed backdrop.
///
/// It is an APG modal dialog. The background is inert, Tab stays inside, and
/// Escape or a press on the backdrop closes it (only the topmost overlay
/// reacts). Focus lands on the first control and returns to the trigger on
/// close. The dialog reports role `Dialog`, `modal`, and the title as its
/// name; the description is its accessible description. The close button
/// is named "Close" and sits last in Tab order.
///
/// A dialog fades in and out (instantly with reduced motion). A narrow
/// window stacks the footer's buttons in a column. Direction follows
/// [`crate::theme::direction`].
///
/// Open state is either the caller's flag ([`Dialog::open`]) or kept by the
/// dialog ([`Dialog::default_open`]); open an uncontrolled one with
/// [`set_open`](super::set_open) on `egui::Id::unique(id)`.
///
/// ```
/// # egui::__run_test_ctx(|ctx| {
/// use tokito_ui::components::{Dialog, DialogSize};
/// let t = tokito_ui::Tokens::dark();
/// tokito_ui::theme::apply(ctx, &t);
/// let mut open = true;
/// let out = Dialog::new("rename", "Rename project")
///     .description("Pick a name your team will recognise.")
///     .size(DialogSize::Sm)
///     .open(&mut open)
///     .footer(|ui| {
///         if ui.button("Cancel").clicked() {
///             ui.close();
///         }
///     })
///     .show(ctx, &t, |ui| {
///         ui.label("Body");
///     });
/// assert!(out.closed.is_none());
/// # });
/// ```
#[must_use]
pub struct Dialog<'a> {
    id: Id,
    title: String,
    description: Option<String>,
    size: DialogSize,
    chrome: DialogChrome,
    open: Option<&'a mut bool>,
    default_open: bool,
    closable: bool,
    close_button: bool,
    dismiss_on_backdrop: bool,
    initial_focus: InitialFocus,
    footer: Option<Slot<'a>>,
    legacy_width: Option<f32>,
}

impl<'a> Dialog<'a> {
    /// A dialog keyed by `id`, which must be stable and unique, titled
    /// `title`. The title is also its accessible name.
    pub fn new(id: impl Hash + std::fmt::Debug, title: impl Into<String>) -> Self {
        Self {
            id: Id::unique(id),
            title: title.into(),
            description: None,
            size: DialogSize::Md,
            chrome: DialogChrome::Padded,
            open: None,
            default_open: false,
            closable: true,
            close_button: true,
            dismiss_on_backdrop: true,
            initial_focus: InitialFocus::FirstFocusable,
            footer: None,
            legacy_width: None,
        }
    }

    /// A line of supporting text under the title; the dialog's accessible
    /// description.
    pub fn description(mut self, text: impl Into<String>) -> Self {
        self.description = Some(text.into());
        self
    }

    /// The dialog's width. Defaults to [`DialogSize::Md`].
    pub fn size(mut self, size: DialogSize) -> Self {
        self.size = size;
        self
    }

    /// The frame around the content. Defaults to [`DialogChrome::Padded`].
    pub fn chrome(mut self, chrome: DialogChrome) -> Self {
        self.chrome = chrome;
        self
    }

    /// The caller's open flag. The dialog writes `false` when it closes
    /// itself.
    pub fn open(mut self, open: &'a mut bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Let the dialog keep its own open state, starting as `open`. Ignored
    /// when [`Dialog::open`] is set.
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    /// With `closable` false nothing the user does closes the dialog: Escape
    /// (still consumed), a press on the backdrop and the close button do
    /// nothing, and the button is not drawn. For a step that must not be
    /// abandoned. Defaults to true.
    pub fn closable(mut self, closable: bool) -> Self {
        self.closable = closable;
        self
    }

    /// Show the close button (a closable dialog only). Defaults to true.
    pub fn close_button(mut self, show: bool) -> Self {
        self.close_button = show;
        self
    }

    /// Whether a press on the backdrop closes the dialog. Defaults to true.
    pub fn dismiss_on_backdrop(mut self, yes: bool) -> Self {
        self.dismiss_on_backdrop = yes;
        self
    }

    /// Where focus lands when the dialog opens. Defaults to the first
    /// focusable control.
    pub fn initial_focus(mut self, focus: InitialFocus) -> Self {
        self.initial_focus = focus;
        self
    }

    /// The footer: actions, end-aligned, in tab order. A narrow window stacks
    /// them in a column. Call `ui.close()` in a button handler to close the
    /// dialog.
    pub fn footer(mut self, add: impl FnOnce(&mut Ui) + 'a) -> Self {
        self.footer = Some(Box::new(add));
        self
    }

    /// The pre-1.0 `modal` look: `width` is the content width and the frame
    /// is the compact one.
    pub(crate) fn legacy(mut self, content_width: f32) -> Self {
        self.legacy_width = Some(content_width);
        self
    }

    /// The id of the dialog keyed by `id`, for [`set_open`](super::set_open)
    /// and [`is_open`](super::is_open).
    #[must_use]
    pub fn id_of(id: impl Hash + std::fmt::Debug) -> Id {
        Id::unique(id)
    }

    /// Draw the dialog while it is open or animating out. Call it at the top
    /// level of a frame, not inside a panel.
    pub fn show<R>(
        self,
        ctx: &Context,
        t: &Tokens,
        add: impl FnOnce(&mut Ui) -> R,
    ) -> DialogResponse<R> {
        let o = overlay_tokens(ctx);
        let screen = ctx.content_rect();
        let legacy = self.legacy_width.is_some();
        let frame = dialog_frame(t, self.chrome, legacy);
        let inset = frame_inset(&frame);
        let margin = t.spacing.s4;
        let max_w = (screen.width() - margin * 2.0).max(0.0);
        let total = match (self.legacy_width, self.size) {
            (Some(w), _) => w + inset.x,
            (None, DialogSize::Sm) => o.dialog_widths[0],
            (None, DialogSize::Md) => o.dialog_widths[1],
            (None, DialogSize::Lg) => o.dialog_widths[2],
            (None, DialogSize::Xl) => o.dialog_widths[3],
            (None, DialogSize::Full) => max_w,
        }
        .min(max_w);
        let full = self.size == DialogSize::Full && !legacy;
        let max_h = (screen.height() - margin * 2.0 - inset.y).max(0.0);
        let narrow = screen.width() < o.dialog_widths[0] + margin * 2.0;
        let Self {
            id,
            title,
            description,
            chrome,
            open,
            default_open,
            closable,
            close_button: show_x,
            dismiss_on_backdrop,
            initial_focus,
            footer,
            ..
        } = self;
        let mut state = match open {
            Some(flag) => Open::Controlled(flag),
            None => Open::Uncontrolled {
                default: default_open,
            },
        };
        let show_x = closable && show_x;
        let out = ModalSurface::new(
            id,
            title.clone(),
            frame,
            ModalPlacement::Center { width: total },
        )
        .closable(closable)
        .dismiss(Dismiss::default().pointer_outside(dismiss_on_backdrop))
        .initial_focus(if legacy {
            initial_focus
        } else {
            engine_focus(initial_focus)
        })
        .close_reason(DismissReason::CloseButton)
        .show(ctx, t, &mut state, |ui| {
            let node = ui.unique_id();
            if !legacy && initial_focus == InitialFocus::FirstFocusable {
                settle_focus_start(ui, id, true);
            }
            let result = match chrome {
                DialogChrome::Padded => {
                    let head = header(ui, t, &title, description.as_deref(), show_x);
                    if let Some(d) = head.description {
                        crate::a11y::set_described_by(ui.ctx(), node, d);
                    }
                    let r = if legacy {
                        add(ui)
                    } else {
                        let spec = Body {
                            id,
                            height: max_h,
                            fill: full,
                            narrow,
                            inset: Margin::ZERO,
                        };
                        body_and_footer(ui, t, &spec, add, footer)
                    };
                    if let Some(slot) = head.x_slot {
                        close_button(ui, slot, |ui| {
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
                }
                DialogChrome::Bar => {
                    let gap = std::mem::replace(&mut ui.spacing_mut().item_spacing.y, 0.0);
                    let x_slot = title_bar(ui, t, &title);
                    ui.spacing_mut().item_spacing.y = gap;
                    if let Some(d) = description.as_deref() {
                        let r = ui.scope(|ui| {
                            ui.add_space(t.spacing.s3);
                            ui.horizontal(|ui| {
                                ui.add_space(t.spacing.s4_5);
                                description_label(ui, t, d)
                            })
                            .inner
                        });
                        crate::a11y::set_described_by(ui.ctx(), node, r.inner.id);
                    }
                    let r = if legacy {
                        add(ui)
                    } else {
                        let spec = Body {
                            id,
                            height: max_h,
                            fill: full,
                            narrow,
                            inset: Margin::symmetric(t.spacing.s4_5 as i8, t.spacing.s3 as i8),
                        };
                        body_and_footer(ui, t, &spec, add, footer)
                    };
                    if show_x {
                        close_button(ui, x_slot, |ui| {
                            ghost_icon_button(
                                ui,
                                t,
                                icons::ph::X,
                                t.sizes.control_compact,
                                t.colors.subtle_foreground,
                            )
                        });
                    }
                    r
                }
            };
            result
        });
        if !out.open {
            settle_focus_reset(ctx, id);
        }
        DialogResponse {
            inner: out.inner,
            rect: out.rect,
            opened: out.opened,
            closed: out.closed,
        }
    }
}

fn dialog_frame(t: &Tokens, chrome: DialogChrome, legacy: bool) -> Frame {
    let margin = match (chrome, legacy) {
        (DialogChrome::Bar, _) => Margin::ZERO,
        (DialogChrome::Padded, true) => Margin::same(t.spacing.s4 as i8),
        (DialogChrome::Padded, false) => Margin::same(t.spacing.s5 as i8),
    };
    if legacy {
        Frame::new()
            .fill(t.colors.popover)
            .stroke(Stroke::new(t.sizes.stroke, t.colors.border_strong))
            .corner_radius(t.radius.rounding_md())
            .inner_margin(margin)
            .shadow(t.elevation.lg)
    } else {
        surface_frame(t, Surface::Dialog).inner_margin(margin)
    }
}

/// What [`header`] left for the caller.
pub(crate) struct Header {
    /// Where the close button goes. It is drawn after the content, so it
    /// comes last in Tab order. `None` when there is no button.
    pub x_slot: Option<Rect>,
    /// The description label, for the surface's `described_by`.
    pub description: Option<Id>,
}

/// The layout for the end of a row: right-to-left in LTR, mirrored in RTL.
fn end_layout(ctx: &Context) -> Layout {
    if crate::theme::is_rtl(ctx) {
        Layout::left_to_right(Align::Center)
    } else {
        Layout::right_to_left(Align::Center)
    }
}

/// The padded header: the title and a reserved close-button slot on one
/// line, then the description.
pub(crate) fn header(
    ui: &mut Ui,
    t: &Tokens,
    title: &str,
    description: Option<&str>,
    close: bool,
) -> Header {
    let x_size = t.spacing.s5 + t.spacing.half;
    let rtl = crate::theme::is_rtl(ui.ctx());
    let draw_title = |ui: &mut Ui| {
        let r = ui.label(crate::theme::weight(
            RichText::new(title)
                .text_style(TextStyle::Name("h2".into()))
                .color(t.colors.foreground),
            t.typography.weight_semibold,
        ));
        if !title.is_empty() {
            crate::a11y::heading(&r, title, 2);
        }
    };
    let reserve = |ui: &mut Ui| {
        ui.with_layout(end_layout(ui.ctx()), |ui| {
            ui.allocate_exact_size(Vec2::splat(x_size), Sense::hover())
                .0
        })
        .inner
    };
    let x_slot = if rtl {
        ui.allocate_ui_with_layout(
            vec2(ui.available_width(), ui.spacing().interact_size.y),
            Layout::right_to_left(Align::Center),
            |ui| {
                draw_title(ui);
                close.then(|| reserve(ui))
            },
        )
        .inner
    } else {
        ui.horizontal(|ui| {
            draw_title(ui);
            close.then(|| reserve(ui))
        })
        .inner
    };
    let description = description.map(|text| {
        ui.add_space(t.spacing.s1);
        description_label(ui, t, text)
    });
    ui.add_space(t.spacing.s3);
    Header {
        x_slot,
        description: description.map(|r| r.id),
    }
}

fn description_label(ui: &mut Ui, t: &Tokens, text: &str) -> egui::Response {
    ui.label(
        RichText::new(text)
            .size(t.typography.label)
            .color(t.colors.muted_foreground),
    )
}

/// The [`DialogChrome::Bar`] title bar. Returns the slot for its close
/// button, which is drawn after the content so it comes last in Tab order.
pub(crate) fn title_bar(ui: &mut Ui, t: &Tokens, title: &str) -> Rect {
    let rtl = crate::theme::is_rtl(ui.ctx());
    let (rect, _) =
        ui.allocate_exact_size(vec2(ui.available_width(), t.spacing.s8), Sense::hover());
    let g = crate::theme::weighted_galley(
        ui,
        title,
        t.typography.body,
        t.typography.weight_semibold,
        t.colors.foreground,
    );
    let x = if rtl {
        rect.right() - t.spacing.s4_5 - g.size().x
    } else {
        rect.left() + t.spacing.s4_5
    };
    ui.painter().galley(
        pos2(x, rect.center().y - g.size().y / 2.0),
        g,
        t.colors.foreground,
    );
    let y = rect.bottom() - 0.5;
    ui.painter().hline(
        rect.left()..=rect.right(),
        y,
        Stroke::new(t.sizes.stroke, t.colors.border),
    );
    let inset = t.spacing.s3 + t.spacing.s3_5;
    let cx = if rtl {
        rect.left() + inset
    } else {
        rect.right() - inset
    };
    Rect::from_center_size(
        pos2(cx, rect.center().y),
        Vec2::splat(t.sizes.control_compact),
    )
}

/// The close button in `slot`. It is drawn after the content, so opening
/// the surface focuses the first content control and the button comes last
/// in Tab order. A click closes the surface through `ui.close()`.
pub(crate) fn close_button(ui: &mut Ui, slot: Rect, draw: impl FnOnce(&mut Ui) -> egui::Response) {
    let mut x_ui = ui.new_child(UiBuilder::new().max_rect(slot));
    let x = draw(&mut x_ui);
    x.widget_info(|| crate::a11y::labelled(egui::Role::Button, true, "Close"));
    if x.clicked() {
        ui.close();
    }
}

/// How [`body_and_footer`] sizes a body.
pub(crate) struct Body {
    /// Keys the scroll area and the footer's measured size.
    pub id: Id,
    /// The height the whole content may take.
    pub height: f32,
    /// The body grows to fill `height`, pinning the footer to the bottom.
    pub fill: bool,
    /// Stack the footer's buttons in a column.
    pub narrow: bool,
    /// Padding around the body and footer (the bar chrome has none of its own).
    pub inset: Margin,
}

fn footer_key(id: Id) -> Id {
    id.with("tokito_ui.footer_size")
}

/// The scrolling body and the footer under it. The body takes the room the
/// header and footer leave, so the header and footer stay put while it
/// scrolls.
pub(crate) fn body_and_footer<R>(
    ui: &mut Ui,
    t: &Tokens,
    spec: &Body,
    add: impl FnOnce(&mut Ui) -> R,
    footer: Option<Slot<'_>>,
) -> R {
    let footer_size = ui
        .data(|d| d.get_temp::<Vec2>(footer_key(spec.id)))
        .unwrap_or(Vec2::ZERO);
    let (gap, spacing) = if footer.is_some() {
        (t.spacing.s4, ui.spacing().item_spacing.y)
    } else {
        (0.0, 0.0)
    };
    let used = ui.min_rect().height();
    let room = (spec.height - used - footer_size.y - gap - spacing - spec.inset.sum().y).max(0.0);
    let result = Frame::new()
        .inner_margin(Margin {
            bottom: 0,
            ..spec.inset
        })
        .show(ui, |ui| {
            egui::ScrollArea::vertical()
                .id_salt(spec.id.with("tokito_ui.dialog_body"))
                .max_height(room)
                .min_scrolled_height(0.0)
                .auto_shrink([false, !spec.fill])
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    add(ui)
                })
                .inner
        })
        .inner;
    if let Some(add) = footer {
        ui.add_space(gap);
        footer_block(ui, t, spec, add);
    }
    result
}

/// The footer under a body: padded, measured for the next pass.
pub(crate) fn footer_block(ui: &mut Ui, t: &Tokens, spec: &Body, add: Slot<'_>) {
    let known = ui
        .data(|d| d.get_temp::<Vec2>(footer_key(spec.id)))
        .unwrap_or(Vec2::ZERO);
    let size = Frame::new()
        .inner_margin(Margin {
            top: 0,
            ..spec.inset
        })
        .show(ui, |ui| footer_row(ui, t, spec.id, spec.narrow, add))
        .response
        .rect
        .size();
    if known != size {
        ui.data_mut(|d| d.insert_temp(footer_key(spec.id), size));
        if (known - size).abs().max_elem() > 0.5 {
            ui.ctx().request_discard("dialog footer size changed");
        }
    }
}

/// Footer buttons, end-aligned in a row (stacked when `narrow`). The row's
/// width is measured, so the buttons keep their tab order and their visual
/// order.
fn footer_row(ui: &mut Ui, t: &Tokens, id: Id, narrow: bool, add: Slot<'_>) {
    ui.spacing_mut().item_spacing = Vec2::splat(t.spacing.s2);
    if narrow {
        ui.with_layout(Layout::top_down(Align::Center), |ui| add(ui));
        return;
    }
    let key = id.with("tokito_ui.footer_width");
    let known = ui.data(|d| d.get_temp::<f32>(key)).unwrap_or(0.0);
    let rtl = crate::theme::is_rtl(ui.ctx());
    let layout = if rtl {
        Layout::right_to_left(Align::Min)
    } else {
        Layout::left_to_right(Align::Min)
    };
    let width = ui.available_width();
    let used = ui
        .scope_builder(UiBuilder::new().layout(layout), |ui| {
            ui.add_space((width - known).max(0.0));
            ui.scope_builder(UiBuilder::new().layout(layout), |ui| add(ui))
                .response
                .rect
                .width()
        })
        .inner;
    if (used - known).abs() > 0.5 {
        ui.data_mut(|d| d.insert_temp(key, used));
        ui.ctx().request_discard("dialog footer width changed");
    }
}

#[derive(Clone, Copy, Default)]
struct Settled {
    done: bool,
    pass: u64,
}

/// Whether keyboard focus sits on a widget drawn in `ui`'s layer.
fn focus_in_layer(ui: &Ui) -> bool {
    let ctx = ui.ctx();
    ctx.memory(|m| m.focused())
        .and_then(|f| ctx.read_response(f))
        .is_some_and(|r| r.layer_id == ui.layer_id())
}

/// Start of the pass that draws a modal surface's content: while focus has
/// not yet landed inside the surface, clear it and, with `advance`, ask for
/// the next focusable widget. Egui draws a new surface in a sizing pass and
/// may redraw it, so a single request at the moment of opening can be
/// spent on a pass that is thrown away. Asking every pass until focus is
/// inside is robust to that. A request counts as landed only when focus is
/// seen inside at the start of a later pass, because a discarded pass drops
/// the focus it gave. Returns whether focus is still to be placed.
pub(crate) fn settle_focus_start(ui: &Ui, id: Id, advance: bool) -> bool {
    let ctx = ui.ctx();
    let key = id.with("tokito_ui.focus_settled");
    let now = ctx.cumulative_pass_nr();
    let mut st = ctx.data(|d| d.get_temp::<Settled>(key)).unwrap_or_default();
    if now.saturating_sub(st.pass) > 2 {
        st = Settled::default();
    }
    st.pass = now;
    st.done |= focus_in_layer(ui);
    ctx.data_mut(|d| d.insert_temp(key, st));
    if st.done {
        return false;
    }
    ctx.memory_mut(|m| {
        if let Some(f) = m.focused() {
            m.surrender_focus(f);
        }
        if advance {
            m.move_focus(egui::FocusDirection::Next);
        }
    });
    true
}

/// The engine's focus request for a surface whose `wanted` focus is placed by
/// [`settle_focus_start`] instead.
pub(crate) fn engine_focus(wanted: InitialFocus) -> InitialFocus {
    match wanted {
        InitialFocus::FirstFocusable => InitialFocus::None,
        other => other,
    }
}

/// Forget where focus landed once the surface is closed, so it is placed
/// again the next time it opens.
pub(crate) fn settle_focus_reset(ctx: &Context, id: Id) {
    ctx.data_mut(|d| d.remove_temp::<Settled>(id.with("tokito_ui.focus_settled")));
}
