//! Tests for the account / settings redesign primitives (tokito#1437). Each
//! one asserts a measurement or a behaviour that the old code got wrong.

use crate::account::{avatar_color, AccountInfo, AccountOrg};
use crate::components::{
    modal_with, popup_menu, text_button_sized, ButtonKind, ButtonSize, ModalChrome, MENU_W,
};
use crate::menu::{menu_label, menu_row, menu_separator, MenuRow, MENU_ROW_H};
use crate::settings::{
    inline_text_field, settings_card, settings_row, FieldStatus, Leading, SettingsRow,
};
use crate::Tokens;
use egui::{Color32, Ui};
use egui_kittest::{kittest::Queryable, Harness};

fn linear(c: u8) -> f32 {
    let c = f32::from(c) / 255.0;
    if c <= 0.03928 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

/// WCAG contrast of white text on `bg`.
fn contrast_with_white(bg: Color32) -> f32 {
    let l = 0.2126 * linear(bg.r()) + 0.7152 * linear(bg.g()) + 0.0722 * linear(bg.b());
    1.05 / (l + 0.05)
}

/// R3: the old HSV formula gave pastel discs (white initials at 2.2:1). Every
/// avatar colour now carries white text at 4.5:1 or better, in both themes.
#[test]
fn every_avatar_colour_carries_white_initials_at_4_5_to_1() {
    let mut seen = std::collections::HashSet::new();
    for t in [Tokens::dark(), Tokens::light()] {
        for i in 0..400 {
            let c = avatar_color(&t, &format!("person-{i}@x.dev"));
            seen.insert(c);
            assert!(
                contrast_with_white(c) >= 4.5,
                "{c:?} has {:.2}:1 against white",
                contrast_with_white(c)
            );
        }
    }
    assert_eq!(seen.len(), 8, "the whole palette is in use");
}

/// The first frame installs the fonts (Phosphor included) and the theme; the
/// content draws from the second.
fn themed(ui: &mut Ui, t: &Tokens, done: &mut bool) -> bool {
    if *done {
        return true;
    }
    *done = true;
    let mut fonts = egui::FontDefinitions::default();
    crate::theme::add_phosphor(&mut fonts);
    ui.ctx().set_fonts(fonts);
    crate::theme::apply(ui.ctx(), t);
    false
}

fn menu_harness() -> Harness<'static> {
    let t = Tokens::dark();
    let mut done = false;
    let mut h = Harness::builder()
        .with_size(egui::vec2(700.0, 420.0))
        .build_ui(move |ui| {
            if !themed(ui, &t, &mut done) {
                return;
            }
            // Match the app's item spacing, which made the old rows 42 pt apart.
            ui.spacing_mut().item_spacing.y = 10.0;
            let trigger = ui.button("open");
            egui::Popup::open_id(ui.ctx(), egui::Id::new("m"));
            popup_menu(&trigger, &t, "m", |ui| {
                menu_label(ui, &t, "Organization");
                menu_row(
                    ui,
                    &t,
                    MenuRow {
                        label: "Account",
                        ..Default::default()
                    },
                );
                menu_row(
                    ui,
                    &t,
                    MenuRow {
                        label: "Settings",
                        hint: "⌘,",
                        ..Default::default()
                    },
                );
                menu_separator(ui, &t);
                menu_row(
                    ui,
                    &t,
                    MenuRow {
                        label: "Sign out",
                        ..Default::default()
                    },
                );
            });
        });
    for _ in 0..4 {
        h.step();
    }
    h
}

/// R1 and R2: the menu is 256 pt (not egui's 600 pt default `Area`) and its
/// rows sit 30 pt apart, whatever the app's item spacing is.
#[test]
fn a_popup_menu_is_256_wide_with_30_pt_rows() {
    let h = menu_harness();
    let account = h.get_by_label("Account").rect();
    let settings = h.get_by_label("Settings").rect();
    assert!(
        (account.width() - (MENU_W - 10.0)).abs() < 0.6,
        "row is {} wide, menu is {MENU_W}",
        account.width()
    );
    assert!((account.height() - MENU_ROW_H).abs() < 0.1);
    assert!(
        (settings.top() - account.top() - MENU_ROW_H).abs() < 0.1,
        "rows are {} apart",
        settings.top() - account.top()
    );
    // A separator is 9 pt: 4 above the hairline, 1, 4 below.
    let sign_out = h.get_by_label("Sign out").rect();
    assert!((sign_out.top() - settings.bottom() - 9.0).abs() < 0.1);
}

/// An org row is display-only: it neither clicks nor hovers.
#[test]
fn a_display_only_menu_row_does_not_click() {
    struct S {
        clicked: bool,
    }
    let t = Tokens::dark();
    let mut h = Harness::builder().build_ui_state(
        move |ui: &mut Ui, s: &mut S| {
            s.clicked |= menu_row(
                ui,
                &t,
                MenuRow {
                    label: "Personal",
                    interactive: false,
                    ..Default::default()
                },
            )
            .clicked();
        },
        S { clicked: false },
    );
    h.run();
    h.get_by_label("Personal").click();
    h.run();
    assert!(!h.state().clicked);
}

