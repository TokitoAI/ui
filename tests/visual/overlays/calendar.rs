use egui::{Key, Modifiers, Role};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;
use tokito_ui::components::overlays::{
    Calendar, CalendarLocale, CalendarSelection, CaptionLayout, CivilDate, DateRange, Weekday,
};
use tokito_ui::{testing, theme, Tokens};

fn d(y: i32, m: u8, day: u8) -> CivilDate {
    CivilDate::new(y, m, day).expect("a real date")
}

/// The date every test passes as "today": a Wednesday.
fn today() -> CivilDate {
    d(2026, 12, 16)
}

fn name(date: CivilDate) -> String {
    CalendarLocale::en_us().format_full(date)
}

#[derive(Default)]
struct App {
    single: Option<CivilDate>,
    multiple: Vec<CivilDate>,
    range: Option<DateRange>,
    focused: Option<CivilDate>,
    changes: usize,
}

type Cal<'a> = Harness<'a, App>;

fn single(
    t: Tokens,
    app: App,
    extra: impl Fn(Calendar<'_>) -> Calendar<'_> + 'static,
) -> Cal<'static> {
    testing::builder(t)
        .with_size([420.0, 380.0])
        .build_ui_state(
            move |ui, app: &mut App| {
                let out = extra(Calendar::new(
                    "cal",
                    CalendarSelection::Single(&mut app.single),
                    today(),
                ))
                .show(ui, &t);
                app.focused = Some(out.focused_day);
                app.changes += usize::from(out.changed);
            },
            app,
        )
}

fn cell(h: &Cal<'_>, date: CivilDate) -> egui::accesskit::Node {
    h.get_by_label(&name(date)).accesskit_node().data().clone()
}

fn is_disabled(h: &Cal<'_>, date: CivilDate) -> bool {
    cell(h, date).is_disabled()
}

fn is_selected(h: &Cal<'_>, date: CivilDate) -> Option<bool> {
    cell(h, date).is_selected()
}

fn settle(h: &mut Cal<'_>) {
    h.run_steps(4);
}

fn focus_day(h: &mut Cal<'_>, date: CivilDate) {
    h.get_by_label(&name(date)).focus();
    settle(h);
    assert!(h.get_by_label(&name(date)).is_focused(), "{date} has focus");
}

fn press(h: &mut Cal<'_>, key: Key) {
    h.key_press(key);
    settle(h);
}

/// Property-style check of the date arithmetic the grid stands on, before the
/// first snapshot of the file.
#[test]
fn civil_dates_round_trip_before_the_calendar_draws() {
    for n in (-1_000_000..=1_000_000_i64).step_by(7) {
        let date = CivilDate::from_days_since_epoch(n);
        assert_eq!(date.days_since_epoch(), n);
        assert_eq!(date.add_days(1).days_since_epoch(), n + 1);
        assert_eq!(date.add_days(-1).days_since_epoch(), n - 1);
    }
    testing::steps(|case| {
        let mut app = App::default();
        case.render("overlays/calendar-round-trip", [420.0, 380.0], |ui, t| {
            let _ = Calendar::new("cal", CalendarSelection::Single(&mut app.single), today())
                .show(ui, t);
        });
    });
}

#[test]
fn single_selection_marks_today_and_the_picked_day() {
    testing::steps(|case| {
        let app = App {
            single: Some(d(2026, 12, 9)),
            ..App::default()
        };
        let mut h = single(case.tokens, app, |c| c);
        settle(&mut h);
        h.get_by_role_and_label(Role::Grid, "December 2026");
        assert_eq!(is_selected(&h, d(2026, 12, 9)), Some(true));
        assert_eq!(is_selected(&h, today()), Some(false));
        assert_eq!(cell(&h, today()).role(), Role::Cell);
        assert_eq!(cell(&h, today()).description(), Some("Today"));
        let headers = h.query_all_by_role(Role::ColumnHeader).count();
        assert_eq!(headers, 7);
        assert_eq!(
            h.get_by_role_and_label(Role::ColumnHeader, "Sunday")
                .accesskit_node()
                .data()
                .role(),
            Role::ColumnHeader
        );
        case.snapshot(&mut h, "overlays/calendar-single");
        h.get_by_label(&name(d(2026, 12, 21))).click();
        settle(&mut h);
        assert_eq!(h.state().single, Some(d(2026, 12, 21)));
        assert_eq!(h.state().changes, 1);
        case.snapshot(&mut h, "overlays/calendar-single-picked");
        h.get_by_label(&name(d(2026, 12, 21))).click();
        settle(&mut h);
        assert_eq!(h.state().single, None, "pressing the picked day clears it");
        case.snapshot(&mut h, "overlays/calendar-single-cleared");
    });
}

