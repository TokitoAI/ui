//! Plan and credits primitives: the usage level, the header usage ring, the
//! credits meter and its popover summary, the composer's low-credits note,
//! the plan picker's options, and the clickable plan pill.
//!
//! Every number is formatted by the caller from what the server sends; these
//! only draw. A state that needs attention is said once, in its row; these
//! primitives carry it as colour on a count, a bar or an arc, never as a
//! tinted banner or a glyph tile.

use crate::brand::{paint_plan_icon, plan_icon_width, PlanIcon};
use crate::components::{button_visuals, hover_t, paint_button_chrome, paint_spinner, ButtonKind};
use crate::studio::settings::{badge_colors, next_card_row, row_badge, RowBadge};
use crate::theme::{text_format, weighted_galley, W_MEDIUM, W_REGULAR, W_SEMIBOLD};
use crate::{icons, lerp_color, Tokens};
use egui::text::LayoutJob;
use egui::{
    pos2, vec2, Align2, Color32, CornerRadius, Pos2, Rect, Response, Sense, Shape, Stroke,
    StrokeKind, Ui, UiBuilder,
};

// ---------------------------------------------------------------------------
// usage level
// ---------------------------------------------------------------------------

/// How much of a credit window is used, as one of four looks. Red is only for
/// a window with nothing left to spend: a used-up week with top-ups left is
/// a warning, because the run still goes ahead.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum UsageLevel {
    /// Under 50 % used: `text_2`.
    Quiet,
    /// 50–74 %: `accent` (the count stays in `text`).
    Accent,
    /// 75 % or more, or running on top-up credits: `warning`.
    Warning,
    /// Nothing left to spend (`state: exhausted`): `danger`.
    Danger,
}

impl UsageLevel {
    /// The level for a window's `used_percent` and the credits `state`.
    pub fn from(used_percent: u8, exhausted: bool, topup: bool) -> UsageLevel {
        if exhausted {
            UsageLevel::Danger
        } else if topup || used_percent >= 75 {
            UsageLevel::Warning
        } else if used_percent >= 50 {
            UsageLevel::Accent
        } else {
            UsageLevel::Quiet
        }
    }

    /// The colour of a bar or an arc at this level.
    pub fn ink(self, t: &Tokens) -> Color32 {
        match self {
            UsageLevel::Quiet => t.text_2,
            UsageLevel::Accent => t.accent,
            UsageLevel::Warning => t.warning,
            UsageLevel::Danger => t.danger,
        }
    }

    /// The colour of a count at this level: `text` until it needs attention.
    pub fn count_ink(self, t: &Tokens) -> Color32 {
        match self {
            UsageLevel::Quiet | UsageLevel::Accent => t.text,
            UsageLevel::Warning => t.warning,
            UsageLevel::Danger => t.danger,
        }
    }
}

// ---------------------------------------------------------------------------
// usage ring
// ---------------------------------------------------------------------------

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
            diameter: 18.0,
            label: None,
        }
    }
}

/// Paint a ring: a `border_strong` track, and the used arc from 12 o'clock
/// clockwise with butt ends, so a part-filled ring never reads as a spinner.
fn paint_ring(ui: &Ui, t: &Tokens, center: Pos2, ring: &UsageRing<'_>) {
    let stroke_w = if ring.diameter <= t.icon_sm { 2.0 } else { 2.5 };
    let r = (ring.diameter - stroke_w) / 2.0;
    let ink = ring.level.ink(t);
    let frac = if ring.full {
        1.0
    } else {
        (ring.used_percent.min(100) as f32 / 100.0).clamp(0.0, 1.0)
    };
    ui.painter()
        .circle_stroke(center, r, Stroke::new(stroke_w, t.border_strong));
    if frac >= 0.999 {
        ui.painter()
            .circle_stroke(center, r, Stroke::new(stroke_w, ink));
    } else if frac > 0.0 {
        let start = -std::f32::consts::FRAC_PI_2;
        let sweep = frac * std::f32::consts::TAU;
        let n = ((sweep / std::f32::consts::TAU) * 64.0).ceil().max(2.0) as usize;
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
    let label_g = ring
        .label
        .map(|l| weighted_galley(ui, l, t.typography.small, W_MEDIUM, ring.level.ink(t)));
    let w = ring.diameter + label_g.as_ref().map_or(0.0, |g| t.space_1_5 + g.size().x);
    let (rect, response) = ui.allocate_exact_size(vec2(w, ring.diameter), Sense::hover());
    crate::a11y::describe(&response, egui::Role::Meter, ring.label.unwrap_or("Usage"));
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
                rect.left() + ring.diameter + t.space_1_5,
                rect.center().y - g.size().y / 2.0,
            ),
            g,
            ink,
        );
    }
    response
}

/// The width of a [`usage_ring_button`] for `ring`.
pub(crate) fn usage_ring_button_width(ui: &Ui, ring: &UsageRing<'_>) -> f32 {
    let t = crate::theme::tokens(ui.ctx());
    let label_w = ring.label.map_or(0.0, |l| {
        t.space_1_5
            + weighted_galley(ui, l, t.typography.small, W_MEDIUM, Color32::PLACEHOLDER)
                .size()
                .x
    });
    (ring.diameter + label_w + t.space_3).max(t.control_sm)
}

