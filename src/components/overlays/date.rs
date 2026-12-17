//! Calendar dates without a time zone or a time of day.
//!
//! [`CivilDate`] is a proleptic Gregorian date, [`Weekday`] a day of the week
//! and [`DateRange`] a pair of dates a calendar selects. The arithmetic is
//! Howard Hinnant's civil-date algorithms, so it needs no date crate. With the
//! `chrono` or `jiff` cargo feature on, [`CivilDate`] and [`Weekday`] convert
//! to and from that crate's date and weekday types.
//!
//! ```
//! use tokito_ui::components::overlays::{CivilDate, Weekday};
//! let d = CivilDate::new(2024, 1, 31).unwrap();
//! assert_eq!(d.weekday(), Weekday::Wed);
//! assert_eq!(d.add_months(1), CivilDate::new(2024, 2, 29).unwrap());
//! ```
use std::fmt;

/// A day of the week, Monday first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum Weekday {
    /// Monday.
    Mon,
    /// Tuesday.
    Tue,
    /// Wednesday.
    Wed,
    /// Thursday.
    Thu,
    /// Friday.
    Fri,
    /// Saturday.
    Sat,
    /// Sunday.
    Sun,
}

impl Weekday {
    /// Every weekday, Monday first.
    pub const ALL: [Weekday; 7] = [
        Weekday::Mon,
        Weekday::Tue,
        Weekday::Wed,
        Weekday::Thu,
        Weekday::Fri,
        Weekday::Sat,
        Weekday::Sun,
    ];

    /// Position in the week, counted from Monday as 0.
    #[must_use]
    pub fn index(self) -> usize {
        self as usize
    }

    /// The weekday `n` days after this one. `n` may be negative.
    #[must_use]
    pub fn plus_days(self, n: i32) -> Self {
        Self::ALL[(self.index() as i64 + i64::from(n)).rem_euclid(7) as usize]
    }
}

/// A proleptic Gregorian date: a year, a month and a day, with no time zone and
/// no time of day. Dates order chronologically.
///
/// ```
/// use tokito_ui::components::overlays::CivilDate;
/// assert!(CivilDate::new(2026, 2, 29).is_none());
/// let d = CivilDate::new(2026, 12, 16).unwrap();
/// assert_eq!(d.to_string(), "2026-12-16");
/// assert_eq!(CivilDate::from_days_since_epoch(d.days_since_epoch()), d);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CivilDate {
    year: i32,
    month: u8,
    day: u8,
}

impl CivilDate {
    /// The date, or `None` when the month or the day does not exist.
    #[must_use]
    pub const fn new(year: i32, month: u8, day: u8) -> Option<Self> {
        if month >= 1 && month <= 12 && day >= 1 && day <= Self::days_in_month(year, month) {
            Some(Self { year, month, day })
        } else {
            None
        }
    }

    /// The year; negative years count astronomically (year 0 is 1 BC).
    #[must_use]
    pub fn year(self) -> i32 {
        self.year
    }

    /// The month, 1 to 12.
    #[must_use]
    pub fn month(self) -> u8 {
        self.month
    }

    /// The day of the month, 1 to 31.
    #[must_use]
    pub fn day(self) -> u8 {
        self.day
    }