#[test]
fn a_required_single_selection_cannot_be_cleared() {
    testing::steps(|case| {
        let app = App {
            single: Some(d(2026, 12, 9)),
            ..App::default()
        };
        let mut h = single(case.tokens, app, |c| c.required(true));
        settle(&mut h);
        h.get_by_label(&name(d(2026, 12, 9))).click();
        settle(&mut h);
        assert_eq!(h.state().single, Some(d(2026, 12, 9)));
        assert_eq!(h.state().changes, 0);
        case.snapshot(&mut h, "overlays/calendar-required");
    });
}

#[test]
fn the_grid_has_rows_and_a_roving_tab_stop() {
    testing::steps(|case| {
        let mut h = single(case.tokens, App::default(), |c| c);
        settle(&mut h);
        // Header row plus five week rows in December 2026.
        assert_eq!(h.query_all_by_role(Role::Row).count(), 6);
        assert_eq!(h.query_all_by_role(Role::Cell).count(), 35);
        h.get_by_label("Go to previous month").focus();
        settle(&mut h);
        press(&mut h, Key::Tab);
        press(&mut h, Key::Tab);
        assert!(
            h.get_by_label(&name(today())).is_focused(),
            "Tab goes previous, next, then straight to today in the grid"
        );
        press(&mut h, Key::Tab);
        assert!(
            h.query_all_by_role(Role::Cell).all(|c| !c.is_focused()),
            "the grid is one Tab stop"
        );
        case.snapshot(&mut h, "overlays/calendar-tab-leaves-grid");
    });
}

#[test]
fn arrow_keys_rove_over_days_and_cross_months() {
    testing::steps(|case| {
        let mut h = single(case.tokens, App::default(), |c| c);
        settle(&mut h);
        focus_day(&mut h, today());
        case.snapshot(&mut h, "overlays/calendar-focus-today");
        press(&mut h, Key::ArrowRight);
        assert!(h.get_by_label(&name(d(2026, 12, 17))).is_focused());
        press(&mut h, Key::ArrowDown);
        assert!(h.get_by_label(&name(d(2026, 12, 24))).is_focused());
        press(&mut h, Key::ArrowLeft);
        press(&mut h, Key::ArrowUp);
        assert!(h.get_by_label(&name(d(2026, 12, 16))).is_focused());
        press(&mut h, Key::Home);
        assert!(
            h.get_by_label(&name(d(2026, 12, 13))).is_focused(),
            "Home goes to the Sunday"
        );
        press(&mut h, Key::End);
        assert!(
            h.get_by_label(&name(d(2026, 12, 19))).is_focused(),
            "End goes to the Saturday"
        );
        case.snapshot(&mut h, "overlays/calendar-focus-end-of-week");
        for _ in 0..13 {
            press(&mut h, Key::ArrowRight);
        }
        assert_eq!(h.state().focused, Some(d(2027, 1, 1)));
        h.get_by_role_and_label(Role::Grid, "January 2027");
        assert!(h.get_by_label(&name(d(2027, 1, 1))).is_focused());
        case.snapshot(&mut h, "overlays/calendar-focus-next-month");
    });
}

