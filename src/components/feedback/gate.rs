use crate::components::*;
use crate::icons;
use crate::tokens::Tokens;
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
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// # use tokito_ui::{components::*, icons::ph};
/// let t = tokito_ui::theme::tokens(ui.ctx());
/// gate_overlay(ui,&t,ph::INFO,"Locked","Sign in to continue.",ph::CHECK,"Sign in");
/// # });
/// ```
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
    gate_overlay_with(
        ui,
        t,
        ui.next_auto_id(),
        Gate::new(heading, body, button_label)
            .badge(badge_icon)
            .icon(button_icon),
    )
    .clicked()
}
#[non_exhaustive]
#[must_use]
pub struct Gate<'a> {
    heading: &'a str,
    body: &'a str,
    button_label: &'a str,
    badge: &'a str,
    icon: &'a str,
    busy: bool,
}
impl<'a> Gate<'a> {
    pub fn new(heading: &'a str, body: &'a str, button_label: &'a str) -> Self {
        Self {
            heading,
            body,
            button_label,
            badge: "",
            icon: "",
            busy: false,
        }
    }
    pub fn badge(mut self, glyph: &'a str) -> Self {
        self.badge = glyph;
        self
    }
    pub fn icon(mut self, glyph: &'a str) -> Self {
        self.icon = glyph;
        self
    }
    pub fn busy(mut self, busy: bool) -> Self {
        self.busy = busy;
        self
    }
}
/// Fill the supplied region and return the call-to-action response.
/// Render this in place of gated content so hidden controls cannot take focus.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// # use tokito_ui::components::*;
/// let t=tokito_ui::theme::tokens(ui.ctx());
/// gate_overlay_with(ui,&t,"cloud",Gate::new("Cloud","Connect to continue","Sign in"));
/// # });
/// ```
pub fn gate_overlay_with(
    ui: &mut Ui,
    t: &Tokens,
    id: impl std::hash::Hash + std::fmt::Debug,
    gate: Gate<'_>,
) -> egui::Response {
    let Gate {
        heading,
        body,
        button_label,
        badge: badge_icon,
        icon: button_icon,
        busy,
    } = gate;
    let id = ui.make_persistent_id(id);
    let rect = ui.available_rect_before_wrap();
    // Claim the whole area as click-and-drag so nothing behind it is
    // clickable while gated — `Sense::hover()` alone does not intercept
    // clicks under egui 0.35's hit-testing (a hover-only rect never blocks
    // a click from reaching whatever egui would otherwise hit at that
    // position), so it would silently fail to actually gate the area.
    // Intercept the pointer without adding an empty tab stop before the action.
    ui.allocate_rect(rect, Sense::hover());
    let shield = ui.interact(rect, id, Sense::CLICK | Sense::DRAG);
    if busy {
        crate::a11y::busy(&shield);
    }
    crate::a11y::node(&shield, |n| n.set_description(body));
    crate::a11y::describe(&shield, egui::Role::Region, heading);

    // Layer 1: a near-opaque base — the closest egui gets to a heavy
    // backdrop scrim without real blur support.
    let scrim = t.colors.scrim;
    ui.painter().rect_filled(rect, 0.0, scrim);

    // Interpolate a single translucent mesh. Overlapping translucent fills
    // accumulate alpha and leave visible bands on light surfaces.
    let radius = (rect.width().min(rect.height()) * 0.42).max(t.feedback.gate_min_radius);
    const SEGMENTS: u32 = 64;
    let mut glow = egui::Mesh::default();
    glow.colored_vertex(rect.center(), t.colors.violet_soft);
    for i in 0..=SEGMENTS {
        let delta = Vec2::angled(std::f32::consts::TAU * i as f32 / SEGMENTS as f32) * radius;
        glow.colored_vertex(
            rect.center() + delta * 0.5,
            t.colors
                .primary_soft
                .gamma_multiply(t.opacity.gate_glow_edge),
        );
        glow.colored_vertex(rect.center() + delta, egui::Color32::TRANSPARENT);
        if i > 0 {
            let outer = i * 2 + 2;
            glow.add_triangle(0, outer - 3, outer - 1);
            glow.add_triangle(outer - 3, outer - 2, outer - 1);
            glow.add_triangle(outer - 2, outer, outer - 1);
        }
    }
    ui.painter_at(rect).add(glow);

    ui.scope_builder(
        crate::a11y::parent(UiBuilder::new().id_salt(id).max_rect(rect), shield.id),
        |ui| {
            ui.set_clip_rect(rect.intersect(ui.clip_rect()));
            egui::ScrollArea::vertical()
                .id_salt(id)
                .max_height(rect.height())
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.with_layout(Layout::top_down(Align::Center), |ui| {
                        ui.add_space(
                            (rect.height() * 0.5 - t.feedback.gate_content_inset)
                                .max(rect.height() * 0.12),
                        );

                        if rect.height() >= t.feedback.gate_content_inset * 2. {
                            let tile_side = t.feedback.gate_tile_size;
                            let tile_resp = crate::brand::brand_tile(ui, tile_side);
                            if !badge_icon.is_empty() {
                                let badge_d = t.sizes.control_sm;
                                let badge_c = if crate::theme::is_rtl(ui.ctx()) {
                                    tile_resp.rect.left_bottom()
                                        + egui::vec2(badge_d, -badge_d) * 0.32
                                } else {
                                    tile_resp.rect.right_bottom() - Vec2::splat(badge_d * 0.32)
                                };
                                // Separation ring so the badge reads as sitting *on* the tile
                                // rather than merging into it.
                                ui.painter().circle_filled(
                                    badge_c,
                                    badge_d * 0.5 + (t.spacing.s1 - t.sizes.stroke),
                                    scrim,
                                );
                                ui.painter().circle_filled(
                                    badge_c,
                                    badge_d * 0.5,
                                    t.colors.primary,
                                );
                                ui.painter().text(
                                    badge_c,
                                    egui::Align2::CENTER_CENTER,
                                    badge_icon,
                                    icons::font(badge_d * 0.56),
                                    t.colors.primary_foreground,
                                );
                            }
                            ui.add_space(t.spacing.s5);
                        }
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
                        let r = ui
                            .add_enabled_ui(!busy, |ui| {
                                if busy {
                                    text_button_state(
                                        ui,
                                        t,
                                        ButtonKind::Primary,
                                        ButtonSize::Md,
                                        button_label,
                                        ButtonState::busy(),
                                    )
                                } else if button_icon.is_empty() {
                                    text_button(
                                        ui,
                                        t,
                                        ButtonKind::Primary,
                                        button_label,
                                        t.sizes.control_lg,
                                    )
                                } else {
                                    icon_text_button(
                                        ui,
                                        t,
                                        ButtonKind::Primary,
                                        button_icon,
                                        button_label,
                                        t.sizes.control_lg,
                                    )
                                }
                            })
                            .inner;
                        if busy {
                            crate::a11y::busy(&r);
                            crate::a11y::disabled(&r);
                        }
                        r
                    })
                    .inner
                })
                .inner
        },
    )
    .inner
}
