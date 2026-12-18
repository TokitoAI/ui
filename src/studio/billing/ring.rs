//! The usage ring: how much of a credit window is used, drawn as an arc.
use super::*;
use crate::theme::weighted_galley;
use crate::Tokens;
use egui::{pos2, vec2, Color32, Pos2, Response, Sense, Shape, Stroke, Ui};

/// What a [`usage_ring`] shows. Build it with [`UsageRing::for_window`].
///
/// ```
/// # use tokito_ui::studio::{UsageLevel, UsageRing};
/// let mut ring = UsageRing::for_window(62, false, false);
/// ring.label = Some("58 left");
/// assert_eq!(ring.level, UsageLevel::Accent);
/// ```
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
#[must_use]
pub struct UsageRing<'a> {
    /// The share of the window used, 0–100: the arc's length. Above 100
    /// counts as 100.
    pub used_percent: u8,
    /// The arc's colour.
    pub level: UsageLevel,
    /// Draw a closed circle in the level colour whatever `used_percent` is:
    /// running on top-ups, or out of credits.
    pub full: bool,
    /// The ring's diameter in points: 18 in the header, 12 in the composer note.
    pub diameter: f32,
    /// A count 6 pt right of the ring, 12 / 500 in the level colour ("58
    /// left", "372 top-up"). It also names the ring for assistive technology.
    pub label: Option<&'a str>,
}

impl UsageRing<'_> {
    /// The ring for a window: its level from [`UsageLevel::from`], and a full
    /// circle when the window is used up (`exhausted` or `topup`). The diameter
    /// is `sizes.icon_button` and there is no label.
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

/// Paint a ring: a `border` track, and the used arc from 12 o'clock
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
        .circle_stroke(center, r, Stroke::new(stroke_w, t.colors.border));
    if frac >= 0.999 {
        ui.painter()
            .circle_stroke(center, r, Stroke::new(stroke_w, ink));
    } else if frac > 0.0 {
        let start = -std::f32::consts::FRAC_PI_2;
        let sweep = frac * std::f32::consts::TAU;
        let n = ((sweep / std::f32::consts::TAU) * t.studio.usage_arc_segments)
            .ceil()
            .max(2.0) as usize;
        // The arc runs the way the reading direction does: clockwise, or
        // anticlockwise in a right-to-left layout.
        let side = if crate::theme::is_rtl(ui.ctx()) {
            -1.0
        } else {
            1.0
        };
        let pts: Vec<Pos2> = (0..=n)
            .map(|i| {
                let a = start + sweep * i as f32 / n as f32;
                center + vec2(side * a.cos(), a.sin()) * r
            })
            .collect();
        ui.painter()
            .add(Shape::line(pts, Stroke::new(stroke_w, ink)));
    }
}

/// A usage ring on its own (no button): the ring, then its label if any.
///
/// ```
/// # use tokito_ui::{studio::{usage_ring, UsageRing}, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// let mut ring = UsageRing::for_window(62, false, false);
/// ring.label = Some("58 left");
/// usage_ring(ui, &t, ring);
/// # });
/// ```
///
/// # Accessibility
///
/// Not interactive. Reported as an [`egui::Role::Meter`] named by the label,
/// or by the `usage` label of [`StudioLabels`](crate::studio::StudioLabels)
/// when there is none, with a numeric value of `used_percent` on a 0 to 100
/// scale.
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
    let rtl = crate::theme::is_rtl(ui.ctx());
    let mut run = crate::theme::Run::new(rtl, rect, 0.0);
    let center = pos2(run.centre(ring.diameter), rect.center().y);
    paint_ring(ui, t, center, &ring);
    run.advance(ring.diameter);
    run.advance(t.spacing.s1_5);
    if let Some(g) = label_g {
        let ink = ring.level.ink(t);
        ui.painter().galley(
            pos2(run.left(g.size().x), rect.center().y - g.size().y / 2.0),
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
///
/// ```
/// # use tokito_ui::{studio::{usage_ring_button, UsageRing}, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// let mut popover_open = false;
/// let ring = UsageRing::for_window(62, false, false);
/// let button = usage_ring_button(ui, &t, ring, popover_open);
/// if button.clicked() {
///     popover_open = !popover_open;
/// }
/// # let _ = popover_open;
/// # });
/// ```
///
/// # Keyboard
///
/// The button senses clicks: it takes Tab focus, draws the focus ring, and a
/// focused button is activated like any egui click target (Enter or Space).
///
/// # Accessibility
///
/// Reported as an [`egui::Role::Button`]. Its name is the `credits_value`
/// label filled with the ring's label, or the plain `credits` label when the
/// ring has none (both [`StudioLabels`](crate::studio::StudioLabels)).
pub fn usage_ring_button(ui: &mut Ui, t: &Tokens, mut ring: UsageRing<'_>, open: bool) -> Response {
    // The ring lives inside the button's row: its outer edge never passes it.
    ring.diameter = ring.diameter.min(t.sizes.control_sm);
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
    // The content is centred, and starts at the button's start side of the middle.
    let rtl = crate::theme::is_rtl(ui.ctx());
    let mut run = crate::theme::Run::at(
        rtl,
        if rtl {
            rect.center().x + content_w / 2.0
        } else {
            rect.center().x - content_w / 2.0
        },
    );
    paint_ring(
        ui,
        t,
        pos2(run.centre(ring.diameter), rect.center().y),
        &ring,
    );
    run.advance(ring.diameter);
    run.advance(t.spacing.s1_5);
    if let Some(g) = label_g {
        let ink = ring.level.ink(t);
        ui.painter().galley(
            pos2(run.left(g.size().x), rect.center().y - g.size().y / 2.0),
            g,
            ink,
        );
    }
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response
}