#[test]
fn page_keys_move_by_month_and_year() {
    testing::steps(|case| {
        let mut h = single(case.tokens, App::default(), |c| c);
        settle(&mut h);
        focus_day(&mut h, d(2026, 12, 31));
        press(&mut h, Key::PageDown);
        assert_eq!(h.state().focused, Some(d(2027, 1, 31)));
        press(&mut h, Key::PageDown);
        assert_eq!(
            h.state().focused,
            Some(d(2027, 2, 28)),
            "the day clamps to the month"
        );
        h.get_by_role_and_label(Role::Grid, "February 2027");
        case.snapshot(&mut h, "overlays/calendar-page-down");
        press(&mut h, Key::PageUp);
        assert_eq!(h.state().focused, Some(d(2027, 1, 28)));
        h.key_press_modifiers(Modifiers::SHIFT, Key::PageUp);
        settle(&mut h);
        assert_eq!(h.state().focused, Some(d(2026, 1, 28)));
        h.get_by_role_and_label(Role::Grid, "January 2026");
        case.snapshot(&mut h, "overlays/calendar-shift-page-up");
        h.key_press_modifiers(Modifiers::SHIFT, Key::PageDown);
        settle(&mut h);
        assert_eq!(h.state().focused, Some(d(2027, 1, 28)));
    });
}

#[test]
fn enter_and_space_pick_the_focused_day() {
    testing::steps(|case| {
        let mut h = single(case.tokens, App::default(), |c| c);
        settle(&mut h);
        focus_day(&mut h, today());
        press(&mut h, Key::ArrowRight);
        press(&mut h, Key::Enter);
        assert_eq!(h.state().single, Some(d(2026, 12, 17)));
        press(&mut h, Key::ArrowRight);
        press(&mut h, Key::Space);
        assert_eq!(h.state().single, Some(d(2026, 12, 18)));
        assert_eq!(is_selected(&h, d(2026, 12, 18)), Some(true));
        case.snapshot(&mut h, "overlays/calendar-key-picked");
    });
}

#[test]
fn disabled_days_take_focus_but_not_a_pick() {
    testing::steps(|case| {
        let weekend = |date: CivilDate| matches!(date.weekday(), Weekday::Sat | Weekday::Sun);
        let mut h = testing::builder(case.tokens)
            .with_size([420.0, 380.0])
            .build_ui_state(
                move |ui, app: &mut App| {
                    let t = theme::tokens(ui.ctx());
                    let out =
                        Calendar::new("cal", CalendarSelection::Single(&mut app.single), today())
                            .disabled(&weekend)
                            .show(ui, &t);
                    app.focused = Some(out.focused_day);
                    app.changes += usize::from(out.changed);
                },
                App::default(),
            );
        settle(&mut h);
        assert!(is_disabled(&h, d(2026, 12, 19)));
        focus_day(&mut h, d(2026, 12, 19));
        press(&mut h, Key::Enter);
        assert_eq!(h.state().single, None, "a disabled day cannot be picked");
        h.get_by_label(&name(d(2026, 12, 20))).click();
        settle(&mut h);
        assert_eq!(h.state().single, None);
        h.get_by_label(&name(d(2026, 12, 18))).click();
        settle(&mut h);
        assert_eq!(h.state().single, Some(d(2026, 12, 18)));
        case.snapshot(&mut h, "overlays/calendar-disabled-weekends");
    });
}

#[test]
fn a_window_disables_days_outside_it_and_its_month_buttons() {
    testing::steps(|case| {
        let mut h = single(case.tokens, App::default(), |c| {
            c.min(d(2026, 12, 10)).max(d(2027, 1, 20))
        });
        settle(&mut h);
        assert!(h
            .get_by_label(&name(d(2026, 12, 9)))
            .accesskit_node()
            .data()
            .is_disabled());
        assert!(!h
            .get_by_label(&name(d(2026, 12, 10)))
            .accesskit_node()
            .data()
            .is_disabled());
        assert!(h
            .get_by_label("Go to previous month")
            .accesskit_node()
            .data()
            .is_disabled());
        assert!(!h
            .get_by_label("Go to next month")
            .accesskit_node()
            .data()
            .is_disabled());
        case.snapshot(&mut h, "overlays/calendar-min-max");
        h.get_by_label("Go to next month").click();
        settle(&mut h);
        h.get_by_role_and_label(Role::Grid, "January 2027");
        assert!(h
            .get_by_label("Go to next month")
            .accesskit_node()
            .data()
            .is_disabled());
        assert!(h
            .get_by_label(&name(d(2027, 1, 21)))
            .accesskit_node()
            .data()
            .is_disabled());
        case.snapshot(&mut h, "overlays/calendar-max-month");
        focus_day(&mut h, d(2027, 1, 20));
        press(&mut h, Key::ArrowRight);
        assert_eq!(
            h.state().focused,
            Some(d(2027, 1, 20)),
            "focus stops at the window"
        );
    });
}

