//! An eyebrow, a heading and a lead.
use egui::Ui;

use super::rich_text::{eyebrow, heading, rich, Style};
use crate::content::Heading;
use crate::layout::Cx;

/// Draws `h` as the H2 of a section, aligned to the start and at most `Measures::heading` wide.
pub fn section_heading(ui: &mut Ui, cx: &Cx, h: &Heading) {
    ui.scope(|ui| {
        ui.set_max_width(cx.m.heading.min(ui.available_width()));
        eyebrow(ui, cx, h.eyebrow);
        ui.add_space(cx.t.spacing.s2);
        heading(ui, cx, 2, h.title);
        if let Some(lead) = &h.lead {
            ui.add_space(cx.t.spacing.s3);
            let style = Style {
                size: cx.ty.lead,
                weight: cx.t.typography.weight_regular,
                color: cx.t.colors.muted_foreground,
            };
            rich(ui, cx, lead, style);
        }
    });
}
