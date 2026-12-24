//! Whole-number editors: [`number_input`] for a compact cell and
//! [`number_field`] for a form control.
//!
//! Both edit a private text buffer and report a value only when the user
//! commits it, so a caller can save on commit without a write per keystroke.
//! Values are `u64` and clamp to a range. Use [`number_field`] in a
//! [`field`](fn@crate::components::field) or with a step; use [`number_input`]
//! for a quantity cell in a table or a small toolbar setting.
use crate::lerp_color;
use crate::tokens::Tokens;
use egui::{vec2, Align, Color32, Layout, Response, Sense, Stroke, Ui, UiBuilder};
use std::hash::Hash;

/// Result of a [`number_input`] frame.
#[must_use]
pub struct NumberInputResponse {
    /// The inner text edit's response (focus and hover; attach tooltips here).
    pub response: Response,
    /// `Some(new)` on the frame the user commits a changed value: Enter,
    /// focus loss, a pause in typing, or (for [`number_field`]) a step key.
    /// `None` while editing, on Escape (which reverts), and when the committed
    /// value equals the current one.
    pub committed: Option<u64>,
}

/// Look of a [`number_input`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum NumberInputStyle {
    /// Reads as plain text until hovered / focused: an editable table cell
    /// (a BOM line quantity). 28 pt tall.
    Inline,
    /// An always-bordered form field: a toolbar setting ("Boards").
    /// 34 pt tall, the height of [`search_field`](crate::components::search_field) / [`text_input`](crate::components::text_input) and a
    /// toolbar's 34 pt buttons, so it lines up in a [`toolbar`](crate::components::toolbar) row.
    Field,
}

/// Draws a compact, right-aligned integer field for inline table editing (a BOM
/// quantity) or a small toolbar setting, per [`NumberInputStyle`].
///
/// It edits a private text buffer while focused and only reports a value
/// when the user **commits**: Enter, clicking away, or a short pause
/// with no further keystrokes. A caller can persist on commit without
/// per-keystroke writes or a separate Save button. Escape reverts.
/// Non-digits are ignored; the committed value is clamped to `min..=max`.
///
/// The debounced auto-commit exists because blur alone isn't a reliable
/// signal: a host that stops rendering this widget (e.g. switching away
/// from the tab/page it lives on) never produces a `lost_focus` event, so a
/// typed-but-uncommitted value used to simply vanish. After a short pause
/// (`t.motion.number_input_debounce`) of no new keystrokes it
/// commits anyway, while the widget is still being drawn; it cannot fire
/// once the host stops calling this function, so a switch within the
/// debounce window can still lose a very recent keystroke, but every other
/// case now survives.
///
/// `id_source` must be stable and unique per row (e.g. `("bom_qty",
/// line_id)`): the edit buffer is keyed off it. `label` is the accessible
/// name, such as "Quantity" or "Boards". It is not drawn, so name what the
/// number counts. `width` is in points. The field takes at most 9 digits.
///
/// # Keyboard
///
/// Editing keys are egui's own. Enter or Tab commits, as does clicking away or
/// pausing. Escape drops digits that were not committed yet. There is no step key: use
/// [`number_field`] for Up and Down.
///
/// # Accessibility
///
/// The role is `NumberInput`, named by `label`, with the range as its
/// minimum and maximum, and the typed number as its value. For a visible
/// label, a description and validation use [`number_field`].
///
/// ```
/// # use tokito_ui::{components::*, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// let mut boards = 1;
/// let edit = number_input(
///     ui,
///     &t,
///     "boards",
///     "Boards",
///     boards,
///     1,
///     100,
///     t.sizes.menu_min_width,
///     NumberInputStyle::Field,
/// );
/// if let Some(value) = edit.committed {
///     boards = value;
/// }
/// # });
/// ```
pub fn number_input(
    ui: &mut Ui,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    label: &str,
    value: u64,
    min: u64,
    max: u64,
    width: f32,
    style: NumberInputStyle,
) -> NumberInputResponse {
    let height = match style {
        NumberInputStyle::Inline => t.sizes.control_compact,
        NumberInputStyle::Field => t.sizes.control_md,
    };
    integer_editor(
        ui,
        t,
        egui::Id::unique(id_source),
        label,
        value,
        min,
        max,
        width,
        style,
        height,
        9,
        false,
        super::Validation::Unchecked,
        None,
    )
}

