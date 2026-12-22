//! A label and value row for property panels.
//!
//! [`inspector_row`] draws a muted label on one side and its value on the other.
//! Reach for it to list the facts about a selected object, such as a part's
//! package, value and footprint.

use crate::tokens::Tokens;
use egui::{Align, Layout, RichText, Ui};

/// A key/value row for inspector and property panels.
///
/// The label uses `subtle_foreground` and the value uses `foreground`. Both
/// wrap cleanly without overlapping, expose `Role::Term` / `Role::Definition`
/// semantics, and mirror columns under RTL. A wrapped label keeps its natural
/// spacing: it is never justified across the column.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// tokito_ui::components::inspector_row(ui, &t, "Package", "0603");
/// # });
/// ```
pub fn inspector_row(ui: &mut Ui, t: &Tokens, label: &str, value: impl Into<String>) {
    let value = value.into();
    let rtl = crate::theme::is_rtl(ui.ctx());
    ui.columns(2, |columns| {
        if rtl {
            columns[0].with_layout(Layout::top_down(Align::Min), |ui| {
                let val_resp = ui.add(
                    egui::Label::new(RichText::new(&value).small().color(t.colors.foreground))
                        .wrap(),
                );
                crate::a11y::describe(&val_resp, egui::Role::Definition, &value);
            });
            columns[1].with_layout(Layout::top_down(Align::Max), |ui| {
                let key_resp = ui.add(
                    egui::Label::new(
                        RichText::new(label)
                            .small()
                            .color(t.colors.subtle_foreground),
                    )
                    .wrap(),
                );
                crate::a11y::describe(&key_resp, egui::Role::Term, label);
            });
        } else {
            columns[0].with_layout(Layout::top_down(Align::Min), |ui| {
                let key_resp = ui.add(
                    egui::Label::new(
                        RichText::new(label)
                            .small()
                            .color(t.colors.subtle_foreground),
                    )
                    .wrap(),
                );
                crate::a11y::describe(&key_resp, egui::Role::Term, label);
            });
            columns[1].with_layout(Layout::top_down(Align::Max), |ui| {
                let val_resp = ui.add(
                    egui::Label::new(RichText::new(&value).small().color(t.colors.foreground))
                        .wrap(),
                );
                crate::a11y::describe(&val_resp, egui::Role::Definition, &value);
            });
        }
    });
    ui.add_space(t.spacing.half);
}
