//! The date family: Calendar, Date Picker and Date Range Picker.
use super::*;
use tokito_ui::components::overlays::{
    Calendar, CalendarLocale, CalendarOptions, CalendarSelection, CaptionLayout, CivilDate,
    DatePicker, DateRange, DateRangePicker,
};

#[derive(Clone, Default)]
struct State {
    single: Option<CivilDate>,
    multiple: Vec<CivilDate>,
    range: Option<DateRange>,
    dropdown: Option<CivilDate>,
    weeks: Option<CivilDate>,
    gb: bool,
    picked: Option<CivilDate>,
    with_presets: Option<CivilDate>,
    windowed: Option<CivilDate>,
    stay: Option<DateRange>,
}

/// Today, read from the system clock: the library takes it from its caller.
fn today() -> CivilDate {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    CivilDate::from_days_since_epoch((secs / 86_400) as i64)
}

pub(super) fn show(ui: &mut egui::Ui, t: &Tokens) {
    let id = egui::Id::unique("gallery_dates");
    let mut s: State = ui.data(|d| d.get_temp(id)).unwrap_or_default();
    let today = today();
    let locale = if s.gb {
        CalendarLocale::en_gb()
    } else {
        CalendarLocale::en_us()
    };

    ui.add_space(t.spacing.s5);
    c::section_header(ui, t, "Calendar", None);
    ui.add_space(t.spacing.s2_5);
    let regions = ["en-US (week starts Sunday)", "en-GB (week starts Monday)"];
    c::select(
        ui,
        t,
        "dates_locale",
        regions[usize::from(s.gb)],
        t.spacing.s8 * 5.0,
        |ui| {
            for (i, label) in regions.iter().enumerate() {
                if c::select_option(ui, t, label, usize::from(s.gb) == i) {
                    s.gb = i == 1;
                }
            }
        },
    );
    ui.add_space(t.spacing.s3);
    ui.horizontal_top(|ui| {
        ui.vertical(|ui| {
            c::caption_label(ui, t, "Single");
            let _ = Calendar::new("g_single", CalendarSelection::Single(&mut s.single), today)
                .locale(&locale)
                .show(ui, t);
        });
        ui.add_space(t.spacing.s5);
        ui.vertical(|ui| {
            c::caption_label(ui, t, "Multiple, at most 3");
            let _ = Calendar::new(
                "g_multi",
                CalendarSelection::Multiple(&mut s.multiple),
                today,
            )
            .locale(&locale)
            .max_selected(3)
            .show(ui, t);
        });
    });
    ui.add_space(t.spacing.s4);
    c::caption_label(ui, t, "Range, two months, weekends disabled");
    let weekend = |d: CivilDate| d.weekday().index() >= 5;
    let _ = Calendar::new("g_range", CalendarSelection::Range(&mut s.range), today)
        .locale(&locale)
        .number_of_months(2)
        .disabled(&weekend)
        .show(ui, t);
    ui.add_space(t.spacing.s4);
    ui.horizontal_top(|ui| {
        ui.vertical(|ui| {
            c::caption_label(ui, t, "Dropdown caption");
            let _ = Calendar::new("g_drop", CalendarSelection::Single(&mut s.dropdown), today)
                .locale(&locale)
                .caption(CaptionLayout::Dropdown)
                .show(ui, t);
        });
        ui.add_space(t.spacing.s5);
        ui.vertical(|ui| {
            c::caption_label(ui, t, "Week numbers, fixed weeks");
            let _ = Calendar::new("g_weeks", CalendarSelection::Single(&mut s.weeks), today)
                .locale(&locale)
                .show_week_numbers(true)
                .fixed_weeks(true)
                .show(ui, t);
        });
    });

    ui.add_space(t.spacing.s5);
    c::section_header(ui, t, "Date Picker", None);
    ui.add_space(t.spacing.s2_5);
    let presets = [
        ("Today", today),
        ("Tomorrow", today.add_days(1)),
        ("In 3 days", today.add_days(3)),
        ("In a week", today.add_days(7)),
    ];
    let window = CalendarOptions::default()
        .min(today.add_days(-7))
        .max(today.add_days(30));
    ui.horizontal(|ui| {
        let _ = DatePicker::new("g_pick", &mut s.picked, today)
            .clearable(true)
            .show(ui, t);
        let _ = DatePicker::new("g_presets", &mut s.with_presets, today)
            .presets(&presets)
            .show(ui, t);
        let _ = DatePicker::new("g_window", &mut s.windowed, today)
            .calendar(window)
            .placeholder("Within the next month")
            .show(ui, t);
    });
    ui.add_space(t.spacing.s5);
    c::section_header(ui, t, "Date Range Picker", None);
    ui.add_space(t.spacing.s2_5);
    let _ = DateRangePicker::new("g_stay", &mut s.stay, today).show(ui, t);
    ui.add_space(t.spacing.s5);

    ui.data_mut(|d| d.insert_temp(id, s));
}