fn integer_editor(
    ui: &mut Ui,
    t: &Tokens,
    id: egui::Id,
    name: &str,
    value: u64,
    min: u64,
    max: u64,
    width: f32,
    style: NumberInputStyle,
    height: f32,
    limit: usize,
    readonly: bool,
    validation: super::Validation<'_>,
    step: Option<u64>,
) -> NumberInputResponse {
    let buf_id = id.with("number_input_buf");
    let last_edit_id = id.with("number_input_last_edit");
    let last_committed_id = id.with("number_input_committed_buf");
    // Dirty: the user changed the text since focus or since the last commit.
    let dirty_id = id.with("number_input_dirty");
    let (rect, frame_resp) =
        ui.allocate_exact_size(crate::focus::target(t, vec2(width, height)), Sense::hover());
    let focused = ui.memory(|m| m.has_focus(id));
    let hv = crate::motion::hover(ui, id.with("hover"), frame_resp.hovered() || focused);

    // A focused field keeps its private buffer only while the user has an
    // uncommitted edit in it; otherwise it follows `value`.
    let dirty = ui.data(|d| d.get_temp::<bool>(dirty_id)).unwrap_or(false);
    let mut buf: String = if !readonly && (focused || ui.memory(|m| m.had_focus_last_frame(id))) {
        if dirty {
            ui.data(|d| d.get_temp::<String>(buf_id))
                .unwrap_or_else(|| value.to_string())
        } else {
            let current = value.to_string();
            ui.data_mut(|d| {
                d.insert_temp(buf_id, current.clone());
                d.insert_temp(last_committed_id, current.clone());
            });
            current
        }
    } else {
        value.to_string()
    };

    let (fill, border) = match style {
        NumberInputStyle::Inline => (
            lerp_color(Color32::TRANSPARENT, t.colors.popover, hv),
            lerp_color(Color32::TRANSPARENT, t.colors.border_strong, hv),
        ),
        NumberInputStyle::Field => (
            t.colors.card,
            lerp_color(t.colors.border, t.colors.border_strong, hv),
        ),
    };
    if fill.a() > 0 {
        ui.painter().rect_filled(rect, t.radius.rounding_sm(), fill);
    }
    ui.painter().rect_stroke(
        rect,
        t.radius.rounding_sm(),
        Stroke::new(t.sizes.stroke, validation.border(t, border)),
        egui::StrokeKind::Inside,
    );
    let mut edit_rect = rect.shrink2(vec2(t.spacing.s2, 0.0));
    edit_rect.max.y -= super::editors::centring_nudge(ui, edit_rect.height());
    let mut edit_ui = ui.new_child(
        UiBuilder::new()
            .max_rect(edit_rect)
            .layout(Layout::right_to_left(Align::Center)),
    );
    // The text is laid out inside `edit_rect`, but the caret at its end needs room beyond it.
    edit_ui.set_clip_rect(rect.shrink(t.sizes.stroke).intersect(ui.clip_rect()));
    let mut immutable = buf.as_str();
    let edit_buffer: &mut dyn egui::TextBuffer = if readonly { &mut immutable } else { &mut buf };
    let response = edit_ui.add(
        crate::keyboard::guard_enter(ui.ctx(), egui::TextEdit::singleline(edit_buffer))
            .clip_text(true)
            .id(id)
            .frame(egui::Frame::NONE)
            .align(egui::Align2::RIGHT_CENTER)
            .char_limit(limit)
            .desired_width(edit_rect.width()),
    );
    crate::a11y::node(&response, |node| {
        node.set_role(egui::Role::NumberInput);
        node.set_label(crate::a11y::name(name));
        node.set_min_numeric_value(min as f64);
        node.set_max_numeric_value(max as f64);
        if let Ok(number) = buf.parse::<u64>() {
            node.set_numeric_value(number as f64);
        }
    });
    crate::focus::ring_at(ui, &response, rect);
    buf.retain(|c| c.is_ascii_digit());

    if readonly || !ui.is_enabled() {
        ui.data_mut(|d| {
            d.remove::<String>(buf_id);
            d.remove::<f64>(last_edit_id);
            d.remove::<String>(last_committed_id);
            d.remove::<bool>(dirty_id);
        });
        return NumberInputResponse {
            response,
            committed: None,
        };
    }
    if let Some(step) = step {
        use egui::accesskit::{Action, ActionData};
        crate::a11y::node(&response, |n| {
            n.set_numeric_value_step(step as f64);
            n.add_action(Action::Increment);
            n.add_action(Action::Decrement);
            n.add_action(Action::SetValue);
        });
        let base = buf.parse::<u64>().unwrap_or(value);
        let next = ui.input(|input| {
            for a in input.accesskit_action_requests(id, Action::SetValue) {
                match &a.data {
                    Some(ActionData::NumericValue(n)) if n.is_finite() => return Some(*n as u64),
                    Some(ActionData::Value(text)) => return text.parse::<u64>().ok(),
                    _ => {}
                }
            }
            let inc = input.num_accesskit_action_requests(id, Action::Increment);
            let dec = input.num_accesskit_action_requests(id, Action::Decrement);
            if focused && input.key_pressed(egui::Key::Home) {
                Some(min)
            } else if focused && input.key_pressed(egui::Key::End) {
                Some(max)
            } else if inc > 0 || focused && input.key_pressed(egui::Key::ArrowUp) {
                Some(base.saturating_add(step))
            } else if dec > 0 || focused && input.key_pressed(egui::Key::ArrowDown) {
                Some(base.saturating_sub(step))
            } else {
                None
            }
        });
        if let Some(next) = next.map(|v| v.clamp(min, max)) {
            let editing = response.has_focus();
            ui.data_mut(|d| {
                if editing {
                    d.insert_temp(buf_id, next.to_string());
                    d.insert_temp(last_committed_id, next.to_string());
                } else {
                    d.remove::<String>(buf_id);
                    d.remove::<String>(last_committed_id);
                }
                d.remove::<f64>(last_edit_id);
                d.remove::<bool>(dirty_id);
            });
            return NumberInputResponse {
                response,
                committed: (next != value).then_some(next),
            };
        }
    }
    let mut committed = None;
    if response.gained_focus() {
        ui.data_mut(|d| d.remove::<bool>(dirty_id));
    }
    if response.changed() {
        ui.data_mut(|d| d.insert_temp(dirty_id, true));
    }
    if response.lost_focus() {
        let escaped = ui.input(|i| i.key_pressed(egui::Key::Escape));
        if !escaped {
            if let Ok(parsed) = buf.parse::<u64>() {
                let parsed = parsed.clamp(min, max);
                if parsed != value {
                    committed = Some(parsed);
                }
            }
        }
        ui.data_mut(|d| {
            d.remove::<String>(buf_id);
            d.remove::<f64>(last_edit_id);
            d.remove::<String>(last_committed_id);
            d.remove::<bool>(dirty_id);
        });
    } else if response.has_focus() {
        let now = ui.input(|i| i.time);
        if response.changed() {
            ui.data_mut(|d| d.insert_temp(last_edit_id, now));
        }
        ui.data_mut(|d| d.insert_temp(buf_id, buf.clone()));

        let last_edit: f64 = ui.data(|d| d.get_temp(last_edit_id)).unwrap_or(now);
        let already_committed: String = ui
            .data(|d| d.get_temp::<String>(last_committed_id))
            .unwrap_or_default();
        let elapsed = (now - last_edit).max(0.0);
        let debounce = t.motion.number_input_debounce.as_secs_f64();
        if elapsed >= debounce && buf != already_committed {
            // Text that is no number yet (cleared, about to be retyped) stays
            // an edit in progress: the field keeps it rather than following
            // `value`.
            let parses = if let Ok(parsed) = buf.parse::<u64>() {
                let parsed = parsed.clamp(min, max);
                if parsed != value {
                    committed = Some(parsed);
                }
                true
            } else {
                false
            };
            ui.data_mut(|d| {
                d.insert_temp(last_committed_id, buf);
                if parses {
                    d.remove::<bool>(dirty_id);
                }
            });
        } else if elapsed < debounce && buf != already_committed {
            // A focused `TextEdit` already repaints for cursor blink, but
            // don't depend on that happening to land this check: ask
            // explicitly for a repaint right when the debounce window ends.
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_secs_f64(
                    (debounce - elapsed).max(0.0),
                ));
        }
    }
    NumberInputResponse {
        response,
        committed,
    }
}