    /// Whether `year` has 366 days.
    #[must_use]
    pub const fn is_leap_year(year: i32) -> bool {
        (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
    }

    /// The number of days in `month` (1 to 12) of `year`; 0 for any other month.
    #[must_use]
    pub const fn days_in_month(year: i32, month: u8) -> u8 {
        match month {
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            4 | 6 | 9 | 11 => 30,
            2 if Self::is_leap_year(year) => 29,
            2 => 28,
            _ => 0,
        }
    }

    /// Days since 1970-01-01, negative before it.
    #[must_use]
    pub fn days_since_epoch(self) -> i64 {
        let y = i64::from(self.year) - i64::from(self.month <= 2);
        let era = y.div_euclid(400);
        let yoe = y - era * 400;
        let m = i64::from(self.month);
        let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + i64::from(self.day) - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        era * 146_097 + doe - 719_468
    }

    /// The date `days` after 1970-01-01. A year beyond the `i32` range clamps
    /// to its bound.
    #[must_use]
    pub fn from_days_since_epoch(days: i64) -> Self {
        let z = days.saturating_add(719_468);
        let era = z.div_euclid(146_097);
        let doe = z - era * 146_097;
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let day = (doy - (153 * mp + 2) / 5 + 1) as u8;
        let month = if mp < 10 { mp + 3 } else { mp - 9 } as u8;
        let year = (yoe + era * 400 + i64::from(month <= 2))
            .clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32;
        Self {
            year,
            month,
            day: day.min(Self::days_in_month(year, month)),
        }
    }

    /// The day of the week.
    #[must_use]
    pub fn weekday(self) -> Weekday {
        // 1970-01-01 was a Thursday.
        Weekday::Thu.plus_days((self.days_since_epoch().rem_euclid(7)) as i32)
    }

    /// The date `n` days later, or earlier for a negative `n`.
    #[must_use]
    pub fn add_days(self, n: i32) -> Self {
        Self::from_days_since_epoch(self.days_since_epoch() + i64::from(n))
    }

    /// The date `n` months later, with the day clamped to the length of the
    /// target month (31 January plus one month is the end of February).
    #[must_use]
    pub fn add_months(self, n: i32) -> Self {
        let total = i64::from(self.year) * 12 + i64::from(self.month - 1) + i64::from(n);
        let year = total
            .div_euclid(12)
            .clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32;
        let month = total.rem_euclid(12) as u8 + 1;
        Self {
            year,
            month,
            day: self.day.min(Self::days_in_month(year, month)),
        }
    }

    /// The date `n` years later, with 29 February clamped to 28 February in a
    /// common year.
    #[must_use]
    pub fn add_years(self, n: i32) -> Self {
        let year = self.year.saturating_add(n);
        Self {
            year,
            month: self.month,
            day: self.day.min(Self::days_in_month(year, self.month)),
        }
    }

    /// The first day of this date's month.
    #[must_use]
    pub fn start_of_month(self) -> Self {
        Self { day: 1, ..self }
    }

    /// The last day of this date's month.
    #[must_use]
    pub fn end_of_month(self) -> Self {
        Self {
            day: Self::days_in_month(self.year, self.month),
            ..self
        }
    }

    /// This date with the day replaced, clamped to the month's length.
    #[must_use]
    pub fn with_day_clamped(self, day: u8) -> Self {
        Self {
            day: day.clamp(1, Self::days_in_month(self.year, self.month)),
            ..self
        }
    }

    /// Days from `other` to this date: positive when this date is later.
    #[must_use]
    pub fn days_since(self, other: Self) -> i64 {
        self.days_since_epoch() - other.days_since_epoch()
    }

    /// The ISO 8601 week-numbering year and week (1 to 53). Weeks start on
    /// Monday and week 1 holds the year's first Thursday.
    #[must_use]
    pub fn iso_week(self) -> (i32, u8) {
        let thursday = self.add_days(3 - self.weekday().index() as i32);
        let ordinal = thursday.days_since(Self {
            month: 1,
            day: 1,
            ..thursday
        });
        (thursday.year, (ordinal / 7 + 1) as u8)
    }

    /// A zero-based index of the month, counted from year 0: months compare and
    /// subtract as plain integers.
    #[must_use]
    pub(crate) fn month_index(self) -> i64 {
        i64::from(self.year) * 12 + i64::from(self.month - 1)
    }

    /// The first day of the month at `index` (see [`Self::month_index`]).
    #[must_use]
    pub(crate) fn from_month_index(index: i64) -> Self {
        let year = index
            .div_euclid(12)
            .clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32;
        Self {
            year,
            month: index.rem_euclid(12) as u8 + 1,
            day: 1,
        }
    }
}

impl fmt::Display for CivilDate {
    /// ISO 8601: `2026-12-16`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

/// A span of dates a range calendar selects. `end` is `None` while only the
/// start has been picked.
///
/// ```
/// use tokito_ui::components::overlays::{CivilDate, DateRange};
/// let a = CivilDate::new(2026, 12, 1).unwrap();
/// let b = CivilDate::new(2026, 12, 16).unwrap();
/// let r = DateRange::new(b, a);
/// assert_eq!((r.start, r.end), (a, Some(b)));
/// assert!(r.contains(a.add_days(3)));
/// assert_eq!(r.len_days(), Some(16));
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct DateRange {
    /// The first date of the range.
    pub start: CivilDate,
    /// The last date of the range, or `None` while only the start is picked.
    pub end: Option<CivilDate>,
}

impl DateRange {
    /// A complete range between two dates, in either order.
    #[must_use]
    pub fn new(a: CivilDate, b: CivilDate) -> Self {
        Self {
            start: a.min(b),
            end: Some(a.max(b)),
        }
    }

