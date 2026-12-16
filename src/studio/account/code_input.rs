use crate::components::text_input;
use crate::Tokens;
use egui::{Response, Ui};
use std::hash::Hash;

/// How many digits a sign-in code has.
pub const CODE_LEN: usize = 8;

/// Reduce whatever was typed or pasted to a sign-in code: ASCII digits only
/// (spaces, hyphens and any other separators dropped), at most [`CODE_LEN`].
pub fn normalize_code(raw: &str) -> String {
    raw.chars()
        .filter(char::is_ascii_digit)
        .take(CODE_LEN)
        .collect()
}

/// Whether `raw` has digits that are not `0`-`9` (Arabic-Indic, full-width…).
pub fn has_non_ascii_digits(raw: &str) -> bool {
    raw.chars().any(|c| c.is_numeric() && !c.is_ascii_digit())
}

/// What [`code_input`] saw this frame.
#[must_use]
pub struct CodeInputResponse {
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