/// The header's usage button: a 30 pt ghost button holding the ring (and its
/// count, when it has one). `row_hover` on hover and while its popover is
/// `open`. The caller attaches the tooltip and the popover.
pub fn usage_ring_button(ui: &mut Ui, t: &Tokens, ring: UsageRing<'_>, open: bool) -> Response {
    let label_g = ring
        .label
        .map(|l| weighted_galley(ui, l, t.typography.small, W_MEDIUM, ring.level.ink(t)));
    let content_w = ring.diameter + label_g.as_ref().map_or(0.0, |g| t.space_1_5 + g.size().x);
    let w = usage_ring_button_width(ui, &ring);
    let (rect, response) = ui.allocate_exact_size(
        crate::focus::target(t, vec2(w, t.control_sm)),
        Sense::click(),
    );
    crate::focus::ring(ui, t, &response);
    let name = match ring.label {
        Some(l) => format!("Credits: {l}"),
        None => "Credits".to_owned(),
    };
    response.widget_info(|| crate::a11y::labeled(egui::Role::Button, ui.is_enabled(), &name));
    let hv = hover_t(ui, response.id, response.hovered() || open);
    if hv > 0.001 {
        ui.painter()
            .rect_filled(rect, t.rounding_sm(), t.row_hover.gamma_multiply(hv));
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
                x0 + ring.diameter + t.space_1_5,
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

// ---------------------------------------------------------------------------
// usage bar, meter, summary, note
// ---------------------------------------------------------------------------

/// A 6 pt bar, radius 3, on a `row_selected` track. The fill eases to a new
/// value over 300 ms.
fn usage_bar(ui: &mut Ui, t: &Tokens, id: egui::Id, used_percent: u8, ink: Color32) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), t.space_1_5), Sense::hover());
    let target = (used_percent.min(100) as f32 / 100.0).clamp(0.0, 1.0);
    let frac = crate::motion::value(ui.ctx(), id, target, t.motion.slow);
    ui.painter().rect_filled(
        rect,
        CornerRadius::same((t.space_1 - t.stroke) as u8),
        t.row_selected,
    );
    if frac > 0.0 {
        let w = (rect.width() * frac).max(t.space_1_5).min(rect.width());
        ui.painter().rect_filled(
            Rect::from_min_size(rect.min, vec2(w, rect.height())),
            CornerRadius::same((t.space_1 - t.stroke) as u8),
            ink,
        );
    }
}

/// The left/right line under a bar: 12 in `text_2`, with an optional 12 pt
/// spinner before the right text.
fn bar_footer(ui: &mut Ui, t: &Tokens, left: &str, right: &str, spinner: bool) {
    let lg = weighted_galley(ui, left, t.typography.small, W_REGULAR, t.text_2);
    let rg = weighted_galley(ui, right, t.typography.small, W_REGULAR, t.text_2);
    let h = lg.size().y.max(rg.size().y);
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), h), Sense::hover());
    response.widget_info(|| crate::a11y::labeled(egui::Role::Label, true, left));
    ui.painter().galley(rect.min, lg, t.text_2);
    let rx = rect.right() - rg.size().x;
    let rr = Rect::from_min_size(pos2(rx, rect.top()), rg.size());
    ui.interact(rr, response.id.with("right"), Sense::hover())
        .widget_info(|| crate::a11y::labeled(egui::Role::Label, true, right));
    ui.painter().galley(rr.min, rg, t.text_2);
    if spinner {
        paint_spinner(
            ui,
            pos2(rx - t.space_1_5 - t.space_1_5, rect.center().y),
            t.space_3,
            t.text_2,
        );
    }
}

/// What a [`usage_meter`] shows. Every string is formatted by the caller.
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
#[must_use]
pub struct UsageMeter<'a> {
    /// "This week", or "Team credits this week" for an org pool.
    pub label: &'a str,
    /// Credits left, formatted ("412").
    pub left: &'a str,
    /// The window's allowance, formatted ("635").
    pub total: &'a str,
    pub used_percent: u8,
    pub level: UsageLevel,
    /// "Resets Mon 5:30 AM".
    pub reset_text: &'a str,
    /// "35% used", or "Updating…" while a refresh is failing.
    pub right_text: &'a str,
    /// A 12 pt spinner before `right_text`.
    pub right_spinner: bool,
    /// The last known value while the server can't be reached: the count in
    /// `text_2`, the bar in `text_3`.
    pub stale: bool,
}

impl<'a> UsageMeter<'a> {
    /// Start with a current, active window. Set `level` for top-ups or exhaustion.
    pub fn new(label: &'a str, left: &'a str, total: &'a str, used_percent: u8) -> Self {
        Self {
            label,
            left,
            total,
            used_percent,
            level: UsageLevel::from(used_percent, false, false),
            reset_text: "",
            right_text: "",
            right_spinner: false,
            stale: false,
        }
    }
}

/// The credits row of a settings card: "{label} … {left} left of {total}", a
/// 6 pt bar, then the reset time and the used share. About 78 tall, padded 16
/// at the sides and 14 above and below; a hairline above it when it isn't the
/// card's first row.
pub fn usage_meter(ui: &mut Ui, t: &Tokens, m: UsageMeter<'_>) -> Response {
    let (card, idx, _) = next_card_row(ui);
    let id = card.with(("usage_meter", idx));
    let top = ui.cursor().top();
    let full_w = ui.available_width();
    if idx > 0 {
        ui.painter().hline(
            ui.max_rect().left()..=ui.max_rect().left() + full_w,
            top + 0.5,
            Stroke::new(t.stroke, t.border_soft),
        );
    }
    let inner = Rect::from_min_max(
        pos2(ui.max_rect().left() + t.space_4, top + t.space_3_5),
        pos2(ui.max_rect().left() + full_w - t.space_4, f32::INFINITY),
    );
    let mut child = ui.new_child(UiBuilder::new().max_rect(inner).id_salt(id));
    child.spacing_mut().item_spacing = vec2(0.0, 0.0);
    let (count_ink, bar_ink) = if m.stale {
        (t.text_2, t.text_3)
    } else {
        (m.level.count_ink(t), m.level.ink(t))
    };

    // Line 1: the label, and the count on the right.
    let lg = weighted_galley(&child, m.label, t.typography.label, W_MEDIUM, t.text);
    let mut job = LayoutJob::default();
    job.append(
        &format!("{} left", m.left),
        0.0,
        text_format(t.typography.label, count_ink, W_SEMIBOLD),
    );
    job.append(
        &format!(" of {}", m.total),
        0.0,
        text_format(t.typography.small, t.text_2, W_REGULAR),
    );
    let cg = child.fonts_mut(|f| f.layout_job(job));
    let h1 = lg.size().y.max(cg.size().y);
    let (r1, resp) = child.allocate_exact_size(vec2(inner.width(), h1), Sense::hover());
    let summary = format!("{}: {} left of {}", m.label, m.left, m.total);
    resp.widget_info(|| crate::a11y::labeled(egui::Role::Label, true, &summary));
    // Align the two on their baselines: both rows are one line, so their
    // bottoms differ only by their descents, which scale with the size.
    child
        .painter()
        .galley(pos2(r1.left(), r1.bottom() - lg.size().y), lg, t.text);
    child.painter().galley(
        pos2(r1.right() - cg.size().x, r1.bottom() - cg.size().y),
        cg,
        count_ink,
    );
    child.add_space(t.space_2_5);
    usage_bar(&mut child, t, id.with("bar"), m.used_percent, bar_ink);
    child.add_space(t.space_2);
    bar_footer(&mut child, t, m.reset_text, m.right_text, m.right_spinner);
    let bottom = child.min_rect().bottom() + t.space_3_5;
    let (rect, response) = ui.allocate_exact_size(vec2(full_w, bottom - top), Sense::hover());
    let _ = rect;
    response
}

