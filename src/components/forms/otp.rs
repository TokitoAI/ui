//! A segmented one-time code editor: [`input_otp`].
//!
//! The code is one text edit, drawn as a row of boxes. Because it is one
//! editor, pasting, selection, cursor movement and screen readers work on the
//! whole code, not on six separate fields. Use it for verification codes and
//! short activation keys.
use super::Control;
use crate::{focus, keyboard, Tokens};
use egui::{Align, FontId, Frame, Response, Role, Stroke, TextBuffer, TextEdit, Ui};
use std::num::NonZeroUsize;

/// The characters an [`input_otp`] accepts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum OtpAlphabet {
    /// The ASCII digits 0 to 9. Digits from other scripts are dropped.
    AsciiDigits,
    /// ASCII letters and digits.
    AsciiAlphanumeric,
}
/// The options for [`input_otp`]: the control, code length, alphabet and
/// separators.
#[must_use]
#[non_exhaustive]
pub struct OtpOptions<'a> {
    /// Identity, name and state of the code field.
    pub control: Control<'a>,
    /// The number of characters in a full code, and of boxes drawn.
    pub length: NonZeroUsize,
    /// The characters the field accepts.
    pub alphabet: OtpAlphabet,
    /// Positions where a wider gap splits the boxes. `3` leaves a gap after
    /// the third box. Values of 0 or of `length` or more are ignored.
    pub separators_after: &'a [usize],
}
impl<'a> OtpOptions<'a> {
    /// Creates options for a code of `length` digits with no separators.
    pub fn new(control: Control<'a>, length: NonZeroUsize) -> Self {
        Self {
            control,
            length,
            alphabet: OtpAlphabet::AsciiDigits,
            separators_after: &[],
        }
    }
    /// Sets the characters the field accepts.
    pub fn alphabet(mut self, v: OtpAlphabet) -> Self {
        self.alphabet = v;
        self
    }
    /// Sets where the gaps between groups of boxes go.
    pub fn separators_after(mut self, v: &'a [usize]) -> Self {
        self.separators_after = v;
        self
    }
}
/// What [`input_otp`] reports for one frame.
#[must_use]
pub struct OtpResponse {
    /// The response of the underlying text edit.
    pub response: Response,
    /// True when the code text differs from what it was at the start of this
    /// frame.
    pub changed: bool,
    /// True when the code has exactly `length` characters, all in the
    /// alphabet.
    pub complete: bool,
    /// True on the frame Enter ends editing. It is false while an input
    /// method composition is active, for a disabled or read-only field, and
    /// when focus is lost any other way. Check `complete` too.
    pub submitted: bool,
    /// True on a frame where pasted or typed text held numeric characters
    /// that are not ASCII digits, such as Arabic-Indic digits. They are dropped; show a hint.
    pub non_ascii_digits: bool,
}
struct OtpBuffer<'a> {
    value: &'a mut String,
    opts: &'a OtpOptions<'a>,
    rejected: bool,
}
impl TextBuffer for OtpBuffer<'_> {
    fn as_str(&self) -> &str {
        self.value
    }
    fn is_mutable(&self) -> bool {
        !self.opts.control.read_only
    }
    fn insert_text(&mut self, text: &str, at: egui::text::CharIndex) -> usize {
        if !self.is_mutable() {
            return 0;
        }
        self.rejected |= text.chars().any(|c| c.is_numeric() && !c.is_ascii_digit());
        let filtered: String = text
            .chars()
            .filter(|c| match self.opts.alphabet {
                OtpAlphabet::AsciiDigits => c.is_ascii_digit(),
                OtpAlphabet::AsciiAlphanumeric => c.is_ascii_alphanumeric(),
            })
            .take(
                self.opts
                    .length
                    .get()
                    .saturating_sub(self.value.chars().count()),
            )
            .collect();
        self.value.insert_text(&filtered, at)
    }
    fn delete_char_range(&mut self, r: std::ops::Range<egui::text::CharIndex>) {
        if self.is_mutable() {
            self.value.delete_char_range(r);
        }
    }
    fn type_id(&self) -> std::any::TypeId {
        std::any::TypeId::of::<OtpBuffer<'static>>()
    }
}
/// Draws a one-time code editor and returns what changed. `value` holds the
/// code typed so far; it never grows past `length` characters and holds only
/// characters of the alphabet. Other characters are dropped as they are typed
/// or pasted, so a pasted code with spaces or dashes still fills the boxes.
///
/// The boxes share the width the control allows, and no box is wider than the
/// control is tall. Separators add a wider gap after chosen boxes.
///
/// # Keyboard
///
/// The whole code is one Tab stop and one text edit. Typing inserts at the
/// cursor, and editing keys are egui's own. Enter ends editing and sets
/// [`OtpResponse::submitted`]; while an IME composition is active Enter is
/// left to the input method. With `read_only` the code can be selected but not
/// changed.
///
/// # Accessibility
///
/// The role is `TextInput`, named by the control's name, with the code as its
/// value. It carries the description and the required, read-only, disabled
/// and invalid states. The boxes are painted only and are not separate nodes.
///
/// ```
/// # use tokito_ui::{components::*, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// let mut s = String::new();
/// let opts = OtpOptions::new(
///     Control::new(ui.scope_id().with("code"), "Verification code"),
///     6.try_into().unwrap(),
/// );
/// let state = input_otp(ui, &t, opts, &mut s);
/// if state.submitted && state.complete {
///     ui.label("Code entered");
/// }
/// # });
/// ```
pub fn input_otp(ui: &mut Ui, t: &Tokens, opts: OtpOptions<'_>, value: &mut String) -> OtpResponse {
    let c = opts.control;
    let count = opts.length.get();
    let height = c.size.height(t).max(t.sizes.target_size);
    let gap = t.spacing.s2;
    let font = FontId::monospace(t.typography.mono);
    let char_width = ui
        .painter()
        .layout_no_wrap("0".to_owned(), font.clone(), t.colors.foreground)
        .size()
        .x;
    let starts_group = |i: usize| i > 0 && i < count && opts.separators_after.contains(&i);
    let groups = opts
        .separators_after
        .iter()
        .copied()
        .filter(|&i| starts_group(i))
        .collect::<std::collections::BTreeSet<_>>();
    let gaps = groups.len() as f32 * gap;
    let available = c
        .width
        .unwrap_or_else(|| ui.available_width())
        .min(ui.available_width());
    let side = ((available - gaps) / count as f32).clamp(char_width, height.max(char_width));
    let width = side * count as f32 + gaps;
    let old = value.clone();
    let mut buf = OtpBuffer {
        value,
        opts: &opts,
        rejected: false,
    };
    let composing = keyboard::composing(ui.ctx());
    let (r, group_rect) = ui
        .add_enabled_ui(c.enabled, |ui| {
            // The galley and the painted cells use the same advance, keeping native
            // cursor placement, range selection and hit testing on one editor.
            let lead = ((side - char_width) / 2.0).max(0.0);
            let mut layout = |ui: &Ui, text: &dyn TextBuffer, _: f32| {
                let mut job = egui::text::LayoutJob::default();
                for (i, ch) in text.as_str().chars().enumerate() {
                    let before = if starts_group(i) {
                        gap
                    } else if i == 0 {
                        lead
                    } else {
                        0.0
                    };
                    job.append(
                        &ch.to_string(),
                        before,
                        egui::TextFormat {
                            font_id: font.clone(),
                            color: t.colors.foreground,
                            extra_letter_spacing: side - char_width,
                            ..Default::default()
                        },
                    );
                }
                if job.text.is_empty() {
                    job.append(
                        "",
                        0.0,
                        egui::TextFormat {
                            font_id: font.clone(),
                            ..Default::default()
                        },
                    );
                }
                ui.fonts_mut(|f| f.layout_job(job))
            };
            let size = egui::vec2(width, height);
            let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
            // Cells are laid out in groups: the boxes between two separators share one bordered
            // shape, so only the ends of a group are rounded and the boxes inside it are divided
            // by hairlines.
            let mut cells = Vec::with_capacity(count);
            let mut x = rect.left();
            for i in 0..count {
                if starts_group(i) {
                    x += gap;
                }
                cells.push(egui::Rect::from_min_size(
                    egui::pos2(x, rect.top()),
                    egui::vec2(side, height),
                ));
                x += side;
            }
            let mut groups: Vec<std::ops::Range<usize>> = Vec::new();
            let mut from = 0;
            for i in 1..=count {
                if i == count || starts_group(i) {
                    groups.push(from..i);
                    from = i;
                }
            }
            let radius = t.radius.rounding_sm();
            let stroke = Stroke::new(t.sizes.stroke, c.validation.border(t, t.colors.border));
            let bounds =
                |group: &std::ops::Range<usize>| cells[group.start].union(cells[group.end - 1]);
            for group in groups
                .iter()
                .filter(|g| bounds(g).left() <= ui.clip_rect().right())
            {
                ui.painter()
                    .rect_filled(bounds(group), radius, t.colors.card);
            }
            let selection = ui.painter().add(egui::Shape::Noop);
            for group in groups
                .iter()
                .filter(|g| bounds(g).left() <= ui.clip_rect().right())
            {
                ui.painter()
                    .rect_stroke(bounds(group), radius, stroke, egui::StrokeKind::Inside);
                for cell in &cells[group.start + 1..group.end] {
                    ui.painter().vline(
                        cell.left() + t.sizes.stroke / 2.0,
                        cell.y_range().shrink(t.sizes.stroke),
                        stroke,
                    );
                }
            }
            let caret = ui.visuals().text_cursor;
            let selection_fill = ui.visuals().selection.bg_fill;
            let mut child = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(rect)
                    .layout(egui::Layout::left_to_right(Align::Center)),
            );
            child.set_clip_rect(rect.intersect(ui.clip_rect()));
            // The editor's own caret and selection follow the letter-spaced galley, which is
            // not what a box row should show. Both are painted per cell instead.
            child.visuals_mut().text_cursor.stroke = Stroke::NONE;
            child.visuals_mut().selection.bg_fill = egui::Color32::TRANSPARENT;
            let response = child.add(
                keyboard::guard_enter(ui.ctx(), TextEdit::singleline(&mut buf))
                    .id(c.id)
                    .align(egui::Align2::LEFT_CENTER)
                    .frame(Frame::NONE)
                    .min_size(size)
                    .desired_width(width)
                    .layouter(&mut layout),
            );
            let range = response
                .has_focus()
                .then(|| TextEdit::load_state(ui.ctx(), c.id))
                .flatten()
                .and_then(|state| state.cursor.char_range());
            if let Some(range) = range {
                let [lo, hi] = [range.primary.index.0, range.secondary.index.0];
                let (lo, hi) = (lo.min(hi), lo.max(hi));
                let mut fills = Vec::new();
                let inner = (t.radius.sm - t.sizes.stroke).max(0.0) as u8;
                for group in &groups {
                    for i in group.clone().filter(|i| (lo..hi).contains(i)) {
                        let (first, last) = (i == group.start, i + 1 == group.end);
                        fills.push(egui::Shape::rect_filled(
                            cells[i].shrink(t.sizes.stroke),
                            egui::CornerRadius {
                                nw: if first { inner } else { 0 },
                                sw: if first { inner } else { 0 },
                                ne: if last { inner } else { 0 },
                                se: if last { inner } else { 0 },
                            },
                            selection_fill,
                        ));
                    }
                }
                ui.painter().set(selection, egui::Shape::Vec(fills));
                if lo == hi && ui.input(|i| i.focused) && !c.read_only {
                    let filled = buf.value.chars().count();
                    paint_caret(ui, t, &caret, &cells, (lo, filled), char_width, c.id);
                }
            }
            (response, rect)
        })
        .inner;
    let changed = *buf.value != old;
    let complete = buf.value.chars().count() == count
        && buf.value.chars().all(|ch| match opts.alphabet {
            OtpAlphabet::AsciiDigits => ch.is_ascii_digit(),
            OtpAlphabet::AsciiAlphanumeric => ch.is_ascii_alphanumeric(),
        });
    let submitted = !composing
        && c.enabled
        && !c.read_only
        && r.lost_focus()
        && ui.input(|i| i.key_pressed(egui::Key::Enter));
    c.decorate(ui, &r, Role::TextInput);
    focus::ring_at(ui, &r, group_rect);
    OtpResponse {
        response: r,
        changed,
        complete,
        submitted,
        non_ascii_digits: buf.rejected,
    }
}