    /// A range with only its start picked.
    #[must_use]
    pub fn starting(start: CivilDate) -> Self {
        Self { start, end: None }
    }

    /// Whether `date` lies in the range, ends included. A range with no end
    /// holds only its start.
    #[must_use]
    pub fn contains(&self, date: CivilDate) -> bool {
        date >= self.start && date <= self.end.unwrap_or(self.start)
    }

    /// The number of days the range spans, ends included; `None` without an end.
    #[must_use]
    pub fn len_days(&self) -> Option<u32> {
        self.end.map(|end| (end.days_since(self.start) + 1) as u32)
    }
}

/// The words a calendar and its pickers show and announce.
///
/// ```
/// use tokito_ui::components::overlays::CalendarLabels;
/// let mut labels = CalendarLabels::default();
/// labels.clear = "Reset".to_owned();
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct CalendarLabels {
    /// The accessible name of the previous-month button.
    pub previous_month: String,
    /// The accessible name of the next-month button.
    pub next_month: String,
    /// The name of the month dropdown.
    pub month: String,
    /// The name of the year dropdown.
    pub year: String,
    /// The description of today's cell.
    pub today: String,
    /// The name of a week-number cell is this and the number.
    pub week: String,
    /// The name of the single-date picker dialog.
    pub choose_date: String,
    /// The name of the date-range picker dialog.
    pub choose_date_range: String,
    /// What a picker trigger announces when nothing is picked.
    pub not_set: String,
    /// The text of a date picker's clear button.
    pub clear: String,
    /// The placeholder of the presets dropdown.
    pub presets: String,
    /// The placeholder of a single-date picker trigger with no date.
    pub pick_date: String,
    /// The placeholder of a date-range picker trigger with no range.
    pub pick_date_range: String,
    /// The accessible name of a date picker trigger.
    pub date: String,
    /// The accessible name of a date-range picker trigger.
    pub date_range: String,
}

impl Default for CalendarLabels {
    fn default() -> Self {
        let s = |text: &str| text.to_owned();
        Self {
            previous_month: s("Go to previous month"),
            next_month: s("Go to next month"),
            month: s("Month"),
            year: s("Year"),
            today: s("Today"),
            week: s("Week"),
            choose_date: s("Choose date"),
            choose_date_range: s("Choose date range"),
            not_set: s("not set"),
            clear: s("Clear"),
            presets: s("Select a preset"),
            pick_date: s("Pick a date"),
            pick_date_range: s("Pick a date range"),
            date: s("Date"),
            date_range: s("Date range"),
        }
    }
}

/// Month and weekday names, the first day of the week and the date order a
/// calendar uses. Arrays are indexed from January and from Monday.
///
/// ```
/// use tokito_ui::components::overlays::{CalendarLocale, CivilDate, Weekday};
/// let us = CalendarLocale::en_us();
/// let gb = CalendarLocale::en_gb();
/// assert_eq!((us.week_start, gb.week_start), (Weekday::Sun, Weekday::Mon));
/// let d = CivilDate::new(2026, 12, 16).unwrap();
/// assert_eq!(us.format_long(d), "December 16, 2026");
/// assert_eq!(gb.format_long(d), "16 December 2026");
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct CalendarLocale {
    /// The weekday shown in the first column.
    pub week_start: Weekday,
    /// Whether the day comes before the month ("16 December 2026").
    pub day_first: bool,
    /// Full month names, January first. They caption a month and name a day.
    pub month_names: [String; 12],
    /// Short month names, January first. They fill the month dropdown and
    /// the text of a picker trigger.
    pub month_short: [String; 12],
    /// Short weekday names, Monday first. They head the day columns.
    pub weekday_short: [String; 7],
    /// Full weekday names, Monday first. They are the accessible names of the
    /// column headers and the start of a day's name.
    pub weekday_long: [String; 7],
    /// The words the calendar and its pickers show and announce.
    pub labels: CalendarLabels,
}

fn names<const N: usize>(list: [&str; N]) -> [String; N] {
    list.map(str::to_owned)
}

impl CalendarLocale {
    fn english(week_start: Weekday, day_first: bool) -> Self {
        Self {
            week_start,
            day_first,
            month_names: names([
                "January",
                "February",
                "March",
                "April",
                "May",
                "June",
                "July",
                "August",
                "September",
                "October",
                "November",
                "December",
            ]),
            month_short: names([
                "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
            ]),
            weekday_short: names(["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"]),
            weekday_long: names([
                "Monday",
                "Tuesday",
                "Wednesday",
                "Thursday",
                "Friday",
                "Saturday",
                "Sunday",
            ]),
            labels: CalendarLabels::default(),
        }
    }

