//! A month grid that picks one date, many dates or a range.
//!
//! [`Calendar`] follows the WAI-ARIA Authoring Practices date-picker grid:
//! the grid is one Tab stop and the arrow keys rove over the days, so a screen
//! reader hears the grid, its rows, the weekday headers and each day by its
//! full date. The caller supplies today's date (the library has no clock) and
//! the selection, and reads the new selection back from the same place.
//!
//! ```
//! # egui::__run_test_ui(|ui| {
//! use tokito_ui::components::overlays::{Calendar, CalendarSelection, CivilDate};
//! let t = tokito_ui::Tokens::dark();
//! let today = CivilDate::new(2026, 12, 16).unwrap();
//! let mut picked = None;
//! let out = Calendar::new("due", CalendarSelection::Single(&mut picked), today)
//!     .min(today)
//!     .show(ui, &t);
//! if out.changed {
//!     // `picked` holds the new date.
//! }
//! # });
//! ```
mod grid;
use super::date::{CalendarLocale, CivilDate, DateRange, Weekday};
use super::overlay_tokens;
use crate::tokens::Tokens;
use egui::{Context, Id, Key, Modifiers, Response, Ui, Vec2};
use grid::{Drawn, Look, SelView};
use std::hash::Hash;
use std::sync::OnceLock;

/// What a calendar picks, and where the pick is stored.
#[non_exhaustive]
pub enum CalendarSelection<'a> {
    /// At most one date. Pressing the picked date clears it unless
    /// [`CalendarOptions::required`] is set.
    Single(&'a mut Option<CivilDate>),
    /// Any number of dates, up to [`CalendarOptions::max_selected`].
    Multiple(&'a mut Vec<CivilDate>),
    /// A span. The first press sets the start, the second the end, and a press
    /// before the start (or on a finished range) starts over.
    Range(&'a mut Option<DateRange>),
}

/// What the caption of each month shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum CaptionLayout {
    /// The month and year as text.
    #[default]
    Label,
    /// A month dropdown and a year dropdown.
    Dropdown,
    /// A month dropdown and the year as text.
    DropdownMonths,
    /// The month as text and a year dropdown.
    DropdownYears,
}

/// How many years a dropdown caption lists before and after today, when no
/// window or [`CalendarOptions::year_range`] limits it.
const DEFAULT_YEARS_BEFORE: i32 = 100;
const DEFAULT_YEARS_AFTER: i32 = 10;
/// The most months a calendar shows side by side.
const MAX_MONTHS: u8 = 3;

/// The settings shared by a [`Calendar`] and the pickers that hold one.
///
/// ```
/// use tokito_ui::components::overlays::{CalendarOptions, CivilDate};
/// let opts = CalendarOptions::default()
///     .min(CivilDate::new(2026, 1, 1).unwrap())
///     .number_of_months(2)
///     .fixed_weeks(true);
/// # let _ = opts;
/// ```
#[derive(Clone, Copy)]
#[must_use]
pub struct CalendarOptions<'a> {
    months: u8,
    min: Option<CivilDate>,
    max: Option<CivilDate>,
    disabled: Option<&'a dyn Fn(CivilDate) -> bool>,
    min_range_days: Option<u32>,
    max_range_days: Option<u32>,
    max_selected: Option<usize>,
    locale: Option<&'a CalendarLocale>,
    outside_days: bool,
    fixed_weeks: bool,
    week_numbers: bool,
    caption: CaptionLayout,
    year_range: Option<(i32, i32)>,
    required: bool,
}

impl Default for CalendarOptions<'_> {
    fn default() -> Self {
        Self {
            months: 1,
            min: None,
            max: None,
            disabled: None,
            min_range_days: None,
            max_range_days: None,
            max_selected: None,
            locale: None,
            outside_days: true,
            fixed_weeks: false,
            week_numbers: false,
            caption: CaptionLayout::Label,
            year_range: None,
            required: false,
        }
    }
}

