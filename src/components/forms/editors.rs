//! Text editors: [`input`] for one line and [`textarea`] for several.
//!
//! Both wrap egui's `TextEdit`, so cursor movement, selection, clipboard,
//! undo and IME composition behave as in any egui text field. They take a
//! [`Control`](super::Control) for identity, name and state, and sit well
//! inside [`field`](fn@crate::components::field) or an [`input_group`](fn@crate::components::input_group).
//! Use [`input`] for names, secrets and search boxes, [`textarea`] for notes.
use super::{field::first_row_key, Control};
use crate::components::ScrollAreaExt as _;
use crate::{focus, keyboard, theme, Tokens};
use egui::{Frame, Response, RichText, Role, Stroke, TextBuffer, TextEdit, Ui};
use std::num::NonZeroUsize;

/// What an [`input`] is for. It changes the glyphs shown and the role
/// reported to assistive technology.
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum InputKind {
    /// Plain text. The default.
    #[default]
    Text,
    /// A secret such as a password: the characters are masked, and the field
    /// reports the `PasswordInput` role.
    Secret,
    /// A search box: a magnifier glyph is drawn at the start, and the field
    /// reports the `SearchInput` role.
    Search,
}
/// The options for [`input`]: the control, its kind, and the text around it.
#[must_use]
#[non_exhaustive]
pub struct InputOptions<'a> {
    /// Identity, name and state of the input.
    pub control: Control<'a>,
    /// What the input is for.
    pub kind: InputKind,
    /// Placeholder text shown while the input is empty.
    pub hint: &'a str,
    /// Passive text drawn inside the border before the edited text, such as a
    /// currency sign. Empty draws nothing.
    pub prefix: &'a str,
    /// Passive text drawn inside the border after the edited text, such as a
    /// unit. Empty draws nothing.
    pub suffix: &'a str,
}
impl<'a> InputOptions<'a> {
    /// Creates options for `control`: [`InputKind::Text`], no hint, no prefix
    /// and no suffix.
    pub fn new(control: Control<'a>) -> Self {
        Self {
            control,
            kind: InputKind::Text,
            hint: "",
            prefix: "",
            suffix: "",
        }
    }
    /// Sets what the input is for.
    pub fn kind(mut self, v: InputKind) -> Self {
        self.kind = v;
        self
    }
    /// Sets the placeholder text.
    pub fn hint(mut self, v: &'a str) -> Self {
        self.hint = v;
        self
    }
    /// Sets the text drawn before the edited text.
    pub fn prefix(mut self, v: &'a str) -> Self {
        self.prefix = v;
        self
    }
    /// Sets the text drawn after the edited text.
    pub fn suffix(mut self, v: &'a str) -> Self {
        self.suffix = v;
        self
    }
}
pub(super) fn frame(t: &Tokens, c: Control<'_>) -> Frame {
    if c.borderless {
        Frame::NONE
    } else {
        Frame::new()
            .corner_radius(t.radius.rounding_sm())
            .fill(t.colors.card)
            .stroke(Stroke::new(
                t.sizes.stroke,
                c.validation.border(t, t.colors.border),
            ))
            .inner_margin(egui::Margin::symmetric(
                t.spacing.s2 as i8,
                t.spacing.half as i8,
            ))
    }
}
/// The box around a [`textarea`]: the same border and fill as [`frame`], but padded `s2` on every
/// side so the first line does not hug the top edge.
fn textarea_frame(t: &Tokens, c: Control<'_>) -> Frame {
    if c.borderless {
        Frame::NONE
    } else {
        frame(t, c).inner_margin(egui::Margin::same(t.spacing.s2 as i8))
    }
}
/// Extra room, in points, to take from the bottom of a single-line field so its text sits on a
/// whole pixel. The editor centres its line box in the `room` its margins leave; when that leaves
/// half a pixel above the box the glyphs round down onto the next pixel row and read as low.
/// Taking one unit from the bottom moves the box up by half a pixel onto the grid.
pub(super) fn centring_nudge(ui: &Ui, room: f32) -> f32 {
    let font = egui::TextStyle::Body.resolve(ui.style());
    let line = ui
        .painter()
        .layout_no_wrap("H".to_owned(), font, egui::Color32::WHITE)
        .size()
        .y;
    let pixels = (room - line) / 2.0 * ui.ctx().pixels_per_point();
    f32::from((pixels.fract().abs() - 0.5).abs() < 1e-3)
}
/// How much a [`frame`] adds to the height of the editor inside it: the vertical margin and the
/// border on both sides.
pub(super) fn frame_padding_y(t: &Tokens) -> f32 {
    2.0 * (t.spacing.half + t.sizes.stroke)
}
fn hover_border(ui: &Ui, t: &Tokens, c: Control<'_>, r: &Response, rect: egui::Rect) {
    if c.borderless || matches!(c.validation, super::Validation::Invalid(_)) {
        return;
    }
    let hover = crate::motion::hover(ui, r.id.with("hover"), r.hovered() && r.enabled());
    if hover > 0.0 {
        ui.painter().rect_stroke(
            rect,
            t.radius.rounding_sm(),
            Stroke::new(
                t.sizes.stroke,
                crate::lerp_color(t.colors.border, t.colors.border_strong, hover),
            ),
            egui::StrokeKind::Inside,
        );
    }
}