#[test]
fn month_buttons_page_and_announce_the_new_month() {
    testing::steps(|case| {
        let mut h = single(case.tokens, App::default(), |c| c);
        settle(&mut h);
        h.get_by_label("Go to previous month").click();
        settle(&mut h);
        h.get_by_role_and_label(Role::Grid, "November 2026");
        let live = h.get_by_role_and_label(Role::Status, "November 2026");
        assert_eq!(
            live.accesskit_node().data().live(),
            Some(egui::accesskit::Live::Polite)
        );
        case.snapshot(&mut h, "overlays/calendar-previous-month");
        h.get_by_label("Go to next month").click();
        h.get_by_label("Go to next month").click();
        settle(&mut h);
        h.get_by_role_and_label(Role::Grid, "January 2027");
    });
}

#[test]
fn multiple_selection_toggles_and_stops_at_the_limit() {
    testing::steps(|case| {
        let mut h = testing::builder(case.tokens)
            .with_size([420.0, 380.0])
            .build_ui_state(
                move |ui, app: &mut App| {
                    let t = theme::tokens(ui.ctx());
                    let out = Calendar::new(
                        "cal",
                        CalendarSelection::Multiple(&mut app.multiple),
                        today(),
                    )
                    .max_selected(3)
                    .show(ui, &t);
                    app.changes += usize::from(out.changed);
                },
                App::default(),
            );
        settle(&mut h);
        for day in [8, 10, 14] {
            h.get_by_label(&name(d(2026, 12, day))).click();
            settle(&mut h);
        }
        assert_eq!(
            h.state().multiple,
            vec![d(2026, 12, 8), d(2026, 12, 10), d(2026, 12, 14)]
        );
        assert!(
            is_disabled(&h, d(2026, 12, 15)),
            "the limit disables the rest"
        );
        assert!(!h
            .get_by_label(&name(d(2026, 12, 10)))
            .accesskit_node()
            .data()
            .is_disabled());
        h.get_by_label(&name(d(2026, 12, 15))).click();
        settle(&mut h);
        assert_eq!(h.state().multiple.len(), 3);
        case.snapshot(&mut h, "overlays/calendar-multiple-limit");
        h.get_by_label(&name(d(2026, 12, 10))).click();
        settle(&mut h);
        assert_eq!(h.state().multiple, vec![d(2026, 12, 8), d(2026, 12, 14)]);
        case.snapshot(&mut h, "overlays/calendar-multiple-removed");
    });
}

fn ranged(t: Tokens, months: u8, app: App) -> Cal<'static> {
    testing::builder(t)
        .with_size([760.0, 380.0])
        .build_ui_state(
            move |ui, app: &mut App| {
                let out = Calendar::new("cal", CalendarSelection::Range(&mut app.range), today())
                    .number_of_months(months)
                    .show(ui, &t);
                app.changes += usize::from(out.changed);
            },
            app,
        )
}

