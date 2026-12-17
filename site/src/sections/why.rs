//! Why the library exists.
use egui::Ui;

use super::{band, cap, columns, Tone};
use crate::app::Page;
use crate::content::id;
use crate::layout::Cx;
use crate::widgets::{rich, section_heading, Style};

/// Draws the "Why we built it" section.
pub fn show(ui: &mut Ui, cx: &Cx, page: &Page) {
    let (heading, paragraphs) = &page.content.why;
    let t = cx.t;
    band(ui, cx, id::WHY, Tone::Page, None, |ui| {
        let style = Style {
            size: cx.ty.lead - 1.0,
            weight: t.typography.weight_regular,
            color: t.colors.muted_foreground,
        };
        let text = |ui: &mut Ui| {
            for (i, paragraph) in paragraphs.iter().enumerate() {
                if i > 0 {
                    ui.add_space(t.spacing.s4);
                }
                rich(ui, cx, paragraph, style);
            }
        };
        if cx.l.desktop() {
            columns(
                ui,
                cx.l.gap,
                &[cx.l.span(4), cx.l.span(8).min(cx.m.lead)],
                |i, ui| {
                    if i == 0 {
                        section_heading(ui, cx, heading);
                    } else {
                        ui.add_space(t.spacing.s2);
                        text(ui);
                    }
                },
            );
        } else {
            section_heading(ui, cx, heading);
            ui.add_space(t.spacing.s5);
            ui.scope(|ui| {
                cap(ui, cx.m.short);
                text(ui);
            });
        }
    });
}