/// What a [`usage_summary`] shows: the body of the header ring's popover.
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
#[must_use]
pub struct UsageSummary<'a> {
    /// "Pro · credits this week", 11.5 / 500 in `text_3`.
    pub title: &'a str,
    /// "412", 20 / 600.
    pub left: &'a str,
    /// " of 635 left", 12.5 in `text_2`.
    pub of_total: &'a str,
    pub used_percent: u8,
    pub level: UsageLevel,
    pub reset_text: &'a str,
    pub right_text: &'a str,
    pub stale: bool,
    /// Draw the bar and the footer line. Off for an org with no weekly
    /// window, where there is nothing to fill.
    pub bar: bool,
}

impl<'a> UsageSummary<'a> {
    /// A current window with a usage bar and no footer text.
    pub fn new(title: &'a str, left: &'a str, of_total: &'a str, used_percent: u8) -> Self {
        Self {
            title,
            left,
            of_total,
            used_percent,
            level: UsageLevel::from(used_percent, false, false),
            reset_text: "",
            right_text: "",
            stale: false,
            bar: true,
        }
    }
}

/// The header ring's popover body: a small title, the big count, a 6 pt bar,
/// and the reset / used line. Sits in a 256 wide [`popover`](crate::components::popover)
/// above a [`menu_separator`](crate::menu::menu_separator) and the "Plan &
/// billing" [`menu_row`](crate::menu::menu_row).
pub fn usage_summary(ui: &mut Ui, t: &Tokens, s: UsageSummary<'_>) {
    let id = ui.scope_id().with(("usage_summary", s.title));
    let pad = t.space_2;
    let w = ui.available_width();
    let top = ui.cursor().top();
    let inner = Rect::from_min_max(
        pos2(ui.max_rect().left() + pad, top + pad),
        pos2(ui.max_rect().left() + w - pad, f32::INFINITY),
    );
    let mut c = ui.new_child(UiBuilder::new().max_rect(inner).id_salt(id));
    c.spacing_mut().item_spacing = vec2(0.0, 0.0);
    let (count_ink, bar_ink) = if s.stale {
        (t.text_2, t.text_3)
    } else {
        (s.level.count_ink(t), s.level.ink(t))
    };
    let tg = weighted_galley(&c, s.title, t.typography.detail, W_MEDIUM, t.text_3);
    let (tr, tresp) = c.allocate_exact_size(vec2(inner.width(), tg.size().y), Sense::hover());
    tresp.widget_info(|| crate::a11y::labeled(egui::Role::Label, true, s.title));
    c.painter().galley(tr.min, tg, t.text_3);
    c.add_space(t.space_1_5);
    let mut job = LayoutJob::default();
    job.append(
        s.left,
        0.0,
        text_format(t.typography.title, count_ink, W_SEMIBOLD),
    );
    job.append(
        s.of_total,
        t.space_1_5,
        text_format(t.typography.compact, t.text_2, W_REGULAR),
    );
    let bg = c.fonts_mut(|f| f.layout_job(job));
    let (br, bresp) = c.allocate_exact_size(vec2(inner.width(), bg.size().y), Sense::hover());
    let said = format!("{}{}", s.left, s.of_total);
    bresp.widget_info(|| crate::a11y::labeled(egui::Role::Label, true, &said));
    c.painter().galley(br.min, bg, count_ink);
    if s.bar {
        c.add_space(t.space_2_5);
        usage_bar(&mut c, t, id.with("bar"), s.used_percent, bar_ink);
        c.add_space(t.space_2);
        bar_footer(&mut c, t, s.reset_text, s.right_text, false);
    } else if !s.reset_text.is_empty() {
        c.add_space(t.space_1_5);
        bar_footer(&mut c, t, s.reset_text, s.right_text, false);
    }
    let bottom = c.min_rect().bottom() + t.space_2;
    ui.allocate_exact_size(vec2(w, bottom - top), Sense::hover());
}

/// The quiet line above the chat composer when credits run low: a 12 pt ring,
/// `lead` in the level colour, then `rest` in `text_2` ("58 credits left this
/// week" + "· resets Mon 5:30 AM"). One line, never wrapped.
pub fn usage_note(
    ui: &mut Ui,
    t: &Tokens,
    ring: UsageRing<'_>,
    lead: &str,
    rest: &str,
) -> Response {
    let ring = UsageRing {
        diameter: t.space_3,
        label: None,
        ..ring
    };
    let ink = ring.level.ink(t);
    let mut job = LayoutJob::default();
    job.append(lead, 0.0, text_format(t.typography.small, ink, W_REGULAR));
    if !rest.is_empty() {
        job.append(
            rest,
            t.space_1,
            text_format(t.typography.small, t.text_2, W_REGULAR),
        );
    }
    let g = ui.fonts_mut(|f| f.layout_job(job));
    let w = t.space_1 + t.space_3 + t.space_1_5 + g.size().x + t.space_1;
    let h = g.size().y.max(t.space_3);
    let (rect, response) = ui.allocate_exact_size(vec2(w, h), Sense::hover());
    let said = format!("{lead} {rest}");
    response.widget_info(|| crate::a11y::labeled(egui::Role::Label, true, said.trim()));
    paint_ring(
        ui,
        t,
        pos2(rect.left() + t.space_1 + t.space_1_5, rect.center().y),
        &ring,
    );
    ui.painter().galley(
        pos2(
            rect.left() + t.space_1 + t.space_3 + t.space_1_5,
            rect.center().y - g.size().y / 2.0,
        ),
        g,
        ink,
    );
    response
}

// ---------------------------------------------------------------------------
// plan picker
// ---------------------------------------------------------------------------

/// A [`PlanOption`]'s button.
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
#[must_use]
pub struct PlanButton<'a> {
    pub kind: ButtonKind,
    pub label: &'a str,
    /// A disabled button ("Current plan") has no hover and no click.
    pub enabled: bool,
    /// A spinner before the label while the action runs (it is disabled
    /// meanwhile).
    pub busy: bool,
}

