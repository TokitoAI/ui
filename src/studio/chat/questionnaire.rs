//! The questionnaire: a card that asks the reader one question at a time.
//!
//! Reach for [`Questionnaire`] when the assistant needs several answers
//! before it can go on. Describe the questions with [`QuestionnaireItem`],
//! keep the reader's progress in a [`QuestionnaireState`], and read the
//! answers from [`QuestionnaireResponse::submitted`].

use super::shimmer::{one_line, wrapped};
use crate::components::{text_button_sized, ButtonKind, ButtonSize};
use crate::studio::labels::{fill, StudioLabels};
use crate::studio::roving::TabStop;
use crate::tokens::Tokens;
use crate::{icons, lerp_color};
use egui::{
    pos2, vec2, Align, Id, Key, Layout, Modifiers, Rect, Response, Role, Sense, Stroke, Ui,
};
use std::collections::{BTreeMap, BTreeSet};
use std::hash::Hash;

/// How a [`Questionnaire`] assigns keys to answers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum QuestionnaireShortcuts {
    /// No answer keys. This is the default.
    #[default]
    None,
    /// A to Z, in choice order. Disabled choices are skipped.
    Letters,
    /// 1 to 9, in choice order. Disabled choices are skipped.
    Numbers,
}

/// Whether an item has an answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ItemStatus {
    /// Nothing has been chosen or written, and the item was not skipped.
    Unanswered,
    /// The item has an answer.
    Answered,
    /// An optional item the reader chose to leave empty.
    Skipped,
}

/// One answer. A skipped item has none.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum Answer {
    /// The value of the chosen fixed answer.
    Single(String),
    /// The values of the chosen fixed answers.
    Multiple(Vec<String>),
    /// Text the reader wrote instead.
    Freeform(String),
}

impl Answer {
    fn is_empty(&self) -> bool {
        match self {
            Self::Single(s) => s.is_empty(),
            Self::Multiple(v) => v.is_empty(),
            Self::Freeform(s) => s.trim().is_empty(),
        }
    }
}

#[derive(Clone, Debug)]
struct Choice<'a> {
    value: &'a str,
    label: &'a str,
    description: Option<&'a str>,
    disabled: bool,
}

/// One question.
#[must_use]
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct QuestionnaireItem<'a> {
    name: &'a str,
    prompt: &'a str,
    description: Option<&'a str>,
    choices: Vec<Choice<'a>>,
    input: Option<(&'a str, &'a str)>,
    required: bool,
    multiple: bool,
    disabled: bool,
    invalid: Option<&'a str>,
}