    /// US English: weeks start on Sunday and the month comes first.
    #[must_use]
    pub fn en_us() -> Self {
        Self::english(Weekday::Sun, false)
    }

    /// British English: weeks start on Monday and the day comes first.
    #[must_use]
    pub fn en_gb() -> Self {
        Self::english(Weekday::Mon, true)
    }

    /// The month's full name; empty for a month outside 1 to 12.
    #[must_use]
    pub fn month_name(&self, month: u8) -> &str {
        self.month_names
            .get(usize::from(month).wrapping_sub(1))
            .map_or("", String::as_str)
    }

    /// "December 2026": the caption of a month.
    #[must_use]
    pub fn format_month(&self, date: CivilDate) -> String {
        format!("{} {}", self.month_name(date.month()), date.year())
    }

    /// "December 16, 2026" or "16 December 2026".
    #[must_use]
    pub fn format_long(&self, date: CivilDate) -> String {
        let month = self.month_name(date.month());
        if self.day_first {
            format!("{} {month} {}", date.day(), date.year())
        } else {
            format!("{month} {}, {}", date.day(), date.year())
        }
    }

    /// "Wednesday, December 16, 2026": the accessible name of a day.
    #[must_use]
    pub fn format_full(&self, date: CivilDate) -> String {
        format!(
            "{}, {}",
            self.weekday_long[date.weekday().index()],
            self.format_long(date)
        )
    }

    fn short_month(&self, month: u8) -> &str {
        self.month_short
            .get(usize::from(month).wrapping_sub(1))
            .map_or("", String::as_str)
    }

    fn format_short(&self, date: CivilDate, with_year: bool) -> String {
        let month = self.short_month(date.month());
        match (self.day_first, with_year) {
            (true, true) => format!("{} {month} {}", date.day(), date.year()),
            (true, false) => format!("{} {month}", date.day()),
            (false, true) => format!("{month} {}, {}", date.day(), date.year()),
            (false, false) => format!("{month} {}", date.day()),
        }
    }