impl<'a> PlanButton<'a> {
    /// An enabled plan action.
    pub fn new(kind: ButtonKind, label: &'a str) -> Self {
        Self {
            kind,
            label,
            enabled: true,
            busy: false,
        }
    }
}

/// One column of the plan picker.
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
#[must_use]
pub struct PlanOption<'a> {
    pub icon: PlanIcon,
    /// The plan's name, 14 / 600.
    pub name: &'a str,
    /// An Info pill at the right of the header ("Current plan").
    pub badge: Option<&'a str>,
    /// The headline price, 26 / 600 ("₹2,100", "$25", "₹0").
    pub price: &'a str,
    /// After the price, 12.5 in `text_2` ("a month + GST", "forever").
    pub unit: &'a str,
    /// Under the price, 12 in `text_2`. Its line is reserved even when empty,
    /// so the columns align.
    pub tax_line: Option<&'a str>,
    pub features: &'a [&'a str],
    pub button: PlanButton<'a>,
    /// Under the button, centred, 11.5 in `text_2`.
    pub hint: Option<&'a str>,
    /// Under the button, 12 in `warning`: a problem the person didn't cause
    /// ("Payments are unavailable right now. …").
    pub error: Option<&'a str>,
    /// The recommended option: a 1 px `accent` border at 45 % and accent
    /// check marks.
    pub recommended: bool,
}

impl<'a> PlanOption<'a> {
    /// Create an option with no recommendation, tax line or error.
    pub fn new(
        icon: PlanIcon,
        name: &'a str,
        price: &'a str,
        unit: &'a str,
        button: PlanButton<'a>,
    ) -> Self {
        Self {
            icon,
            name,
            badge: None,
            price,
            unit,
            tax_line: None,
            features: &[],
            button,
            hint: None,
            error: None,
            recommended: false,
        }
    }
}

/// One plan option, filling the width it is given. Returns the button's
/// response. Lay out two side by side with [`plan_option_pair`].
pub fn plan_option(ui: &mut Ui, t: &Tokens, opt: PlanOption<'_>) -> Response {
    plan_option_inner(ui, t, opt, 0.0, 0.0).0
}

/// Two plan options side by side at 0.8 : 1.2 with a 12 pt gap, their buttons
/// aligned. Returns the two buttons' responses.
pub fn plan_option_pair(
    ui: &mut Ui,
    t: &Tokens,
    left: PlanOption<'_>,
    right: PlanOption<'_>,
) -> [Response; 2] {
    let id = ui.scope_id().with("plan_option_pair");
    // Last frame's tallest top part and tallest card: both columns match them,
    // so the buttons line up and the cards end together.
    let target = ui
        .data(|d| d.get_temp::<(f32, f32)>(id))
        .unwrap_or((0.0, 0.0));
    let w = ui.available_width();
    let lw = ((w - t.space_3) * 0.4).floor();
    let rw = w - t.space_3 - lw;
    let top = ui.cursor().min;
    let mut lc = ui.new_child(
        UiBuilder::new()
            .max_rect(Rect::from_min_size(top, vec2(lw, f32::INFINITY)))
            .id_salt("plan_option_left"),
    );
    let (lr, lh) = plan_option_inner(&mut lc, t, left, target.0, target.1);
    let mut rc = ui.new_child(
        UiBuilder::new()
            .max_rect(Rect::from_min_size(
                pos2(top.x + lw + t.space_3, top.y),
                vec2(rw, f32::INFINITY),
            ))
            .id_salt("plan_option_right"),
    );
    let (rr, rh) = plan_option_inner(&mut rc, t, right, target.0, target.1);
    let want = (lh.0.max(rh.0), lh.1.max(rh.1));
    if (want.0 - target.0).abs() > 0.5 || (want.1 - target.1).abs() > 0.5 {
        ui.data_mut(|d| d.insert_temp(id, want));
        ui.ctx().request_repaint();
    }
    let bottom = lc.min_rect().bottom().max(rc.min_rect().bottom());
    ui.allocate_exact_size(vec2(w, bottom - top.y), Sense::hover());
    [lr, rr]
}

