use crate::tokens::Tokens;
use egui::Ui;

/// Separate sections in a sidebar.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// tokito_ui::components::sidebar_divider(ui, &t);
/// # });
/// ```
pub fn sidebar_divider(ui: &mut Ui, t: &Tokens) {
    ui.add_space(t.spacing.s2);
    ui.separator();
    ui.add_space(t.spacing.s1);
}
