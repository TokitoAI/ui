//! The credits row of a settings card, and the bar and footer it shares with
//! [`usage_summary`](super::usage_summary).
use super::*;
use crate::components::paint_spinner;
use crate::studio::settings::next_card_row;
use crate::theme::{text_format, weighted_galley};
use crate::Tokens;
use egui::text::LayoutJob;
use egui::{pos2, vec2, Color32, CornerRadius, Rect, Response, Sense, Stroke, Ui, UiBuilder};

/// A 6 pt bar, radius 3, on a `border` track. The fill eases to a new
/// value over 300 ms.
pub(super) fn usage_bar(ui: &mut Ui, t: &Tokens, id: egui::Id, used_percent: u8, ink: Color32) {
    let (rect, _) =
        ui.allocate_exact_size(vec2(ui.available_width(), t.spacing.s1_5), Sense::hover());
    let target = (used_percent.min(100) as f32 / 100.0).clamp(0.0, 1.0);
    let frac = crate::motion::value(ui.ctx(), id, target, t.motion.slow);
    ui.painter().rect_filled(
        rect,
        CornerRadius::same((t.spacing.s1 - t.sizes.stroke) as u8),
        t.colors.border,
    );
    if frac > 0.0 {
        let w = (rect.width() * frac).max(t.spacing.s1_5).min(rect.width());
        let x = crate::theme::start_x(crate::theme::is_rtl(ui.ctx()), rect, 0.0, w);
        ui.painter().rect_filled(
            Rect::from_min_size(pos2(x, rect.top()), vec2(w, rect.height())),
            CornerRadius::same((t.spacing.s1 - t.sizes.stroke) as u8),
            ink,
        );
    }
}

/// The left/right line under a bar: 12 in `subtle_foreground`, with an optional 12 pt
/// spinner before the right text.
pub(super) fn bar_footer(ui: &mut Ui, t: &Tokens, left: &str, right: &str, spinner: bool) {
    let lg = weighted_galley(
        ui,
        left,
        t.typography.small,
        t.typography.weight_regular,
        t.colors.subtle_foreground,
    );
    let rg = weighted_galley(
        ui,
        right,
        t.typography.small,
        t.typography.weight_regular,
        t.colors.subtle_foreground,
    );
    let h = lg.size().y.max(rg.size().y);
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), h), Sense::hover());
    response.widget_info(|| crate::a11y::labelled(egui::Role::Label, true, left));
    let rtl = crate::theme::is_rtl(ui.ctx());
    let lx = crate::theme::start_x(rtl, rect, 0.0, lg.size().x);
    ui.painter()
        .galley(pos2(lx, rect.top()), lg, t.colors.subtle_foreground);
    let rx = crate::theme::end_x(rtl, rect, 0.0, rg.size().x);
    let rg_w = rg.size().x;
    let rr = Rect::from_min_size(pos2(rx, rect.top()), rg.size());
    ui.interact(rr, response.id.with("right"), Sense::hover())
        .widget_info(|| crate::a11y::labelled(egui::Role::Label, true, right));
    ui.painter().galley(rr.min, rg, t.colors.subtle_foreground);
    if spinner {
        paint_spinner(
            ui,
            t,
            pos2(
                if rtl {
                    rx + rg_w + t.spacing.s1_5 + t.spacing.s1_5
                } else {
                    rx - t.spacing.s1_5 - t.spacing.s1_5
                },
                rect.center().y,
            ),
            t.spacing.s3,
            t.colors.subtle_foreground,
        );
    }
}