#[test]
fn a_range_takes_a_start_then_an_end_then_starts_over() {
    testing::steps(|case| {
        let mut h = ranged(case.tokens, 1, App::default());
        settle(&mut h);
        h.get_by_label(&name(d(2026, 12, 9))).click();
        settle(&mut h);
        assert_eq!(h.state().range, Some(DateRange::starting(d(2026, 12, 9))));
        case.snapshot(&mut h, "overlays/calendar-range-start");
        h.get_by_label(&name(d(2026, 12, 3))).click();
        settle(&mut h);
        assert_eq!(
            h.state().range,
            Some(DateRange::starting(d(2026, 12, 3))),
            "a press before the start restarts"
        );
        h.get_by_label(&name(d(2026, 12, 12))).hover();
        settle(&mut h);
        case.snapshot(&mut h, "overlays/calendar-range-preview");
        h.get_by_label(&name(d(2026, 12, 12))).click();
        settle(&mut h);
        assert_eq!(
            h.state().range,
            Some(DateRange::new(d(2026, 12, 3), d(2026, 12, 12)))
        );
        h.get_by_label(&name(d(2026, 12, 1))).hover();
        settle(&mut h);
        case.snapshot(&mut h, "overlays/calendar-range-complete");
        h.get_by_label(&name(d(2026, 12, 20))).click();
        settle(&mut h);
        assert_eq!(
            h.state().range,
            Some(DateRange::starting(d(2026, 12, 20))),
            "a press on a finished range starts over"
        );
    });
}

#[test]
fn a_range_spans_two_months_and_keys_pick_it() {
    testing::steps(|case| {
        let app = App {
            range: Some(DateRange::new(d(2026, 12, 28), d(2027, 1, 4))),
            ..App::default()
        };
        let mut h = ranged(case.tokens, 2, app);
        settle(&mut h);
        h.get_by_role_and_label(Role::Grid, "December 2026");
        h.get_by_role_and_label(Role::Grid, "January 2027");
        case.snapshot(&mut h, "overlays/calendar-range-across-months");
        let mut h = ranged(case.tokens, 2, App::default());
        settle(&mut h);
        focus_day(&mut h, today());
        press(&mut h, Key::Enter);
        for _ in 0..3 {
            press(&mut h, Key::PageDown);
        }
        h.get_by_role_and_label(Role::Grid, "March 2027");
        assert!(h.get_by_label(&name(d(2027, 3, 16))).is_focused());
        press(&mut h, Key::Enter);
        assert_eq!(
            h.state().range,
            Some(DateRange::new(d(2026, 12, 16), d(2027, 3, 16)))
        );
        case.snapshot(&mut h, "overlays/calendar-range-keys");
    });
}

#[test]
fn range_length_limits_disable_the_days_that_break_them() {
    testing::steps(|case| {
        let app = App {
            range: Some(DateRange::starting(d(2026, 12, 10))),
            ..App::default()
        };
        let mut h = testing::builder(case.tokens)
            .with_size([420.0, 380.0])
            .build_ui_state(
                move |ui, app: &mut App| {
                    let t = theme::tokens(ui.ctx());
                    let _ = Calendar::new("cal", CalendarSelection::Range(&mut app.range), today())
                        .min_range_days(3)
                        .max_range_days(6)
                        .show(ui, &t);
                },
                app,
            );
        settle(&mut h);
        let disabled = |h: &Cal<'_>, day| is_disabled(h, d(2026, 12, day));
        assert!(disabled(&h, 10) && disabled(&h, 11), "too short");
        assert!(!disabled(&h, 12) && !disabled(&h, 15), "within the limits");
        assert!(disabled(&h, 16) && disabled(&h, 20), "too long");
        case.snapshot(&mut h, "overlays/calendar-range-limits");
    });
}

