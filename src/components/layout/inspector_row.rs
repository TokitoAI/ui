use crate::tokens::Tokens;
use egui::{Align, Layout, RichText, Ui};

/// A label-on-the-left, value-on-the-right key/value row.
///
/// Used in inspector / property panels and detail cards. The label is muted
/// (`text_2`), the value uses the primary `text` colour. Both are small.
/// Long values wrap within their column instead of overlapping the label.
pub fn inspector_row(ui: &mut Ui, t: &Tokens, label: &str, value: impl Into<String>) {
    let value = value.into();
    ui.columns(2, |columns| {
        columns[0].add(
            egui::Label::new(
                RichText::new(label)
                    .small()
                    .color(t.colors.subtle_foreground),
            )
            .wrap(),
        );
        columns[1].with_layout(Layout::top_down(Align::Max), |ui| {
            ui.add(
                egui::Label::new(RichText::new(value).small().color(t.colors.foreground)).wrap(),
            );
        });
    });
    ui.add_space(t.spacing.half);
}