/// The options for [`number_field`]: the control, its range, look and step.
#[must_use]
#[non_exhaustive]
pub struct NumberOptions<'a> {
    /// Identity, name and state of the field.
    pub control: super::Control<'a>,
    /// The smallest and largest value the field accepts. Committed values are
    /// clamped into it. If the start is above the end the field is disabled
    /// and marked invalid.
    pub limits: std::ops::RangeInclusive<u64>,
    /// How the field looks.
    pub style: NumberInputStyle,
    /// How much Up, Down and assistive-technology increments change the value.
    pub step: std::num::NonZeroU64,
}
impl<'a> NumberOptions<'a> {
    /// Creates options for `control` with `limits`, [`NumberInputStyle::Field`]
    /// and a step of 1.
    pub fn new(control: super::Control<'a>, limits: std::ops::RangeInclusive<u64>) -> Self {
        Self {
            control,
            limits,
            style: NumberInputStyle::Field,
            step: std::num::NonZeroU64::MIN,
        }
    }
    /// Sets how the field looks.
    pub fn style(mut self, value: NumberInputStyle) -> Self {
        self.style = value;
        self
    }
    /// Sets the amount one step changes the value by.
    pub fn step(mut self, value: std::num::NonZeroU64) -> Self {
        self.step = value;
        self
    }
}
/// Draws a named integer editor and returns a value only when the user
/// commits. The box is as tall as [`Control::size`](super::Control::size) and
/// takes its width from the control. `value` is the caller's current number.
///
/// Typed digits are held in a buffer and committed by the rules of
/// [`number_input`]. Step keys commit at once and clamp to the range. With
/// `read_only` the number is shown but cannot be edited.
///
/// # Keyboard
///
/// - Up and Down add or subtract the step.
/// - Home and End jump to the minimum and maximum.
/// - Enter or Tab commits typed digits; Escape reverts them.
///
/// # Accessibility
///
/// The role is `SpinButton`, named by the control's name, with the range as
/// minimum and maximum, the typed number as the value and the step as the
/// value step. While editable it offers the increment, decrement and
/// set-value actions. It also carries the description and the required, read-only, disabled and invalid
/// states.
///
/// ```
/// # use tokito_ui::{components::*, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// let mut v = 1;
/// let options = NumberOptions::new(
///     Control::new(ui.scope_id().with("boards"), "Boards"),
///     1..=100,
/// );
/// if let Some(next) = number_field(ui, &t, options, v).committed {
///     v = next;
/// }
/// # });
/// ```
pub fn number_field(
    ui: &mut Ui,
    t: &Tokens,
    opts: NumberOptions<'_>,
    value: u64,
) -> NumberInputResponse {
    let c = opts.control;
    let (min, max) = opts.limits.into_inner();
    let valid = min <= max;
    let mut result = ui
        .add_enabled_ui(c.enabled && valid, |ui| {
            integer_editor(
                ui,
                t,
                c.id,
                c.name,
                value,
                min,
                max.max(min),
                c.dimensions(ui, t).x,
                opts.style,
                c.size.height(t),
                usize::MAX,
                c.read_only,
                c.validation,
                Some(opts.step.get()),
            )
        })
        .inner;
    c.decorate(ui, &result.response, egui::Role::SpinButton);
    if !valid {
        crate::a11y::invalid(&result.response);
        result.committed = None;
    }
    result
}
