//! The questions, as an accordion.
use egui::Ui;
use tokito_ui::components as c;

use super::{band, columns, Tone};
use crate::app::Page;
use crate::content::{id, Content};
use crate::layout::Cx;
use crate::widgets::{rich, section_heading, Style};

/// Draws the FAQ section: the heading beside the questions on a wide page, above them otherwise.
pub fn show(ui: &mut Ui, cx: &Cx, page: &mut Page) {
    let t = cx.t;
    band(ui, cx, id::FAQ, Tone::Raised, None, |ui| {
        let Page { content, faq, .. } = page;
        let heading = |ui: &mut Ui, content: &Content| {
            section_heading(ui, cx, &content.faq_heading);
        };
        if cx.l.desktop() {
            columns(ui, cx.l.gap, &[cx.l.span(4), cx.l.span(8)], |i, ui| {
                if i == 0 {
                    heading(ui, content);
                } else {
                    accordion(ui, cx, content, faq);
                }
            });
        } else {
            heading(ui, content);
            ui.add_space(t.spacing.s6);
            accordion(ui, cx, content, faq);
        }
    });
}

fn accordion(ui: &mut Ui, cx: &Cx, content: &Content, faq: &mut c::AccordionState) {
    let t = cx.t;
    let keys: Vec<String> = (0..content.faq.len()).map(|n| format!("faq-{n}")).collect();
    let _ = c::Accordion::new(ui, "faq-accordion")
        .variant(c::AccordionVariant::Separated)
        .show_controlled(ui, t, faq, |acc| {
            for (n, item) in content.faq.iter().enumerate() {
                acc.item(&keys[n], item.question, |ui| {
                    rich(
                        ui,
                        cx,
                        &item.answer,
                        Style {
                            size: cx.ty.body,
                            weight: t.typography.weight_regular,
                            color: t.colors.muted_foreground,
                        },
                    );
                });
            }
        });
}
