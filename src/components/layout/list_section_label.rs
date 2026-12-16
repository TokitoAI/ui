use crate::tokens::Tokens;
use egui::{RichText, Ui};

/// A small "Symbols (24)" style label that groups items in a list / side
/// panel.
///
/// Smaller and lighter than [`section_header`](crate::components::section_header) — meant for use within a
/// dense scrollable list, not as a top-of-page heading. The count appears
/// in parentheses after the label.
pub fn list_section_label(ui: &mut Ui, t: &Tokens, label: &str, count: usize) {
    ui.add_space(t.spacing.s1);
    ui.label(
        RichText::new(format!("{label} ({count})"))
            .small()
            .strong()
            .color(t.colors.subtle_foreground),
    );
    ui.add_space(t.spacing.s1);
}