    /// "Dec 1 – Dec 16, 2026". The start keeps its year when the end falls in
    /// another one, and a range with no end shows its start and a dash.
    #[must_use]
    pub fn format_range(&self, range: &DateRange) -> String {
        match range.end {
            None => format!("{} –", self.format_short(range.start, true)),
            Some(end) => {
                let start = self.format_short(range.start, range.start.year() != end.year());
                format!("{start} – {}", self.format_short(end, true))
            }
        }
    }
}

/// A date that the other library cannot hold, or whose year does not fit.
#[cfg(any(feature = "chrono", feature = "jiff"))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct DateOutOfRange;

#[cfg(any(feature = "chrono", feature = "jiff"))]
impl fmt::Display for DateOutOfRange {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("the date is outside the range of the target date type")
    }
}

#[cfg(any(feature = "chrono", feature = "jiff"))]
impl std::error::Error for DateOutOfRange {}

#[cfg(feature = "chrono")]
mod chrono_conv {
    use super::{CivilDate, DateOutOfRange, Weekday};
    use chrono::Datelike;

    impl From<chrono::NaiveDate> for CivilDate {
        fn from(d: chrono::NaiveDate) -> Self {
            Self {
                year: d.year(),
                month: d.month() as u8,
                day: d.day() as u8,
            }
        }
    }

    impl TryFrom<CivilDate> for chrono::NaiveDate {
        type Error = DateOutOfRange;
        fn try_from(d: CivilDate) -> Result<Self, DateOutOfRange> {
            chrono::NaiveDate::from_ymd_opt(d.year, u32::from(d.month), u32::from(d.day))
                .ok_or(DateOutOfRange)
        }
    }

    impl From<chrono::Weekday> for Weekday {
        fn from(w: chrono::Weekday) -> Self {
            Weekday::ALL[w.num_days_from_monday() as usize]
        }
    }

    impl From<Weekday> for chrono::Weekday {
        fn from(w: Weekday) -> Self {
            chrono::Weekday::try_from(w.index() as u8).unwrap_or(chrono::Weekday::Mon)
        }
    }
}

#[cfg(feature = "jiff")]
mod jiff_conv {
    use super::{CivilDate, DateOutOfRange, Weekday};

    impl From<jiff::civil::Date> for CivilDate {
        fn from(d: jiff::civil::Date) -> Self {
            Self {
                year: i32::from(d.year()),
                month: d.month() as u8,
                day: d.day() as u8,
            }
        }
    }

    impl TryFrom<CivilDate> for jiff::civil::Date {
        type Error = DateOutOfRange;
        fn try_from(d: CivilDate) -> Result<Self, DateOutOfRange> {
            let year = i16::try_from(d.year).map_err(|_| DateOutOfRange)?;
            jiff::civil::Date::new(year, d.month as i8, d.day as i8).map_err(|_| DateOutOfRange)
        }
    }

    impl From<jiff::civil::Weekday> for Weekday {
        fn from(w: jiff::civil::Weekday) -> Self {
            Weekday::ALL[w.to_monday_zero_offset() as usize]
        }
    }

