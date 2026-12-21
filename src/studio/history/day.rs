//! The heading of one day in a version list.
use crate::studio::presence::set_bounds;
use crate::tokens::Tokens;
use crate::{a11y, theme};
use egui::{pos2, vec2, Sense, Ui};

/// The height `history_day` allocates, before its `s1` space below.
pub(crate) fn day_height(t: &Tokens) -> f32 {
    t.typography.small + t.spacing.s2
}

/// A day heading in a version list ("Today", "Tuesday 9 Dec"): `typography.small`,
/// semibold, `subtle_foreground`, a level 3 heading. It has no count, unlike
/// `list_section_label`, which always prints one. It adds no space above:
/// [`HistoryList::day`](super::HistoryList::day) does that, except for the
/// first heading.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// tokito_ui::studio::history_day(ui, &t, "Today");
/// # });
/// ```
pub fn history_day(ui: &mut Ui, t: &Tokens, label: &str) {
    let rtl = theme::is_rtl(ui.ctx());
    let height = day_height(t);
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    let g = theme::weighted_galley(
        ui,
        label,
        t.typography.small,
        t.typography.weight_semibold,
        t.colors.subtle_foreground,
    );
    let x = theme::start_x(rtl, rect, t.spacing.s2, g.size().x);
    ui.painter().galley(
        pos2(x, rect.center().y - g.size().y / 2.0),
        g,
        t.colors.subtle_foreground,
    );
    a11y::heading(&response, label, 3);
    set_bounds(ui.ctx(), response.id, rect);
    ui.add_space(t.spacing.s1);
}
