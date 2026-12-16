use crate::tokens::Tokens;
use egui::Ui;

/// Separate sections in a sidebar.
pub fn sidebar_divider(ui: &mut Ui, t: &Tokens) {
    ui.add_space(t.spacing.s2);
    ui.separator();
    ui.add_space(t.spacing.s1);
}