/// Paints the blinking caret in the cell the cursor is in: centred in an empty cell, on the
/// leading edge of the character in an occupied one. A cursor after the last character of a
/// full code sits just past that character.
fn paint_caret(
    ui: &Ui,
    t: &Tokens,
    style: &egui::style::TextCursorStyle,
    cells: &[egui::Rect],
    (index, filled): (usize, usize),
    char_width: f32,
    id: egui::Id,
) {
    let Some(last) = cells.last() else { return };
    let (cell, x) = match cells.get(index) {
        Some(cell) if index < filled => (cell, cell.center().x - char_width / 2.0),
        Some(cell) => (cell, cell.center().x),
        None => (
            last,
            last.center().x + char_width / 2.0 + t.sizes.stroke_heavy,
        ),
    };
    let now = ui.input(|i| i.time);
    let memo = id.with("otp_caret_since");
    let since = ui.data_mut(|d| {
        let (seen, since) = d.get_temp::<(usize, f64)>(memo).unwrap_or((index, now));
        let since = if seen == index { since } else { now };
        d.insert_temp(memo, (index, since));
        since
    });
    let cycle = f64::from(style.on_duration + style.off_duration);
    let phase = ((now - since) % cycle) as f32;
    if style.blink {
        let wake = if phase < style.on_duration {
            style.on_duration - phase
        } else {
            style.on_duration + style.off_duration - phase
        };
        ui.request_repaint_after_secs(wake);
        if phase >= style.on_duration {
            return;
        }
    }
    let line = cell.y_range().shrink(t.spacing.s2);
    ui.painter().vline(x, line, style.stroke);
}