/// Draw one option; the part above the button is at least `top_min_h` tall
/// and the whole content at least `total_min_h`. Returns the button's
/// response and the natural heights of the top part and of the content.
fn plan_option_inner(
    ui: &mut Ui,
    t: &Tokens,
    opt: PlanOption<'_>,
    top_min_h: f32,
    total_min_h: f32,
) -> (Response, (f32, f32)) {
    let stroke = if opt.recommended {
        t.accent.gamma_multiply(0.45)
    } else {
        t.border
    };
    let mut natural = 0.0;
    let mut natural_total = 0.0;
    let inner = egui::Frame::new()
        .fill(t.card)
        .stroke(Stroke::new(t.stroke, stroke))
        .corner_radius(t.rounding_md())
        .inner_margin(egui::Margin::same(t.space_4 as i8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
            let w = ui.available_width();
            let start = ui.cursor().top();

            // Header: icon, name, badge on the right.
            let ng = weighted_galley(ui, opt.name, t.typography.body, W_SEMIBOLD, t.text);
            let (hr, hresp) = ui.allocate_exact_size(vec2(w, t.space_5), Sense::hover());
            hresp.widget_info(|| crate::a11y::labeled(egui::Role::Label, true, opt.name));
            let iw = plan_icon_width(t.space_5);
            paint_plan_icon(
                ui,
                t,
                opt.icon,
                Rect::from_min_size(hr.min, vec2(iw, t.space_5)),
            );
            ui.painter().galley(
                pos2(
                    hr.left() + iw + t.space_2,
                    hr.center().y - ng.size().y / 2.0,
                ),
                ng,
                t.text,
            );
            if let Some(badge) = opt.badge {
                let mut bc = ui.new_child(
                    UiBuilder::new()
                        .max_rect(hr)
                        .layout(egui::Layout::right_to_left(egui::Align::Center)),
                );
                row_badge(
                    &mut bc,
                    t,
                    RowBadge {
                        kind: crate::components::BannerKind::Info,
                        text: badge,
                        spinner: false,
                    },
                );
            }

            // Price and unit on one baseline.
            ui.add_space(t.space_3);
            let pg = weighted_galley(ui, opt.price, t.space_5 + t.space_half, W_SEMIBOLD, t.text);
            let ug = weighted_galley(ui, opt.unit, t.typography.compact, W_REGULAR, t.text_2);
            let (pr, presp) = ui.allocate_exact_size(vec2(w, pg.size().y), Sense::hover());
            let said = format!("{} {}", opt.price, opt.unit);
            presp.widget_info(|| crate::a11y::labeled(egui::Role::Label, true, &said));
            let px = pg.size().x;
            ui.painter().galley(pr.min, pg.clone(), t.text);
            // Baselines: the bottom of each row less its descent, which is a
            // fixed share of the font size.
            let base = pr.top() + pg.rows[0].row.height() - (t.space_5 + t.space_half) * 0.24;
            ui.painter().galley(
                pos2(
                    pr.left() + px + t.space_1_5,
                    base - (ug.size().y - t.typography.compact * 0.24),
                ),
                ug,
                t.text_2,
            );
            ui.add_space(t.space_half);
            let tax = opt.tax_line.unwrap_or("");
            let tg = crate::theme::elided_weighted_galley(
                ui,
                tax,
                t.typography.small,
                W_REGULAR,
                t.text_2,
                w,
            );
            let (tr, tresp) =
                ui.allocate_exact_size(vec2(w, tg.size().y.max(t.space_4)), Sense::hover());
            if !tax.is_empty() {
                tresp.widget_info(|| crate::a11y::labeled(egui::Role::Label, true, tax));
                ui.painter().galley(tr.min, tg, t.text_2);
            }

            // Features.
            ui.add_space(t.space_3_5);
            let check_ink = if opt.recommended { t.accent } else { t.text_2 };
            for (i, f) in opt.features.iter().enumerate() {
                if i > 0 {
                    ui.add_space(t.space_2 - t.stroke);
                }
                let mut job = LayoutJob::single_section(
                    (*f).to_owned(),
                    text_format(t.typography.compact, t.text, W_REGULAR),
                );
                job.wrap.max_width = (w - (t.space_5 - t.space_half)).max(1.0);
                let fg = ui.fonts_mut(|fo| fo.layout_job(job));
                let (fr, fresp) = ui.allocate_exact_size(vec2(w, fg.size().y), Sense::hover());
                fresp.widget_info(|| crate::a11y::labeled(egui::Role::Label, true, *f));
                let first_h = fg.rows.first().map_or(t.space_3_5, |r| r.row.height());
                ui.painter().text(
                    pos2(fr.left() + (t.space_2 - t.stroke), fr.top() + first_h / 2.0),
                    Align2::CENTER_CENTER,
                    icons::ph::CHECK,
                    icons::font(t.icon_base),
                    check_ink,
                );
                ui.painter().galley(
                    pos2(fr.left() + (t.space_5 - t.space_half), fr.top()),
                    fg,
                    t.text,
                );
            }
            natural = ui.cursor().top() - start;
            if top_min_h > natural {
                ui.add_space(top_min_h - natural);
            }
            ui.add_space(t.space_4);

            // The button, full width; a subscribe error right under it, then
            // the hint.
            let resp = plan_button(ui, t, opt.button, w);
            if let Some(err) = opt.error {
                ui.add_space(t.space_2);
                let mut job = LayoutJob::single_section(
                    err.to_owned(),
                    crate::studio::settings::para_format(t.space_3, t.warning),
                );
                job.wrap.max_width = w.max(1.0);
                job.halign = egui::Align::Center;
                let eg = ui.fonts_mut(|f| f.layout_job(job));
                let (er, eresp) = ui.allocate_exact_size(vec2(w, eg.size().y), Sense::hover());
                eresp.widget_info(|| crate::a11y::labeled(egui::Role::Label, true, err));
                ui.painter()
                    .galley(pos2(er.center().x, er.top()), eg, t.warning);
            }
            if let Some(hint) = opt.hint {
                ui.add_space(t.space_2);
                let mut job = LayoutJob::single_section(
                    hint.to_owned(),
                    crate::studio::settings::para_format(t.typography.detail, t.text_2),
                );
                job.wrap.max_width = w.max(1.0);
                job.halign = egui::Align::Center;
                let hg = ui.fonts_mut(|f| f.layout_job(job));
                let (hr, hresp) = ui.allocate_exact_size(vec2(w, hg.size().y), Sense::hover());
                hresp.widget_info(|| crate::a11y::labeled(egui::Role::Label, true, hint));
                ui.painter()
                    .galley(pos2(hr.center().x, hr.top()), hg, t.text_2);
            }
            // Measured without the padding added below, so the target can
            // shrink again when the other column does.
            natural_total = ui.cursor().top() - start - (top_min_h - natural).max(0.0);
            let drawn = ui.cursor().top() - start;
            if total_min_h > drawn {
                ui.add_space(total_min_h - drawn);
            }
            resp
        });
    if opt.recommended {
        // A faint inner ring under the accent border lifts the option without
        // a tinted fill.
        ui.painter().rect_stroke(
            inner.response.rect.shrink(t.stroke),
            CornerRadius::same((t.radius_md - 1.0) as u8),
            Stroke::new(t.stroke, t.accent.gamma_multiply(0.10)),
            StrokeKind::Inside,
        );
    }
    (inner.inner, (natural, natural_total))
}

/// A full-width Md (34) button with disabled and busy looks.
fn plan_button(ui: &mut Ui, t: &Tokens, b: PlanButton<'_>, w: f32) -> Response {
    let live = b.enabled && !b.busy;
    let sense = if live { Sense::click() } else { Sense::hover() };
    let (rect, response) =
        ui.allocate_exact_size(crate::focus::target(t, vec2(w, t.control_md)), sense);
    crate::focus::ring(ui, t, &response);
    response.widget_info(|| crate::a11y::labeled(egui::Role::Button, live, b.label));
    let hv = hover_t(ui, response.id, live && response.hovered());
    let (fill, ink, border) = if b.enabled {
        button_visuals(t, b.kind, hv)
    } else {
        (t.card_hover, t.text_disabled, None)
    };
    paint_button_chrome(ui, rect, t, fill, border);
    let wgt = if b.kind == ButtonKind::Secondary || !b.enabled {
        W_MEDIUM
    } else {
        W_SEMIBOLD
    };
    let g = crate::theme::elided_weighted_galley(
        ui,
        b.label,
        t.typography.label,
        wgt,
        ink,
        w - t.space_5,
    );
    let spin_w = if b.busy {
        t.space_3_5 + (t.space_2 - t.stroke)
    } else {
        0.0
    };
    let x = rect.center().x - (g.size().x + spin_w) / 2.0;
    if b.busy {
        paint_spinner(
            ui,
            pos2(x + (t.space_2 - t.stroke), rect.center().y),
            t.space_3_5,
            ink,
        );
    }
    ui.painter()
        .galley(pos2(x + spin_w, rect.center().y - g.size().y / 2.0), g, ink);
    if live && response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response
}

