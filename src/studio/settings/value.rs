//! A read-only value for a settings row's control slot.
use crate::theme::weighted_galley;
use crate::Tokens;
use egui::{Response, Sense, Ui};

/// A value shown in a settings row's control slot: 12.5 in `subtle_foreground`, named for
/// assistive tech. For a date or a short status ("Last used today").
///
/// ```
/// # use tokito_ui::{studio::settings_value, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// settings_value(ui, &t, "Last used today");
/// # });
/// ```
pub fn settings_value(ui: &mut Ui, t: &Tokens, text: &str) -> Response {
    let g = weighted_galley(
        ui,
        text,
        t.typography.compact,
        t.typography.weight_regular,
        t.colors.subtle_foreground,
    );
    let (rect, response) = ui.allocate_exact_size(g.size(), Sense::hover());
    response.widget_info(|| crate::a11y::labelled(egui::Role::Label, true, text));
    ui.painter().galley(rect.min, g, t.colors.subtle_foreground);
    response
}
