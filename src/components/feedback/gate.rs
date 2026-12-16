use crate::components::*;
use crate::tokens::Tokens;
use crate::{icons, lerp_color};
use egui::{Align, Layout, RichText, Sense, TextStyle, Ui, UiBuilder, Vec2};

/// A full-bleed gated / locked state: a heavy tinted scrim filling `ui`'s
/// current available rect, with a centred vertical stack — a rounded
/// brand-tile visual carrying a small corner badge glyph, a display-weight
/// heading, one muted subline, and a primary CTA with a leading icon.
///
/// egui has no real backdrop blur, so the scrim is approximated with a
/// high-opacity base fill plus a soft two-layer accent glow behind the
/// card for depth, rather than a translucent wash over live content —
/// give this its own `Ui` scoped to exactly the region that should read as
/// gated (e.g. a `CentralPanel` spanning a message list *and* its
/// composer), not a thin strip over just part of it.
///
/// Generalized on purpose: only the icon, heading, body copy, and button
/// icon/label are baked in here — what the button *does* is entirely the
/// caller's concern. Today's only consumer is the chat panel's Tokito
/// Cloud sign-in gate, but any future gated/empty chrome state (a locked
/// feature, an unconfigured integration, …) can reuse this unchanged.
///
/// Returns `true` on the frame the CTA is clicked.
#[allow(clippy::too_many_arguments)]
pub fn gate_overlay(
    ui: &mut Ui,
    t: &Tokens,
    badge_icon: &str,
    heading: &str,
    body: &str,
    button_icon: &str,
    button_label: &str,
) -> bool {
    let rect = ui.available_rect_before_wrap();
    // Claim the whole area as click-and-drag so nothing behind it is
    // clickable while gated — `Sense::hover()` alone does not intercept
    // clicks under egui 0.35's hit-testing (a hover-only rect never blocks
    // a click from reaching whatever egui would otherwise hit at that
    // position), so it would silently fail to actually gate the area.
    // Intercept the pointer without adding an empty tab stop before the action.
    let shield = ui.allocate_rect(rect, Sense::CLICK | Sense::DRAG);
    crate::a11y::describe(&shield, egui::Role::Region, heading);

    // Layer 1: a near-opaque base — the closest egui gets to a heavy
    // backdrop scrim without real blur support.
    let scrim = t.colors.scrim;
    ui.painter().rect_filled(rect, 0.0, scrim);

    // Layer 2: a soft accent glow centred behind the card, for depth — not
    // a real blur, but a multi-step alpha ramp (several concentric fills,
    // each fainter and larger than the last) reads as a soft falloff
    // rather than the hard-edged concentric rings a single pair of flat
    // circles produced. Colour drifts from `primary` at the rim to
    // `accent_2` at the core so the glow itself carries the two-tone brand
    // gradient instead of a flat wash.
    let glow_r = (rect.width().min(rect.height()) * 0.42).max(t.feedback.gate_min_radius);
    const GLOW_STEPS: usize = 7;
    for step in 0..GLOW_STEPS {
        // `f` sweeps 0.0 (outermost, faintest) .. 1.0 (innermost, most
        // saturated) — painted in that order so each smaller, stronger
        // ring layers on top of the softer ones behind it.
        let f = step as f32 / (GLOW_STEPS - 1) as f32;
        let r = glow_r * (1.0 - f * 0.8);
        let colour = lerp_color(t.colors.primary_soft, t.colors.violet_soft, f);
        let step_colour = colour.gamma_multiply(egui::lerp(t.opacity.gate_glow_edge..=1.0, f));
        ui.painter().circle_filled(rect.center(), r, step_colour);
    }

    let mut clicked = false;
    ui.scope_builder(
        crate::a11y::parent(UiBuilder::new().max_rect(rect), shield.id),
        |ui| {
            ui.allocate_ui_with_layout(rect.size(), Layout::top_down(Align::Center), |ui| {
                ui.add_space(
                    (rect.height() * 0.5 - t.feedback.gate_content_inset).max(rect.height() * 0.12),
                );

                // Visual: the brand tile with a small lock badge overlapped at
                // its bottom-right corner (falls back to a plain rounded tile
                // if the caller ever needs a badge-less variant — not needed
                // today, so not parameterised yet).
                let tile_side = t.feedback.gate_tile_size;
                let tile_resp = crate::brand::brand_tile(ui, tile_side);
                let badge_d = t.sizes.control_sm;
                let badge_c = tile_resp.rect.right_bottom() - Vec2::splat(badge_d * 0.32);
                // Separation ring so the badge reads as sitting *on* the tile
                // rather than merging into it.
                ui.painter().circle_filled(
                    badge_c,
                    badge_d * 0.5 + (t.spacing.s1 - t.sizes.stroke),
                    scrim,
                );
                ui.painter()
                    .circle_filled(badge_c, badge_d * 0.5, t.colors.primary);
                ui.painter().text(
                    badge_c,
                    egui::Align2::CENTER_CENTER,
                    badge_icon,
                    icons::font(badge_d * 0.56),
                    t.colors.primary_foreground,
                );

                ui.add_space(t.spacing.s5);
                ui.label(
                    RichText::new(heading)
                        .text_style(TextStyle::Heading)
                        .strong()
                        .color(t.colors.foreground),
                );
                ui.add_space(t.spacing.s2);
                ui.label(
                    RichText::new(body)
                        .size(t.typography.body)
                        .color(t.colors.subtle_foreground),
                );
                ui.add_space(t.spacing.s5);
                if icon_text_button(
                    ui,
                    t,
                    ButtonKind::Primary,
                    button_icon,
                    button_label,
                    t.sizes.control_lg - t.spacing.half,
                )
                .clicked()
                {
                    clicked = true;
                }
            });
        },
    );
    clicked
}
