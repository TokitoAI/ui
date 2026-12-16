use super::*;
use crate::components::*;
use crate::icons;
use crate::tokens::Tokens;
use egui::{Align, Layout, RichText, Stroke, Ui, Vec2};
use std::hash::Hash;

/// Interaction result from [`status_card`] and [`status_overlay`].
#[must_use]
pub struct StatusOverlayResponse<R> {
    /// Value returned by the caller's content closure.
    pub inner: R,
    /// The user activated the optional header action.
    pub action_clicked: bool,
    /// The user dismissed the overlay with its close button.
    pub dismissed: bool,
}

/// A compact, dismissible status card that participates in its parent's
/// layout.
///
/// Use this for persistent workspace state that has a natural home in a side
/// rail or panel. Unlike [`status_overlay`], it never creates a foreground
/// layer, so it cannot cover adjacent controls. Domain content is supplied by
/// `add_contents`; the component owns the surface, header, optional action,
/// and close affordance.
pub fn status_card<R>(
    ui: &mut Ui,
    t: &Tokens,
    kind: BannerKind,
    glyph: &str,
    title: &str,
    action_label: Option<&str>,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> StatusOverlayResponse<R> {
    status_card_frame(ui, t, kind, glyph, title, action_label, false, add_contents)
}

/// A compact, dismissible floating status panel.
///
/// This is the shared primitive for contextual summaries that must sit above
/// a workspace without becoming an undismissable obstruction. Domain content
/// is supplied by `add_contents`; the component owns the surface, header,
/// optional action and close affordance. Consumers should remember dismissal
/// state and provide another discoverable route back to the same information.
pub fn status_overlay<R>(
    ctx: &egui::Context,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    anchor_offset: Vec2,
    width: f32,
    kind: BannerKind,
    glyph: &str,
    title: &str,
    action_label: Option<&str>,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> StatusOverlayResponse<R> {
    let mut inner = None;

    egui::Area::new(egui::Id::unique(id_source))
        .anchor(egui::Align2::RIGHT_TOP, anchor_offset)
        .order(crate::tokens::Layers::OVERLAY)
        .interactable(true)
        .show(ctx, |ui| {
            ui.set_width(width);
            inner = Some(status_card_frame(
                ui,
                t,
                kind,
                glyph,
                title,
                action_label,
                true,
                add_contents,
            ));
        });

    inner.expect("status overlay content is always rendered")
}

fn status_card_frame<R>(
    ui: &mut Ui,
    t: &Tokens,
    kind: BannerKind,
    glyph: &str,
    title: &str,
    action_label: Option<&str>,
    floating: bool,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> StatusOverlayResponse<R> {
    let accent = match kind {
        BannerKind::Success => t.colors.success,
        BannerKind::Danger => t.colors.destructive,
        BannerKind::Warning => t.colors.warning,
        BannerKind::Info => t.colors.subtle_foreground,
        BannerKind::Accent => t.colors.primary,
    };
    let mut dismissed = false;
    let mut action_clicked = false;
    let shadow = if floating {
        t.elevation.sm
    } else {
        egui::epaint::Shadow::NONE
    };
    let response = egui::Frame::new()
        .fill(t.colors.card)
        .stroke(Stroke::new(t.sizes.stroke, t.colors.border))
        .inner_margin(egui::Margin::symmetric(
            t.spacing.s3 as i8,
            t.spacing.s2_5 as i8,
        ))
        .corner_radius(t.radius.rounding_md())
        .shadow(shadow)
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(icons::icon(glyph, t.typography.body, accent));
                ui.label(RichText::new(title).strong().color(t.colors.foreground));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if icon_button(
                        ui,
                        t,
                        icons::ph::X,
                        t.spacing.s5 - t.spacing.half,
                        t.colors.subtle_foreground,
                    )
                    .on_hover_text("Dismiss")
                    .clicked()
                    {
                        dismissed = true;
                    }
                    if let Some(label) = action_label {
                        action_clicked = text_button(
                            ui,
                            t,
                            ButtonKind::Secondary,
                            label,
                            t.spacing.s5 - t.spacing.half,
                        )
                        .clicked();
                    }
                });
            });
            ui.add_space(t.spacing.s1_5);
            add_contents(ui)
        });

    crate::a11y::describe(&response.response, egui::Role::Status, title);
    StatusOverlayResponse {
        inner: response.inner,
        action_clicked,
        dismissed,
    }
}
