//! The assistant's "still working" bubble.

use super::*;
use crate::components::*;
use crate::lerp_color;
use crate::tokens::Tokens;
use egui::{pos2, vec2, Align, Response, RichText, Sense, Ui};
use std::hash::Hash;

/// Draw an assistant bubble for slow background work.
///
/// This is the quiet loading state for chat: an assistant-panel bubble with a
/// badge showing `label`, three breathing dots, and `detail` in italics under
/// them. The host supplies both strings; the widget adds no wording of its
/// own. A blank `detail` leaves the italic line out.
///
/// `id_source` scopes child ids so several activity bubbles can coexist
/// without their animation state fighting.
///
/// # Accessibility
///
/// The bubble is a `Role::Status` group, marked busy and polite-live, named
/// "label: detail" (or just the label when `detail` is blank). The dots are
/// decoration and add nothing to that name.
///
/// ```
/// # use tokito_ui::{studio::chat_activity, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// chat_activity(ui, &t, "activity", "Working", "Checking the 12 V rail against the part list.");
/// # });
/// ```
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
                    crate::theme::vertical(ui.ctx()),
                    |ui| {
                        ui.with_layout(crate::theme::horizontal(ui.ctx(), Align::Center), |ui| {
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
    // The slot is exactly as wide as the dots at their largest, so the pill
    // pads both ends by its own margin and nothing more.
    let reach = t.spacing.half + t.studio.chat_wave_growth;
    let (rect, response) = ui.allocate_exact_size(
        vec2(2.0 * reach + 2.0 * t.spacing.s2_5, t.spacing.s3_5),
        Sense::hover(),
    );
    let painter = ui.painter();
    for i in 0..3 {
        let inset = reach + i as f32 * t.spacing.s2_5;
        let x = crate::theme::start_x(crate::theme::is_rtl(ui.ctx()), rect, inset, 0.0);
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
