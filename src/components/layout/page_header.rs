use crate::tokens::Tokens;
use egui::{RichText, TextStyle, Ui};

/// A page header: a large title over a muted subtitle.
pub fn page_header(ui: &mut Ui, t: &Tokens, title: &str, subtitle: &str) {
    let heading = ui.label(crate::theme::weight(
        RichText::new(title)
            .text_style(TextStyle::Heading)
            .color(t.colors.foreground),
        t.typography.weight_semibold,
    ));
    crate::a11y::heading(&heading, title, 1);
    ui.add_space(t.spacing.s1_5);
    ui.label(
        RichText::new(subtitle)
            .size(t.typography.body)
            .color(t.colors.subtle_foreground),
    );
}
