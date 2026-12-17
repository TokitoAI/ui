//! A quiet one-line note for a settings page.
use crate::theme::text_format;
use crate::Tokens;
use egui::{Response, Ui};

/// A quiet note: `detail` size in `muted_foreground`, wrapping to the room it
/// has. It says one thing and asks for nothing ("Projects are in your
/// personal organization for now."). Assistive technology reads it as a label.
///
/// ```
/// # use tokito_ui::{studio::quiet_line, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// quiet_line(ui, &t, "Projects are in your personal organization for now.");
/// # });
/// ```
pub fn quiet_line(ui: &mut Ui, t: &Tokens, text: &str) -> Response {
    let job = egui::text::LayoutJob::single_section(
        text.to_owned(),
        text_format(
            t.typography.detail,
            t.colors.muted_foreground,
            t.typography.weight_regular,
        ),
    );
    ui.add(egui::Label::new(job).wrap())
}