/// What a [`usage_meter`] shows. Every string is formatted by the caller. Build
/// it with [`UsageMeter::new`] and set the other fields on the result.
///
/// ```
/// # use tokito_ui::studio::{UsageLevel, UsageMeter};
/// let mut m = UsageMeter::new("This week", "412", "635", 35);
/// m.reset_text = "Resets Mon 5:30 AM";
/// m.right_text = "35% used";
/// assert_eq!(m.level, UsageLevel::Quiet);
/// ```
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
    /// The share of the window used, 0–100: the bar's fill. Above 100 counts
    /// as 100.
    pub used_percent: u8,
    /// The colour of the count and the bar. [`UsageMeter::new`] derives it from
    /// `used_percent`; set it for top-ups or exhaustion.
    pub level: UsageLevel,
    /// "Resets Mon 5:30 AM".
    pub reset_text: &'a str,
    /// "35% used", or "Updating…" while a refresh is failing.
    pub right_text: &'a str,
    /// A 12 pt spinner before `right_text`.
    pub right_spinner: bool,
    /// The last known value while the server can't be reached: the count in
    /// `subtle_foreground`, the bar in `muted_foreground`.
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
///
/// Call it as a direct child of [`settings_card`](crate::studio::settings_card),
/// like any settings row.
///
/// ```
/// # use tokito_ui::{studio::{settings_card, usage_meter, UsageMeter}, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// settings_card(ui, &t, |ui| {
///     let mut m = UsageMeter::new("This week", "412", "635", 35);
///     m.reset_text = "Resets Mon 5:30 AM";
///     m.right_text = "35% used";
///     usage_meter(ui, &t, m);
/// });
/// # });
/// ```
///
/// # Accessibility
///
/// The row is not interactive. The count line is reported as an
/// [`egui::Role::Meter`] named "label: left left of total", with a numeric
/// value of `used_percent` on a 0 to 100 scale. The reset and used texts are
/// separate labels.
pub fn usage_meter(ui: &mut Ui, t: &Tokens, m: UsageMeter<'_>) -> Response {
    let (card, idx, _) = next_card_row(ui);
    let id = card.with(("usage_meter", idx));
    let top = ui.cursor().top();
    let full_w = ui.available_width();
    if idx > 0 {
        ui.painter().hline(
            ui.max_rect().left()..=ui.max_rect().left() + full_w,
            top + 0.5,
            Stroke::new(t.sizes.stroke, t.colors.surface_edge()),
        );
    }
    let inner = Rect::from_min_max(
        pos2(ui.max_rect().left() + t.spacing.s4, top + t.spacing.s3_5),
        pos2(ui.max_rect().left() + full_w - t.spacing.s4, f32::INFINITY),
    );
    let mut child = ui.new_child(UiBuilder::new().max_rect(inner).id_salt(id));
    child.spacing_mut().item_spacing = vec2(0.0, 0.0);
    let (count_ink, bar_ink) = if m.stale {
        (t.colors.subtle_foreground, t.colors.muted_foreground)
    } else {
        (m.level.count_ink(t), m.level.ink(t))
    };

    // Line 1: the label, and the count on the right.
    let lg = weighted_galley(
        &child,
        m.label,
        t.typography.label,
        t.typography.weight_medium,
        t.colors.foreground,
    );
    let mut job = LayoutJob::default();
    job.append(
        &format!("{} left", m.left),
        0.0,
        text_format(t.typography.label, count_ink, t.typography.weight_semibold),
    );
    job.append(
        &format!(" of {}", m.total),
        0.0,
        text_format(
            t.typography.small,
            t.colors.subtle_foreground,
            t.typography.weight_regular,
        ),
    );
    let cg = child.fonts_mut(|f| f.layout_job(job));
    let h1 = lg.size().y.max(cg.size().y);
    let (r1, resp) = child.allocate_exact_size(vec2(inner.width(), h1), Sense::hover());
    let summary = format!("{}: {} left of {}", m.label, m.left, m.total);
    crate::a11y::describe(&resp, egui::Role::Meter, &summary);
    crate::a11y::node(&resp, |n| {
        n.set_min_numeric_value(0.0);
        n.set_max_numeric_value(100.0);
        n.set_numeric_value(f64::from(m.used_percent.min(100)));
    });
    // Align the two on their baselines: both rows are one line, so their
    // bottoms differ only by their descents, which scale with the size.
    let rtl = crate::theme::is_rtl(ui.ctx());
    child.painter().galley(
        pos2(
            crate::theme::start_x(rtl, r1, 0.0, lg.size().x),
            r1.bottom() - lg.size().y,
        ),
        lg,
        t.colors.foreground,
    );
    child.painter().galley(
        pos2(
            crate::theme::end_x(rtl, r1, 0.0, cg.size().x),
            r1.bottom() - cg.size().y,
        ),
        cg,
        count_ink,
    );
    child.add_space(t.spacing.s2_5);
    usage_bar(&mut child, t, id.with("bar"), m.used_percent, bar_ink);
    // With nothing to say under the bar, the card ends under it.
    if !(m.reset_text.is_empty() && m.right_text.is_empty() && !m.right_spinner) {
        child.add_space(t.spacing.s2);
        bar_footer(&mut child, t, m.reset_text, m.right_text, m.right_spinner);
    }
    let bottom = child.min_rect().bottom() + t.spacing.s3_5;
    let (rect, response) = ui.allocate_exact_size(vec2(full_w, bottom - top), Sense::hover());
    let _ = rect;
    response
}
