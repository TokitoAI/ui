//! The body of the header usage ring's popover.
use super::*;
use crate::theme::{text_format, weighted_galley};
use crate::Tokens;
use egui::text::LayoutJob;
use egui::{pos2, vec2, Rect, Sense, Ui, UiBuilder};

/// What a [`usage_summary`] shows: the body of the header ring's popover. Build
/// it with [`UsageSummary::new`] and set the other fields on the result.
///
/// ```
/// # use tokito_ui::studio::UsageSummary;
/// let mut s = UsageSummary::new("Pro · credits this week", "412", " of 635 left", 35);
/// s.reset_text = "Resets Mon 5:30 AM";
/// s.right_text = "35% used";
/// assert!(s.bar);
/// ```
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
#[must_use]
pub struct UsageSummary<'a> {
    /// "Pro · credits this week", 11.5 / 500 in `muted_foreground`.
    pub title: &'a str,
    /// "412", 20 / 600.
    pub left: &'a str,
    /// " of 635 left", 12.5 in `subtle_foreground`.
    pub of_total: &'a str,
    /// The share of the window used, 0–100: the bar's fill. Above 100 counts
    /// as 100.
    pub used_percent: u8,
    /// The colour of the count and the bar. [`UsageSummary::new`] derives it
    /// from `used_percent`.
    pub level: UsageLevel,
    /// The footer's left text ("Resets Mon 5:30 AM"). Empty with no bar draws
    /// no footer.
    pub reset_text: &'a str,
    /// The footer's right text ("35% used").
    pub right_text: &'a str,
    /// The last known value while the server can't be reached: the count in
    /// `subtle_foreground`, the bar in `muted_foreground`.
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
///
/// ```
/// # use tokito_ui::{studio::{usage_summary, UsageSummary}, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// let mut s = UsageSummary::new("Pro · credits this week", "412", " of 635 left", 35);
/// s.reset_text = "Resets Mon 5:30 AM";
/// s.right_text = "35% used";
/// usage_summary(ui, &t, s);
/// # });
/// ```
///
/// # Accessibility
///
/// Not interactive. The title, the count line and the two footer texts are
/// each reported as a separate label.
pub fn usage_summary(ui: &mut Ui, t: &Tokens, s: UsageSummary<'_>) {
    let id = ui.scope_id().with(("usage_summary", s.title));
    let pad = t.spacing.s2;
    let w = ui.available_width();
    let top = ui.cursor().top();
    let inner = Rect::from_min_max(
        pos2(ui.max_rect().left() + pad, top + pad),
        pos2(ui.max_rect().left() + w - pad, f32::INFINITY),
    );
    let mut c = ui.new_child(UiBuilder::new().max_rect(inner).id_salt(id));
    c.spacing_mut().item_spacing = vec2(0.0, 0.0);
    let (count_ink, bar_ink) = if s.stale {
        (t.colors.subtle_foreground, t.colors.muted_foreground)
    } else {
        (s.level.count_ink(t), s.level.ink(t))
    };
    let tg = weighted_galley(
        &c,
        s.title,
        t.typography.detail,
        t.typography.weight_medium,
        t.colors.muted_foreground,
    );
    let (tr, tresp) = c.allocate_exact_size(vec2(inner.width(), tg.size().y), Sense::hover());
    tresp.widget_info(|| crate::a11y::labelled(egui::Role::Label, true, s.title));
    let rtl = crate::theme::is_rtl(c.ctx());
    let tx = crate::theme::start_x(rtl, tr, 0.0, tg.size().x);
    c.painter()
        .galley(pos2(tx, tr.top()), tg, t.colors.muted_foreground);
    c.add_space(t.spacing.s1_5);
    let mut job = LayoutJob::default();
    job.append(
        s.left,
        0.0,
        text_format(t.typography.title, count_ink, t.typography.weight_semibold),
    );
    job.append(
        s.of_total,
        t.spacing.s1_5,
        text_format(
            t.typography.compact,
            t.colors.subtle_foreground,
            t.typography.weight_regular,
        ),
    );
    let bg = c.fonts_mut(|f| f.layout_job(job));
    let (br, bresp) = c.allocate_exact_size(vec2(inner.width(), bg.size().y), Sense::hover());
    let said = format!("{}{}", s.left, s.of_total);
    bresp.widget_info(|| crate::a11y::labelled(egui::Role::Label, true, &said));
    let bx = crate::theme::start_x(rtl, br, 0.0, bg.size().x);
    c.painter().galley(pos2(bx, br.top()), bg, count_ink);
    if s.bar {
        c.add_space(t.spacing.s2_5);
        usage_bar(&mut c, t, id.with("bar"), s.used_percent, bar_ink);
        c.add_space(t.spacing.s2);
        bar_footer(&mut c, t, s.reset_text, s.right_text, false);
    } else if !s.reset_text.is_empty() {
        c.add_space(t.spacing.s1_5);
        bar_footer(&mut c, t, s.reset_text, s.right_text, false);
    }
    let bottom = c.min_rect().bottom() + t.spacing.s2;
    ui.allocate_exact_size(vec2(w, bottom - top), Sense::hover());
}