    impl From<Weekday> for jiff::civil::Weekday {
        fn from(w: Weekday) -> Self {
            jiff::civil::Weekday::from_monday_zero_offset(w.index() as i8)
                .unwrap_or(jiff::civil::Weekday::Monday)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(y: i32, m: u8, day: u8) -> CivilDate {
        CivilDate::new(y, m, day).expect("a real date")
    }

    #[test]
    fn leap_years_follow_the_gregorian_rule() {
        for (year, leap) in [
            (2000, true),
            (1900, false),
            (2024, true),
            (2026, false),
            (2100, false),
            (0, true),
            (-4, true),
            (-100, false),
        ] {
            assert_eq!(CivilDate::is_leap_year(year), leap, "{year}");
        }
    }

    #[test]
    fn month_lengths() {
        let lengths = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
        for (i, len) in lengths.iter().enumerate() {
            assert_eq!(CivilDate::days_in_month(2026, i as u8 + 1), *len);
        }
        assert_eq!(CivilDate::days_in_month(2024, 2), 29);
        assert_eq!(CivilDate::days_in_month(2026, 0), 0);
        assert_eq!(CivilDate::days_in_month(2026, 13), 0);
    }

    #[test]
    fn new_rejects_dates_that_do_not_exist() {
        assert!(CivilDate::new(2026, 2, 29).is_none());
        assert!(CivilDate::new(2024, 2, 29).is_some());
        assert!(CivilDate::new(2026, 4, 31).is_none());
        assert!(CivilDate::new(2026, 0, 1).is_none());
        assert!(CivilDate::new(2026, 1, 0).is_none());
        assert!(CivilDate::new(2026, 13, 1).is_none());
    }

    #[test]
    fn weekdays_match_known_dates() {
        assert_eq!(d(1970, 1, 1).weekday(), Weekday::Thu);
        assert_eq!(d(2000, 1, 1).weekday(), Weekday::Sat);
        assert_eq!(d(2024, 2, 29).weekday(), Weekday::Thu);
        assert_eq!(d(2026, 12, 16).weekday(), Weekday::Wed);
        assert_eq!(d(1969, 12, 31).weekday(), Weekday::Wed);
        assert_eq!(d(1600, 1, 1).weekday(), Weekday::Sat);
    }

    #[test]
    fn epoch_days_round_trip_over_two_million_days() {
        assert_eq!(d(1970, 1, 1).days_since_epoch(), 0);
        assert_eq!(d(2000, 3, 1).days_since_epoch(), 11_017);
        for n in -1_000_000..=1_000_000_i64 {
            let date = CivilDate::from_days_since_epoch(n);
            assert_eq!(date.days_since_epoch(), n);
            assert!(CivilDate::new(date.year(), date.month(), date.day()).is_some());
        }
    }

    #[test]
    fn consecutive_days_are_consecutive_dates() {
        let mut date = d(1999, 12, 25);
        for _ in 0..4000 {
            let next = date.add_days(1);
            assert!(next > date);
            assert_eq!(next.days_since(date), 1);
            assert_eq!(next.weekday(), date.weekday().plus_days(1));
            date = next;
        }
    }

    #[test]
    fn add_days_crosses_month_and_year_boundaries() {
        assert_eq!(d(2026, 12, 31).add_days(1), d(2027, 1, 1));
        assert_eq!(d(2027, 1, 1).add_days(-1), d(2026, 12, 31));
        assert_eq!(d(2024, 2, 28).add_days(1), d(2024, 2, 29));
        assert_eq!(d(2026, 2, 28).add_days(1), d(2026, 3, 1));
        assert_eq!(d(2026, 12, 16).add_days(365), d(2027, 12, 16));
    }

    #[test]
    fn add_months_clamps_the_day() {
        assert_eq!(d(2024, 1, 31).add_months(1), d(2024, 2, 29));
        assert_eq!(d(2026, 1, 31).add_months(1), d(2026, 2, 28));
        assert_eq!(d(2026, 3, 31).add_months(-1), d(2026, 2, 28));
        assert_eq!(d(2026, 12, 16).add_months(1), d(2027, 1, 16));
        assert_eq!(d(2026, 1, 16).add_months(-1), d(2025, 12, 16));
        assert_eq!(d(2026, 5, 31).add_months(13), d(2027, 6, 30));
        assert_eq!(d(2026, 5, 31).add_months(-17), d(2024, 12, 31));
    }

    #[test]
    fn add_years_clamps_a_leap_day() {
        assert_eq!(d(2024, 2, 29).add_years(1), d(2025, 2, 28));
        assert_eq!(d(2024, 2, 29).add_years(4), d(2028, 2, 29));
        assert_eq!(d(2026, 12, 16).add_years(-1), d(2025, 12, 16));
        assert_eq!(d(i32::MAX, 6, 1).add_years(5).year(), i32::MAX);
    }

    #[test]
    fn extremes_clamp_instead_of_wrapping() {
        assert_eq!(CivilDate::from_days_since_epoch(i64::MAX).year(), i32::MAX);
        assert_eq!(CivilDate::from_days_since_epoch(i64::MIN).year(), i32::MIN);
        assert_eq!(d(i32::MAX, 12, 1).add_months(5).year(), i32::MAX);
    }

    #[test]
    fn month_helpers() {
        assert_eq!(d(2026, 12, 16).start_of_month(), d(2026, 12, 1));
        assert_eq!(d(2024, 2, 10).end_of_month(), d(2024, 2, 29));
        assert_eq!(d(2026, 2, 3).with_day_clamped(31), d(2026, 2, 28));
        assert_eq!(d(2026, 2, 3).with_day_clamped(0), d(2026, 2, 1));
        let m = d(2026, 12, 16);
        assert_eq!(CivilDate::from_month_index(m.month_index()), d(2026, 12, 1));
        assert_eq!(
            CivilDate::from_month_index(m.month_index() + 1),
            d(2027, 1, 1)
        );
    }

    #[test]
    fn iso_weeks_follow_the_thursday_rule() {
        assert_eq!(d(2026, 12, 16).iso_week(), (2026, 51));
        assert_eq!(d(2021, 1, 3).iso_week(), (2020, 53));
        assert_eq!(d(2021, 1, 4).iso_week(), (2021, 1));
        assert_eq!(d(2024, 12, 30).iso_week(), (2025, 1));
        assert_eq!(d(2026, 1, 1).iso_week(), (2026, 1));
        assert_eq!(d(2026, 12, 31).iso_week(), (2026, 53));
        assert_eq!(d(2016, 1, 1).iso_week(), (2015, 53));
    }

    #[test]
    fn dates_order_chronologically_and_display_as_iso() {
        assert!(d(2026, 12, 16) < d(2027, 1, 1));
        assert!(d(2026, 2, 1) < d(2026, 12, 1));
        assert_eq!(d(2026, 1, 5).to_string(), "2026-01-05");
    }

    #[test]
    fn weekday_arithmetic_wraps() {
        assert_eq!(Weekday::Sun.plus_days(1), Weekday::Mon);
        assert_eq!(Weekday::Mon.plus_days(-1), Weekday::Sun);
        assert_eq!(Weekday::Wed.plus_days(-10), Weekday::Sun);
        assert_eq!(Weekday::Mon.index(), 0);
        assert_eq!(Weekday::Sun.index(), 6);
    }

    #[test]
    fn ranges_order_their_ends_and_report_length() {
        let a = d(2026, 12, 1);
        let b = d(2026, 12, 16);
        assert_eq!(DateRange::new(b, a), DateRange::new(a, b));
        let r = DateRange::new(a, b);
        assert!(r.contains(a) && r.contains(b) && r.contains(d(2026, 12, 9)));
        assert!(!r.contains(d(2026, 11, 30)) && !r.contains(d(2026, 12, 17)));
        assert_eq!(r.len_days(), Some(16));
        let open = DateRange::starting(a);
        assert!(open.contains(a) && !open.contains(a.add_days(1)));
        assert_eq!(open.len_days(), None);
    }

    #[test]
    fn locales_format_dates_in_their_own_order() {
        let us = CalendarLocale::en_us();
        let gb = CalendarLocale::en_gb();
        let day = d(2026, 12, 16);
        assert_eq!(us.format_full(day), "Wednesday, December 16, 2026");
        assert_eq!(gb.format_full(day), "Wednesday, 16 December 2026");
        assert_eq!(us.format_month(day), "December 2026");
        let range = DateRange::new(d(2026, 12, 1), day);
        assert_eq!(us.format_range(&range), "Dec 1 – Dec 16, 2026");
        assert_eq!(gb.format_range(&range), "1 Dec – 16 Dec 2026");
        let across = DateRange::new(d(2025, 12, 30), d(2026, 1, 2));
        assert_eq!(us.format_range(&across), "Dec 30, 2025 – Jan 2, 2026");
        assert_eq!(us.format_range(&DateRange::starting(day)), "Dec 16, 2026 –");
        assert_eq!(us.month_name(0), "");
        assert_eq!(us.month_name(13), "");
    }

    #[cfg(feature = "chrono")]
    #[test]
    fn chrono_dates_convert_both_ways() {
        let c = chrono::NaiveDate::from_ymd_opt(2026, 12, 16).unwrap();
        let ours = CivilDate::from(c);
        assert_eq!(ours, d(2026, 12, 16));
        assert_eq!(chrono::NaiveDate::try_from(ours), Ok(c));
        assert_eq!(
            chrono::NaiveDate::try_from(d(300_000, 1, 1)),
            Err(DateOutOfRange)
        );
        for w in Weekday::ALL {
            assert_eq!(Weekday::from(chrono::Weekday::from(w)), w);
        }
        assert_eq!(Weekday::from(chrono::Weekday::Wed), ours.weekday());
    }

    #[cfg(feature = "jiff")]
    #[test]
    fn jiff_dates_convert_both_ways() {
        let j = jiff::civil::date(2026, 12, 16);
        let ours = CivilDate::from(j);
        assert_eq!(ours, d(2026, 12, 16));
        assert_eq!(jiff::civil::Date::try_from(ours), Ok(j));
        assert_eq!(
            jiff::civil::Date::try_from(d(100_000, 1, 1)),
            Err(DateOutOfRange)
        );
        for w in Weekday::ALL {
            assert_eq!(Weekday::from(jiff::civil::Weekday::from(w)), w);
        }
        assert_eq!(Weekday::from(j.weekday()), ours.weekday());
    }

    #[cfg(feature = "chrono")]
    #[test]
    fn chrono_round_trips_and_agrees_on_every_day_from_1600_to_2400() {
        use chrono::Datelike;
        let mut c = chrono::NaiveDate::from_ymd_opt(1600, 1, 1).unwrap();
        let end = chrono::NaiveDate::from_ymd_opt(2400, 12, 31).unwrap();
        let mut ours = CivilDate::from(c);
        while c <= end {
            assert_eq!(CivilDate::from(c), ours, "{c}");
            assert_eq!(chrono::NaiveDate::try_from(ours), Ok(c), "{c}");
            assert_eq!(ours.weekday(), Weekday::from(c.weekday()), "{c}");
            let iso = c.iso_week();
            assert_eq!(ours.iso_week(), (iso.year(), iso.week() as u8), "{c}");
            assert_eq!(
                ours.end_of_month().day(),
                CivilDate::days_in_month(c.year(), c.month() as u8),
                "{c}"
            );
            assert_eq!(CivilDate::is_leap_year(c.year()), c.leap_year(), "{c}");
            c = c.succ_opt().unwrap();
            ours = ours.add_days(1);
        }
        for edge in [chrono::NaiveDate::MIN, chrono::NaiveDate::MAX] {
            assert_eq!(chrono::NaiveDate::try_from(CivilDate::from(edge)), Ok(edge));
        }
        let past_max = CivilDate::from(chrono::NaiveDate::MAX).add_days(1);
        assert_eq!(chrono::NaiveDate::try_from(past_max), Err(DateOutOfRange));
    }

    #[cfg(feature = "jiff")]
    #[test]
    fn jiff_round_trips_and_agrees_on_every_day_from_1600_to_2400() {
        let mut j = jiff::civil::date(1600, 1, 1);
        let end = jiff::civil::date(2400, 12, 31);
        let mut ours = CivilDate::from(j);
        while j <= end {
            assert_eq!(CivilDate::from(j), ours, "{j}");
            assert_eq!(jiff::civil::Date::try_from(ours), Ok(j), "{j}");
            assert_eq!(ours.weekday(), Weekday::from(j.weekday()), "{j}");
            let iso = j.iso_week_date();
            assert_eq!(
                ours.iso_week(),
                (i32::from(iso.year()), iso.week() as u8),
                "{j}"
            );
            assert_eq!(ours.end_of_month().day(), j.days_in_month() as u8, "{j}");
            j = j.tomorrow().unwrap();
            ours = ours.add_days(1);
        }
        for edge in [jiff::civil::Date::MIN, jiff::civil::Date::MAX] {
            assert_eq!(jiff::civil::Date::try_from(CivilDate::from(edge)), Ok(edge));
        }
        let past_max = CivilDate::from(jiff::civil::Date::MAX).add_days(1);
        assert_eq!(jiff::civil::Date::try_from(past_max), Err(DateOutOfRange));
    }
}
