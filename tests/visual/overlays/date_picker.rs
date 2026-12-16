use egui::{Key, Role};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;
use tokito_ui::components::overlays::{
    is_open, CalendarLocale, CalendarOptions, CivilDate, DatePicker, DateRange, DateRangePicker,
};
use tokito_ui::components::ButtonSize;
use tokito_ui::{testing, theme, Tokens};

const fn ymd(y: i32, m: u8, day: u8) -> CivilDate {
    match CivilDate::new(y, m, day) {
        Some(date) => date,
        None => panic!("not a date"),
    }
}

fn d(y: i32, m: u8, day: u8) -> CivilDate {
    ymd(y, m, day)
}

fn today() -> CivilDate {
    d(2026, 12, 16)
}

fn name(date: CivilDate) -> String {
    CalendarLocale::en_us().format_full(date)
}

#[derive(Default)]
struct App {
    date: Option<CivilDate>,
    range: Option<DateRange>,
    changes: usize,
    open: bool,
}

type Picker<'a> = Harness<'a, App>;

const PRESETS: [(&str, CivilDate); 3] = [
    ("Today", ymd(2026, 12, 16)),
    ("Tomorrow", ymd(2026, 12, 17)),
    ("In a week", ymd(2026, 12, 23)),
];

fn date_picker(
    t: Tokens,
    app: App,
    build: impl for<'a> Fn(DatePicker<'a>) -> DatePicker<'a> + 'static,
) -> Picker<'static> {
    testing::builder(t)
        .with_size([440.0, 470.0])
        .build_ui_state(
            move |ui, app: &mut App| {
                let out = build(DatePicker::new("when", &mut app.date, today())).show(ui, &t);
                app.changes += usize::from(out.changed);
                app.open = out.open;
            },
            app,
        )
}

fn range_picker(t: Tokens, app: App) -> Picker<'static> {
    testing::builder(t)
        .with_size([760.0, 470.0])
        .build_ui_state(
            move |ui, app: &mut App| {
                let out = DateRangePicker::new("stay", &mut app.range, today()).show(ui, &t);
                app.changes += usize::from(out.changed);
                app.open = out.open;
            },
            app,
        )
}

fn settle(h: &mut Picker<'_>) {
    h.run_steps(5);
}

fn press(h: &mut Picker<'_>, key: Key) {
    h.key_press(key);
    settle(h);
}

fn has_trigger(h: &Picker<'_>, label: &str) -> bool {
    h.query_by_role_and_label(Role::Button, label).is_some()
}

#[test]
fn trigger_variants_and_sizes() {
    testing::steps(|case| {
        let mut empty = None;
        let mut set = Some(d(2026, 12, 9));
        let mut small = Some(d(2026, 12, 9));
        let mut bad = None;
        let mut off = Some(d(2026, 12, 9));
        let mut range = Some(DateRange::new(d(2026, 12, 1), d(2026, 12, 16)));
        let mut open_range = Some(DateRange::starting(d(2026, 12, 1)));
        let mut none = None;
        case.render("overlays/date-picker-triggers", [440.0, 520.0], |ui, t| {
            ui.spacing_mut().item_spacing.y = t.spacing.s2;
            let _ = DatePicker::new("p1", &mut empty, today()).show(ui, t);
            let _ = DatePicker::new("p2", &mut set, today()).show(ui, t);
            let _ = DatePicker::new("p3", &mut small, today())
                .size(ButtonSize::Sm)
                .show(ui, t);
            let _ = DatePicker::new("p4", &mut bad, today())
                .invalid(true)
                .show(ui, t);
            let _ = DatePicker::new("p5", &mut off, today())
                .disabled(true)
                .show(ui, t);
            let _ = DateRangePicker::new("r1", &mut none, today()).show(ui, t);
            let _ = DateRangePicker::new("r2", &mut range, today()).show(ui, t);
            let _ = DateRangePicker::new("r3", &mut open_range, today()).show(ui, t);
        });
    });
}

#[test]
fn the_trigger_names_its_value_and_opens_a_named_dialog() {
    testing::steps(|case| {
        let app = App {
            date: Some(d(2026, 12, 9)),
            ..App::default()
        };
        let mut h = date_picker(case.tokens, app, |p| p);
        settle(&mut h);
        let trigger = h.get_by_role_and_label(Role::Button, "Date, December 9, 2026");
        let data = trigger.accesskit_node().data().clone();
        assert_eq!(data.has_popup(), Some(egui::accesskit::HasPopup::Dialog));
        assert_eq!(data.is_expanded(), Some(false));
        assert!(h.query_by_role(Role::Dialog).is_none());
        trigger.click();
        settle(&mut h);
        h.get_by_role_and_label(Role::Dialog, "Choose date");
        assert_eq!(
            h.get_by_role_and_label(Role::Button, "Date, December 9, 2026")
                .accesskit_node()
                .data()
                .is_expanded(),
            Some(true)
        );
        assert!(
            h.get_by_label(&name(d(2026, 12, 9))).is_focused(),
            "focus lands on the picked day"
        );
        assert!(is_open(&h.ctx, DatePicker::popup_id("when")));
        case.snapshot(&mut h, "overlays/date-picker-open");
    });
}