/// A price in a settings row's control slot: `main` at 13 / 500 in `text`,
/// then `sub` at 12 in `text_2` ("₹2,478 a month" + "· incl. GST"). Either
/// may be empty.
pub fn price_value(ui: &mut Ui, t: &Tokens, main: &str, sub: &str) -> Response {
    let mut job = LayoutJob::default();
    job.append(main, 0.0, text_format(t.typography.label, t.text, W_MEDIUM));
    if !sub.is_empty() {
        let gap = if main.is_empty() { 0.0 } else { t.space_1 };
        job.append(
            sub,
            gap,
            text_format(t.typography.small, t.text_2, W_REGULAR),
        );
    }
    let g = ui.fonts_mut(|f| f.layout_job(job));
    let (rect, response) = ui.allocate_exact_size(g.size(), Sense::hover());
    let said = format!("{main} {sub}");
    response.widget_info(|| crate::a11y::labeled(egui::Role::Label, true, said.trim()));
    ui.painter().galley(rect.min, g, t.text);
    response
}

// ---------------------------------------------------------------------------
// pill link, quiet link
// ---------------------------------------------------------------------------

/// The tone of a [`pill_link`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum PillTone {
    /// `row_hover` fill, `border`, `text_2`.
    Neutral,
    /// The warning status tone ("Pro · ends Dec 28").
    Warning,
    /// The danger status tone ("Pro · payment failed").
    Danger,
}

/// What a [`pill_link`] shows.
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
#[must_use]
pub struct PillLink<'a> {
    /// A 14 pt plan icon before the text.
    pub icon: Option<PlanIcon>,
    pub text: &'a str,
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
/// `text`; the toned ones deepen their wash. "Pro plan ›" on the Account page,
/// which opens Plan & billing.
pub fn pill_link(ui: &mut Ui, t: &Tokens, p: PillLink<'_>) -> Response {
    let g = weighted_galley(
        ui,
        p.text,
        t.typography.small,
        W_MEDIUM,
        Color32::PLACEHOLDER,
    );
    let icon_w = p
        .icon
        .map_or(0.0, |_| plan_icon_width(t.space_3_5) + t.space_1);
    let left_pad = if p.icon.is_some() {
        t.space_1_5
    } else {
        t.space_2 + t.stroke
    };
    let w = left_pad + icon_w + g.size().x + t.space_1 + t.space_3 + (t.space_2 - t.stroke);
    let (rect, response) = ui.allocate_exact_size(
        crate::focus::target(t, vec2(w, t.space_5 - t.space_half)),
        Sense::click(),
    );
    crate::focus::ring(ui, t, &response);
    response.widget_info(|| crate::a11y::labeled(egui::Role::Link, true, p.text));
    let hv = hover_t(ui, response.id, response.hovered());
    let (fill, ink, stroke) = match p.tone {
        PillTone::Neutral => (
            lerp_color(t.row_hover, t.card_hover, hv),
            lerp_color(t.text_2, t.text, hv),
            Some(lerp_color(t.border, t.border_strong, hv)),
        ),
        PillTone::Warning | PillTone::Danger => {
            let kind = if p.tone == PillTone::Warning {
                crate::components::BannerKind::Warning
            } else {
                crate::components::BannerKind::Danger
            };
            let (fill, ink, _) = badge_colors(t, kind);
            (fill.gamma_multiply(1.0 + 0.5 * hv), ink, None)
        }
    };
    let r = CornerRadius::same((t.radius_md - t.stroke) as u8);
    ui.painter().rect_filled(rect, r, fill);
    if let Some(s) = stroke {
        ui.painter().rect_stroke(
            rect.shrink(t.stroke * 0.5),
            r,
            Stroke::new(t.stroke, s),
            StrokeKind::Outside,
        );
    }
    let mut x = rect.left() + left_pad;
    if let Some(icon) = p.icon {
        let iw = plan_icon_width(t.space_3_5);
        paint_plan_icon(
            ui,
            t,
            icon,
            Rect::from_center_size(pos2(x + iw / 2.0, rect.center().y), vec2(iw, t.space_3_5)),
        );
        x += iw + t.space_1;
    }
    let gw = g.size().x;
    ui.painter()
        .galley(pos2(x, rect.center().y - g.size().y / 2.0), g, ink);
    ui.painter().text(
        pos2(x + gw + t.space_1 + t.space_1_5, rect.center().y),
        Align2::CENTER_CENTER,
        icons::ph::CARET_RIGHT,
        icons::font(t.icon_sm),
        ink,
    );
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response
}

/// A quiet text link: 12.5 in `text_2` with a `border_strong` underline 3 pt
/// below the baseline; `text` on hover. Beside a button in a row or a gate
/// ("Reopen checkout", "See usage"), where an accent [`link`](crate::components::link)
/// would compete with the button.
pub fn quiet_link(ui: &mut Ui, t: &Tokens, label: &str) -> Response {
    let g = weighted_galley(
        ui,
        label,
        t.typography.compact,
        W_REGULAR,
        Color32::PLACEHOLDER,
    );
    let (rect, response) = ui.allocate_exact_size(
        crate::focus::target(t, g.size() + vec2(0.0, t.space_half)),
        Sense::click(),
    );
    crate::focus::ring(ui, t, &response);
    response.widget_info(|| crate::a11y::labeled(egui::Role::Link, true, label));
    let hv = hover_t(ui, response.id, response.hovered());
    let ink = lerp_color(t.text_2, t.text, hv);
    let base = rect.top() + g.rows.first().map_or(g.size().y, |r| r.row.height())
        - t.typography.compact * 0.24;
    ui.painter().galley(rect.min, g, ink);
    ui.painter().hline(
        rect.left()..=rect.right(),
        (base + (t.space_1 - t.stroke)).round() + 0.5,
        Stroke::new(t.stroke, lerp_color(t.border_strong, t.text_2, hv)),
    );
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response
}

