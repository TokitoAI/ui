use crate::tokens::Tokens;
use crate::{icons, lerp_color};
use egui::{vec2, Align, Response, Sense, TextStyle, Ui, Vec2};
use std::hash::Hash;

/// A trail like "Projects › Hardware › Power". Every segment but the last is
/// a link back up; the last is where you are. Returns one [`Response`] per
/// segment, in order, so each can also take a drop.
pub fn breadcrumb(
    ui: &mut Ui,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    segments: &[&str],
) -> Vec<Response> {
    let id = ui.make_persistent_id(id_source);
    let font = TextStyle::Body.resolve(ui.style());
    let mut responses = Vec::with_capacity(segments.len());
    crate::a11y::group(ui, id, egui::Role::Navigation, "Breadcrumb", |ui| {
        ui.allocate_ui_with_layout(
            vec2(ui.available_width(), t.sizes.target_size),
            crate::theme::horizontal(ui.ctx(), Align::Center),
            |ui| {
                ui.spacing_mut().item_spacing.x = t.spacing.s1;
                for (index, segment) in segments.iter().enumerate() {
                    let last = index + 1 == segments.len();
                    if index > 0 {
                        let glyph =
                            crate::theme::directional_icon(ui.ctx(), icons::ph::CARET_RIGHT);
                        let (rect, _) =
                            ui.allocate_exact_size(Vec2::splat(t.sizes.icon_sm), Sense::hover());
                        ui.painter().text(
                            rect.center(),
                            egui::Align2::CENTER_CENTER,
                            glyph,
                            icons::font(t.sizes.icon_sm),
                            t.colors.muted_foreground,
                        );
                    }
                    // A long name never pushes the trail off: each segment gets at
                    // most a share of the row.
                    let room =
                        (ui.available_width() / (segments.len() - index) as f32).max(t.spacing.s7);
                    let galley = crate::components::elided(
                        ui,
                        segment,
                        font.clone(),
                        t.colors.foreground,
                        room,
                    );
                    let pad = vec2(t.spacing.s1, t.spacing.half);
                    let (rect, _) = ui.allocate_exact_size(
                        crate::focus::target(t, galley.size() + pad * 2.0),
                        Sense::hover(),
                    );
                    let response = ui.interact(rect, id.with(index), Sense::click());
                    crate::a11y::describe(&response, egui::Role::Link, segment);
                    if last {
                        crate::a11y::node(&response, |n| {
                            n.set_aria_current(egui::accesskit::AriaCurrent::Page)
                        });
                    }
                    crate::focus::ring(ui, &response);
                    let hv = if last {
                        0.0
                    } else {
                        crate::motion::hover(ui, response.id, response.hovered())
                    };
                    if hv > 0.0 {
                        ui.painter().rect_filled(
                            rect,
                            t.radius.rounding_xs(),
                            t.colors.card_hover.gamma_multiply(hv),
                        );
                    }
                    let ink = if last {
                        t.colors.foreground
                    } else {
                        lerp_color(t.colors.subtle_foreground, t.colors.foreground, hv)
                    };
                    ui.painter().galley(rect.min + pad, galley, ink);
                    if !last && response.hovered() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    responses.push(response.on_hover_text(*segment));
                }
            },
        );
    });
    responses
}