fn text_buffer(
    value: &mut String,
    readonly: bool,
    edit: impl FnOnce(&mut dyn TextBuffer) -> Response,
) -> Response {
    if readonly {
        edit(&mut value.as_str())
    } else {
        edit(value)
    }
}
/// Draws a single-line text editor in a bordered box and returns the
/// `TextEdit` response. The box is as tall as [`Control::size`] and as wide as
/// [`Control::width`] allows.
///
/// With [`Validation::Invalid`](super::Validation::Invalid) the border turns
/// `destructive`. With `read_only` the text can be selected and copied but not
/// changed. [`InputKind`] picks plain, masked or search styling.
///
/// # Keyboard
///
/// Editing keys are egui's own. While an IME composition is active, Enter is
/// left to the input method and does not end editing.
///
/// # Accessibility
///
/// The role is `TextInput`, `PasswordInput` or `SearchInput` by kind. The name
/// is the control's name, or the visible label when drawn in a [`field`](fn@crate::components::field).
/// The node also reports the description, and the required, read-only,
/// disabled and invalid states. Outside a [`field`](fn@crate::components::field) the
/// validation message is appended to the description.
///
/// ```
/// # use tokito_ui::{components::*, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// let mut s = String::new();
/// input(
///     ui,
///     &t,
///     InputOptions::new(Control::new(ui.scope_id().with("search"), "Search"))
///         .kind(InputKind::Search),
///     &mut s,
/// );
/// # });
/// ```
pub fn input(ui: &mut Ui, t: &Tokens, opts: InputOptions<'_>, value: &mut String) -> Response {
    let c = opts.control;
    let size = c.dimensions(ui, t);
    let response = ui
        .add_enabled_ui(c.enabled, |ui| {
            text_buffer(value, c.read_only, |buf| {
                let mut surface = frame(t, c);
                let nudge = centring_nudge(ui, size.y - surface.total_margin().sum().y);
                surface.inner_margin.bottom =
                    surface.inner_margin.bottom.saturating_add(nudge as i8);
                let mut edit = keyboard::guard_enter(ui.ctx(), TextEdit::singleline(buf))
                    .id(c.id)
                    .frame(surface)
                    .hint_text(opts.hint)
                    .desired_width(size.x)
                    .min_size(size)
                    .align(if theme::is_rtl(ui.ctx()) {
                        egui::Align2::RIGHT_CENTER
                    } else {
                        egui::Align2::LEFT_CENTER
                    })
                    .password(opts.kind == InputKind::Secret)
                    .clip_text(true);
                let rtl = theme::is_rtl(ui.ctx());
                if opts.kind == InputKind::Search {
                    let glyph = RichText::new(crate::icons::ph::MAGNIFYING_GLASS)
                        .font(crate::icons::font(t.sizes.icon_sm));
                    edit = if rtl {
                        edit.suffix(glyph)
                    } else {
                        edit.prefix(glyph)
                    };
                }
                if !opts.prefix.is_empty() {
                    edit = if rtl {
                        edit.suffix(opts.prefix.to_owned())
                    } else {
                        edit.prefix(opts.prefix.to_owned())
                    };
                }
                if !opts.suffix.is_empty() {
                    edit = if rtl {
                        edit.prefix(opts.suffix.to_owned())
                    } else {
                        edit.suffix(opts.suffix.to_owned())
                    };
                }
                ui.add(edit)
            })
        })
        .inner;
    hover_border(ui, t, c, &response, response.rect);
    c.decorate(
        ui,
        &response,
        match opts.kind {
            InputKind::Text => Role::TextInput,
            InputKind::Secret => Role::PasswordInput,
            InputKind::Search => Role::SearchInput,
        },
    );
    focus::ring(ui, &response);
    response
}