#[test]
fn static_layouts() {
    testing::steps(|case| {
        let sel = Some(d(2026, 12, 9));
        let mut pick = sel;
        case.render("overlays/calendar-outside-days", [420.0, 380.0], |ui, t| {
            let _ = Calendar::new("a", CalendarSelection::Single(&mut pick), today()).show(ui, t);
        });
        case.render(
            "overlays/calendar-no-outside-days",
            [420.0, 380.0],
            |ui, t| {
                let _ = Calendar::new("a", CalendarSelection::Single(&mut pick), today())
                    .show_outside_days(false)
                    .show(ui, t);
            },
        );
        case.render("overlays/calendar-fixed-weeks", [420.0, 380.0], |ui, t| {
            let _ = Calendar::new("a", CalendarSelection::Single(&mut pick), today())
                .fixed_weeks(true)
                .show(ui, t);
        });
        case.render("overlays/calendar-week-numbers", [460.0, 380.0], |ui, t| {
            let _ = Calendar::new("a", CalendarSelection::Single(&mut pick), today())
                .show_week_numbers(true)
                .show(ui, t);
        });
        let gb = CalendarLocale::en_gb();
        case.render(
            "overlays/calendar-en-gb-monday-start",
            [420.0, 380.0],
            |ui, t| {
                let _ = Calendar::new("a", CalendarSelection::Single(&mut pick), today())
                    .locale(&gb)
                    .show_week_numbers(true)
                    .show(ui, t);
            },
        );
        let mut range = Some(DateRange::new(d(2026, 12, 8), d(2026, 12, 22)));
        case.render(
            "overlays/calendar-three-months",
            [1100.0, 380.0],
            |ui, t| {
                let _ = Calendar::new("a", CalendarSelection::Range(&mut range), today())
                    .number_of_months(3)
                    .show(ui, t);
            },
        );
    });
}

#[test]
fn dropdown_captions_choose_month_and_year() {
    testing::steps(|case| {
        let mut sel = Some(d(2026, 12, 9));
        for (layout, label) in [
            (CaptionLayout::Dropdown, "dropdown"),
            (CaptionLayout::DropdownMonths, "dropdown-months"),
            (CaptionLayout::DropdownYears, "dropdown-years"),
        ] {
            case.render(
                &format!("overlays/calendar-caption-{label}"),
                [420.0, 380.0],
                |ui, t| {
                    let _ = Calendar::new("a", CalendarSelection::Single(&mut sel), today())
                        .caption(layout)
                        .show(ui, t);
                },
            );
        }
        let mut h = single(case.tokens, App::default(), |c| {
            c.caption(CaptionLayout::Dropdown).year_range(2020, 2030)
        });
        settle(&mut h);
        h.get_by_role_and_label(Role::ComboBox, "Dec").click();
        settle(&mut h);
        // The open list scrolls to the shown month, so pick a neighbour.
        h.get_by_role_and_label(Role::ListBoxOption, "October")
            .click();
        settle(&mut h);
        h.get_by_role_and_label(Role::Grid, "October 2026");
        case.snapshot(&mut h, "overlays/calendar-caption-month-chosen");
        h.get_by_role_and_label(Role::ComboBox, "2026").click();
        settle(&mut h);
        h.get_by_label("2028").click();
        settle(&mut h);
        h.get_by_role_and_label(Role::Grid, "October 2028");
    });
}

#[test]
fn rtl_mirrors_the_grid_and_the_arrow_keys() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size([420.0, 380.0])
            .build_ui_state(
                move |ui, app: &mut App| {
                    theme::set_direction(ui.ctx(), theme::Direction::Rtl);
                    let mut range = app.range;
                    let out = Calendar::new("cal", CalendarSelection::Range(&mut range), today())
                        .show(ui, &t);
                    app.focused = Some(out.focused_day);
                },
                App {
                    range: Some(DateRange::new(d(2026, 12, 8), d(2026, 12, 12))),
                    ..App::default()
                },
            );
        settle(&mut h);
        let sun = h.get_by_role_and_label(Role::ColumnHeader, "Sunday").rect();
        let sat = h
            .get_by_role_and_label(Role::ColumnHeader, "Saturday")
            .rect();
        assert!(
            sun.center().x > sat.center().x,
            "the week runs right to left"
        );
        focus_day(&mut h, today());
        press(&mut h, Key::ArrowLeft);
        assert_eq!(
            h.state().focused,
            Some(d(2026, 12, 17)),
            "Left is forward in RTL"
        );
        press(&mut h, Key::ArrowRight);
        assert_eq!(h.state().focused, Some(d(2026, 12, 16)));
        case.snapshot(&mut h, "overlays/calendar-rtl");
        theme::set_direction(&h.ctx, theme::Direction::Ltr);
    });
}