impl<'a> QuestionnaireItem<'a> {
    /// Start an item. `name` identifies it in the state and in the submitted
    /// answers, and `prompt` is the question the reader sees. It starts
    /// optional, single-choice and enabled, with no choices.
    pub fn new(name: &'a str, prompt: &'a str) -> Self {
        Self {
            name,
            prompt,
            description: None,
            choices: Vec::new(),
            input: None,
            required: false,
            multiple: false,
            disabled: false,
            invalid: None,
        }
    }
    /// Add a line of help under the prompt.
    pub fn description(mut self, description: &'a str) -> Self {
        self.description = Some(description);
        self
    }
    /// Add a fixed answer. `value` is what the answer holds when chosen, and
    /// `label` is what the reader sees.
    pub fn choice(mut self, value: &'a str, label: &'a str) -> Self {
        self.choices.push(Choice {
            value,
            label,
            description: None,
            disabled: false,
        });
        self
    }
    /// Add a fixed answer with a line of explanation under its label.
    pub fn choice_described(
        mut self,
        value: &'a str,
        label: &'a str,
        description: &'a str,
    ) -> Self {
        self.choices.push(Choice {
            value,
            label,
            description: Some(description),
            disabled: false,
        });
        self
    }
    /// Add a fixed answer that is shown but cannot be chosen, and is skipped
    /// by arrow keys and shortcuts.
    pub fn choice_disabled(mut self, value: &'a str, label: &'a str) -> Self {
        self.choices.push(Choice {
            value,
            label,
            description: None,
            disabled: true,
        });
        self
    }
    /// A freeform answer. `accessible_name` is what assistive technology
    /// reads: a placeholder is not a name.
    pub fn input(mut self, accessible_name: &'a str, placeholder: &'a str) -> Self {
        self.input = Some((accessible_name, placeholder));
        self
    }
    /// Make the item required: it has no Skip button, and Next or Submit
    /// fails until it is answered.
    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }
    /// Fixed choices become checkboxes.
    pub fn multiple(mut self, multiple: bool) -> Self {
        self.multiple = multiple;
        self
    }
    /// Removes the item from progress, navigation, validation and submission.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    /// A message from an external validator. It marks the item invalid.
    pub fn invalid(mut self, message: Option<&'a str>) -> Self {
        self.invalid = message;
        self
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FocusRequest {
    Item,
    FirstAnswer,
}

/// What the reader has done so far. Keep it between frames. With the `serde`
/// feature you can save it and restore it to resume: the active item, the
/// answers and the skipped items are saved. A validation message and a pending
/// focus request are not; they belong to one session.
#[derive(Clone, Debug, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(default))]
#[non_exhaustive]
pub struct QuestionnaireState {
    active: Option<String>,
    answers: BTreeMap<String, Answer>,
    skipped: BTreeSet<String>,
    #[cfg_attr(feature = "serde", serde(skip))]
    errors: BTreeMap<String, String>,
    #[cfg_attr(feature = "serde", serde(skip))]
    focus: Option<FocusRequest>,
}

impl QuestionnaireState {
    /// Start with no answers, at the first enabled item.
    pub fn new() -> Self {
        Self::default()
    }
    /// Start (or resume) at the item `name`.
    pub fn with_active(mut self, name: &str) -> Self {
        self.set_active(name);
        self
    }
    /// Make the item `name` the active one and move focus to it on the next
    /// frame.
    pub fn set_active(&mut self, name: &str) {
        self.active = Some(name.to_owned());
        self.focus = Some(FocusRequest::Item);
    }
    /// Return the name of the active item, or `None` when none was set and
    /// the first frame has not moved on.
    pub fn active(&self) -> Option<&str> {
        self.active.as_deref()
    }
    /// Return the answer to the item `name`, if it has one.
    pub fn answer(&self, name: &str) -> Option<&Answer> {
        self.answers.get(name)
    }
    /// A default answer, for resuming a draft.
    pub fn set_answer(&mut self, name: &str, answer: Answer) {
        self.skipped.remove(name);
        if answer.is_empty() {
            self.answers.remove(name);
        } else {
            self.answers.insert(name.to_owned(), answer);
        }
    }
    /// Every answer, in item-name order.
    pub fn answers(&self) -> impl Iterator<Item = (&str, &Answer)> {
        self.answers.iter().map(|(n, a)| (n.as_str(), a))
    }
    /// Mark an optional item as left empty on purpose, for resuming a draft.
    /// It drops any answer the item had.
    pub fn set_skipped(&mut self, name: &str) {
        self.answers.remove(name);
        self.skipped.insert(name.to_owned());
    }
    /// The items left empty on purpose, in item-name order.
    pub fn skipped(&self) -> impl Iterator<Item = &str> {
        self.skipped.iter().map(String::as_str)
    }
    /// Say whether the item `name` is answered, skipped or neither.
    pub fn status(&self, name: &str) -> ItemStatus {
        if self.answers.contains_key(name) {
            ItemStatus::Answered
        } else if self.skipped.contains(name) {
            ItemStatus::Skipped
        } else {
            ItemStatus::Unanswered
        }
    }
    /// Back to the first item with no answers, skips or errors.
    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

/// A multi-step questionnaire that asks one question at a time: single
/// choice, multiple choice, freeform, and skippable. Build it with
/// [`Questionnaire::new`], add [`item`](Self::item)s, and call
/// [`show`](Self::show) every frame with the same [`QuestionnaireState`]. The
/// state keeps the answers after a submit; call
/// [`QuestionnaireState::reset`] to ask again.
///
/// # Keyboard
///
/// Behaviour and keys follow shadcn's Questionnaire on top of the WAI-ARIA
/// Radio Group and Checkbox patterns, and apply only while focus is inside the
/// questionnaire, so a text field elsewhere in the app keeps its own keys. Tab
/// moves between answers and actions. In a radio group Up, Down, Left and
/// Right (Left and Right swap under right-to-left) move to the previous or
/// next answer, select it, and wrap at the ends; with a freeform field after
/// the choices, Down from the last choice goes to the field instead of
/// wrapping. Checkboxes move with Up and Down. Space selects or toggles. Enter
/// picks the radio that has focus, or continues when it is already picked;
/// it never toggles a checkbox, and continues from one once something is
/// checked. Left and Right elsewhere go to the previous and next item (swapped
/// under right-to-left). Ctrl or Cmd with Enter continues from anywhere in the
/// questionnaire, or submits on the last item. Letter and number shortcuts
/// pause while a text field has focus and never advance.
///
/// # Accessibility
///
/// Each item is a named group (the question) with its
/// description and error; fixed answers are radio buttons or checkboxes; the
/// freeform field has the name you give it; progress is a named progress
/// indicator; a failed validation shows an alert and moves focus to an answer,
/// and moving to another item focuses it.
///
/// ```
/// # use tokito_ui::studio::*;
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// let mut state = QuestionnaireState::new();
/// let out = Questionnaire::new("clarify")
///     .item(QuestionnaireItem::new("scope", "Which files are in scope?").required(true).choice("a", "Component only").choice("b", "The whole crate"))
///     .show(ui, &t, &mut state);
/// assert!(out.submitted.is_none());
/// # });
/// ```
#[must_use]
pub struct Questionnaire<'a> {
    id_salt: Id,
    items: Vec<QuestionnaireItem<'a>>,
    shortcuts: QuestionnaireShortcuts,
}

/// What [`Questionnaire::show`] returns.
#[must_use]
pub struct QuestionnaireResponse {
    /// The card as a whole.
    pub response: Response,
    /// The answers of every enabled, answered item, when the reader submitted
    /// a valid questionnaire. Skipped items are absent.
    pub submitted: Option<Vec<(String, Answer)>>,
    /// The item that became active this frame.
    pub active_changed: Option<String>,
    /// Every item whose status changed this frame, with its new status.
    pub status_changed: Vec<(String, ItemStatus)>,
    /// The item that failed validation this frame; focus has moved to it.
    pub validation_failed: Option<String>,
}

impl<'a> Questionnaire<'a> {
    /// Start an empty questionnaire. `id_salt` keeps its widget ids apart
    /// from other questionnaires.
    pub fn new(id_salt: impl Hash + std::fmt::Debug) -> Self {
        Self {
            id_salt: Id::NULL.with(id_salt),
            items: Vec::new(),
            shortcuts: QuestionnaireShortcuts::None,
        }
    }
    /// Add the next question. Questions are asked in the order added.
    pub fn item(mut self, item: QuestionnaireItem<'a>) -> Self {
        self.items.push(item);
        self
    }
    /// Set the keys that pick a fixed answer: letters or numbers, shown as a
    /// hint on each choice. Off by default.
    pub fn shortcuts(mut self, shortcuts: QuestionnaireShortcuts) -> Self {
        self.shortcuts = shortcuts;
        self
    }
}

fn shortcut_key(shortcuts: QuestionnaireShortcuts, n: usize) -> Option<(Key, String)> {
    match shortcuts {
        QuestionnaireShortcuts::None => None,
        QuestionnaireShortcuts::Letters => {
            let c = (b'A' + u8::try_from(n).ok().filter(|n| *n < 26)?) as char;
            Key::from_name(&c.to_string()).map(|k| (k, c.to_string()))
        }
        QuestionnaireShortcuts::Numbers => {
            let c = char::from_digit(u32::try_from(n + 1).ok().filter(|n| *n <= 9)?, 10)?;
            Key::from_name(&c.to_string()).map(|k| (k, c.to_string()))
        }
    }
}

fn validate(
    item: &QuestionnaireItem<'_>,
    state: &QuestionnaireState,
    labels: &StudioLabels,
) -> Option<String> {
    if let Some(m) = item.invalid {
        return Some(m.to_owned());
    }
    match state.status(item.name) {
        ItemStatus::Answered | ItemStatus::Skipped => None,
        ItemStatus::Unanswered if item.required => Some(labels.choose_to_continue.clone()),
        ItemStatus::Unanswered => Some(labels.answer_or_skip.clone()),
    }
}

impl Questionnaire<'_> {
    /// Draw the active question, update `state` from what the reader does,
    /// and report the outcome. A frame with an invalid Next or Submit sets
    /// [`QuestionnaireResponse::validation_failed`]; a valid Submit sets
    /// [`QuestionnaireResponse::submitted`].
    pub fn show(
        self,
        ui: &mut Ui,
        t: &Tokens,
        state: &mut QuestionnaireState,
    ) -> QuestionnaireResponse {
        let Self {
            id_salt,
            items,
            shortcuts,
        } = self;
        let id = ui.make_persistent_id(id_salt);
        let rtl = crate::theme::is_rtl(ui.ctx());
        let labels = StudioLabels::get(ui.ctx());
        let enabled: Vec<usize> = (0..items.len()).filter(|i| !items[*i].disabled).collect();
        let mut out = QuestionnaireResponse {
            response: ui.interact(Rect::NOTHING, id, Sense::hover()),
            submitted: None,
            active_changed: None,
            status_changed: Vec::new(),
            validation_failed: None,
        };
        if enabled.is_empty() {
            return out;
        }
        let before: Vec<(String, ItemStatus)> = items
            .iter()
            .map(|i| (i.name.to_owned(), state.status(i.name)))
            .collect();
        let active_before = state.active.clone();
        let mut pos = state
            .active
            .as_deref()
            .and_then(|n| enabled.iter().position(|i| items[*i].name == n))
            .unwrap_or(0);
        let total = enabled.len();
        let item = &items[enabled[pos]];
        let first = pos == 0;
        let last = pos + 1 == total;
        let item_id = id.with(item.name);
        let focus_id = item_id.with("focus");
        let choice_ids: Vec<Id> = (0..item.choices.len())
            .map(|n| item_id.with(("choice", n)))
            .collect();
        let input_id = item_id.with("input");
        // Keys belong to the questionnaire only while focus is inside it:
        // on the item's heading, a choice, the freeform field or a button.
        // The widgets of the previous frame are the scope, so a focused field
        // elsewhere in the app keeps its own keys.
        let scope_key = id.with("focus-scope");
        let scope: Vec<Id> = ui
            .data(|d| d.get_temp::<Vec<Id>>(scope_key))
            .unwrap_or_default();
        let focused = ui.memory(|m| m.focused());
        let inside = focused.is_some_and(|f| scope.contains(&f));
        let in_text = focused == Some(input_id);
        let in_choice = focused.is_some_and(|f| choice_ids.contains(&f));
        let in_radio = in_choice && !item.multiple;
        let mut new_scope: Vec<Id> = vec![focus_id, input_id];
        new_scope.extend(choice_ids.iter().copied());

        enum Go {
            Next,
            Previous,
            Skip,
        }
        let mut go: Option<Go> = None;

        // Keys for the whole questionnaire. They are taken only when they act,
        // and only from inside, so a key that does nothing here stays
        // available to the rest of the app.
        let (back_key, forward_key) = if rtl {
            (Key::ArrowRight, Key::ArrowLeft)
        } else {
            (Key::ArrowLeft, Key::ArrowRight)
        };
        // Enter on a choice is read before the widgets, because egui turns an
        // Enter on a focused clickable into a click: a checkbox would toggle.
        let mut enter_on_choice = false;
        if inside {
            ui.input_mut(|i| {
                if i.consume_key(Modifiers::COMMAND, Key::Enter) {
                    go = Some(Go::Next);
                }
                if in_choice && i.consume_key(Modifiers::NONE, Key::Enter) {
                    enter_on_choice = true;
                }
                if !in_text && !in_radio {
                    if !first && i.consume_key(Modifiers::NONE, back_key) {
                        go = Some(Go::Previous);
                    }
                    if state.status(item.name) != ItemStatus::Unanswered
                        && i.consume_key(Modifiers::NONE, forward_key)
                    {
                        go = Some(Go::Next);
                    }
                }
            });
        }
        let mut key_choice: Option<usize> = None;
        if inside && !in_text && shortcuts != QuestionnaireShortcuts::None {
            let mut n = 0;
            for (ci, c) in item.choices.iter().enumerate() {
                if c.disabled {
                    continue;
                }
                if let Some((key, _)) = shortcut_key(shortcuts, n) {
                    if ui.input_mut(|i| i.consume_key(Modifiers::NONE, key)) {
                        key_choice = Some(ci);
                    }
                }
                n += 1;
            }
        }

        let width = ui
            .available_width()
            .min(t.studio.kit.questionnaire_max_width);
        let mut continue_from_enter = false;
        let mut focus_after: Option<Id> = None;
        let focused_choice = focused.and_then(|f| choice_ids.iter().position(|c| *c == f));
        let mut to_select: Option<usize> = key_choice;
        let frame = egui::Frame::new()
            .fill(t.colors.card)
            .stroke(Stroke::new(t.sizes.stroke, t.colors.surface_edge()))
            .corner_radius(t.radius.rounding_md())
            .inner_margin(egui::Margin::same(t.spacing.s4 as i8))
            .show(ui, |ui| {
                ui.set_width(width - t.spacing.s4 * 2.0 - t.sizes.stroke * 2.0);
                // Progress.
                let text = fill(
                    &labels.questionnaire_progress,
                    &[("n", &(pos + 1).to_string()), ("total", &total.to_string())],
                );
                let galley = one_line(
                    ui,
                    &text,
                    egui::FontId::new(t.typography.small, egui::FontFamily::Proportional),
                    ui.available_width(),
                );
                let (rect, pr) = ui.allocate_exact_size(
                    vec2(ui.available_width(), galley.size().y),
                    Sense::hover(),
                );
                ui.painter().galley(
                    if rtl {
                        pos2(rect.right() - galley.size().x, rect.top())
                    } else {
                        rect.min
                    },
                    galley,
                    t.colors.muted_foreground,
                );
                crate::a11y::describe(
                    &pr,
                    Role::ProgressIndicator,
                    &labels.questionnaire_progress_name,
                );
                crate::a11y::node(&pr, |n| {
                    n.set_min_numeric_value(1.0);
                    n.set_max_numeric_value(total as f64);
                    n.set_numeric_value((pos + 1) as f64);
                    n.set_value(text.clone());
                });
                ui.add_space(t.spacing.s2);

                crate::a11y::group(ui, item_id, Role::Group, item.prompt, |ui| {
                    // The prompt is also the item's focus target.
                    let title = wrapped(
                        ui,
                        item.prompt,
                        egui::FontId::new(t.typography.subtitle, egui::FontFamily::Proportional),
                        ui.available_width(),
                    );
                    // The ring sits round the heading, not on its ink: the room
                    // above and below it is part of the heading's own height.
                    let breathe = vec2(t.spacing.s1_5, t.spacing.s1);
                    let (rect, _) = ui.allocate_exact_size(
                        vec2(ui.available_width(), title.size().y + 2.0 * breathe.y),
                        Sense::hover(),
                    );
                    let fr = ui.interact(rect, focus_id, Sense::focusable_noninteractive());
                    crate::a11y::heading(&fr, item.prompt, 2);
                    let ink_top = rect.top() + breathe.y;
                    ui.painter().galley(
                        if rtl {
                            pos2(rect.right() - title.size().x, ink_top)
                        } else {
                            pos2(rect.left(), ink_top)
                        },
                        title,
                        t.colors.foreground,
                    );
                    crate::focus::ring_inset(ui, &fr, rect.expand2(vec2(breathe.x, 0.0)));
                    if state.focus == Some(FocusRequest::Item) {
                        ui.memory_mut(|m| m.request_focus(focus_id));
                    }
                    if let Some(d) = item.description {
                        let g = wrapped(
                            ui,
                            d,
                            egui::FontId::new(t.typography.label, egui::FontFamily::Proportional),
                            ui.available_width(),
                        );
                        let (r, resp) = ui.allocate_exact_size(
                            vec2(ui.available_width(), g.size().y),
                            Sense::hover(),
                        );
                        ui.painter().galley(
                            if rtl {
                                pos2(r.right() - g.size().x, r.top())
                            } else {
                                r.min
                            },
                            g,
                            t.colors.muted_foreground,
                        );
                        crate::a11y::describe(&resp, Role::Label, d);
                    }
                    ui.add_space(t.spacing.s3);

                    let selected: Vec<bool> = item
                        .choices
                        .iter()
                        .map(|c| match state.answers.get(item.name) {
                            Some(Answer::Single(v)) => v == c.value,
                            Some(Answer::Multiple(vs)) => vs.iter().any(|v| v == c.value),
                            _ => false,
                        })
                        .collect();
                    // Radios are one Tab stop (roving): the chosen one, or the
                    // first enabled one. Arrow keys move within the group, so
                    // egui must not also treat them as spatial navigation.
                    let active_radio = selected
                        .iter()
                        .position(|s| *s)
                        .or_else(|| item.choices.iter().position(|c| !c.disabled));
                    let radios = TabStop::new(item_id.with("radios"));
                    ui.memory_mut(|m| {
                        for id in &choice_ids {
                            m.set_focus_lock_filter(
                                *id,
                                egui::EventFilter {
                                    vertical_arrows: true,
                                    horizontal_arrows: !item.multiple,
                                    ..Default::default()
                                },
                            );
                        }
                    });
                    let mut shortcut_n = 0;
                    for (ci, c) in item.choices.iter().enumerate() {
                        let key_hint = if c.disabled {
                            None
                        } else {
                            let k = shortcut_key(shortcuts, shortcut_n);
                            shortcut_n += 1;
                            k.map(|(_, s)| s)
                        };
                        let r = choice_row(
                            ui,
                            t,
                            choice_ids[ci],
                            c,
                            item.multiple,
                            selected[ci],
                            key_hint.as_deref(),
                            item.invalid.is_some() || state.errors.contains_key(item.name),
                            if item.multiple {
                                Sense::click()
                            } else {
                                radios.sense(ui.ctx(), choice_ids[ci])
                            },
                        );
                        if r.clicked() {
                            to_select = Some(ci);
                        }
                        new_scope.push(r.id);
                        if r.has_focus() {
                            let enabled_choices: Vec<usize> = item
                                .choices
                                .iter()
                                .enumerate()
                                .filter(|(_, c)| !c.disabled)
                                .map(|(i, _)| i)
                                .collect();
                            let at = enabled_choices.iter().position(|i| *i == ci);
                            // Radios also move on Left and Right (mirrored
                            // under right-to-left) and wrap at the ends; a
                            // freeform field after the choices takes the
                            // place of the wrap.
                            let radio = !item.multiple;
                            let (prev_h, next_h) = if radio {
                                ui.input_mut(|i| {
                                    (
                                        i.consume_key(Modifiers::NONE, back_key),
                                        i.consume_key(Modifiers::NONE, forward_key),
                                    )
                                })
                            } else {
                                (false, false)
                            };
                            let (up, down) = ui.input_mut(|i| {
                                (
                                    i.consume_key(Modifiers::NONE, Key::ArrowUp) || prev_h,
                                    i.consume_key(Modifiers::NONE, Key::ArrowDown) || next_h,
                                )
                            });
                            if let Some(at) = at {
                                let wrap = radio && item.input.is_none();
                                let count = enabled_choices.len();
                                let target = if up && at > 0 {
                                    Some(enabled_choices[at - 1])
                                } else if up && wrap && count > 1 {
                                    Some(enabled_choices[count - 1])
                                } else if down && at + 1 < count {
                                    Some(enabled_choices[at + 1])
                                } else if down && wrap && count > 1 {
                                    Some(enabled_choices[0])
                                } else {
                                    None
                                };
                                if let Some(tc) = target {
                                    focus_after = Some(choice_ids[tc]);
                                    if radio {
                                        to_select = Some(tc);
                                    }
                                } else if down && item.input.is_some() {
                                    focus_after = Some(input_id);
                                }
                            }
                        }
                        ui.add_space(t.spacing.s1_5);
                    }
                    if let Some((name, placeholder)) = item.input {
                        let mut text = match state.answers.get(item.name) {
                            Some(Answer::Freeform(s)) => s.clone(),
                            _ => String::new(),
                        };
                        let r = text_input_with_id(
                            ui,
                            t,
                            input_id,
                            &mut text,
                            placeholder,
                            ui.available_width(),
                        );
                        crate::a11y::node(&r, |n| n.set_label(name));
                        new_scope.push(r.id);
                        if r.changed() {
                            state.skipped.remove(item.name);
                            state.errors.remove(item.name);
                            if text.trim().is_empty() {
                                state.answers.remove(item.name);
                            } else {
                                state
                                    .answers
                                    .insert(item.name.to_owned(), Answer::Freeform(text));
                            }
                        }
                        if r.has_focus() {
                            let up = ui.input_mut(|i| i.key_pressed(Key::ArrowUp));
                            if up
                                && !state.answers.contains_key(item.name)
                                && !item.choices.is_empty()
                            {
                                if let Some(last) = item.choices.iter().rposition(|c| !c.disabled) {
                                    focus_after = Some(choice_ids[last]);
                                }
                            }
                        }
                        if r.lost_focus()
                            && ui.input(|i| i.key_pressed(Key::Enter))
                            && matches!(state.answers.get(item.name), Some(Answer::Freeform(_)))
                        {
                            continue_from_enter = true;
                        }
                    }
                    let mut asked_for: Option<usize> = None;
                    if state.focus == Some(FocusRequest::FirstAnswer) {
                        if let Some(first_choice) = item.choices.iter().position(|c| !c.disabled) {
                            ui.memory_mut(|m| m.request_focus(choice_ids[first_choice]));
                            asked_for = Some(first_choice);
                        } else if item.input.is_some() {
                            ui.memory_mut(|m| m.request_focus(input_id));
                        }
                    }
                    if !item.multiple {
                        // The one radio in the Tab order is the one focus is
                        // going to, else the one that has it, else the choice
                        // made. A radio that is not the stop cannot hold focus.
                        let moving_to =
                            focus_after.and_then(|f| choice_ids.iter().position(|c| *c == f));
                        let has_focus = ui
                            .memory(|m| m.focused())
                            .and_then(|f| choice_ids.iter().position(|c| *c == f));
                        let enabled_choice = |n: &usize| !item.choices[*n].disabled;
                        if let Some(stop) = moving_to
                            .or(asked_for)
                            .or(has_focus)
                            .or(active_radio)
                            .filter(enabled_choice)
                        {
                            radios.set_stop(ui.ctx(), choice_ids[stop]);
                        }
                    }
                    if let Some(msg) = item
                        .invalid
                        .map(str::to_owned)
                        .or_else(|| state.errors.get(item.name).cloned())
                    {
                        ui.add_space(t.spacing.s1);
                        let g = wrapped(
                            ui,
                            &msg,
                            egui::FontId::new(t.typography.label, egui::FontFamily::Proportional),
                            ui.available_width(),
                        );
                        let (r, resp) = ui.allocate_exact_size(
                            vec2(ui.available_width(), g.size().y),
                            Sense::hover(),
                        );
                        ui.painter().galley(
                            if rtl {
                                pos2(r.right() - g.size().x, r.top())
                            } else {
                                r.min
                            },
                            g,
                            t.colors.destructive,
                        );
                        crate::a11y::describe(&resp, Role::Alert, &msg);
                        crate::a11y::node(&resp, |n| n.set_live(egui::accesskit::Live::Assertive));
                    }
                });
                ui.add_space(t.spacing.s4);
                crate::theme::row(ui, |ui| {
                    if !first {
                        let r = text_button_sized(
                            ui,
                            t,
                            ButtonKind::Secondary,
                            ButtonSize::Sm,
                            &labels.previous,
                        );
                        new_scope.push(r.id);
                        if r.clicked() {
                            go = Some(Go::Previous);
                        }
                    }
                    let end = if rtl {
                        Layout::left_to_right(Align::Center)
                    } else {
                        Layout::right_to_left(Align::Center)
                    };
                    ui.with_layout(end, |ui| {
                        let label = if last { &labels.submit } else { &labels.next };
                        let r =
                            text_button_sized(ui, t, ButtonKind::Primary, ButtonSize::Sm, label);
                        new_scope.push(r.id);
                        if r.clicked() {
                            go = Some(Go::Next);
                        }
                        if !item.required {
                            let r = text_button_sized(
                                ui,
                                t,
                                ButtonKind::Secondary,
                                ButtonSize::Sm,
                                &labels.skip,
                            );
                            new_scope.push(r.id);
                            if r.clicked() {
                                go = Some(Go::Skip);
                            }
                        }
                    });
                });
            });
        out.response = frame.response;
        ui.data_mut(|d| d.insert_temp(scope_key, new_scope));
        state.focus = None;
        if let Some(id) = focus_after {
            ui.memory_mut(|m| m.request_focus(id));
        }
        // Enter on a choice never toggles it. On a radio it picks the one
        // that has focus, or continues when that one is already picked; on a
        // checkbox it continues once something is checked.
        if enter_on_choice && !item.multiple && to_select.is_none() {
            if let Some(fc) = focused_choice.filter(|fc| !item.choices[*fc].disabled) {
                let picked = matches!(
                    state.answers.get(item.name),
                    Some(Answer::Single(v)) if v == item.choices[fc].value
                );
                if picked {
                    continue_from_enter = true;
                } else {
                    to_select = Some(fc);
                }
            }
        }
        // Apply selection.
        if let Some(ci) = to_select {
            let c = &item.choices[ci];
            if !c.disabled {
                state.skipped.remove(item.name);
                state.errors.remove(item.name);
                if item.multiple {
                    let mut vs = match state.answers.get(item.name) {
                        Some(Answer::Multiple(vs)) => vs.clone(),
                        _ => Vec::new(),
                    };
                    if let Some(p) = vs.iter().position(|v| v == c.value) {
                        vs.remove(p);
                    } else {
                        vs.push(c.value.to_owned());
                    }
                    state.set_answer(item.name, Answer::Multiple(vs));
                } else {
                    state.set_answer(item.name, Answer::Single(c.value.to_owned()));
                }
            }
        }
        if enter_on_choice
            && item.multiple
            && focused_choice.is_some_and(|fc| !item.choices[fc].disabled)
            && state.status(item.name) == ItemStatus::Answered
        {
            continue_from_enter = true;
        }
        if continue_from_enter && go.is_none() {
            go = Some(Go::Next);
        }
        // Navigation.
        let mut failed: Option<(usize, String)> = None;
        let mut submit = false;
        match go {
            Some(Go::Previous) if pos > 0 => {
                pos -= 1;
                state.active = Some(items[enabled[pos]].name.to_owned());
                state.focus = Some(FocusRequest::Item);
            }
            Some(Go::Skip) => {
                state.answers.remove(item.name);
                state.skipped.insert(item.name.to_owned());
                state.errors.remove(item.name);
                if last {
                    submit = true;
                } else {
                    pos += 1;
                    state.active = Some(items[enabled[pos]].name.to_owned());
                    state.focus = Some(FocusRequest::Item);
                }
            }
            Some(Go::Next) => {
                if let Some(msg) = validate(item, state, &labels) {
                    failed = Some((pos, msg));
                } else if last {
                    submit = true;
                } else {
                    pos += 1;
                    state.active = Some(items[enabled[pos]].name.to_owned());
                    state.focus = Some(FocusRequest::Item);
                }
            }
            _ => {}
        }
        if submit {
            // Every enabled item must be valid.
            for (n, i) in enabled.iter().enumerate() {
                if let Some(msg) = validate(&items[*i], state, &labels) {
                    failed = Some((n, msg));
                    break;
                }
            }
            if failed.is_none() {
                out.submitted = Some(
                    enabled
                        .iter()
                        .filter_map(|i| {
                            let name = items[*i].name;
                            state
                                .answers
                                .get(name)
                                .map(|a| (name.to_owned(), a.clone()))
                        })
                        .collect(),
                );
            }
        }
        if let Some((n, msg)) = failed {
            let name = items[enabled[n]].name;
            state.errors.insert(name.to_owned(), msg);
            state.active = Some(name.to_owned());
            state.focus = Some(FocusRequest::FirstAnswer);
            out.validation_failed = Some(name.to_owned());
        }
        if state.active != active_before {
            out.active_changed = state.active.clone();
        }
        for (name, was) in before {
            let now = state.status(&name);
            if now != was {
                out.status_changed.push((name, now));
            }
        }
        if state.focus.is_some() {
            ui.ctx().request_repaint();
        }
        out
    }
}

