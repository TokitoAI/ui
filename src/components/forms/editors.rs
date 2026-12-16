//! Text-based controls using egui's editor and native editing commands.
use super::Control;
use crate::{focus, keyboard, theme, Tokens};
use egui::{Frame, Response, RichText, Role, Stroke, TextBuffer, TextEdit, Ui};
use std::num::NonZeroUsize;

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum InputKind {
    #[default]
    Text,
    Secret,
    Search,
}
#[must_use]
#[non_exhaustive]
pub struct InputOptions<'a> {
    pub control: Control<'a>,
    pub kind: InputKind,
    pub hint: &'a str,
    pub prefix: &'a str,
    pub suffix: &'a str,
}
impl<'a> InputOptions<'a> {
    pub fn new(control: Control<'a>) -> Self {
        Self {
            control,
            kind: InputKind::Text,
            hint: "",
            prefix: "",
            suffix: "",
        }
    }
    pub fn kind(mut self, v: InputKind) -> Self {
        self.kind = v;
        self
    }
    pub fn hint(mut self, v: &'a str) -> Self {
        self.hint = v;
        self
    }
    pub fn prefix(mut self, v: &'a str) -> Self {
        self.prefix = v;
        self
    }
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
/// Single-line editor with text, masked-secret and search variants.
/// ```
/// # use tokito_ui::{components::*, Tokens};
/// # fn draw(ui: &mut egui::Ui, t: &Tokens, s: &mut String) {
/// input(
///     ui,
///     t,
///     InputOptions::new(Control::new(ui.scope_id().with("search"), "Search"))
///         .kind(InputKind::Search),
///     s,
/// );
/// # }
/// ```
pub fn input(ui: &mut Ui, t: &Tokens, opts: InputOptions<'_>, value: &mut String) -> Response {
    let c = opts.control;
    let size = c.dimensions(ui, t);
    let response = ui
        .add_enabled_ui(c.enabled, |ui| {
            text_buffer(value, c.read_only, |buf| {
                let mut edit = keyboard::guard_enter(ui.ctx(), TextEdit::singleline(buf))
                    .id(c.id)
                    .frame(frame(t, c))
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

#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
pub enum TextareaHeight {
    Fixed(NonZeroUsize),
    Auto {
        min: NonZeroUsize,
        max: NonZeroUsize,
    },
}
#[must_use]
#[non_exhaustive]
pub struct TextareaOptions<'a> {
    pub control: Control<'a>,
    pub height: TextareaHeight,
    pub hint: &'a str,
}
impl<'a> TextareaOptions<'a> {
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
    pub fn height(mut self, v: TextareaHeight) -> Self {
        self.height = v;
        self
    }
    pub fn hint(mut self, v: &'a str) -> Self {
        self.hint = v;
        self
    }
}
/// Multiline editor that grows to its wrapped contents and scrolls at its row cap.
/// ```
/// # use tokito_ui::{components::*, Tokens};
/// # fn draw(ui: &mut egui::Ui, t: &Tokens, s: &mut String) {
/// textarea(
///     ui,
///     t,
///     TextareaOptions::new(Control::new(ui.scope_id().with("notes"), "Notes")),
///     s,
/// );
/// # }
/// ```
pub fn textarea(
    ui: &mut Ui,
    t: &Tokens,
    opts: TextareaOptions<'_>,
    value: &mut String,
) -> Response {
    let c = opts.control;
    let outer = frame(t, c);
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
    let body = outer.show(ui, |ui| {
        ui.set_width(width);
        ui.add_enabled_ui(c.enabled, |ui| {
            egui::ScrollArea::vertical()
                .id_salt(c.id.with("scroll"))
                .max_height(height)
                .min_scrolled_height(height)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.set_width(width);
                    text_buffer(value, c.read_only, |buf| {
                        ui.add(
                            TextEdit::multiline(buf)
                                .id(c.id)
                                .desired_rows(1)
                                .desired_width(width)
                                .frame(Frame::NONE)
                                .margin(0)
                                .hint_text(opts.hint)
                                .min_size(egui::vec2(width, height)),
                        )
                    })
                })
                .inner
        })
        .inner
    });
    let r = body.inner;
    hover_border(ui, t, c, &r, body.response.rect);
    c.decorate(ui, &r, Role::MultilineTextInput);
    focus::ring_at(ui, &r, body.response.rect);
    r
}