/// Rows of a settings card are at least 56 pt, a clickable row reports a
/// click, and a plain row does not.
#[test]
fn settings_rows_are_56_tall_and_only_clickable_rows_click() {
    struct S {
        plain: bool,
        link: bool,
    }
    let t = Tokens::dark();
    let mut done = false;
    let mut h = Harness::builder()
        .with_size(egui::vec2(600.0, 400.0))
        .build_ui_state(
            move |ui: &mut Ui, s: &mut S| {
                if !themed(ui, &t, &mut done) {
                    return;
                }
                ui.spacing_mut().item_spacing.y = 0.0;
                settings_card(ui, &t, |ui| {
                    s.plain |= settings_row(
                        ui,
                        &t,
                        SettingsRow {
                            label: "Plain row",
                            ..Default::default()
                        },
                        |_| {},
                    )
                    .clicked();
                    s.link |= settings_row(
                        ui,
                        &t,
                        SettingsRow {
                            label: "Link row",
                            description: Some("Opens something"),
                            clickable: true,
                            leading: Some(Leading::Glyph(crate::icons::ph::GEAR_SIX)),
                            ..Default::default()
                        },
                        |_| {},
                    )
                    .clicked();
                });
            },
            S {
                plain: false,
                link: false,
            },
        );
    for _ in 0..3 {
        h.step();
    }
    let plain = h.get_by_label("Plain row").rect();
    let link = h.get_by_label("Link row").rect();
    assert!(plain.height() >= 56.0, "{plain:?}");
    assert!((link.top() - plain.top() - plain.height()).abs() < 0.6);
    h.get_by_label("Plain row").click();
    h.run();
    assert!(!h.state().plain);
    h.get_by_label("Link row").click();
    h.run();
    assert!(h.state().link);
}

struct FieldState {
    open: bool,
    text: String,
    status: u8,
}

fn field_modal(status_of: fn(u8) -> FieldStatus<'static>) -> Harness<'static, FieldState> {
    let t = Tokens::dark();
    let mut done = false;
    let mut h = Harness::builder()
        .with_size(egui::vec2(700.0, 500.0))
        .build_ui_state(
            move |ui: &mut Ui, s: &mut FieldState| {
                if !themed(ui, &t, &mut done) {
                    return;
                }
                let status = status_of(s.status);
                let mut open = s.open;
                modal_with(
                    ui.ctx(),
                    &t,
                    &mut open,
                    "Settings",
                    500.0,
                    true,
                    ModalChrome::Bar,
                    |ui| {
                        ui.add_space(8.0);
                        inline_text_field(
                            ui,
                            &t,
                            "name",
                            &mut s.text,
                            "Add your name",
                            240.0,
                            status,
                        );
                    },
                );
                s.open = open;
            },
            FieldState {
                open: true,
                text: "Ada".into(),
                status: 0,
            },
        );
    for _ in 0..4 {
        h.step();
    }
    h
}

/// An inline field owns Escape while it has focus (it reverts its text), so
/// an enclosing modal stays open; with no focused field Escape closes it.
#[test]
fn escape_in_a_focused_field_does_not_close_the_modal() {
    let mut h = field_modal(|_| FieldStatus::Idle);
    h.key_press(egui::Key::Escape);
    for _ in 0..3 {
        h.step();
    }
    assert!(
        !h.state().open,
        "no field has focus: Escape closes the modal"
    );

    let mut h = field_modal(|_| FieldStatus::Idle);
    h.get_by_role(egui::accesskit::Role::TextInput).click();
    for _ in 0..3 {
        h.step();
    }
    h.key_press(egui::Key::Escape);
    for _ in 0..3 {
        h.step();
    }
    assert!(h.state().open, "the focused field kept Escape");
}

/// The close button of a bar modal closes it.
#[test]
fn the_bar_modal_closes_from_its_x() {
    let mut h = field_modal(|_| FieldStatus::Idle);
    h.get_by_label("Close").click();
    for _ in 0..3 {
        h.step();
    }
    assert!(!h.state().open);
}

/// An invalid or failed field says why under itself; an idle one says nothing.
#[test]
fn an_invalid_field_shows_its_message() {
    let idle = field_modal(|_| FieldStatus::Idle);
    assert!(idle.query_by_label("Too long.").is_none());
    let bad = field_modal(|_| FieldStatus::Invalid("Too long."));
    assert!(bad.query_by_label("Too long.").is_some());
    let failed = field_modal(|_| FieldStatus::Failed("Couldn't save."));
    assert!(failed.query_by_label("Couldn't save.").is_some());
}

/// A small button is 30 pt tall with 12 pt of padding either side.
#[test]
fn a_small_button_is_30_tall() {
    let t = Tokens::dark();
    let mut done = false;
    let mut h = Harness::builder().build_ui(move |ui| {
        if !themed(ui, &t, &mut done) {
            return;
        }
        text_button_sized(ui, &t, ButtonKind::Primary, ButtonSize::Sm, "Sign in");
    });
    h.run();
    assert!((h.get_by_label("Sign in").rect().height() - 30.0).abs() < 0.1);
}

/// The account info used by the chip and sidebar row names the person.
#[test]
fn account_info_without_a_name_falls_back_to_the_email_local_part() {
    let orgs = [AccountOrg {
        id: "o",
        name: "Personal",
        active: true,
    }];
    let info = AccountInfo {
        name: "",
        email: "ada@x.dev",
        orgs: &orgs,
    };
    assert_eq!(info.label(), "ada");
}
