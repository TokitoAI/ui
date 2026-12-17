//! Four numbers about the library.
use egui::{RichText, Ui};
use tokito_ui::theme;

use super::{band, columns, Tone};
use crate::app::Page;
use crate::content::id;
use crate::layout::Cx;

fn stat(ui: &mut Ui, cx: &Cx, value: &str, label: &str) {
    let t = cx.t;
    ui.label(theme::weight(
        RichText::new(value)
            .size(cx.ty.h2 + 8.0)
            .color(t.colors.foreground)
            .line_height(Some(cx.ty.h2 + 12.0)),
        t.typography.weight_semibold,
    ));
    ui.label(
        RichText::new(label)
            .size(cx.ty.small)
            .color(t.colors.muted_foreground),
    );
}

/// Draws the stats band.
pub fn show(ui: &mut Ui, cx: &Cx, page: &Page) {
    let stats = &page.content.stats;
    let pad = cx.l.pad;
    let mut tight = *cx;
    tight.l.pad = (pad / 2.0).min(cx.t.spacing.s7);
    band(ui, &tight, id::STATS, Tone::Raised, None, |ui| {
        let per_row = if cx.l.phone() { 2 } else { stats.len() };
        for row in stats.chunks(per_row) {
            let gap = cx.l.gap;
            let width = (ui.available_width() - gap * (per_row as f32 - 1.0)) / per_row as f32;
            columns(ui, gap, &vec![width; row.len()], |i, ui| {
                stat(ui, cx, &row[i].value, row[i].label);
            });
            ui.add_space(cx.t.spacing.s5);
        }
        ui.add_space(-cx.t.spacing.s5);
    });
}
