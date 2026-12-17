//! A card with an icon tile, a heading and text.
use egui::{vec2, Align2, FontId, Sense, Ui};

use super::rich_text::{heading, rich, Style};
use crate::content::Rich;
use crate::layout::Cx;

/// Draws one card: a tile of `primary_soft` holding `icon`, then `title` and `body`. The card is at least
/// `inner_height` tall inside its padding, so a row of cards can match. Returns the height its content needs.
pub fn feature_card(
    ui: &mut Ui,
    cx: &Cx,
    icon: &str,
    title: &str,
    body: &Rich,
    inner_height: f32,
) -> f32 {
    let t = cx.t;
    egui::Frame::new()
        .fill(t.colors.card)
        .stroke((t.sizes.stroke, t.colors.border))
        .corner_radius(t.radius.rounding_lg())
        .inner_margin(t.spacing.s5)
        .show(ui, |ui| {
            let top = ui.cursor().min.y;
            ui.set_width(ui.available_width());
            ui.set_min_height(inner_height);
            let (rect, _) = ui.allocate_exact_size(vec2(40.0, 40.0), Sense::hover());
            ui.painter()
                .rect_filled(rect, t.radius.rounding_md(), t.colors.primary_soft);
            ui.painter().text(
                rect.center(),
                Align2::CENTER_CENTER,
                icon,
                FontId::proportional(t.sizes.icon_lg),
                t.colors.primary,
            );
            ui.add_space(t.spacing.s4);
            heading(ui, cx, 3, title);
            ui.add_space(t.spacing.s2);
            rich(
                ui,
                cx,
                body,
                Style {
                    size: cx.ty.small + 1.0,
                    weight: t.typography.weight_regular,
                    color: t.colors.muted_foreground,
                },
            );
            let needed = ui.cursor().min.y - top;
            needed
        })
        .inner
}
