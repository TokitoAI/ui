use super::*;
use crate::theme::weighted_galley;
use crate::Tokens;
use egui::{pos2, vec2, Color32, Pos2, Response, Sense, Shape, Stroke, Ui};

/// What a [`usage_ring`] shows.
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
#[must_use]
pub struct UsageRing<'a> {
    /// The share of the window used, 0–100: the arc's length.
    pub used_percent: u8,
    pub level: UsageLevel,
    /// Draw a closed circle in the level colour whatever `used_percent` is:
    /// running on top-ups, or out of credits.
    pub full: bool,
    /// 18 in the header, 12 in the composer note.
    pub diameter: f32,
    /// A count 6 pt right of the ring, 12 / 500 in the level colour ("58
    /// left", "372 top-up").
    pub label: Option<&'a str>,
}

impl UsageRing<'_> {
    /// The ring for a window: its level from [`UsageLevel::from`], and a full
    /// circle when the window is used up (`exhausted` or `topup`).
    pub fn for_window(used_percent: u8, exhausted: bool, topup: bool) -> UsageRing<'static> {
        UsageRing {
            used_percent,
            level: UsageLevel::from(used_percent, exhausted, topup),
            full: exhausted || topup,
            diameter: crate::tokens::Sizes::default().icon_button,
            label: None,
        }
    }
}

/// Paint a ring: a `border_strong` track, and the used arc from 12 o'clock
/// clockwise with butt ends, so a part-filled ring never reads as a spinner.
pub(super) fn paint_ring(ui: &Ui, t: &Tokens, center: Pos2, ring: &UsageRing<'_>) {
    let stroke_w = if ring.diameter <= t.sizes.icon_sm {
        t.sizes.stroke_heavy
    } else {
        t.studio.usage_stroke
    };
    let r = (ring.diameter - stroke_w) / 2.0;
    let ink = ring.level.ink(t);
    let frac = if ring.full {
        1.0
    } else {
        (ring.used_percent.min(100) as f32 / 100.0).clamp(0.0, 1.0)
    };
    ui.painter()
        .circle_stroke(center, r, Stroke::new(stroke_w, t.colors.border_strong));
    if frac >= 0.999 {
        ui.painter()
            .circle_stroke(center, r, Stroke::new(stroke_w, ink));
    } else if frac > 0.0 {
        let start = -std::f32::consts::FRAC_PI_2;
        let sweep = frac * std::f32::consts::TAU;
        let n = ((sweep / std::f32::consts::TAU) * t.studio.usage_arc_segments)
            .ceil()
            .max(2.0) as usize;
        let pts: Vec<Pos2> = (0..=n)
            .map(|i| {
                let a = start + sweep * i as f32 / n as f32;
                center + vec2(a.cos(), a.sin()) * r
            })
            .collect();
        ui.painter()
            .add(Shape::line(pts, Stroke::new(stroke_w, ink)));
    }
}

/// A usage ring on its own (no button): the ring, then its label if any.
pub fn usage_ring(ui: &mut Ui, t: &Tokens, ring: UsageRing<'_>) -> Response {
    let label_g = ring.label.map(|l| {
        weighted_galley(
            ui,
            l,
            t.typography.small,
            t.typography.weight_medium,
            ring.level.ink(t),
        )
    });
    let w = ring.diameter
        + label_g
            .as_ref()
            .map_or(0.0, |g| t.spacing.s1_5 + g.size().x);
    let (rect, response) = ui.allocate_exact_size(vec2(w, ring.diameter), Sense::hover());
    let labels = crate::studio::labels::StudioLabels::get(ui.ctx());
    crate::a11y::describe(
        &response,
        egui::Role::Meter,
        ring.label.unwrap_or(&labels.usage),
    );
    crate::a11y::node(&response, |n| {
        n.set_numeric_value(f64::from(ring.used_percent.min(100)));
        n.set_min_numeric_value(0.0);
        n.set_max_numeric_value(100.0);
    });
    let center = pos2(rect.left() + ring.diameter / 2.0, rect.center().y);
    paint_ring(ui, t, center, &ring);
    if let Some(g) = label_g {
        let ink = ring.level.ink(t);
        ui.painter().galley(
            pos2(
                rect.left() + ring.diameter + t.spacing.s1_5,
                rect.center().y - g.size().y / 2.0,
            ),
            g,
            ink,
        );
    }
    response
}

/// The width of a [`usage_ring_button`] for `ring`.
pub(crate) fn usage_ring_button_width(ui: &Ui, t: &Tokens, ring: &UsageRing<'_>) -> f32 {
    let label_w = ring.label.map_or(0.0, |l| {
        t.spacing.s1_5
            + weighted_galley(
                ui,
                l,
                t.typography.small,
                t.typography.weight_medium,
                Color32::PLACEHOLDER,
            )
            .size()
            .x
    });
    (ring.diameter + label_w + t.spacing.s3).max(t.sizes.control_sm)
}

/// The header's usage button: a 30 pt ghost button holding the ring (and its
/// count, when it has one). `row_hover` on hover and while its popover is
/// `open`. The caller attaches the tooltip and the popover.
pub fn usage_ring_button(ui: &mut Ui, t: &Tokens, ring: UsageRing<'_>, open: bool) -> Response {
    let label_g = ring.label.map(|l| {
        weighted_galley(
            ui,
            l,
            t.typography.small,
            t.typography.weight_medium,
            ring.level.ink(t),
        )
    });
    let content_w = ring.diameter
        + label_g
            .as_ref()
            .map_or(0.0, |g| t.spacing.s1_5 + g.size().x);
    let w = usage_ring_button_width(ui, t, &ring);
    let (rect, response) = ui.allocate_exact_size(
        crate::focus::target(t, vec2(w, t.sizes.control_sm)),
        Sense::click(),
    );
    crate::focus::ring(ui, &response);
    let labels = crate::studio::labels::StudioLabels::get(ui.ctx());
    let name = match ring.label {
        Some(l) => crate::studio::labels::fill(&labels.credits_value, &[("value", l)]),
        None => labels.credits.clone(),
    };
    response.widget_info(|| crate::a11y::labelled(egui::Role::Button, ui.is_enabled(), &name));
    let hv = crate::motion::hover(ui, response.id, response.hovered() || open);
    if hv > 0.001 {
        ui.painter().rect_filled(
            rect,
            t.radius.rounding_sm(),
            t.colors.row_hover.gamma_multiply(hv),
        );
    }
    let x0 = rect.center().x - content_w / 2.0;
    paint_ring(
        ui,
        t,
        pos2(x0 + ring.diameter / 2.0, rect.center().y),
        &ring,
    );
    if let Some(g) = label_g {
        let ink = ring.level.ink(t);
        ui.painter().galley(
            pos2(
                x0 + ring.diameter + t.spacing.s1_5,
                rect.center().y - g.size().y / 2.0,
            ),
            g,
            ink,
        );
    }
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response
}