#[test]
fn picking_a_day_closes_the_dialog_and_returns_focus() {
    testing::steps(|case| {
        let mut h = date_picker(case.tokens, App::default(), |p| p);
        settle(&mut h);
        h.get_by_role_and_label(Role::Button, "Date, not set")
            .click();
        settle(&mut h);
        assert!(
            h.get_by_label(&name(today())).is_focused(),
            "an empty picker focuses today"
        );
        h.get_by_label(&name(d(2026, 12, 21))).click();
        settle(&mut h);
        assert_eq!(h.state().date, Some(d(2026, 12, 21)));
        assert!(!h.state().open);
        assert!(h.query_by_role(Role::Dialog).is_none());
        assert!(has_trigger(&h, "Date, December 21, 2026"));
        assert!(h
            .get_by_role_and_label(Role::Button, "Date, December 21, 2026")
            .is_focused());
        case.snapshot(&mut h, "overlays/date-picker-picked");
    });
}

#[test]
fn the_keyboard_opens_the_dialog_and_escape_closes_it() {
    testing::steps(|case| {
        let app = App {
            date: Some(d(2026, 12, 9)),
            ..App::default()
        };
        let mut h = date_picker(case.tokens, app, |p| p);
        settle(&mut h);
        h.get_by_role_and_label(Role::Button, "Date, December 9, 2026")
            .focus();
        settle(&mut h);
        press(&mut h, Key::Enter);
        assert!(h.state().open, "Enter opens");
        assert!(h.get_by_label(&name(d(2026, 12, 9))).is_focused());
        press(&mut h, Key::ArrowRight);
        press(&mut h, Key::Escape);
        assert!(!h.state().open, "Escape closes");
        assert_eq!(
            h.state().date,
            Some(d(2026, 12, 9)),
            "Escape keeps the value"
        );
        assert!(h
            .get_by_role_and_label(Role::Button, "Date, December 9, 2026")
            .is_focused());
        press(&mut h, Key::ArrowDown);
        assert!(h.state().open, "Down opens");
        assert!(h.get_by_label(&name(d(2026, 12, 9))).is_focused());
        press(&mut h, Key::ArrowRight);
        press(&mut h, Key::Enter);
        assert_eq!(h.state().date, Some(d(2026, 12, 10)));
        assert!(!h.state().open);
        assert!(h
            .get_by_role_and_label(Role::Button, "Date, December 10, 2026")
            .is_focused());
        case.snapshot(&mut h, "overlays/date-picker-keyboard-picked");
    });
}

#[test]
fn a_press_outside_closes_the_dialog() {
    testing::steps(|case| {
        let mut h = date_picker(case.tokens, App::default(), |p| p);
        settle(&mut h);
        h.get_by_role_and_label(Role::Button, "Date, not set")
            .click();
        settle(&mut h);
        assert!(h.state().open);
        let pos = egui::pos2(430.0, 460.0);
        h.event(egui::Event::PointerMoved(pos));
        for pressed in [true, false] {
            h.event(egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Default::default(),
            });
            settle(&mut h);
            if pressed {
                assert!(!h.state().open, "the press closes it");
                assert!(
                    !h.get_by_role_and_label(Role::Button, "Date, not set")
                        .is_focused(),
                    "a press elsewhere keeps focus where the press put it"
                );
            }
        }
        assert_eq!(h.state().date, None);
        case.snapshot(&mut h, "overlays/date-picker-dismissed");
    });
}

#[test]
fn a_disabled_picker_does_not_open() {
    testing::steps(|case| {
        let mut h = date_picker(case.tokens, App::default(), |p| p.disabled(true));
        settle(&mut h);
        let trigger = h.get_by_role_and_label(Role::Button, "Date, not set");
        assert!(trigger.accesskit_node().data().is_disabled());
        trigger.click();
        settle(&mut h);
        assert!(!h.state().open);
        case.snapshot(&mut h, "overlays/date-picker-disabled-click");
    });
}

#[test]
fn presets_fill_the_value_and_close() {
    testing::steps(|case| {
        let mut h = date_picker(case.tokens, App::default(), |p| p.presets(&PRESETS));
        settle(&mut h);
        h.get_by_role_and_label(Role::Button, "Date, not set")
            .click();
        settle(&mut h);
        h.get_by_role_and_label(Role::ComboBox, "Select a preset");
        case.snapshot(&mut h, "overlays/date-picker-presets");
        h.get_by_role_and_label(Role::ComboBox, "Select a preset")
            .click();
        settle(&mut h);
        h.get_by_label("In a week");
        case.snapshot(&mut h, "overlays/date-picker-presets-open");
        h.get_by_label("In a week").click();
        settle(&mut h);
        assert_eq!(h.state().date, Some(d(2026, 12, 23)));
        assert!(!h.state().open, "choosing a preset closes the dialog");
    });
}

