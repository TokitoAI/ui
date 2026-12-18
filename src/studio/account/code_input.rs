//! The one-time sign-in code field and the rules that clean up what is typed.
//!
//! [`code_input`] is the field. [`normalize_code`] and [`has_non_ascii_digits`]
//! are the pure rules behind it, public so a host can apply them to a code that
//! arrives some other way (a deep link, say).
use crate::components::text_input;
use crate::Tokens;
use egui::{Response, Ui};
use std::hash::Hash;

/// How many digits a sign-in code has.
pub const CODE_LEN: usize = 8;

/// Reduce whatever was typed or pasted to a sign-in code: ASCII digits only
/// (spaces, hyphens and any other separators dropped), at most [`CODE_LEN`].
///
/// ```
/// # use tokito_ui::studio::normalize_code;
/// assert_eq!(normalize_code("1234 5678"), "12345678");
/// assert_eq!(normalize_code("12-34-56-78-90"), "12345678");
/// ```
pub fn normalize_code(raw: &str) -> String {
    raw.chars()
        .filter(char::is_ascii_digit)
        .take(CODE_LEN)
        .collect()
}

/// Whether `raw` has digits that are not `0`-`9` (Arabic-Indic, full-width…).
///
/// ```
/// # use tokito_ui::studio::has_non_ascii_digits;
/// assert!(has_non_ascii_digits("٤٨٢١"));
/// assert!(!has_non_ascii_digits("4821"));
/// ```
pub fn has_non_ascii_digits(raw: &str) -> bool {
    raw.chars().any(|c| c.is_numeric() && !c.is_ascii_digit())
}

/// What [`code_input`] saw this frame.
#[must_use]
pub struct CodeInputResponse {
    /// The text field's own [`Response`], for focus, layout and tooltips.
    pub response: Response,
    /// The text changed (typed or pasted) this frame.
    pub changed: bool,
    /// All [`CODE_LEN`] digits are present.
    pub complete: bool,
    /// Enter was pressed in the field.
    pub submitted: bool,
    /// Digits from another script (say "٤٨٢١") were typed or pasted and
    /// dropped; the caller should say "Use the digits 0–9.".
    pub non_ascii_digits: bool,
}

/// One field for a one-time code. A pasted code with spaces or hyphens is
/// normalised in place (see [`normalize_code`]); the caller decides what to
/// do when it becomes `complete` (the dialog verifies it at once).
///
/// `width` is the field's width in points. `id_source` keys its text state and
/// must be stable.
///
/// ```
/// # use tokito_ui::{studio::{code_input, CODE_LEN}, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// let mut code = String::new();
/// let out = code_input(ui, &t, "sign_in_code", &mut code, 240.0);
/// if out.complete || out.submitted {
///     assert_eq!(code.len(), CODE_LEN);
/// }
/// # });
/// ```
///
/// # Keyboard
///
/// Typing and pasting go through the text field. Enter reports
/// [`CodeInputResponse::submitted`] when the field loses focus on that key,
/// and not while an input method is composing.
///
/// # Accessibility
///
/// The field is named by the `verification_code` label and described by the
/// `code_length` label (both [`StudioLabels`](crate::studio::StudioLabels)).
/// It is marked invalid while the text holds non-ASCII digits.
pub fn code_input(
    ui: &mut Ui,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    value: &mut String,
    width: f32,
) -> CodeInputResponse {
    let before = value.clone();
    let labels = crate::studio::labels::StudioLabels::get(ui.ctx());
    let response = text_input(ui, t, id_source, value, "1234 5678", width);
    let non_ascii_digits = has_non_ascii_digits(value);
    crate::a11y::node(&response, |n| {
        n.set_label(labels.verification_code.clone());
        n.set_description(crate::studio::labels::fill(
            &labels.code_length,
            &[("n", &CODE_LEN.to_string())],
        ));
    });
    if non_ascii_digits {
        crate::a11y::invalid(&response);
        // egui swaps a focused field's border for the selection stroke, which
        // would hide the error; draw it again over that.
        ui.painter().rect_stroke(
            response.rect,
            t.radius.rounding_sm(),
            egui::Stroke::new(t.sizes.stroke, t.colors.destructive),
            egui::StrokeKind::Inside,
        );
    }
    let normalized = normalize_code(value);
    if normalized != *value {
        *value = normalized;
    }
    let submitted = response.lost_focus()
        && !crate::keyboard::composing(ui.ctx())
        && ui.input(|i| i.key_pressed(egui::Key::Enter));
    CodeInputResponse {
        changed: *value != before,
        complete: value.chars().count() == CODE_LEN,
        submitted,
        non_ascii_digits,
        response,
    }
}
