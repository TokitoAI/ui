//! What the components do for keyboards and screen readers.
use egui::{Frame, Margin, Ui};
use tokito_ui::{components as c, icons::ph};

use super::{band, cap, columns, Tone};
use crate::app::Page;
use crate::content::id;
use crate::layout::Cx;
use crate::widgets::{body, feature_card, follow, rich, section_heading, Style};

const ICONS: [&str; 6] = [
    ph::TREE_STRUCTURE,
    ph::COMMAND,
    ph::TARGET,
    ph::CURSOR_CLICK,
    ph::WAVE_SINE,
    ph::TRANSLATE,
];

/// Draws the Accessibility section.
pub fn show(ui: &mut Ui, cx: &Cx, page: &Page) {
    let t = cx.t;
    let a = &page.content.accessibility;
    band(ui, cx, id::ACCESSIBILITY, Tone::Raised, None, |ui| {
        section_heading(ui, cx, &a.heading);
        ui.add_space(t.spacing.s6);
        let per_row = cx.l.pick(1, 2, 3);
        let width = (ui.available_width() - cx.l.gap * (per_row as f32 - 1.0)) / per_row as f32;
        for (row, cards) in a.cards.chunks(per_row).enumerate() {
            let key = ui.scope_id().with(("card-row", row));
            let height = ui.data(|d| d.get_temp::<f32>(key)).unwrap_or(0.0);
            let mut needed = 0.0_f32;
            columns(ui, cx.l.gap, &vec![width; cards.len()], |i, ui| {
                let n = row * per_row + i;
                needed = needed.max(feature_card(
                    ui,
                    cx,
                    ICONS[n],
                    cards[i].title,
                    &cards[i].body,
                    height,
                ));
            });
            if (needed - height).abs() > 0.5 {
                ui.data_mut(|d| d.insert_temp(key, needed));
                ui.ctx().request_repaint();
            }
            ui.add_space(cx.l.gap);
        }
        ui.add_space(t.spacing.s3);
        ui.scope(|ui| {
            cap(ui, cx.m.prose);
            body(ui, cx, a.line);
            ui.add_space(t.spacing.s5);
            Frame::new()
                .fill(t.colors.primary_soft)
                .stroke((t.sizes.stroke, t.colors.border))
                .corner_radius(t.radius.rounding_lg())
                .inner_margin(Margin::same(t.spacing.s5 as i8))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    rich(
                        ui,
                        cx,
                        &a.notice,
                        Style {
                            size: cx.ty.body,
                            weight: t.typography.weight_regular,
                            color: t.colors.foreground,
                        },
                    );
                    ui.add_space(t.spacing.s3);
                    if c::Button::new(a.notice_link)
                        .variant(c::ActionVariant::Outline)
                        .leading_icon(ph::TEXT_ALIGN_LEFT)
                        .show(ui, t)
                        .clicked()
                    {
                        follow(ui.ctx(), "?view=text");
                    }
                });
        });
    });
}