fn text_input_with_id(
    ui: &mut Ui,
    t: &Tokens,
    id: Id,
    text: &mut String,
    hint: &str,
    width: f32,
) -> Response {
    let edit = crate::keyboard::guard_enter(
        ui.ctx(),
        egui::TextEdit::singleline(text)
            .id(id)
            .hint_text(egui::RichText::new(hint).color(t.colors.muted_foreground))
            .desired_width(width)
            .margin(egui::Margin::symmetric(
                t.spacing.s3 as i8,
                t.spacing.s2 as i8,
            )),
    );
    let r = ui.add(edit);
    crate::focus::ring(ui, &r);
    r
}

#[allow(clippy::too_many_arguments)]
fn choice_row(
    ui: &mut Ui,
    t: &Tokens,
    id: Id,
    c: &Choice<'_>,
    multiple: bool,
    selected: bool,
    key_hint: Option<&str>,
    invalid: bool,
    sense: Sense,
) -> Response {
    let rtl = crate::theme::is_rtl(ui.ctx());
    let width = ui.available_width();
    let ind = t.studio.kit.questionnaire_indicator;
    let pad = t.spacing.s3;
    let hint_w = key_hint.map_or(0.0, |_| t.spacing.s5 + t.spacing.s1);
    let text_w = (width - pad * 2.0 - ind - t.spacing.s3 - hint_w).max(0.0);
    let label = wrapped(
        ui,
        c.label,
        egui::FontId::new(t.typography.body, egui::FontFamily::Proportional),
        text_w,
    );
    let desc = c.description.map(|d| {
        wrapped(
            ui,
            d,
            egui::FontId::new(t.typography.small, egui::FontFamily::Proportional),
            text_w,
        )
    });
    let text_h = label.size().y + desc.as_ref().map_or(0.0, |d| d.size().y);
    let h = (text_h + pad * 2.0).max(t.studio.kit.questionnaire_choice_height);
    let sense = if c.disabled { Sense::hover() } else { sense };
    let (rect, _) = ui.allocate_exact_size(vec2(width, h), Sense::hover());
    let r = ui.interact(rect, id, sense);
    let hv = if c.disabled {
        0.0
    } else {
        crate::motion::hover(ui, r.id, r.hovered())
    };
    let border = if invalid && !selected {
        t.colors.destructive
    } else if selected {
        t.colors.primary
    } else {
        lerp_color(t.colors.border, t.colors.border_strong, hv)
    };
    ui.painter().rect_filled(
        rect,
        t.radius.rounding_sm(),
        if selected {
            t.colors.primary_soft
        } else {
            lerp_color(t.colors.card, t.colors.card_hover, hv)
        },
    );
    ui.painter().rect_stroke(
        rect,
        t.radius.rounding_sm(),
        Stroke::new(t.sizes.stroke, border),
        egui::StrokeKind::Inside,
    );
    let dim = if c.disabled { t.opacity.disabled } else { 1.0 };
    let (ix, tx) = if rtl {
        (
            rect.right() - pad - ind,
            rect.right() - pad - ind - t.spacing.s3 - text_w,
        )
    } else {
        (rect.left() + pad, rect.left() + pad + ind + t.spacing.s3)
    };
    let box_rect = Rect::from_min_size(pos2(ix, rect.center().y - ind * 0.5), vec2(ind, ind));
    let indicator_ink = if selected {
        t.colors.primary
    } else {
        t.colors.border_strong
    };
    let radius = if multiple {
        t.radius.rounding_xs()
    } else {
        egui::CornerRadius::same(t.radius.full as u8)
    };
    ui.painter().rect_stroke(
        box_rect,
        radius,
        Stroke::new(t.sizes.stroke_medium, indicator_ink.gamma_multiply(dim)),
        egui::StrokeKind::Inside,
    );
    if selected {
        if multiple {
            ui.painter()
                .rect_filled(box_rect, radius, t.colors.primary.gamma_multiply(dim));
            ui.painter().text(
                box_rect.center(),
                egui::Align2::CENTER_CENTER,
                icons::ph::CHECK,
                icons::font(ind * t.studio.kit.choice_glyph_ratio),
                t.colors.primary_foreground,
            );
        } else {
            ui.painter().circle_filled(
                box_rect.center(),
                ind * t.studio.kit.choice_dot_ratio,
                t.colors.primary.gamma_multiply(dim),
            );
        }
    }
    let top = rect.center().y - text_h * 0.5;
    // Under RTL the text hugs the indicator on the right.
    let edge = |g: &std::sync::Arc<egui::Galley>| {
        if rtl {
            tx + text_w - g.size().x
        } else {
            tx
        }
    };
    ui.painter().galley(
        pos2(edge(&label), top),
        label.clone(),
        t.colors.foreground.gamma_multiply(dim),
    );
    if let Some(d) = &desc {
        ui.painter().galley(
            pos2(edge(d), top + label.size().y),
            d.clone(),
            t.colors.muted_foreground.gamma_multiply(dim),
        );
    }
    if let Some(k) = key_hint {
        let kr = Rect::from_center_size(
            pos2(
                if rtl {
                    rect.left() + pad + t.spacing.s5 * 0.5
                } else {
                    rect.right() - pad - t.spacing.s5 * 0.5
                },
                rect.center().y,
            ),
            vec2(t.spacing.s5, t.spacing.s5),
        );
        ui.painter().rect_stroke(
            kr,
            t.radius.rounding_xs(),
            Stroke::new(t.sizes.stroke, t.colors.surface_edge()),
            egui::StrokeKind::Inside,
        );
        ui.painter().text(
            kr.center(),
            egui::Align2::CENTER_CENTER,
            k,
            egui::FontId::new(t.typography.small, egui::FontFamily::Proportional),
            t.colors.muted_foreground,
        );
    }
    if multiple {
        crate::a11y::describe(&r, Role::CheckBox, c.label);
        crate::a11y::checked(&r, selected);
    } else {
        crate::a11y::radio(&r, c.label, selected);
    }
    if let Some(k) = key_hint {
        let k = k.to_owned();
        crate::a11y::node(&r, move |n| n.set_keyboard_shortcut(k));
    }
    if c.disabled {
        crate::a11y::disabled(&r);
    }
    crate::focus::ring(ui, &r);
    if r.hovered() && !c.disabled {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    r
}
