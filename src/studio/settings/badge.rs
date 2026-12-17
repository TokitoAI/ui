//! The small status pill beside a settings row's label.
use super::*;
use crate::theme::weighted_galley;
use crate::Tokens;
use egui::{pos2, vec2, Color32, CornerRadius, Rect, Response, Sense, Stroke, StrokeKind, Ui};

pub(super) fn row_badge_width(ui: &Ui, t: &Tokens, b: RowBadge<'_>) -> f32 {
    let g = weighted_galley(
        ui,
        b.text,
        t.typography.detail,
        t.typography.weight_medium,
        Color32::PLACEHOLDER,
    );
    g.size().x
        + t.spacing.s2 * 2.0
        + if b.spinner {
            t.spacing.s2_5 + t.spacing.s1 + t.sizes.stroke
        } else {
            0.0
        }
}

/// Fill and ink of a status pill of `kind`.
pub(crate) fn badge_colors(
    t: &Tokens,
    kind: crate::components::BannerKind,
) -> (Color32, Color32, Option<Color32>) {
    use crate::components::BannerKind as K;
    let wash = |c: Color32| c.gamma_multiply(t.opacity.badge);
    match kind {
        K::Info => (
            t.colors.card,
            t.colors.subtle_foreground,
            Some(t.colors.border),
        ),
        K::Accent => (t.colors.primary_soft, t.colors.primary, None),
        K::Warning => (wash(t.colors.warning), t.colors.warning, None),
        K::Danger => (wash(t.colors.destructive), t.colors.destructive, None),
        K::Success => (wash(t.colors.success), t.colors.success, None),
    }
}

pub(super) fn paint_row_badge(ui: &Ui, t: &Tokens, b: RowBadge<'_>, rect: Rect) {
    let (fill, ink, stroke) = badge_colors(t, b.kind);
    let r = CornerRadius::same((t.studio.row_badge_height / 2.0) as u8);
    ui.painter().rect_filled(rect, r, fill);
    if let Some(s) = stroke {
        ui.painter().rect_stroke(
            rect.shrink(t.sizes.stroke * 0.5),
            r,
            Stroke::new(t.sizes.stroke, s),
            StrokeKind::Outside,
        );
    }
    let rtl = crate::theme::is_rtl(ui.ctx());
    let mut run = crate::theme::Run::new(rtl, rect, t.spacing.s2);
    if b.spinner {
        crate::components::paint_spinner(
            ui,
            t,
            pos2(
                run.x() + if rtl { -1.0 } else { 1.0 } * (t.spacing.s1 + t.sizes.stroke),
                rect.center().y,
            ),
            t.spacing.s2_5,
            ink,
        );
        run.advance(t.spacing.s2_5 + (t.spacing.s1 + t.sizes.stroke));
    }
    let g = weighted_galley(
        ui,
        b.text,
        t.typography.detail,
        t.typography.weight_medium,
        ink,
    );
    ui.painter().galley(
        pos2(run.left(g.size().x), rect.center().y - g.size().y / 2.0),
        g,
        ink,
    );
}

/// A status pill on its own (20 tall, 11.5 / 500, no glyph): the same pill a
/// [`SettingsRow::badge`] draws, for a header ("Current plan") or a value.
/// The pill is not interactive; assistive technology reads it as a label with
/// its text.
///
/// ```
/// # use tokito_ui::{components::BannerKind, studio::{row_badge, RowBadge}, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// row_badge(ui, &t, RowBadge::new(BannerKind::Info, "Current plan"));
/// # });
/// ```
pub fn row_badge(ui: &mut Ui, t: &Tokens, badge: RowBadge<'_>) -> Response {
    let w = row_badge_width(ui, t, badge);
    let (rect, response) =
        ui.allocate_exact_size(vec2(w, t.studio.row_badge_height), Sense::hover());
    response.widget_info(|| crate::a11y::labelled(egui::Role::Label, true, badge.text));
    paint_row_badge(ui, t, badge, rect);
    response
}
