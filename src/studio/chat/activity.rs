use super::*;
use crate::components::*;
use crate::lerp_color;
use crate::tokens::Tokens;
use egui::{pos2, vec2, Align, Layout, Response, RichText, Sense, Ui};
use std::hash::Hash;

/// Assistant activity bubble for slow background work.
///
/// This is the "premium but quiet" loading state for chat: normal assistant
/// bubble chrome, a compact status row, three breathing dots, and product-
/// facing detail copy. It deliberately avoids backend/provider wording; the
/// host supplies the `label` and `detail` copy.
///
/// `id_source` scopes child ids so multiple activity bubbles can coexist
/// without reflow making their animation state fight.
pub fn chat_activity(
    ui: &mut Ui,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    label: &str,
    detail: &str,
) {
    ui.push_id(id_source, |ui| {
        let said = if detail.trim().is_empty() {
            label.to_owned()
        } else {
            format!("{label}: {detail}")
        };
        // A polite, busy status: assistive technology hears the work, not
        // the three animated dots.
        let node = ui.scope_id().with("chat_activity");
        crate::a11y::group(ui, node, egui::Role::Status, &said, |ui| {
            crate::a11y::node_by_id(ui.ctx(), ui.unique_id(), |n| {
                n.set_live(egui::accesskit::Live::Polite);
                n.set_busy();
            });
            chat_bubble(ui, t, BubbleKind::AssistantPanel, |ui| {
                let available = ui.available_width().max(0.0);
                let content_width = if available < t.studio.chat_compact_width {
                    available
                } else {
                    available.min(t.sizes.panel_width)
                };
                let time = crate::motion::time(ui);
                ui.allocate_ui_with_layout(
                    vec2(content_width, 0.0),
                    Layout::top_down(Align::Min).with_cross_justify(true),
                    |ui| {
                        ui.horizontal(|ui| {
                            badge(ui, t, label);
                            ui.add_space(t.spacing.s1);
                            activity_dots(ui, t, time);
                        });

                        if !detail.trim().is_empty() {
                            ui.add_space(t.spacing.s2);
                            ui.add(
                                egui::Label::new(
                                    RichText::new(detail)
                                        .italics()
                                        .color(t.colors.subtle_foreground),
                                )
                                .wrap(),
                            );
                        }
                    },
                );
            });
        });
    });
}

fn activity_dots(ui: &mut Ui, t: &Tokens, time: f32) -> Response {
    let (rect, response) =
        ui.allocate_exact_size(vec2(t.sizes.control_md, t.spacing.s3_5), Sense::hover());
    let painter = ui.painter();
    for i in 0..3 {
        let x = rect.left() + (t.spacing.s2 - t.sizes.stroke) + i as f32 * t.spacing.s2_5;
        let wave = ((time * t.studio.chat_wave_rate + i as f32 * t.studio.chat_wave_phase).sin()
            * 0.5
            + 0.5)
            .clamp(0.0, 1.0);
        let radius = t.spacing.half + wave * t.studio.chat_wave_growth;
        let ink = lerp_color(
            t.colors.muted_foreground,
            t.colors.primary,
            egui::lerp(
                t.studio.opacity.activity_rest..=t.studio.opacity.activity_peak,
                wave,
            ),
        );
        painter.circle_filled(
            pos2(x, rect.center().y),
            radius,
            ink.gamma_multiply(t.studio.opacity.activity_dot),
        );
    }
    response
}