impl<'a> CalendarOptions<'a> {
    pub(super) fn resolved_locale(&self) -> &'a CalendarLocale {
        self.locale.unwrap_or_else(|| default_locale())
    }

    /// Months shown side by side, 1 to 3.
    pub fn number_of_months(mut self, n: u8) -> Self {
        self.months = n.clamp(1, MAX_MONTHS);
        self
    }
    /// The earliest date that can be picked.
    pub fn min(mut self, date: CivilDate) -> Self {
        self.min = Some(date);
        self
    }
    /// The latest date that can be picked.
    pub fn max(mut self, date: CivilDate) -> Self {
        self.max = Some(date);
        self
    }
    /// Dates the predicate accepts cannot be picked (weekends, holidays).
    /// They keep keyboard focus, as the APG asks.
    pub fn disabled(mut self, predicate: &'a dyn Fn(CivilDate) -> bool) -> Self {
        self.disabled = Some(predicate);
        self
    }
    /// The fewest days (ends included) a picked range spans.
    pub fn min_range_days(mut self, days: u32) -> Self {
        self.min_range_days = Some(days);
        self
    }
    /// The most days (ends included) a picked range spans.
    pub fn max_range_days(mut self, days: u32) -> Self {
        self.max_range_days = Some(days);
        self
    }
    /// The most dates a multiple selection holds.
    pub fn max_selected(mut self, n: usize) -> Self {
        self.max_selected = Some(n);
        self
    }
    /// Names, week start and date order. English (US) by default.
    pub fn locale(mut self, locale: &'a CalendarLocale) -> Self {
        self.locale = Some(locale);
        self
    }
    /// Show the days of the neighbouring months that share a week row.
    /// On by default.
    pub fn show_outside_days(mut self, yes: bool) -> Self {
        self.outside_days = yes;
        self
    }
    /// Always draw six week rows, so the height does not change by month.
    pub fn fixed_weeks(mut self, yes: bool) -> Self {
        self.fixed_weeks = yes;
        self
    }
    /// Show the ISO week number before each row.
    pub fn show_week_numbers(mut self, yes: bool) -> Self {
        self.week_numbers = yes;
        self
    }
    /// What each month's caption shows.
    pub fn caption(mut self, caption: CaptionLayout) -> Self {
        self.caption = caption;
        self
    }
    /// The years a dropdown caption lists, both ends included.
    pub fn year_range(mut self, from: i32, to: i32) -> Self {
        self.year_range = Some((from.min(to), from.max(to)));
        self
    }
    /// A single selection cannot be cleared by pressing the picked date again.
    pub fn required(mut self, yes: bool) -> Self {
        self.required = yes;
        self
    }
}

/// The width of a calendar drawn with `options`.
pub(super) fn calendar_width(ctx: &Context, t: &Tokens, options: &CalendarOptions<'_>) -> f32 {
    let months = f32::from(options.months.clamp(1, MAX_MONTHS));
    let columns = if options.week_numbers { 8.0 } else { 7.0 };
    cell_side(ctx, t) * columns * months + t.spacing.s4 * (months - 1.0)
}

/// A calendar. Build it, then call [`Calendar::show`].
///
/// # Keyboard
///
/// The day grid is one Tab stop: only the day with the roving focus is
/// reachable by Tab. With it focused:
///
/// - Left and Right move a day (swapped in right-to-left text), Up and Down
///   move a week.
/// - Home and End move to the first and last day of that week.
/// - Page Up and Page Down move a month, Shift with them moves a year.
/// - Enter or Space presses the day, as a click does.
///
/// A move clamps to the `min` and `max` dates and scrolls the shown months to
/// keep the focused day in view. The caption buttons, month and year dropdowns
/// come before the grid in Tab order.
///
/// # Accessibility
///
/// The grid has role `Grid`; its weekday headers are `ColumnHeader`s named by
/// the full weekday, its week numbers `RowHeader`s, and each day a `Cell`
/// named by its full date ("Wednesday, December 16, 2026"). A day reports
/// whether it is selected and whether it is disabled, and today's cell
/// carries [`CalendarLabels::today`](crate::components::overlays::CalendarLabels::today) as its description. The shown month
/// is announced politely when it changes. An assistive-technology focus
/// request on a shown day moves the roving focus to it.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use tokito_ui::components::overlays::{Calendar, CalendarSelection, CivilDate};
/// let t = tokito_ui::Tokens::dark();
/// let today = CivilDate::new(2026, 12, 16).unwrap();
/// let mut stay = None;
/// let out = Calendar::new("stay", CalendarSelection::Range(&mut stay), today)
///     .number_of_months(2)
///     .show(ui, &t);
/// assert!(!out.changed);
/// # });
/// ```
#[must_use]
pub struct Calendar<'a> {
    id: Id,
    selection: CalendarSelection<'a>,
    today: CivilDate,
    month: Option<&'a mut CivilDate>,
    options: CalendarOptions<'a>,
    autofocus: bool,
}