#[test]
fn clear_empties_the_value() {
    testing::steps(|case| {
        let app = App {
            date: Some(d(2026, 12, 9)),
            ..App::default()
        };
        let mut h = date_picker(case.tokens, app, |p| p.clearable(true));
        settle(&mut h);
        h.get_by_role_and_label(Role::Button, "Date, December 9, 2026")
            .click();
        settle(&mut h);
        h.get_by_role_and_label(Role::Button, "Clear");
        case.snapshot(&mut h, "overlays/date-picker-clearable");
        h.get_by_role_and_label(Role::Button, "Clear").click();
        settle(&mut h);
        assert_eq!(h.state().date, None);
        assert!(!h.state().open);
        assert!(has_trigger(&h, "Date, not set"));
        case.snapshot(&mut h, "overlays/date-picker-cleared");
    });
}

#[test]
fn the_calendar_options_reach_the_dialog() {
    testing::steps(|case| {
        let weekend = |date: CivilDate| date.weekday().index() >= 5;
        let mut h = testing::builder(case.tokens)
            .with_size([440.0, 470.0])
            .build_ui_state(
                move |ui, app: &mut App| {
                    let t = theme::tokens(ui.ctx());
                    let options = CalendarOptions::default()
                        .min(d(2026, 12, 10))
                        .max(d(2026, 12, 28))
                        .disabled(&weekend);
                    let out = DatePicker::new("when", &mut app.date, today())
                        .calendar(options)
                        .show(ui, &t);
                    app.open = out.open;
                },
                App::default(),
            );
        settle(&mut h);
        h.get_by_role_and_label(Role::Button, "Date, not set")
            .click();
        settle(&mut h);
        assert!(h
            .get_by_label(&name(d(2026, 12, 9)))
            .accesskit_node()
            .data()
            .is_disabled());
        assert!(h
            .get_by_label(&name(d(2026, 12, 19)))
            .accesskit_node()
            .data()
            .is_disabled());
        case.snapshot(&mut h, "overlays/date-picker-min-max");
    });
}

#[test]
fn a_range_picker_closes_only_when_the_range_is_complete() {
    testing::steps(|case| {
        let mut h = range_picker(case.tokens, App::default());
        settle(&mut h);
        h.get_by_role_and_label(Role::Button, "Date range, not set")
            .click();
        settle(&mut h);
        h.get_by_role_and_label(Role::Dialog, "Choose date range");
        h.get_by_role_and_label(Role::Grid, "December 2026");
        h.get_by_role_and_label(Role::Grid, "January 2027");
        case.snapshot(&mut h, "overlays/date-range-picker-open");
        h.get_by_label(&name(d(2026, 12, 9))).click();
        settle(&mut h);
        assert!(h.state().open, "a start alone keeps it open");
        assert_eq!(h.state().range, Some(DateRange::starting(d(2026, 12, 9))));
        case.snapshot(&mut h, "overlays/date-range-picker-start-picked");
        h.get_by_label(&name(d(2027, 1, 6))).click();
        settle(&mut h);
        assert!(!h.state().open, "the end closes it");
        assert_eq!(
            h.state().range,
            Some(DateRange::new(d(2026, 12, 9), d(2027, 1, 6)))
        );
        let label = "Date range, Dec 9, 2026 – Jan 6, 2027";
        assert!(has_trigger(&h, label));
        assert!(h.get_by_role_and_label(Role::Button, label).is_focused());
        case.snapshot(&mut h, "overlays/date-range-picker-complete");
    });
}

#[test]
fn escape_on_a_range_picker_returns_focus_and_keeps_the_start() {
    testing::steps(|case| {
        let mut h = range_picker(case.tokens, App::default());
        settle(&mut h);
        h.get_by_role_and_label(Role::Button, "Date range, not set")
            .focus();
        settle(&mut h);
        press(&mut h, Key::Enter);
        assert!(h.state().open);
        press(&mut h, Key::Enter);
        press(&mut h, Key::Escape);
        assert!(!h.state().open);
        assert!(h
            .get_by_role_and_label(Role::Button, "Date range, Dec 16, 2026 –")
            .is_focused());
        case.snapshot(&mut h, "overlays/date-range-picker-escape");
    });
}

#[test]
fn rtl_mirrors_the_trigger() {
    testing::steps(|case| {
        let t = case.tokens;
        let app = App {
            date: Some(d(2026, 12, 9)),
            ..App::default()
        };
        let mut h = testing::builder(t)
            .with_size([440.0, 120.0])
            .build_ui_state(
                move |ui, app: &mut App| {
                    theme::set_direction(ui.ctx(), theme::Direction::Rtl);
                    let _ = DatePicker::new("when", &mut app.date, today()).show(ui, &t);
                },
                app,
            );
        settle(&mut h);
        case.snapshot(&mut h, "overlays/date-picker-rtl");
        theme::set_direction(&h.ctx, theme::Direction::Ltr);
    });
}
