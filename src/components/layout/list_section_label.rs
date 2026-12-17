//! A small heading that groups items in a dense list.
//!
//! [`list_section_label`] draws a "Symbols (24)" style label with a count. Reach
//! for it inside a scrollable list or side panel. For a page or panel heading use
//! a section header.

use crate::tokens::Tokens;
use egui::{RichText, Ui};

/// A small `"Symbols (24)"` style heading (`Role::Heading`, level 3) that
/// groups items in a list or side panel.
///
/// Smaller and lighter than [`section_header`](crate::components::section_header)
/// — meant for use within a dense scrollable list, not as a top-of-page heading.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// tokito_ui::components::list_section_label(ui, &t, "Symbols", 24);
/// # });
/// ```
pub fn list_section_label(ui: &mut Ui, t: &Tokens, label: &str, count: usize) {
    ui.add_space(t.spacing.s1);
    let text = format!("{label} ({count})");
    let resp = ui.label(
        RichText::new(&text)
            .small()
            .strong()
            .color(t.colors.subtle_foreground),
    );
    crate::a11y::heading(&resp, &text, 3);
    ui.add_space(t.spacing.s1);
}