/// What a [`Calendar`] did this pass.
#[must_use]
#[non_exhaustive]
pub struct CalendarResponse {
    /// The calendar's whole area. Marked changed when the selection changed.
    pub response: Response,
    /// The selection changed this pass.
    pub changed: bool,
    /// The day that has the roving focus.
    pub focused_day: CivilDate,
    /// The visible month changed this pass.
    pub month_changed: bool,
}

#[derive(Clone, Copy)]
struct State {
    focused: CivilDate,
    shown: CivilDate,
    /// An initial-focus request not yet delivered.
    pending_focus: bool,
}

impl State {
    /// Shift the shown months so that the focused day is among them.
    fn reveal_focus(&mut self, months: usize) {
        let focus = self.focused.month_index();
        let first = self.shown.month_index();
        let last = first + months as i64 - 1;
        if focus < first {
            self.shown = CivilDate::from_month_index(focus);
        } else if focus > last {
            self.shown = CivilDate::from_month_index(focus - (months as i64 - 1));
        }
    }

    /// Move the focused day into the shown months, keeping its day number.
    fn pull_focus(&mut self, months: usize) {
        let focus = self.focused.month_index();
        let first = self.shown.month_index();
        let last = first + months as i64 - 1;
        if focus < first || focus > last {
            let month = CivilDate::from_month_index(focus.clamp(first, last));
            self.focused = month.with_day_clamped(self.focused.day());
        }
    }
}

pub(super) fn default_locale() -> &'static CalendarLocale {
    static LOCALE: OnceLock<CalendarLocale> = OnceLock::new();
    LOCALE.get_or_init(CalendarLocale::en_us)
}

fn state_key(id: Id) -> Id {
    id.with("tokito_ui.calendar_state")
}

fn hover_key(id: Id) -> Id {
    id.with("tokito_ui.calendar_hover")
}

/// Drop the remembered month and focused day of the calendar `id`, so its
/// next pass starts from the selection or from today.
pub(crate) fn forget(ctx: &Context, id: impl Hash + std::fmt::Debug) {
    let id = Id::unique(id);
    ctx.data_mut(|d| {
        d.remove::<State>(state_key(id));
        d.remove::<Option<CivilDate>>(hover_key(id));
    });
}

impl<'a> Calendar<'a> {
    /// A calendar keyed by `id`, picking into `selection`. `today` marks the
    /// current day and is where an empty calendar starts.
    pub fn new(
        id: impl Hash + std::fmt::Debug,
        selection: CalendarSelection<'a>,
        today: CivilDate,
    ) -> Self {
        Self {
            id: Id::unique(id),
            selection,
            today,
            month: None,
            options: CalendarOptions::default(),
            autofocus: false,
        }
    }

    /// The widget id of the cell for `date` in the calendar keyed `id`: the
    /// target of an initial-focus request.
    #[must_use]
    pub fn day_id(id: impl Hash + std::fmt::Debug, date: CivilDate) -> Id {
        day_id(Id::unique(id), date)
    }

    /// Control the first visible month: the calendar reads it each pass and
    /// writes it when the user navigates.
    pub fn month(mut self, shown: &'a mut CivilDate) -> Self {
        self.month = Some(shown);
        self
    }

    /// Apply a [`CalendarOptions`] set.
    pub fn options(mut self, options: CalendarOptions<'a>) -> Self {
        self.options = options;
        self
    }

    /// Move keyboard focus to the focused day the first time the calendar is
    /// drawn, for a calendar that opens inside a popover or dialog.
    pub fn autofocus(mut self, yes: bool) -> Self {
        self.autofocus = yes;
        self
    }

