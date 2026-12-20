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
use egui::scroll_area::ScrollBarVisibility;
use egui::{
    pos2, vec2, Align, Context, FontFamily, FontId, Frame, Id, Layout, Margin, Rect, RichText,
    Sense, Stroke, Ui, UiBuilder, Vec2,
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
    /// A title bar over a hairline, then the body inset by `s4_5` across and `s3` down, the
    /// same margins as the bar's description.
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

/// The words a dialog, sheet and drawer announce.
///
/// ```
/// use tokito_ui::components::overlays::DialogLabels;
/// let mut labels = DialogLabels::default();
/// labels.close = "Fermer".to_owned();
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct DialogLabels {
    /// The accessible name of the close button.
    pub close: String,
    /// The accessible name of an untitled sheet.
    pub sheet: String,
    /// The accessible name of an untitled drawer.
    pub drawer: String,
    /// The accessible name of a drawer's resize handle.
    pub resize_drawer: String,
}

impl Default for DialogLabels {
    fn default() -> Self {
        let s = |text: &str| text.to_owned();
        Self {
            close: s("Close"),
            sheet: s("Sheet"),
            drawer: s("Drawer"),
            resize_drawer: s("Resize drawer"),
        }
    }
}

/// A centred modal dialog: a title, an optional description, a scrolling
/// body and a footer of actions, over a dimmed backdrop.
///
/// It is an APG modal dialog. The background is inert, Tab stays inside, and
/// Escape or a press on the backdrop closes it (only the topmost overlay
/// reacts). Focus lands on the first control and returns to the trigger on
/// close. The dialog reports role `Dialog`, `modal`, and the title as its
/// name; the description is its accessible description. The close button
/// is named by [`DialogLabels::close`] ("Close") and sits last in Tab order.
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
    labels: DialogLabels,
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
            labels: DialogLabels::default(),
        }
    }

    /// The words the dialog announces. Defaults to English.
    pub fn labels(mut self, labels: DialogLabels) -> Self {
        self.labels = labels;
        self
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
            labels,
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
        .initial_focus(initial_focus)
        .close_reason(DismissReason::CloseButton)
        .show(ctx, t, &mut state, |ui| {
            let node = ui.unique_id();
            let result = match chrome {
                DialogChrome::Padded => {
                    let head = header(
                        ui,
                        t,
                        &title,
                        description.as_deref(),
                        if show_x {
                            CloseSlot::Button
                        } else {
                            CloseSlot::Reserved
                        },
                    );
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
                            footer_align: FooterAlign::End,
                        };
                        body_and_footer(ui, t, &spec, add, footer)
                    };
                    if let Some(slot) = head.x_slot {
                        let slot = reanchored(ui, slot, head.end);
                        close_button(ui, slot, &labels.close, |ui| {
                            icon_button(
                                ui,
                                t,
                                icons::ph::X,
                                close_side(t),
                                t.colors.subtle_foreground,
                            )
                        });
                    }
                    r
                }
                DialogChrome::Bar => {
                    let gap = std::mem::replace(&mut ui.spacing_mut().item_spacing.y, 0.0);
                    let (x_slot, bar_end) = title_bar(ui, t, &title);
                    ui.spacing_mut().item_spacing.y = gap;
                    if let Some(d) = description.as_deref() {
                        let r = ui.scope(|ui| {
                            ui.add_space(t.spacing.s3);
                            ui.with_layout(crate::theme::horizontal(ui.ctx(), Align::Min), |ui| {
                                ui.add_space(t.spacing.s4_5);
                                description_label(ui, t, d)
                            })
                            .inner
                        });
                        crate::a11y::set_described_by(ui.ctx(), node, r.inner.id);
                    }
                    let inset = Margin::symmetric(t.spacing.s4_5 as i8, t.spacing.s3 as i8);
                    let r = if legacy {
                        Frame::new().inner_margin(inset).show(ui, add).inner
                    } else {
                        let spec = Body {
                            id,
                            height: max_h,
                            fill: full,
                            narrow,
                            inset,
                            footer_align: FooterAlign::End,
                        };
                        body_and_footer(ui, t, &spec, add, footer)
                    };
                    if show_x {
                        let slot = reanchored(ui, x_slot, bar_end);
                        close_button(ui, slot, &labels.close, |ui| {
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
            .stroke(Stroke::new(t.sizes.stroke, t.colors.raised_edge()))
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
    /// The x of the end edge of the header row, which `x_slot` was anchored to.
    /// See [`reanchored`].
    pub end: f32,
    /// The description label, for the surface's `described_by`.
    pub description: Option<Id>,
}

/// The font of a dialog title: the `subtitle` size of the typography tokens,
/// proportional. It reads `t` directly, so a dialog draws without
/// [`theme::apply`](crate::theme::apply) having registered a named text style.
pub(crate) fn title_font(t: &Tokens) -> FontId {
    FontId::new(t.typography.subtitle, FontFamily::Proportional)
}

/// The side of a dialog's close button: the minimum hit target.
fn close_side(t: &Tokens) -> f32 {
    crate::focus::target(t, Vec2::splat(t.spacing.s5 + t.spacing.half)).x
}

/// `slot` moved to the end edge of `ui`'s content now, when the body made the dialog wider
/// than the row it was first anchored to, which ended at `end`.
/// Only the close button moves this pass. In RTL the title follows on the next
/// layout pass, when the wider body width is known.
fn reanchored(ui: &Ui, slot: Rect, end: f32) -> Rect {
    let content = ui.min_rect();
    let now = if crate::theme::is_rtl(ui.ctx()) {
        content.left().min(end)
    } else {
        content.right().max(end)
    };
    slot.translate(vec2(now - end, 0.0))
}

/// What a [`header`] reserves for a close button.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CloseSlot {
    /// A close button is drawn: the title row is as tall as its hit target.
    Button,
    /// No button, but the row is as tall as if there were one, so a surface that can be
    /// opened both ways keeps one title-to-description distance.
    Reserved,
    /// A surface that never has a button, like the drawer: the row is the title's height.
    Absent,
}

/// The padded header: the title and a reserved close-button slot on one
/// row, then the description.
///
/// The row is as tall as the close button's hit target with or without a
/// button, so the title and the description keep one distance. The slot is
/// centred on the middle of the title's capitals.
pub(crate) fn header(
    ui: &mut Ui,
    t: &Tokens,
    title: &str,
    description: Option<&str>,
    slot: CloseSlot,
) -> Header {
    let close = slot == CloseSlot::Button;
    let rtl = crate::theme::is_rtl(ui.ctx());
    let x_side = close_side(t);
    let title_w = (ui.available_width() - if close { x_side + t.spacing.s2 } else { 0.0 }).max(0.0);
    let mut job = egui::text::LayoutJob::single_section(
        title.to_owned(),
        crate::theme::text_format(
            t.typography.subtitle,
            t.colors.foreground,
            t.typography.weight_semibold,
        ),
    );
    job.wrap.max_width = title_w;
    let galley = ui.fonts_mut(|f| f.layout_job(job));
    let title_h = galley.size().y;
    let row_h = if slot == CloseSlot::Absent {
        title_h
    } else {
        title_h.max(x_side)
    };
    let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), row_h), Sense::hover());
    let top_left = pos2(
        if rtl {
            row.right() - title_w
        } else {
            row.left()
        },
        row.top() + (row_h - title_h) / 2.0,
    );
    let mut title_ui = ui.new_child(
        UiBuilder::new()
            .max_rect(Rect::from_min_size(top_left, vec2(title_w, title_h)))
            .layout(crate::theme::vertical(ui.ctx())),
    );
    let r = title_ui.label(crate::theme::weight(
        RichText::new(title)
            .font(title_font(t))
            .color(t.colors.foreground),
        t.typography.weight_semibold,
    ));
    if !title.is_empty() {
        crate::a11y::heading(&r, title, 2);
    }
    let end = if rtl { row.left() } else { row.right() };
    let x_slot = close.then(|| {
        let cx = if rtl {
            row.left() + x_side / 2.0
        } else {
            row.right() - x_side / 2.0
        };
        Rect::from_center_size(
            pos2(cx, crate::theme::cap_center_y(&galley, r.rect.min)),
            Vec2::splat(x_side),
        )
    });
    let description = description.map(|text| {
        ui.add_space(t.spacing.s1);
        ui.with_layout(crate::theme::vertical(ui.ctx()), |ui| {
            description_label(ui, t, text)
        })
        .inner
    });
    ui.add_space(t.spacing.s3);
    Header {
        x_slot,
        end,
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
/// button, which is drawn after the content so it comes last in Tab order,
/// and the x of the bar's end edge the slot is anchored to.
pub(crate) fn title_bar(ui: &mut Ui, t: &Tokens, title: &str) -> (Rect, f32) {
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
    let pos = pos2(x, rect.center().y - g.size().y / 2.0);
    let cap_y = crate::theme::cap_center_y(&g, pos);
    ui.painter().galley(pos, g, t.colors.foreground);
    let y = rect.bottom() - 0.5;
    ui.painter().hline(
        rect.left()..=rect.right(),
        y,
        Stroke::new(t.sizes.stroke, t.colors.surface_edge()),
    );
    let inset = t.spacing.s3 + t.spacing.s3_5;
    let cx = if rtl {
        rect.left() + inset
    } else {
        rect.right() - inset
    };
    let slot = Rect::from_center_size(pos2(cx, cap_y), Vec2::splat(t.sizes.control_compact));
    (slot, if rtl { rect.left() } else { rect.right() })
}

/// The close button in `slot`. It is drawn after the content, so opening
/// the surface focuses the first content control and the button comes last
/// in Tab order. A click closes the surface through `ui.close()`.
pub(crate) fn close_button(
    ui: &mut Ui,
    slot: Rect,
    label: &str,
    draw: impl FnOnce(&mut Ui) -> egui::Response,
) {
    let mut x_ui = ui.new_child(UiBuilder::new().max_rect(slot));
    let x = draw(&mut x_ui);
    x.widget_info(|| crate::a11y::labelled(egui::Role::Button, true, label));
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
    /// Where the footer's buttons sit in their row.
    pub footer_align: FooterAlign,
}

/// Where a footer's buttons sit in their row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FooterAlign {
    /// At the end edge. The default of every dialog, sheet and drawer.
    End,
    /// Centred, under a centred title: the small alert dialog.
    Center,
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
    // Measured from the cursor, not `min_rect`: an edge surface sets its
    // content's minimum height to the whole sheet or drawer, so `min_rect`
    // already spans it before the body is placed.
    let used = ui.cursor().min.y - ui.max_rect().min.y;
    let room = (spec.height - used - footer_size.y - gap - spacing - spec.inset.sum().y).max(0.0);
    // The scroll area clips to its own rect, which would cut the focus ring
    // of a control at the body's edge. Grow the clip by the ring's reach and
    // pull the frame in by as much, so the layout does not move.
    let ring = crate::focus::reach(t).ceil() as i8;
    // With a footer under it the footer pads the bottom. Without one the body does, or a bar
    // dialog's last control would sit on the frame's edge.
    let bottom = if footer.is_some() {
        -ring
    } else {
        spec.inset.bottom - ring
    };
    let result = Frame::new()
        .inner_margin(Margin {
            left: spec.inset.left - ring,
            right: spec.inset.right - ring,
            top: spec.inset.top - ring,
            bottom,
        })
        .show(ui, |ui| {
            // The area's own rectangle is the last frame's content size and
            // starts at egui's default area size, so the body would never
            // outgrow it. Lift that bound to the room the dialog really has.
            ui.set_max_height(room + 2.0 * f32::from(ring));
            egui::ScrollArea::vertical()
                .id_salt(spec.id.with("tokito_ui.dialog_body"))
                .content_margin(Margin::same(ring))
                .max_height(room + 2.0 * f32::from(ring))
                .min_scrolled_height(0.0)
                .auto_shrink([false, !spec.fill])
                .scroll_bar_visibility(ScrollBarVisibility::VisibleWhenNeeded)
                .show_themed(ui, t, |ui| {
                    ui.set_width(ui.available_width());
                    ui.with_layout(crate::theme::vertical(ui.ctx()), add).inner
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
        .show(ui, |ui| footer_row(ui, t, spec, add))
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

/// Footer buttons in a row (stacked, one width, when `narrow`), at the end edge or centred by
/// `spec.footer_align`. The row's width is measured, so the buttons keep their tab order and
/// their visual order.
fn footer_row(ui: &mut Ui, t: &Tokens, spec: &Body, add: Slot<'_>) {
    ui.spacing_mut().item_spacing = Vec2::splat(t.spacing.s2);
    if spec.narrow {
        ui.with_layout(Layout::top_down_justified(Align::Center), |ui| add(ui));
        return;
    }
    let key = spec.id.with("tokito_ui.footer_width");
    let known = ui.data(|d| d.get_temp::<Vec2>(key)).unwrap_or(Vec2::ZERO);
    let layout = crate::theme::horizontal(ui.ctx(), Align::Center);
    let width = ui.available_width();
    let free = (width - known.x).max(0.0);
    let lead = match spec.footer_align {
        FooterAlign::End => free,
        FooterAlign::Center => free / 2.0,
    };
    // A centred row spreads over all the room under it, so give it the height its buttons
    // had last frame.
    let row = Rect::from_min_size(
        ui.cursor().min,
        vec2(width, known.y.max(t.sizes.control_md)),
    );
    let used = ui
        .scope_builder(UiBuilder::new().max_rect(row).layout(layout), |ui| {
            ui.add_space(lead);
            ui.scope_builder(UiBuilder::new().layout(layout), |ui| add(ui))
                .response
                .rect
                .size()
        })
        .inner;
    if (used - known).abs().max_elem() > 0.5 {
        ui.data_mut(|d| d.insert_temp(key, used));
        ui.ctx().request_discard("dialog footer width changed");
    }
}
