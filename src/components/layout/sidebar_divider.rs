//! A divider between sections of a sidebar.
//!
//! [`sidebar_divider`] draws a horizontal line with a little space around it.
//! Reach for it between groups of items in a [`Sidebar`](crate::components::Sidebar).

use crate::tokens::Tokens;
use egui::Ui;

/// Draws a horizontal separator line with `spacing.s2` above it and `spacing.s1` below it, to separate sections in a sidebar.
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