    /// See [`CalendarOptions::number_of_months`].
    pub fn number_of_months(mut self, n: u8) -> Self {
        self.options = self.options.number_of_months(n);
        self
    }
    /// See [`CalendarOptions::min`].
    pub fn min(mut self, date: CivilDate) -> Self {
        self.options = self.options.min(date);
        self
    }
    /// See [`CalendarOptions::max`].
    pub fn max(mut self, date: CivilDate) -> Self {
        self.options = self.options.max(date);
        self
    }
    /// See [`CalendarOptions::disabled`].
    pub fn disabled(mut self, predicate: &'a dyn Fn(CivilDate) -> bool) -> Self {
        self.options = self.options.disabled(predicate);
        self
    }
    /// See [`CalendarOptions::min_range_days`].
    pub fn min_range_days(mut self, days: u32) -> Self {
        self.options = self.options.min_range_days(days);
        self
    }
    /// See [`CalendarOptions::max_range_days`].
    pub fn max_range_days(mut self, days: u32) -> Self {
        self.options = self.options.max_range_days(days);
        self
    }
    /// See [`CalendarOptions::max_selected`].
    pub fn max_selected(mut self, n: usize) -> Self {
        self.options = self.options.max_selected(n);
        self
    }
    /// See [`CalendarOptions::locale`].
    pub fn locale(mut self, locale: &'a CalendarLocale) -> Self {
        self.options = self.options.locale(locale);
        self
    }
    /// See [`CalendarOptions::show_outside_days`].
    pub fn show_outside_days(mut self, yes: bool) -> Self {
        self.options = self.options.show_outside_days(yes);
        self
    }
    /// See [`CalendarOptions::fixed_weeks`].
    pub fn fixed_weeks(mut self, yes: bool) -> Self {
        self.options = self.options.fixed_weeks(yes);
        self
    }
    /// See [`CalendarOptions::show_week_numbers`].
    pub fn show_week_numbers(mut self, yes: bool) -> Self {
        self.options = self.options.show_week_numbers(yes);
        self
    }
    /// See [`CalendarOptions::caption`].
    pub fn caption(mut self, caption: CaptionLayout) -> Self {
        self.options = self.options.caption(caption);
        self
    }
    /// See [`CalendarOptions::year_range`].
    pub fn year_range(mut self, from: i32, to: i32) -> Self {
        self.options = self.options.year_range(from, to);
        self
    }
    /// See [`CalendarOptions::required`].
    pub fn required(mut self, yes: bool) -> Self {
        self.options = self.options.required(yes);
        self
    }

    /// Draw the calendar and apply this pass's input.
    pub fn show(self, ui: &mut Ui, t: &Tokens) -> CalendarResponse {
        let Self {
            id,
            mut selection,
            today,
            mut month,
            options,
            autofocus,
        } = self;
        let ctx = ui.ctx().clone();
        let locale = options.locale.unwrap_or_else(|| default_locale());
        let rtl = crate::theme::is_rtl(&ctx);
        let months = usize::from(options.months.clamp(1, MAX_MONTHS));

        let saved: Option<State> = ctx.data(|d| d.get_temp(state_key(id)));
        let mut st = saved.unwrap_or_else(|| {
            let anchor = clamp_to(options, anchor_of(&selection, today));
            State {
                focused: anchor,
                shown: anchor.start_of_month(),
                pending_focus: autofocus,
            }
        });
        let shown_before = st.shown;
        if let Some(shown) = &month {
            st.shown = shown.start_of_month();
            st.pull_focus(months);
        }
        // The pass that opens a popup may be its sizing pass, which cannot hold
        // focus, and a click in it would take the focus straight back. So the
        // request waits for a later pass without a click.
        if st.pending_focus && saved.is_some() && !ctx.input(|i| i.pointer.any_click()) {
            ctx.memory_mut(|m| m.request_focus(day_id(id, st.focused)));
            st.pending_focus = false;
        }

        if let Some(date) = assistive_focus(&ctx, id, st.shown, months) {
            st.focused = date;
            st.reveal_focus(months);
            ctx.memory_mut(|m| m.request_focus(day_id(id, date)));
        }

        let grid_focused = ctx.memory(|m| m.focused()) == Some(day_id(id, st.focused));
        if grid_focused {
            if let Some(target) = key_target(&ctx, st.focused, locale.week_start, rtl) {
                st.focused = clamp_to(options, target);
                st.reveal_focus(months);
                ctx.memory_mut(|m| {
                    m.request_focus(day_id(id, st.focused));
                    m.move_focus(egui::FocusDirection::None);
                });
            }
        }

        let hover: Option<CivilDate> = ctx.data(|d| d.get_temp(hover_key(id))).flatten();
        let look = Look {
            t,
            locale,
            options,
            today,
            id,
            rtl,
            cell: cell_side(&ctx, t),
            active: st.focused,
            grid_focused,
            hover,
            view: SelView::of(&selection),
        };
        let mut out = Drawn::default();
        let response = look.draw(ui, &mut st, months, &mut out);

        let mut changed = false;
        if let Some(date) = out.clicked {
            st.focused = date;
            st.reveal_focus(months);
            ctx.memory_mut(|m| m.request_focus(day_id(id, date)));
            if !look.disabled(date) {
                changed = apply_click(&mut selection, date, &options);
            }
        }
        st.pull_focus(months);
        if let Some(shown) = &mut month {
            if shown.start_of_month() != st.shown {
                **shown = st.shown;
            }
        }
        ctx.data_mut(|d| {
            d.insert_temp(state_key(id), st);
            d.insert_temp(hover_key(id), out.hovered);
        });
        let month_changed = st.shown != shown_before;
        if month_changed {
            ctx.request_repaint();
        }
        let mut response = response;
        if changed {
            response.mark_changed();
        }
        CalendarResponse {
            response,
            changed,
            focused_day: st.focused,
            month_changed,
        }
    }
}