#[cfg(all(test, feature = "testing"))]
mod tests {
    use super::*;

    #[test]
    fn red_is_only_for_nothing_left() {
        crate::testing::both(|| {
            assert_eq!(UsageLevel::from(0, false, false), UsageLevel::Quiet);
            assert_eq!(UsageLevel::from(49, false, false), UsageLevel::Quiet);
            assert_eq!(UsageLevel::from(50, false, false), UsageLevel::Accent);
            assert_eq!(UsageLevel::from(74, false, false), UsageLevel::Accent);
            assert_eq!(UsageLevel::from(75, false, false), UsageLevel::Warning);
            // A used-up week with top-ups left still runs: a warning.
            assert_eq!(UsageLevel::from(100, false, true), UsageLevel::Warning);
            assert_eq!(UsageLevel::from(10, false, true), UsageLevel::Warning);
            assert_eq!(UsageLevel::from(100, true, false), UsageLevel::Danger);
            assert_eq!(UsageLevel::from(3, true, false), UsageLevel::Danger);
            crate::testing::picture(
                "studio/red_is_only_for_nothing_left",
                [360.0, 100.0],
                |ui, t| {
                    ui.horizontal(|ui| {
                        for pct in [0, 50, 90, 100] {
                            usage_ring(ui, t, UsageRing::for_window(pct, false, pct == 100));
                        }
                    });
                },
            );
        });
    }

    #[test]
    fn a_used_up_window_draws_a_closed_ring() {
        crate::testing::both(|| {
            assert!(UsageRing::for_window(100, false, true).full);
            assert!(UsageRing::for_window(100, true, false).full);
            assert!(!UsageRing::for_window(100, false, false).full);
            crate::testing::picture(
                "studio/a_used_up_window_draws_a_closed_ring",
                [360.0, 100.0],
                |ui, t| {
                    ui.horizontal(|ui| {
                        for pct in [0, 50, 90, 100] {
                            usage_ring(ui, t, UsageRing::for_window(pct, false, pct == 100));
                        }
                    });
                },
            );
        });
    }
}

#[cfg(all(test, feature = "testing"))]
mod interaction_tests {
    use super::*;
    use crate::studio::account::{
        account_slot_with, AccountExtras, AccountInfo, AccountOrg, AccountSlot,
    };
    use crate::studio::{inline_gate_with, InlineGate, InlineGateResponse};
    use egui_kittest::kittest::Queryable;

    fn fonts(ctx: &egui::Context) {
        ctx.set_fonts(crate::testing::fonts());
    }

