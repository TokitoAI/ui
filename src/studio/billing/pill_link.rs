//! The "Pro plan ›" pill that links to Plan & billing.
use crate::brand::{paint_plan_icon, plan_icon_width, PlanIcon};
use crate::studio::settings::badge_colors;
use crate::theme::weighted_galley;
use crate::{icons, lerp_color, Tokens};
use egui::{
    pos2, vec2, Align2, Color32, CornerRadius, Rect, Response, Sense, Stroke, StrokeKind, Ui,
};

/// The tone of a [`pill_link`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum PillTone {
    /// `row_hover` fill, `border`, `subtle_foreground`.
    Neutral,
    /// The warning status tone ("Pro · ends Dec 28").
    Warning,
    /// The destructive status tone ("Pro · payment failed").
    Danger,
}

/// What a [`pill_link`] shows. Build it with [`PillLink::new`].
///
/// ```
/// # use tokito_ui::studio::{PillLink, PillTone, Plan, PlanIcon};
/// let mut link = PillLink::new("Pro plan", PillTone::Neutral);
/// link.icon = Some(PlanIcon::Bundled(Plan::Pro));
/// ```
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
#[must_use]
pub struct PillLink<'a> {
    /// A 14 pt plan icon before the text.
    pub icon: Option<PlanIcon>,
    /// The link text, 12 pt medium. It is the accessible name.
    pub text: &'a str,
    /// The colour tone of the pill.
    pub tone: PillTone,
}

impl<'a> PillLink<'a> {
    /// A text-only link.
    pub fn new(text: &'a str, tone: PillTone) -> Self {
        Self {
            icon: None,
            text,
            tone,
        }
    }
}

/// A clickable round pill: a 14 pt plan icon, the text (12 / 500) and a 12 pt
/// caret. On hover the neutral pill takes `card_hover`, `border_strong` and
/// `foreground`; the toned ones deepen their wash. "Pro plan ›" on the Account page,
/// which opens Plan & billing.
///
/// ```
/// # use tokito_ui::{studio::{pill_link, PillLink, PillTone, Plan, PlanIcon}, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// let mut link = PillLink::new("Pro plan", PillTone::Neutral);
/// link.icon = Some(PlanIcon::Bundled(Plan::Pro));
/// if pill_link(ui, &t, link).clicked() {
///     // Open Plan & billing.
/// }
/// # });
/// ```
///
/// # Keyboard
///
/// The pill senses clicks: it takes Tab focus, draws the focus ring, and a
/// focused pill is activated like any egui click target (Enter or Space).
///
/// # Accessibility
///
/// Reported as an [`egui::Role::Link`] named by the text.
pub fn pill_link(ui: &mut Ui, t: &Tokens, p: PillLink<'_>) -> Response {
    let g = weighted_galley(
        ui,
        p.text,
        t.typography.small,
        t.typography.weight_medium,
        Color32::PLACEHOLDER,
    );
    let icon_w = p
        .icon
        .map_or(0.0, |_| plan_icon_width(t.spacing.s3_5) + t.spacing.s1);
    let left_pad = if p.icon.is_some() {
        t.spacing.s1_5
    } else {
        t.spacing.s2 + t.sizes.stroke
    };
    let w = left_pad
        + icon_w
        + g.size().x
        + t.spacing.s1
        + t.spacing.s3
        + (t.spacing.s2 - t.sizes.stroke);
    let (rect, response) = ui.allocate_exact_size(
        crate::focus::target(t, vec2(w, t.spacing.s5 - t.spacing.half)),
        Sense::click(),
    );
    crate::focus::ring(ui, &response);
    response.widget_info(|| crate::a11y::labelled(egui::Role::Link, true, p.text));
    let hv = crate::motion::hover(ui, response.id, response.hovered());
    let (fill, ink, stroke) = match p.tone {
        PillTone::Neutral => (
            lerp_color(t.colors.row_hover, t.colors.card_hover, hv),
            lerp_color(t.colors.subtle_foreground, t.colors.foreground, hv),
            Some(lerp_color(t.colors.border, t.colors.border_strong, hv)),
        ),
        PillTone::Warning | PillTone::Danger => {
            let kind = if p.tone == PillTone::Warning {
                crate::components::BannerKind::Warning
            } else {
                crate::components::BannerKind::Danger
            };
            let (fill, ink, _) = badge_colors(t, kind);
            (
                fill.gamma_multiply(1.0 + t.studio.opacity.pill_hover_gain * hv),
                ink,
                None,
            )
        }
    };
    let r = CornerRadius::same((t.radius.md - t.sizes.stroke) as u8);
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
    let mut run = crate::theme::Run::new(rtl, rect, left_pad);
    if let Some(icon) = p.icon {
        let iw = plan_icon_width(t.spacing.s3_5);
        paint_plan_icon(
            ui,
            t,
            icon,
            Rect::from_center_size(
                pos2(run.centre(iw), rect.center().y),
                vec2(iw, t.spacing.s3_5),
            ),
        );
        run.advance(iw + t.spacing.s1);
    }
    let gw = g.size().x;
    ui.painter().galley(
        pos2(run.left(gw), rect.center().y - g.size().y / 2.0),
        g,
        ink,
    );
    run.advance(gw);
    run.advance(t.spacing.s1);
    run.advance(t.spacing.s1_5);
    ui.painter().text(
        pos2(run.x(), rect.center().y),
        Align2::CENTER_CENTER,
        crate::theme::directional_icon(ui.ctx(), icons::ph::CARET_RIGHT),
        icons::font(t.sizes.icon_sm),
        ink,
    );
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response
}
