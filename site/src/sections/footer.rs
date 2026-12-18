//! Links and the licence.
use egui::{RichText, Ui};
use tokito_ui::{brand_mark, components as c};

use super::{band, columns, Tone};
use crate::app::Page;
use crate::layout::Cx;
use crate::widgets::{caption, follow, muted};

/// Draws the footer.
pub fn show(ui: &mut Ui, cx: &Cx, page: &Page) {
    let t = cx.t;
    let footer = &page.content.footer;
    let mut compact = *cx;
    compact.l.pad = (cx.l.pad / 2.0).min(t.spacing.s8);
    band(ui, &compact, "footer", Tone::Raised, None, |ui| {
        let per_row = cx.l.pick(1, 2, 4);
        let gap = cx.l.gap;
        let width = (ui.available_width() - gap * (per_row as f32 - 1.0)) / per_row as f32;
        for row in footer.columns.chunks(per_row) {
            columns(ui, gap, &vec![width; row.len()], |i, ui| {
                let column = &row[i];
                if i == 0 && std::ptr::eq(column, &footer.columns[0]) {
                    ui.horizontal(|ui| {
                        let _ = brand_mark(ui, cx.t.spacing.s4_5);
                        ui.label(tokito_ui::theme::weight(
                            RichText::new(column.title)
                                .size(t.typography.subtitle)
                                .color(t.colors.foreground),
                            t.typography.weight_semibold,
                        ));
                    });
                } else {
                    ui.label(tokito_ui::theme::weight(
                        RichText::new(column.title)
                            .size(cx.ty.small)
                            .color(t.colors.foreground),
                        t.typography.weight_semibold,
                    ));
                }
                ui.add_space(t.spacing.s2);
                if let Some(text) = column.text {
                    muted(ui, cx, text);
                }
                for (label, href) in &column.links {
                    if c::Link::new(label).show(ui, t).clicked() {
                        follow(ui.ctx(), href);
                    }
                }
            });
            ui.add_space(cx.l.gap);
        }
        ui.add_space(t.spacing.s4);
        caption(ui, cx, footer.legal);
    });
}