    fn option<'a>(label: &'a str, enabled: bool) -> PlanOption<'a> {
        PlanOption {
            icon: crate::brand::PlanIcon::Bundled(crate::brand::Plan::Free),
            name: "Plan",
            badge: None,
            price: "₹0",
            unit: "forever",
            tax_line: None,
            features: &[],
            button: PlanButton {
                kind: ButtonKind::Primary,
                label,
                enabled,
                busy: false,
            },
            hint: None,
            error: None,
            recommended: false,
        }
    }

    #[test]
    fn a_disabled_plan_button_never_reports_a_click() {
        crate::testing::both(|| {
            let mut clicks = [0usize; 2];
            let mut h = crate::testing::case_builder()
                .with_size(egui::vec2(600.0, 400.0))
                .build_ui_state(
                    |ui, clicks: &mut [usize; 2]| {
                        fonts(ui.ctx());
                        let t = crate::testing::test_tokens();
                        let [l, r] = plan_option_pair(
                            ui,
                            &t,
                            option("Current plan", false),
                            option("Upgrade to Pro", true),
                        );
                        clicks[0] += l.clicked() as usize;
                        clicks[1] += r.clicked() as usize;
                    },
                    clicks,
                );
            h.run();
            crate::testing::capture(
                &mut h,
                "studio/a_disabled_plan_button_never_reports_a_click-1-rest",
            );
            h.get_by_label("Current plan").click();
            h.run();
            crate::testing::capture(
                &mut h,
                "studio/a_disabled_plan_button_never_reports_a_click-2-click",
            );
            h.get_by_label("Upgrade to Pro").click();
            h.run();
            clicks = *h.state();
            assert_eq!(clicks, [0, 1]);
            crate::testing::capture(
                &mut h,
                "studio/a_disabled_plan_button_never_reports_a_click",
            );
        });
    }

    #[test]
    fn the_gate_reports_its_button_and_its_link_apart() {
        crate::testing::both(|| {
            let mut h = crate::testing::case_builder()
                .with_size(egui::vec2(500.0, 300.0))
                .build_ui_state(
                    |ui, got: &mut Vec<InlineGateResponse>| {
                        fonts(ui.ctx());
                        let t = crate::testing::test_tokens();
                        let r = inline_gate_with(
                            ui,
                            &t,
                            InlineGate {
                                glyph: None,
                                title: "You've used this week's 12 credits",
                                body: "Your message is kept.",
                                note: None,
                                button: Some((ButtonKind::Primary, "Upgrade to Pro")),
                                link: Some("See usage"),
                            },
                        );
                        if r != InlineGateResponse::default() {
                            got.push(r);
                        }
                    },
                    Vec::new(),
                );
            h.run();
            crate::testing::capture(
                &mut h,
                "studio/the_gate_reports_its_button_and_its_link_apart-1-rest",
            );
            h.get_by_label("See usage").click();
            h.run();
            crate::testing::capture(
                &mut h,
                "studio/the_gate_reports_its_button_and_its_link_apart-2-click",
            );
            h.get_by_label("Upgrade to Pro").click();
            h.run();
            assert_eq!(
                h.state().as_slice(),
                &[
                    InlineGateResponse {
                        button: false,
                        link: true
                    },
                    InlineGateResponse {
                        button: true,
                        link: false
                    },
                ]
            );
            crate::testing::capture(
                &mut h,
                "studio/the_gate_reports_its_button_and_its_link_apart",
            );
        });
    }

    #[test]
    fn a_pill_link_is_a_link_that_clicks() {
        crate::testing::both(|| {
            let mut h = crate::testing::case_builder()
                .with_size(egui::vec2(300.0, 60.0))
                .build_ui_state(
                    |ui, (ready, n): &mut (bool, usize)| {
                        // Fonts apply from the next frame: draw nothing before.
                        if !*ready {
                            fonts(ui.ctx());
                            *ready = true;
                            return;
                        }
                        let t = crate::testing::test_tokens();
                        let r = pill_link(
                            ui,
                            &t,
                            PillLink {
                                icon: Some(crate::brand::PlanIcon::Bundled(
                                    crate::brand::Plan::Pro,
                                )),
                                text: "Pro plan",
                                tone: PillTone::Neutral,
                            },
                        );
                        *n += r.clicked() as usize;
                    },
                    (false, 0usize),
                );
            h.run();
            crate::testing::capture(&mut h, "studio/a_pill_link_is_a_link_that_clicks-1-rest");
            h.get_by_label("Pro plan").click();
            h.run();
            assert_eq!(h.state().1, 1);
            crate::testing::capture(&mut h, "studio/a_pill_link_is_a_link_that_clicks");
        });
    }

    /// The header sheds the ring before the chip loses its name.
    #[test]
    fn a_narrow_slot_sheds_the_usage_ring() {
        crate::testing::both(|| {
            for (max_w, want_ring) in [(400.0, true), (60.0, false)] {
                let mut h = crate::testing::case_builder()
                    .with_size(egui::vec2(500.0, 60.0))
                    .build_ui_state(
                        move |ui, drawn: &mut Option<bool>| {
                            fonts(ui.ctx());
                            let t = crate::testing::test_tokens();
                            let orgs = [AccountOrg {
                                id: "o",
                                name: "Personal",
                                active: true,
                            }];
                            let info = AccountInfo {
                                name: "Joel Libni",
                                email: "joel@tokito.dev",
                                orgs: &orgs,
                                picture: None,
                            };
                            let extras = AccountExtras {
                                usage: Some(UsageRing::for_window(35, false, false)),
                                ..Default::default()
                            };
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    let out = account_slot_with(
                                        ui,
                                        &t,
                                        "slot",
                                        &AccountSlot::SignedIn(info),
                                        max_w,
                                        &extras,
                                    );
                                    *drawn = Some(out.usage.is_some());
                                },
                            );
                        },
                        None,
                    );
                h.run();
                assert_eq!(*h.state(), Some(want_ring), "max_w {max_w}");
                crate::testing::capture(&mut h, &format!("studio/usage-slot-{max_w}"));
            }
        });
    }

    #[test]
    fn a_busy_or_disabled_button_never_clicks() {
        crate::testing::both(|| {
            use crate::components::{text_button_state, ButtonSize, ButtonState};
            let mut h = crate::testing::case_builder()
                .with_size(egui::vec2(500.0, 80.0))
                .build_ui_state(
                    |ui, n: &mut [usize; 3]| {
                        fonts(ui.ctx());
                        let t = crate::testing::test_tokens();
                        ui.horizontal(|ui| {
                            for (i, (label, state)) in [
                                ("Live", ButtonState::default()),
                                (
                                    "Busy",
                                    ButtonState {
                                        busy: true,
                                        ..Default::default()
                                    },
                                ),
                                (
                                    "Off",
                                    ButtonState {
                                        enabled: false,
                                        ..Default::default()
                                    },
                                ),
                            ]
                            .into_iter()
                            .enumerate()
                            {
                                let r = text_button_state(
                                    ui,
                                    &t,
                                    ButtonKind::Secondary,
                                    ButtonSize::Sm,
                                    label,
                                    state,
                                );
                                n[i] += r.clicked() as usize;
                            }
                        });
                    },
                    [0usize; 3],
                );
            h.run_steps(3);
            crate::testing::capture(
                &mut h,
                "studio/a_busy_or_disabled_button_never_clicks-1-rest",
            );
            for label in ["Live", "Busy", "Off"] {
                h.get_by_label(label).click();
                h.run_steps(3);
                crate::testing::capture(&mut h, &format!("studio/button-click-{label}"));
            }
            assert_eq!(*h.state(), [1, 0, 0]);
            crate::testing::capture(&mut h, "studio/a_busy_or_disabled_button_never_clicks");
        });
    }

    #[test]
    fn a_held_composer_keeps_the_draft_and_sends_nothing() {
        crate::testing::both(|| {
            use crate::studio::{chat_composer, ChatComposerState};
            let state = ChatComposerState {
                text: "route the USB pair".into(),
                held: true,
                ..Default::default()
            };
            let mut h = crate::testing::case_builder()
                .with_size(egui::vec2(500.0, 120.0))
                .build_ui_state(
                    |ui, (ready, st, sent): &mut (bool, ChatComposerState, usize)| {
                        // Fonts apply from the next frame: draw nothing before.
                        if !*ready {
                            fonts(ui.ctx());
                            *ready = true;
                            return;
                        }
                        let t = crate::testing::test_tokens();
                        if chat_composer(ui, &t, st, "Ask").is_some() {
                            *sent += 1;
                        }
                    },
                    (false, state, 0usize),
                );
            h.run();
            crate::testing::capture(
                &mut h,
                "studio/a_held_composer_keeps_the_draft_and_sends_nothing-1-rest",
            );
            h.get_by_label("Send").click();
            h.run();
            crate::testing::capture(
                &mut h,
                "studio/a_held_composer_keeps_the_draft_and_sends_nothing-2-click",
            );
            // Focus the editor, then press Enter: nothing is sent and the draft
            // gains no blank line.
            h.get_all_by_value("route the USB pair")
                .next()
                .expect("the editor")
                .click();
            h.run();
            crate::testing::capture(
                &mut h,
                "studio/a_held_composer_keeps_the_draft_and_sends_nothing-3-click",
            );
            h.key_press(egui::Key::Enter);
            h.run();
            crate::testing::capture(
                &mut h,
                "studio/a_held_composer_keeps_the_draft_and_sends_nothing-4-enter",
            );
            assert_eq!(h.state().2, 0);
            assert_eq!(h.state().1.text, "route the USB pair");
            // Shift+Enter still adds a line to the kept draft.
            h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::Enter);
            h.run();
            assert_eq!(h.state().2, 0);
            assert!(h.state().1.text.contains('\n'), "{:?}", h.state().1.text);
            crate::testing::capture(
                &mut h,
                "studio/a_held_composer_keeps_the_draft_and_sends_nothing",
            );
        });
    }
}
