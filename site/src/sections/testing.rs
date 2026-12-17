//! The screenshot test harness.
use egui::Ui;

use super::{band, columns, Tone};
use crate::app::Page;
use crate::content::{id, TESTING};
use crate::layout::Cx;
use crate::widgets::{code_panel, rich, section_heading, Style};

/// Draws the Testing section.
pub fn show(ui: &mut Ui, cx: &Cx, page: &Page) {
    let t = cx.t;
    let testing = &page.content.testing;
    band(ui, cx, id::TESTING, Tone::Page, None, |ui| {
        let left = |ui: &mut Ui| {
            section_heading(ui, cx, &testing.heading);
            ui.add_space(t.spacing.s4);
            rich(
                ui,
                cx,
                &testing.paragraph,
                Style {
                    size: cx.ty.body,
                    weight: t.typography.weight_regular,
                    color: t.colors.muted_foreground,
                },
            );
        };
        let right = |ui: &mut Ui| {
            code_panel(
                ui,
                cx,
                "testing-code",
                "Screenshot test example",
                "Screenshot test",
                "rust",
                TESTING,
            )
        };
        if cx.l.desktop() {
            columns(ui, cx.l.gap, &[cx.l.span(5), cx.l.span(7)], |i, ui| {
                if i == 0 {
                    left(ui)
                } else {
                    right(ui)
                }
            });
        } else {
            left(ui);
            ui.add_space(t.spacing.s5);
            right(ui);
        }
    });
}