/// The shown day that assistive technology asked to focus this pass, if any.
/// Only the roving day is focusable by Tab, so the request is handled here.
fn assistive_focus(ctx: &Context, id: Id, shown: CivilDate, months: usize) -> Option<CivilDate> {
    let target = ctx.input(|i| {
        i.raw.events.iter().find_map(|event| match event {
            egui::Event::AccessKitActionRequest(request)
                if request.action == egui::accesskit::Action::Focus =>
            {
                Some(request.target_node)
            }
            _ => None,
        })
    })?;
    let first = shown.add_days(-7);
    let days = months as i32 * 31 + 14;
    (0..days)
        .map(|n| first.add_days(n))
        .find(|date| day_id(id, *date).accesskit_id() == target)
}

fn day_id(id: Id, date: CivilDate) -> Id {
    id.with(("day", date.days_since_epoch()))
}

fn cell_side(ctx: &Context, t: &Tokens) -> f32 {
    crate::focus::target(t, Vec2::splat(overlay_tokens(ctx).calendar_cell)).x
}

fn anchor_of(selection: &CalendarSelection<'_>, today: CivilDate) -> CivilDate {
    match selection {
        CalendarSelection::Single(d) => **d,
        CalendarSelection::Multiple(v) => v.first().copied(),
        CalendarSelection::Range(r) => r.as_ref().map(|r| r.start),
    }
    .unwrap_or(today)
}

fn clamp_to(options: CalendarOptions<'_>, date: CivilDate) -> CivilDate {
    let date = options.min.map_or(date, |min| date.max(min));
    options.max.map_or(date, |max| date.min(max))
}

/// The day the focused day moves to for the key pressed this pass, if any.
fn key_target(ctx: &Context, from: CivilDate, week_start: Weekday, rtl: bool) -> Option<CivilDate> {
    if crate::keyboard::composing(ctx) {
        return None;
    }
    let (back, forward) = if rtl {
        (Key::ArrowRight, Key::ArrowLeft)
    } else {
        (Key::ArrowLeft, Key::ArrowRight)
    };
    let into_week = (from.weekday().index() + 7 - week_start.index()) % 7;
    ctx.input_mut(|i| {
        let mut press = |mods, key| i.consume_key(mods, key);
        if press(Modifiers::SHIFT, Key::PageUp) {
            Some(from.add_years(-1))
        } else if press(Modifiers::SHIFT, Key::PageDown) {
            Some(from.add_years(1))
        } else if press(Modifiers::NONE, Key::PageUp) {
            Some(from.add_months(-1))
        } else if press(Modifiers::NONE, Key::PageDown) {
            Some(from.add_months(1))
        } else if press(Modifiers::NONE, back) {
            Some(from.add_days(-1))
        } else if press(Modifiers::NONE, forward) {
            Some(from.add_days(1))
        } else if press(Modifiers::NONE, Key::ArrowUp) {
            Some(from.add_days(-7))
        } else if press(Modifiers::NONE, Key::ArrowDown) {
            Some(from.add_days(7))
        } else if press(Modifiers::NONE, Key::Home) {
            Some(from.add_days(-(into_week as i32)))
        } else if press(Modifiers::NONE, Key::End) {
            Some(from.add_days(6 - into_week as i32))
        } else {
            None
        }
    })
}

/// Press `date`: update the selection and report whether it changed.
fn apply_click(
    selection: &mut CalendarSelection<'_>,
    date: CivilDate,
    options: &CalendarOptions<'_>,
) -> bool {
    match selection {
        CalendarSelection::Single(value) => {
            if **value == Some(date) {
                if options.required {
                    return false;
                }
                **value = None;
            } else {
                **value = Some(date);
            }
            true
        }
        CalendarSelection::Multiple(values) => {
            if let Some(at) = values.iter().position(|d| *d == date) {
                values.remove(at);
            } else if options.max_selected.is_some_and(|max| values.len() >= max) {
                return false;
            } else {
                values.push(date);
            }
            true
        }
        CalendarSelection::Range(range) => {
            **range = match **range {
                Some(DateRange { start, end: None }) if date >= start => Some(DateRange {
                    start,
                    end: Some(date),
                }),
                _ => Some(DateRange::starting(date)),
            };
            true
        }
    }
}