/// How tall a [`textarea`] is, counted in rows of body text.
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
pub enum TextareaHeight {
    /// Always this many rows. Longer text scrolls.
    Fixed(NonZeroUsize),
    /// Grows with the wrapped text from `min` rows up to `max` rows, then
    /// scrolls. It is never shorter than the control's own height.
    Auto {
        /// The fewest rows to show.
        min: NonZeroUsize,
        /// The most rows to show before scrolling.
        max: NonZeroUsize,
    },
}
/// The options for [`textarea`]: the control, its height and a hint.
#[must_use]
#[non_exhaustive]
pub struct TextareaOptions<'a> {
    /// Identity, name and state of the textarea.
    pub control: Control<'a>,
    /// How tall the textarea is.
    pub height: TextareaHeight,
    /// Placeholder text shown while the textarea is empty.
    pub hint: &'a str,
}
impl<'a> TextareaOptions<'a> {
    /// Creates options for `control`: [`TextareaHeight::Auto`] from 2 to 8
    /// rows, and no hint.
    pub fn new(control: Control<'a>) -> Self {
        Self {
            control,
            height: TextareaHeight::Auto {
                min: NonZeroUsize::new(2).unwrap(),
                max: NonZeroUsize::new(8).unwrap(),
            },
            hint: "",
        }
    }
    /// Sets how tall the textarea is.
    pub fn height(mut self, v: TextareaHeight) -> Self {
        self.height = v;
        self
    }
    /// Sets the placeholder text.
    pub fn hint(mut self, v: &'a str) -> Self {
        self.hint = v;
        self
    }
}
/// Draws a multiline text editor in a bordered box and returns the `TextEdit`
/// response. By default it grows with its wrapped text and scrolls once it
/// reaches its row cap; see [`TextareaHeight`].
///
/// Enter inserts a new line. With `read_only` the text can be selected and
/// copied but not changed. Invalid validation turns the border `destructive`.
///
/// # Accessibility
///
/// The role is `MultilineTextInput`. The node carries the control's name and
/// description and the required, read-only, disabled and invalid states, as
/// for [`input`].
///
/// ```
/// # use tokito_ui::{components::*, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// let mut s = String::new();
/// textarea(
///     ui,
///     &t,
///     TextareaOptions::new(Control::new(ui.scope_id().with("notes"), "Notes")),
///     &mut s,
/// );
/// # });
/// ```
pub fn textarea(
    ui: &mut Ui,
    t: &Tokens,
    opts: TextareaOptions<'_>,
    value: &mut String,
) -> Response {
    let c = opts.control;
    let outer = textarea_frame(t, c);
    let width = (c.dimensions(ui, t).x - outer.total_margin().sum().x).max(t.sizes.target_size);
    let font = egui::TextStyle::Body.resolve(ui.style());
    let line = ui.text_style_height(&egui::TextStyle::Body);
    let galley = ui
        .painter()
        .layout(value.clone(), font, t.colors.foreground, width);
    let height = match opts.height {
        TextareaHeight::Fixed(n) => line * n.get() as f32,
        TextareaHeight::Auto { min, max } => galley
            .size()
            .y
            .clamp(line * min.get() as f32, line * max.max(min).get() as f32)
            .max(c.size.height(t)),
    };
    let rtl = theme::is_rtl(ui.ctx());
    let first_row = outer.total_margin().sum().y + line;
    let key = first_row_key(c.id);
    if ui.data(|d| d.get_temp::<f32>(key)) != Some(first_row) {
        ui.data_mut(|d| d.insert_temp(key, first_row));
        ui.request_repaint();
    }
    let body = ui
        .add_enabled_ui(c.enabled, |ui| {
            outer.show(ui, |ui| {
                ui.set_width(width);
                egui::ScrollArea::vertical()
                    .id_salt(c.id.with("scroll"))
                    .max_height(height)
                    .min_scrolled_height(height)
                    .auto_shrink([false, false])
                    .show_themed(ui, t, |ui| {
                        ui.set_width(width);
                        text_buffer(value, c.read_only, |buf| {
                            let mut edit = TextEdit::multiline(buf)
                                .id(c.id)
                                .desired_rows(1)
                                .desired_width(width)
                                .frame(Frame::NONE)
                                .margin(0)
                                .hint_text(opts.hint)
                                .min_size(egui::vec2(width, height));
                            if rtl {
                                edit = edit.align(egui::Align2::RIGHT_TOP);
                            }
                            ui.add(edit)
                        })
                    })
                    .inner
            })
        })
        .inner;
    let r = body.inner;
    hover_border(ui, t, c, &r, body.response.rect);
    c.decorate(ui, &r, Role::MultilineTextInput);
    focus::ring_at(ui, &r, body.response.rect);
    r
}
