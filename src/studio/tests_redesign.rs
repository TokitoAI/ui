//! Tests for the account / settings redesign primitives (tokito#1437). Each
//! one asserts a measurement or a behaviour that the old code got wrong.

use crate::components::{
    modal_with, popup_menu, text_button_sized, ButtonKind, ButtonSize, ModalChrome, MENU_W,
};
use crate::menu::{menu_label, menu_row, menu_separator, MenuRow, MENU_ROW_H};
use crate::studio::account::{avatar_color, AccountInfo, AccountOrg};
use crate::studio::settings::{
    inline_text_field, settings_card, settings_facts, settings_row, Fact, FieldStatus, Leading,
    SettingsRow,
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
    crate::testing::both(|| {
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
        crate::testing::picture(
            "studio/every_avatar_colour_carries_white_initials_at_4_5_to_1",
            [360.0, 100.0],
            |ui, t| {
                ui.horizontal(|ui| {
                    for seed in ["Ada Lovelace", "Joel Libni", "joel@x.dev", "AL", "Tokito"] {
                        crate::account::avatar(ui, t, seed, 40.0);
                    }
                });
            },
        );
    });
}

/// The first frame installs the fonts (Phosphor included) and the theme; the
/// content draws from the second.
fn themed(ui: &mut Ui, t: &Tokens, done: &mut bool) -> bool {
    if *done {
        return true;
    }
    *done = true;
    ui.ctx().set_fonts(crate::testing::fonts());
    crate::theme::apply(ui.ctx(), t);
    false
}

fn menu_harness() -> Harness<'static> {
    let t = crate::testing::test_tokens();
    let mut done = false;
    let mut h = crate::testing::case_builder()
        .with_size(egui::vec2(700.0, 420.0))
        .build_ui(move |ui| {
            if !themed(ui, &t, &mut done) {
                return;
            }
            // Match the app's item spacing, which made the old rows 42 pt apart.
            ui.spacing_mut().item_spacing.y = 10.0;
            let trigger = ui.button("open");
            egui::Popup::open_id(ui.ctx(), egui::Id::unique("m"));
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
    crate::testing::both(|| {
        let mut h = menu_harness();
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
        crate::testing::capture(&mut h, "studio/a_popup_menu_is_256_wide_with_30_pt_rows");
    });
}

/// An org row is display-only: it neither clicks nor hovers.
#[test]
fn a_display_only_menu_row_does_not_click() {
    crate::testing::both(|| {
        struct S {
            clicked: bool,
        }
        let t = crate::testing::test_tokens();
        let mut h = crate::testing::case_builder().build_ui_state(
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
        crate::testing::capture(
            &mut h,
            "studio/a_display_only_menu_row_does_not_click-1-rest",
        );
        h.get_by_label("Personal").click();
        h.run();
        assert!(!h.state().clicked);
        crate::testing::capture(&mut h, "studio/a_display_only_menu_row_does_not_click");
    });
}

/// Rows of a settings card are at least 56 pt, a clickable row reports a
/// click, and a plain row does not.
#[test]
fn settings_rows_are_56_tall_and_only_clickable_rows_click() {
    crate::testing::both(|| {
        struct S {
            plain: bool,
            link: bool,
        }
        let t = crate::testing::test_tokens();
        let mut done = false;
        let mut h = crate::testing::case_builder()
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
        crate::testing::capture(
            &mut h,
            "studio/settings_rows_are_56_tall_and_only_clickable_rows_click-1-click",
        );
        assert!(!h.state().plain);
        h.get_by_label("Link row").click();
        h.run();
        assert!(h.state().link);
        crate::testing::capture(
            &mut h,
            "studio/settings_rows_are_56_tall_and_only_clickable_rows_click",
        );
    });
}

struct FieldState {
    open: bool,
    text: String,
    status: u8,
}

fn field_modal(status_of: fn(u8) -> FieldStatus<'static>) -> Harness<'static, FieldState> {
    let t = crate::testing::test_tokens();
    let mut done = false;
    let mut h = crate::testing::case_builder()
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
    crate::testing::both(|| {
        let mut h = field_modal(|_| FieldStatus::Idle);
        crate::testing::capture(&mut h, "studio/field-before-escape");
        h.key_press(egui::Key::Escape);
        for _ in 0..3 {
            h.step();
        }
        assert!(
            !h.state().open,
            "no field has focus: Escape closes the modal"
        );

        crate::testing::capture(
            &mut h,
            "studio/escape_in_a_focused_field_does_not_close_the_modal-1",
        );
        let mut h = field_modal(|_| FieldStatus::Idle);
        h.get_by_role(egui::accesskit::Role::TextInput).click();
        for _ in 0..3 {
            h.step();
        }
        crate::testing::capture(&mut h, "studio/field-focused-before-escape");
        h.key_press(egui::Key::Escape);
        for _ in 0..3 {
            h.step();
        }
        assert!(h.state().open, "the focused field kept Escape");
        crate::testing::capture(
            &mut h,
            "studio/escape_in_a_focused_field_does_not_close_the_modal-2",
        );
    });
}

/// The close button of a bar modal closes it.
#[test]
fn the_bar_modal_closes_from_its_x() {
    crate::testing::both(|| {
        let mut h = field_modal(|_| FieldStatus::Idle);
        crate::testing::capture(&mut h, "studio/title-bar-before-close");
        h.get_by_label("Close").click();
        for _ in 0..3 {
            h.step();
        }
        assert!(!h.state().open);
        crate::testing::capture(&mut h, "studio/the_bar_modal_closes_from_its_x");
    });
}

/// Invalid and failed statuses carry a message for the row; idle ones do not.
#[test]
fn an_invalid_field_carries_its_message_for_the_row() {
    crate::testing::both(|| {
        assert_eq!(FieldStatus::Idle.message(), None);
        assert_eq!(
            FieldStatus::Invalid("Too long.").message(),
            Some("Too long.")
        );
        assert_eq!(FieldStatus::Failed("Nope.").message(), Some("Nope."));
        crate::testing::picture(
            "studio/an_invalid_field_carries_its_message_for_the_row",
            [360.0, 100.0],
            |ui, t| {
                inline_text_field(
                    ui,
                    t,
                    "invalid",
                    &mut "Duplicate".to_owned(),
                    "Name",
                    240.0,
                    FieldStatus::Invalid("Already used"),
                );
            },
        );
    });
}

/// A small button is 30 pt tall with 12 pt of padding either side.
#[test]
fn a_small_button_is_30_tall() {
    crate::testing::both(|| {
        let t = crate::testing::test_tokens();
        let mut done = false;
        let mut h = crate::testing::case_builder().build_ui(move |ui| {
            if !themed(ui, &t, &mut done) {
                return;
            }
            text_button_sized(ui, &t, ButtonKind::Primary, ButtonSize::Sm, "Sign in");
        });
        h.run();
        assert!((h.get_by_label("Sign in").rect().height() - 30.0).abs() < 0.1);
        crate::testing::capture(&mut h, "studio/a_small_button_is_30_tall");
    });
}

/// The account info used by the chip and sidebar row names the person.
#[test]
fn account_info_without_a_name_falls_back_to_the_email_local_part() {
    crate::testing::both(|| {
        let orgs = [AccountOrg {
            id: "o",
            name: "Personal",
            active: true,
        }];
        let info = AccountInfo {
            name: "",
            email: "ada@x.dev",
            orgs: &orgs,
            picture: None,
        };
        assert_eq!(info.label(), "ada");
        crate::testing::picture(
            "studio/account_info_without_a_name_falls_back_to_the_email_local_part",
            [360.0, 100.0],
            |ui, t| {
                crate::studio::account_chip(ui, t, &info);
            },
        );
    });
}

/// Every text the last frame painted: `(text, top-left, width)`.
fn painted_text<S>(h: &Harness<'_, S>) -> Vec<(String, egui::Pos2, f32)> {
    fn walk(s: &egui::epaint::Shape, out: &mut Vec<(String, egui::Pos2, f32)>) {
        match s {
            egui::epaint::Shape::Vec(v) => v.iter().for_each(|s| walk(s, out)),
            egui::epaint::Shape::Text(t) => {
                out.push((t.galley.text().to_owned(), t.pos, t.galley.size().x));
            }
            _ => {}
        }
    }
    let mut out = Vec::new();
    for clipped in &h.output().shapes {
        walk(&clipped.shape, &mut out);
    }
    out
}

/// Two cards on one page keep their own rows: each row has its own height and
/// nothing keeps asking for a repaint once the heights have settled. (They once
/// shared one state, so the rows traded heights every frame.)
#[test]
fn two_cards_do_not_share_row_state_and_the_page_settles() {
    crate::testing::both(|| {
        use crate::studio::settings::{settings_page, settings_section, settings_section_first};
        let t = crate::testing::test_tokens();
        let mut done = false;
        let mut h = crate::testing::case_builder()
        .with_size(egui::vec2(600.0, 500.0))
        .build_ui(move |ui| {
            if !themed(ui, &t, &mut done) {
                return;
            }
            settings_page(ui, &t, "Page", |ui| {
                settings_section_first(ui, &t, "First");
                settings_card(ui, &t, |ui| {
                    settings_row(
                        ui,
                        &t,
                        SettingsRow {
                            label: "A0",
                            prominent: true,
                            ..Default::default()
                        },
                        |_| {},
                    );
                    settings_row(
                        ui,
                        &t,
                        SettingsRow {
                            label: "A1",
                            description: Some(
                                "A description long enough to wrap onto a second and a third line \
                                 inside the card, so this row needs more than 56 points. A description \
                                 long enough to wrap onto a second and a third line inside the card.",
                            ),
                            ..Default::default()
                        },
                        |_| {},
                    );
                });
                settings_section(ui, &t, "Second");
                settings_card(ui, &t, |ui| {
                    settings_row(
                        ui,
                        &t,
                        SettingsRow {
                            label: "B0",
                            ..Default::default()
                        },
                        |_| {},
                    );
                    settings_row(
                        ui,
                        &t,
                        SettingsRow {
                            label: "B1",
                            ..Default::default()
                        },
                        |_| {},
                    );
                });
            });
        });
        for _ in 0..10 {
            h.step();
        }
        assert!((h.get_by_label("A0").rect().height() - 68.0).abs() < 0.6);
        assert!(h.get_by_label("A1").rect().height() > 60.0);
        assert!((h.get_by_label("B1").rect().height() - 56.0).abs() < 0.6);
        assert!((h.get_by_label("B0").rect().height() - 56.0).abs() < 0.6);
        assert!(
            !h.ctx.has_requested_repaint(),
            "rows keep resizing: the page never settles"
        );
        crate::testing::capture(
            &mut h,
            "studio/two_cards_do_not_share_row_state_and_the_page_settles",
        );
    });
}

/// The control of a row is centred on the row, a tall description or not.
#[test]
fn a_field_in_a_row_is_centred_on_the_row() {
    crate::testing::both(|| {
        let t = crate::testing::test_tokens();
        let mut done = false;
        let mut s = String::from("Ada");
        let mut h = crate::testing::case_builder()
            .with_size(egui::vec2(600.0, 300.0))
            .build_ui(move |ui| {
                if !themed(ui, &t, &mut done) {
                    return;
                }
                ui.spacing_mut().item_spacing.y = 0.0;
                settings_card(ui, &t, |ui| {
                    settings_row(
                        ui,
                        &t,
                        SettingsRow {
                            label: "Display name",
                            description: Some(
                                "Shown in Tokito and to people you share projects with.",
                            ),
                            error: Some("Use up to 64 characters with no line breaks."),
                            ..Default::default()
                        },
                        |ui| {
                            inline_text_field(
                                ui,
                                &t,
                                "f",
                                &mut s,
                                "hint",
                                240.0,
                                FieldStatus::Invalid(
                                    "Use up to 64 characters with no line breaks.",
                                ),
                            );
                        },
                    );
                });
            });
        for _ in 0..8 {
            h.step();
        }
        let row = h.get_by_label("Display name").rect();
        let field = h.get_by_role(egui::accesskit::Role::TextInput).rect();
        assert!(
            (row.center().y - field.center().y).abs() < 0.6,
            "row centre {} field centre {}",
            row.center().y,
            field.center().y
        );
        // The error sits left-aligned under the description, at the label's x.
        let text = painted_text(&h);
        let label = text.iter().find(|(s, ..)| s == "Display name").unwrap();
        let error = text
            .iter()
            .find(|(s, ..)| s.starts_with("Use up to 64"))
            .expect("the error is painted");
        assert!((label.1.x - error.1.x).abs() < 0.6);
        crate::testing::capture(&mut h, "studio/a_field_in_a_row_is_centred_on_the_row");
    });
}

/// A menu grows for a row whose label needs more room (up to 420 pt) instead
/// of cutting it; past that cap the label is cut with "…" inside the menu.
#[test]
fn a_menu_grows_for_a_long_label_and_cuts_past_its_cap() {
    crate::testing::both(|| {
        let t = crate::testing::test_tokens();
        for (label, cut) in [
            ("Review selected footprint’s 3D model…", false),
            (
                "Sync from schematic · 12 not on BOM and a good deal more words that go on and on and on and on",
                true,
            ),
        ] {
            let mut done = false;
            let mut h = crate::testing::case_builder()
                .with_size(egui::vec2(800.0, 300.0))
                .build_ui(move |ui| {
                    if !themed(ui, &t, &mut done) {
                        return;
                    }
                    let trigger = ui.button("open");
                    egui::Popup::open_id(ui.ctx(), egui::Id::unique("m"));
                    popup_menu(&trigger, &t, "m", |ui| {
                        menu_row(
                            ui,
                            &t,
                            MenuRow {
                                icon: Some(crate::icons::ph::TREE_STRUCTURE),
                                label,
                                ..Default::default()
                            },
                        );
                    });
                });
            for _ in 0..8 {
                h.step();
            }
            let natural = {
                let text = painted_text(&h);
                let l = text.iter().find(|(s, ..)| s == label).expect("painted");
                l.2
            };
            let row = h.get_by_label(label).rect();
            // Icon 16 + gap 10 + padding 8 + 8, and the menu's 4 + 1 either side.
            let room = row.width() - 8.0 - 26.0 - 8.0;
            if cut {
                assert!(natural <= room + 0.5, "cut label {natural} in room {room}");
                assert!(row.width() <= 420.0 + 0.5, "{}", row.width());
            } else {
                assert!(row.width() > MENU_W - 10.0, "the menu grew: {}", row.width());
                assert!(natural >= room - 0.5 && natural <= room + 0.5, "{natural} vs {room}");
            }
            crate::testing::capture(&mut h, &format!("studio/menu-width-cut-{cut}"));
        }
    });
}

#[test]
fn each_notice_is_its_vendored_upstream_file_byte_for_byte() {
    crate::testing::both(|| {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/licenses/");
        let files = [
            ("Phosphor Icons", "phosphor-icons.LICENSE"),
            ("egui-phosphor", "egui-phosphor.LICENSE-MIT"),
            ("GitHub mark (Octicons)", "octicons.LICENSE"),
        ];
        for (name, file) in files {
            let notice = crate::studio::THIRD_PARTY_NOTICES
                .iter()
                .find(|n| n.name == name)
                .unwrap_or_else(|| panic!("{name} is not listed"));
            let on_disk = std::fs::read_to_string(format!("{dir}{file}")).unwrap();
            assert_eq!(notice.text, on_disk, "{name} differs from {file}");
            for needle in [
                "MIT License",
                "Copyright (c) ",
                "Permission is hereby granted",
                "WITHOUT WARRANTY OF ANY KIND",
                "OUT OF OR IN CONNECTION WITH THE SOFTWARE",
            ] {
                assert!(notice.text.contains(needle), "{name}: {needle:?} missing");
            }
        }
        let phosphor = &crate::studio::THIRD_PARTY_NOTICES[0];
        assert!(phosphor
            .text
            .starts_with("MIT License\n\nCopyright (c) 2020 Phosphor Icons"));
        assert!(crate::studio::THIRD_PARTY_NOTICES
            .iter()
            .all(|n| !n.summary.is_empty() && !n.text.is_empty()));
        crate::testing::picture(
            "studio/each_notice_is_its_vendored_upstream_file_byte_for_byte",
            [600.0, 360.0],
            |ui, t| {
                crate::studio::notices_view(ui, t, crate::studio::THIRD_PARTY_NOTICES);
            },
        );
    });
}

/// The avatar's colour is seeded from the email, so editing the display name
/// does not change it (the initials come from the name, see
/// `AccountInfo::initials_source`).
#[test]
fn the_avatar_seed_is_the_email_not_the_name() {
    crate::testing::both(|| {
        let orgs: [AccountOrg<'_>; 0] = [];
        let named = AccountInfo {
            name: "Ada Lovelace",
            email: "ada@x.dev",
            orgs: &orgs,
            picture: None,
        };
        let unnamed = AccountInfo {
            name: "",
            email: "ada@x.dev",
            orgs: &orgs,
            picture: None,
        };
        assert_eq!(named.seed(), unnamed.seed());
        assert_eq!(named.seed(), "ada@x.dev");
        let no_email = AccountInfo {
            name: "Ada",
            email: "",
            orgs: &orgs,
            picture: None,
        };
        assert_eq!(no_email.seed(), "Ada");
        crate::testing::picture(
            "studio/the_avatar_seed_is_the_email_not_the_name",
            [360.0, 100.0],
            |ui, t| {
                ui.horizontal(|ui| {
                    for seed in ["Ada Lovelace", "Joel Libni", "joel@x.dev", "AL", "Tokito"] {
                        crate::account::avatar(ui, t, seed, 40.0);
                    }
                });
            },
        );
    });
}

/// Every rect stroke colour the last frame painted.
fn stroke_colours(h: &Harness<'_>) -> Vec<Color32> {
    fn walk(s: &egui::epaint::Shape, out: &mut Vec<Color32>) {
        match s {
            egui::epaint::Shape::Vec(v) => v.iter().for_each(|s| walk(s, out)),
            egui::epaint::Shape::Rect(r) => out.push(r.stroke.color),
            _ => {}
        }
    }
    let mut out = Vec::new();
    for c in &h.output().shapes {
        walk(&c.shape, &mut out);
    }
    out
}

fn field_with(status: FieldStatus<'static>, warning: Option<&'static str>) -> Harness<'static> {
    let t = crate::testing::test_tokens();
    let mut done = false;
    let mut s = String::from("Ada");
    let mut h = crate::testing::case_builder()
        .with_size(egui::vec2(600.0, 200.0))
        .build_ui(move |ui| {
            if !themed(ui, &t, &mut done) {
                return;
            }
            settings_card(ui, &t, |ui| {
                settings_row(
                    ui,
                    &t,
                    SettingsRow {
                        label: "Display name",
                        error: status
                            .message()
                            .filter(|_| matches!(status, FieldStatus::Invalid(_))),
                        warning,
                        ..Default::default()
                    },
                    |ui| {
                        inline_text_field(ui, &t, "f", &mut s, "hint", 240.0, status);
                    },
                );
            });
        });
    for _ in 0..6 {
        h.step();
    }
    h
}

/// Invalid is the person's doing (danger border and ring); Failed is the
/// network's (no danger styling, a warning note).
#[test]
fn a_failed_field_is_a_warning_not_an_error() {
    crate::testing::both(|| {
        let t = crate::testing::test_tokens();
        let mut invalid = field_with(FieldStatus::Invalid("Too long."), None);
        assert!(stroke_colours(&invalid).contains(&t.danger));
        let mut failed = field_with(
            FieldStatus::Failed("Couldn't save."),
            Some("Couldn't save."),
        );
        assert!(
            !stroke_colours(&failed).contains(&t.danger),
            "a failed save draws no danger border"
        );
        let note = painted_text_colour(&failed, "Couldn't save.");
        assert_eq!(note, Some(t.warning));
        let bad = painted_text_colour(&invalid, "Too long.");
        assert_eq!(bad, Some(t.danger));
        crate::testing::capture(
            &mut failed,
            "studio/a_failed_field_is_a_warning_not_an_error-2",
        );
        crate::testing::capture(
            &mut invalid,
            "studio/a_failed_field_is_a_warning_not_an_error-1",
        );
    });
}

fn painted_text_colour(h: &Harness<'_>, text: &str) -> Option<Color32> {
    fn walk(s: &egui::epaint::Shape, text: &str, out: &mut Option<Color32>) {
        match s {
            egui::epaint::Shape::Vec(v) => v.iter().for_each(|s| walk(s, text, out)),
            egui::epaint::Shape::Text(t) if t.galley.text() == text => {
                *out = t.galley.job.sections.first().map(|s| s.format.color);
            }
            _ => {}
        }
    }
    let mut out = None;
    for c in &h.output().shapes {
        walk(&c.shape, text, &mut out);
    }
    out
}

/// A named account paints its initials ("JL"), in the colour of its email.
#[test]
fn a_named_account_paints_its_initials_in_the_emails_colour() {
    crate::testing::both(|| {
        let t = crate::testing::test_tokens();
        let mut done = false;
        let orgs = [AccountOrg {
            id: "o",
            name: "Personal",
            active: true,
        }];
        let mut h = crate::testing::case_builder()
            .with_size(egui::vec2(400.0, 60.0))
            .build_ui(move |ui| {
                if !themed(ui, &t, &mut done) {
                    return;
                }
                let info = AccountInfo {
                    name: "Joel Libni",
                    email: "joel@x.dev",
                    orgs: &orgs,
                    picture: None,
                };
                crate::studio::account::account_chip(ui, &t, &info);
            });
        for _ in 0..4 {
            h.step();
        }
        let text = painted_text(&h);
        assert!(text.iter().any(|(s, ..)| s == "JL"), "{text:?}");
        assert!(!text.iter().any(|(s, ..)| s == "J"));
        fn circles(s: &egui::epaint::Shape, out: &mut Vec<Color32>) {
            match s {
                egui::epaint::Shape::Vec(v) => v.iter().for_each(|s| circles(s, out)),
                egui::epaint::Shape::Circle(c) => out.push(c.fill),
                _ => {}
            }
        }
        let mut fills = Vec::new();
        for c in &h.output().shapes {
            circles(&c.shape, &mut fills);
        }
        assert!(fills.contains(&avatar_color(&crate::testing::test_tokens(), "joel@x.dev")));
        crate::testing::capture(
            &mut h,
            "studio/a_named_account_paints_its_initials_in_the_emails_colour",
        );
    });
}

/// A `select` popup grows to its longest option instead of cutting it.
#[test]
fn a_select_popup_grows_for_a_long_option() {
    crate::testing::both(|| {
        let t = crate::testing::test_tokens();
        let mut done = false;
        let long = "A very long export option name that is wider than the box";
        let mut h = crate::testing::case_builder()
            .with_size(egui::vec2(700.0, 300.0))
            .build_ui(move |ui| {
                if !themed(ui, &t, &mut done) {
                    return;
                }
                egui::Popup::open_id(ui.ctx(), egui::Id::unique("sel"));
                crate::components::select(ui, &t, "sel", "PDF", 160.0, |ui| {
                    crate::components::select_option(ui, &t, "PDF", true);
                    crate::components::select_option(ui, &t, long, false);
                });
            });
        for _ in 0..8 {
            h.step();
        }
        let row = h.get_by_label(long).rect();
        let text = painted_text(&h);
        let label = text.iter().find(|(s, ..)| s == long).expect("painted");
        // The row holds the whole label plus its padding, and not much more.
        assert!(
            row.width() >= label.2 + 16.0 - 0.5,
            "{row:?} vs {}",
            label.2
        );
        assert!(row.width() <= 420.0 + 0.5);
        assert!(
            row.width() > 170.0,
            "the popup grew past the 160 pt trigger"
        );
        crate::testing::capture(&mut h, "studio/a_select_popup_grows_for_a_long_option");
    });
}

/// "Personal" lines up with the action rows: the org mark takes an icon's slot.
#[test]
fn the_org_row_label_lines_up_with_the_action_rows() {
    crate::testing::both(|| {
        let t = crate::testing::test_tokens();
        let mut done = false;
        let orgs = [AccountOrg {
            id: "o",
            name: "Personal",
            active: true,
        }];
        let mut h = crate::testing::case_builder()
            .with_size(egui::vec2(500.0, 400.0))
            .build_ui(move |ui| {
                if !themed(ui, &t, &mut done) {
                    return;
                }
                let info = AccountInfo {
                    name: "Joel",
                    email: "joel@x.dev",
                    orgs: &orgs,
                    picture: None,
                };
                egui::Popup::open_id(ui.ctx(), egui::Id::unique("acct"));
                crate::studio::account::account_slot(
                    ui,
                    &t,
                    "acct",
                    &crate::studio::account::AccountSlot::SignedIn(info),
                );
            });
        for _ in 0..6 {
            h.step();
        }
        let text = painted_text(&h);
        let x = |s: &str| text.iter().find(|(t, ..)| t == s).unwrap().1.x;
        assert!((x("Personal") - x("Account")).abs() < 0.5);
        crate::testing::capture(
            &mut h,
            "studio/the_org_row_label_lines_up_with_the_action_rows",
        );
    });
}

/// A checked row reports itself as selected to assistive tech.
#[test]
fn a_checked_menu_row_reports_selected() {
    crate::testing::both(|| {
        let t = crate::testing::test_tokens();
        let mut done = false;
        let mut h = crate::testing::case_builder().build_ui(move |ui| {
            if !themed(ui, &t, &mut done) {
                return;
            }
            menu_row(
                ui,
                &t,
                MenuRow {
                    label: "0.1 mm",
                    checked: true,
                    ..Default::default()
                },
            );
        });
        for _ in 0..3 {
            h.step();
        }
        let node = h.get_by_label("0.1 mm");
        use egui_kittest::kittest::NodeT;
        let n = node.accesskit_node();
        assert!(
            n.is_selected() == Some(true) || n.toggled() == Some(egui::accesskit::Toggled::True),
            "{:?}",
            n.data()
        );
        crate::testing::capture(&mut h, "studio/a_checked_menu_row_reports_selected");
    });
}

/// A label that had to be cut shows in full as a tooltip on hover.
#[test]
fn a_cut_menu_label_shows_in_full_on_hover() {
    crate::testing::both(|| {
        let t = crate::testing::test_tokens();
        let mut done = false;
        let label = "Sync from schematic · 12 not on BOM and a good deal more words that go on and on and on and on";
        let mut h = crate::testing::case_builder()
            .with_size(egui::vec2(700.0, 300.0))
            .build_ui(move |ui| {
                if !themed(ui, &t, &mut done) {
                    return;
                }
                ui.ctx()
                    .all_styles_mut(|s| s.interaction.tooltip_delay = 0.0);
                let trigger = ui.button("open");
                egui::Popup::open_id(ui.ctx(), egui::Id::unique("m"));
                popup_menu(&trigger, &t, "m", |ui| {
                    menu_row(
                        ui,
                        &t,
                        MenuRow {
                            label,
                            ..Default::default()
                        },
                    );
                });
            });
        for _ in 0..4 {
            h.step();
        }
        let at = h.get_by_label(label).rect().center();
        h.hover_at(at);
        for _ in 0..6 {
            h.step();
        }
        let shown = painted_text(&h).iter().filter(|(s, ..)| s == label).count();
        assert!(shown >= 2, "the row and its tooltip: {shown}");
        crate::testing::capture(&mut h, "studio/a_cut_menu_label_shows_in_full_on_hover");
    });
}

const LONG_FIT: &str = "Export the manufacturing package with BOM and CPL…";
const LONG_CUT: &str = "Sync from schematic · 12 not on BOM and a good deal more words that go on and on and on and on";

struct MenuSt {
    long: bool,
    open: bool,
}

/// A menu on a button at the left or right edge, whose first row's label and
/// open state the test drives.
fn driven_menu(right: bool, long: &'static str, short: &'static str) -> Harness<'static, MenuSt> {
    let t = crate::testing::test_tokens();
    let mut done = false;
    crate::testing::case_builder()
        .with_size(egui::vec2(900.0, 400.0))
        .with_max_steps(30)
        .build_ui_state(
            move |ui, s: &mut MenuSt| {
                if !themed(ui, &t, &mut done) {
                    return;
                }
                let trigger = if right {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::TOP), |ui| {
                        ui.button("open")
                    })
                    .inner
                } else {
                    ui.button("open")
                };
                let id = egui::Id::unique("m");
                if s.open {
                    egui::Popup::open_id(ui.ctx(), id);
                } else {
                    egui::Popup::close_id(ui.ctx(), id);
                }
                let label = if s.long { long } else { short };
                popup_menu(&trigger, &t, "m", |ui| {
                    menu_row(
                        ui,
                        &t,
                        MenuRow {
                            label,
                            ..Default::default()
                        },
                    );
                    menu_row(
                        ui,
                        &t,
                        MenuRow {
                            label: "Short",
                            ..Default::default()
                        },
                    );
                });
            },
            MenuSt {
                long: true,
                open: true,
            },
        )
}

/// A label past the cap is cut, and the page still comes to rest: the old
/// code asked for a repaint on every frame while a row was wider than its room.
#[test]
fn a_cut_label_in_a_popup_menu_settles() {
    crate::testing::both(|| {
        let mut h = driven_menu(false, LONG_CUT, "Export");
        assert!(h.try_run().is_ok(), "a cut label repaints forever");
        crate::testing::capture(&mut h, "studio/a_cut_label_in_a_popup_menu_settles-1");
        let mut h = driven_menu(false, LONG_FIT, "Export");
        assert!(h.try_run().is_ok());
        crate::testing::capture(&mut h, "studio/a_cut_label_in_a_popup_menu_settles-2");
    });
}

#[test]
fn a_cut_label_in_a_select_settles() {
    crate::testing::both(|| {
        let t = crate::testing::test_tokens();
        let mut done = false;
        let mut h = crate::testing::case_builder()
            .with_size(egui::vec2(900.0, 400.0))
            .with_max_steps(30)
            .build_ui(move |ui| {
                if !themed(ui, &t, &mut done) {
                    return;
                }
                egui::Popup::open_id(ui.ctx(), egui::Id::unique("sel"));
                crate::components::select(ui, &t, "sel", "PDF", 160.0, |ui| {
                    crate::components::select_option(ui, &t, "PDF", true);
                    crate::components::select_option(ui, &t, LONG_CUT, false);
                });
            });
        assert!(h.try_run().is_ok(), "a cut select option repaints forever");
        crate::testing::capture(&mut h, "studio/a_cut_label_in_a_select_settles");
    });
}

/// A menu is as wide as its widest row now: once the long label is gone, a
/// reopened menu is back to its least width, not the last frame's.
#[test]
fn a_reopened_menu_shrinks_back() {
    crate::testing::both(|| {
        let mut h = driven_menu(false, LONG_FIT, "Export");
        for _ in 0..8 {
            h.step();
        }
        let grown = h.get_by_label("Short").rect().width();
        assert!(grown > MENU_W, "{grown}");
        h.state_mut().open = false;
        for _ in 0..4 {
            h.step();
        }
        h.state_mut().long = false;
        h.state_mut().open = true;
        // Already on the first frame it is drawn: not last time's width.
        h.step();
        let first = h.get_by_label("Short").rect().width();
        assert!(
            first < MENU_W,
            "first frame {first} wide with a short label"
        );
        assert!(h.try_run().is_ok());
        let w = h.get_by_label("Short").rect().width();
        assert!(w < MENU_W, "stayed {w} wide after the long label went");
        crate::testing::capture(&mut h, "studio/a_reopened_menu_shrinks_back");
    });
}

/// A right-aligned menu reopened with a longer label stays on the trigger's
/// right edge at rest, and never shows a row wider than the room it was given.
#[test]
fn a_right_aligned_menu_reopened_longer_stays_aligned() {
    crate::testing::both(|| {
        let mut h = driven_menu(true, LONG_FIT, "Export");
        h.state_mut().long = false;
        assert!(h.try_run().is_ok());
        h.state_mut().open = false;
        for _ in 0..4 {
            h.step();
        }
        h.state_mut().long = true;
        h.state_mut().open = true;
        assert!(h.try_run().is_ok());
        let trigger = h.get_by_label("open").rect();
        let row = h.get_by_label("Short").rect();
        // The menu's right edge is the trigger's: 4 padding + 1 border past the row.
        assert!(
            (row.right() + 5.0 - trigger.right()).abs() < 1.0,
            "row {row:?} trigger {trigger:?}"
        );
        assert!(row.width() > MENU_W);
        crate::testing::capture(
            &mut h,
            "studio/a_right_aligned_menu_reopened_longer_stays_aligned",
        );
    });
}

/// A section label asks for its natural width too, so a long count has the
/// same padding as a row's label.
#[test]
fn a_long_menu_label_gets_equal_padding() {
    crate::testing::both(|| {
        let t = crate::testing::test_tokens();
        let label = "1400 parts without a 3D model";
        let mut done = false;
        let mut h = crate::testing::case_builder()
            .with_size(egui::vec2(600.0, 400.0))
            .with_max_steps(30)
            .build_ui(move |ui| {
                if !themed(ui, &t, &mut done) {
                    return;
                }
                let trigger = ui.button("open");
                egui::Popup::open_id(ui.ctx(), egui::Id::unique("m"));
                crate::components::popup_menu_w(&trigger, &t, 150.0, "m", |ui| {
                    menu_label(ui, &t, label);
                    menu_row(
                        ui,
                        &t,
                        MenuRow {
                            label: "U1",
                            interactive: false,
                            ..Default::default()
                        },
                    );
                });
            });
        assert!(h.try_run().is_ok());
        let row = h.get_by_label("U1").rect();
        let text = painted_text(&h);
        let l = text.iter().find(|(s, ..)| s == label).unwrap();
        let right_gap = row.right() - (l.1.x + l.2);
        assert!((right_gap - 8.0).abs() < 1.0, "right gap {right_gap}");
        crate::testing::capture(&mut h, "studio/a_long_menu_label_gets_equal_padding");
    });
}

/// SHA-256 of `data`, as lower-case hex (to pin vendored files).
fn sha256_hex(data: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let mut msg = data.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&((data.len() as u64) * 8).to_be_bytes());
    for chunk in msg.chunks(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                chunk[4 * i],
                chunk[4 * i + 1],
                chunk[4 * i + 2],
                chunk[4 * i + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let mut v = h;
        for i in 0..64 {
            let s1 = v[4].rotate_right(6) ^ v[4].rotate_right(11) ^ v[4].rotate_right(25);
            let ch = (v[4] & v[5]) ^ (!v[4] & v[6]);
            let t1 = v[7]
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = v[0].rotate_right(2) ^ v[0].rotate_right(13) ^ v[0].rotate_right(22);
            let maj = (v[0] & v[1]) ^ (v[0] & v[2]) ^ (v[1] & v[2]);
            let t2 = s0.wrapping_add(maj);
            v = [
                t1.wrapping_add(t2),
                v[0],
                v[1],
                v[2],
                v[3].wrapping_add(t1),
                v[4],
                v[5],
                v[6],
            ];
        }
        for i in 0..8 {
            h[i] = h[i].wrapping_add(v[i]);
        }
    }
    h.iter().map(|x| format!("{x:08x}")).collect()
}

/// The vendored licence files are the upstream bytes: SHA-256 taken from the
/// upstream files (Phosphor and Octicons fetched from their repositories,
/// egui-phosphor's from its crate), so any edit, even a same-length one in the
/// middle of a sentence, fails. What the page shows is those bytes too.
#[test]
fn the_vendored_licences_are_pinned_to_the_upstream_sha256() {
    crate::testing::both(|| {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/licenses/");
        let pins: [(&str, usize, &str); 4] = [
            (
                "inter.OFL.txt",
                4380,
                "262481e844521b326f5ecd053e59b98c8b2da78c8ee1bdbb6e8174305e54935a",
            ),
            (
                "phosphor-icons.LICENSE",
                1071,
                "6918b72504641180600cbbd4a86b0dfa9dfccf788775694325b71b9a029f6eb4",
            ),
            (
                "egui-phosphor.LICENSE-MIT",
                1092,
                "84babc5467307b56318bc7941383643d206a9278c8624600abd80a76a8aa9337",
            ),
            (
                "octicons.LICENSE",
                1068,
                "da259c8bd0de62713ccdcf88910aebca810644f98c2c912bad814fc79ea778df",
            ),
        ];
        for (file, len, sha) in pins {
            let bytes = std::fs::read(format!("{dir}{file}")).unwrap();
            assert_eq!(bytes.len(), len, "{file}: length");
            assert_eq!(
                sha256_hex(&bytes),
                sha,
                "{file}: bytes differ from upstream"
            );
        }
        for n in crate::studio::THIRD_PARTY_NOTICES.iter().take(4) {
            let h = sha256_hex(n.text.as_bytes());
            assert!(
                pins.iter().any(|(_, _, sha)| *sha == h),
                "{} is not a pinned file",
                n.name
            );
        }
        crate::testing::picture(
            "studio/the_vendored_licences_are_pinned_to_the_upstream_sha256",
            [600.0, 360.0],
            |ui, t| {
                crate::studio::notices_view(ui, t, crate::studio::THIRD_PARTY_NOTICES);
            },
        );
    });
}

fn opacity_of(h: &Harness<'_, MenuSt>, text: &str) -> f32 {
    fn walk(s: &egui::epaint::Shape, text: &str, out: &mut f32) {
        match s {
            egui::epaint::Shape::Vec(v) => v.iter().for_each(|s| walk(s, text, out)),
            egui::epaint::Shape::Text(t) if t.galley.text() == text => *out = t.opacity_factor,
            _ => {}
        }
    }
    let mut out = 0.0;
    for c in &h.output().shapes {
        walk(&c.shape, text, &mut out);
    }
    out
}

/// Every step's visible right-aligned menu: `(overhang past the trigger, label shown cut?)`.
fn trace_visible(h: &mut Harness<'_, MenuSt>, steps: usize) -> Vec<(f32, bool, f32)> {
    let trigger_r = h.get_by_label("open").rect().right();
    let mut out = Vec::new();
    for _ in 0..steps {
        h.step();
        if let Some(node) = h.query_by_label("Short") {
            let r = node.rect();
            if opacity_of(h, "Short") > 0.0 {
                // A menu drawn narrower than its long label is a cut label.
                let cut = painted_text(h)
                    .iter()
                    .find(|(s, ..)| s == LONG_FIT)
                    .is_some_and(|(_, _, w)| *w > r.width() - 16.0 + 0.5);
                out.push((r.right() + 5.0 - trigger_r, cut, r.width()));
            }
        }
    }
    out
}

/// A right-aligned menu reopened with a longer label: on EVERY frame anyone
/// sees, it is on the trigger's right edge and its label is whole. (egui places
/// a reopened popup from its stored narrow size, so the width change redoes the
/// pass instead of showing a frame at the old width.)
#[test]
fn every_visible_frame_of_a_reopened_right_aligned_menu_is_right() {
    crate::testing::both(|| {
        let mut h = driven_menu(true, LONG_FIT, "Export");
        h.state_mut().long = false;
        assert!(h.try_run().is_ok());
        h.state_mut().open = false;
        assert!(h.try_run().is_ok());
        h.state_mut().long = true;
        h.state_mut().open = true;
        let frames = trace_visible(&mut h, 6);
        assert!(!frames.is_empty());
        for (overhang, cut, w) in &frames {
            assert!(
                overhang.abs() < 1.0,
                "a visible frame sticks {overhang} past the trigger (row {w})"
            );
            assert!(!cut, "a visible frame shows the label cut (row {w})");
        }
        assert!(h.try_run().is_ok());
        crate::testing::capture(
            &mut h,
            "studio/every_visible_frame_of_a_reopened_right_aligned_menu_is_right",
        );
    });
}

/// The first open, and a fast close-and-reopen within two passes, are right on
/// the first visible frame too.
#[test]
fn the_first_visible_frame_of_a_menu_is_right_even_on_a_fast_reopen() {
    crate::testing::both(|| {
        let mut h = driven_menu(true, LONG_FIT, "Export");
        let frames = trace_visible(&mut h, 6);
        for (overhang, cut, _) in &frames {
            assert!(overhang.abs() < 1.0 && !cut);
        }
        assert!(h.try_run().is_ok());
        h.set_size(egui::vec2(500.0, 400.0));
        assert!(h.try_run().is_ok());
        let row = h.get_by_label("Short").rect();
        assert!(row.right() <= 500.0, "{row:?}");
        // Close and reopen at once with a short label: no frame at the old width.
        h.state_mut().open = false;
        h.step();
        h.state_mut().long = false;
        h.state_mut().open = true;
        h.step();
        if let Some(n) = h.query_by_label("Short") {
            if opacity_of(&h, "Short") > 0.0 {
                assert!(
                    n.rect().width() < MENU_W,
                    "stale width {}",
                    n.rect().width()
                );
            }
        }
        assert!(h.try_run().is_ok());
        crate::testing::capture(
            &mut h,
            "studio/the_first_visible_frame_of_a_menu_is_right_even_on_a_fast_reopen",
        );
    });
}

/// One popup id opened from two triggers in one frame, and a label that
/// changes with every pass, both come to rest.
#[test]
fn a_shared_popup_id_and_an_oscillating_label_settle() {
    crate::testing::both(|| {
        let t = crate::testing::test_tokens();
        let mut done = false;
        let mut h = crate::testing::case_builder()
            .with_size(egui::vec2(900.0, 400.0))
            .with_max_steps(30)
            .build_ui(move |ui| {
                if !themed(ui, &t, &mut done) {
                    return;
                }
                let a = ui.button("a");
                let b = ui.button("b");
                egui::Popup::open_id(ui.ctx(), egui::Id::unique("m"));
                popup_menu(&a, &t, "m", |ui| {
                    menu_row(
                        ui,
                        &t,
                        MenuRow {
                            label: LONG_FIT,
                            ..Default::default()
                        },
                    );
                });
                popup_menu(&b, &t, "m", |ui| {
                    menu_row(
                        ui,
                        &t,
                        MenuRow {
                            label: "Short",
                            ..Default::default()
                        },
                    );
                });
            });
        assert!(
            h.try_run().is_ok(),
            "one id from two triggers repaints forever"
        );

        let mut done = false;
        crate::testing::capture(
            &mut h,
            "studio/a_shared_popup_id_and_an_oscillating_label_settle-1",
        );
        let mut h = crate::testing::case_builder()
            .with_size(egui::vec2(900.0, 400.0))
            .with_max_steps(30)
            .build_ui(move |ui| {
                if !themed(ui, &t, &mut done) {
                    return;
                }
                let a = ui.button("a");
                egui::Popup::open_id(ui.ctx(), egui::Id::unique("m"));
                let odd = ui.ctx().cumulative_pass_nr() % 2 == 1;
                let label = if odd { LONG_FIT } else { "Short label" };
                popup_menu(&a, &t, "m", |ui| {
                    menu_row(
                        ui,
                        &t,
                        MenuRow {
                            label,
                            ..Default::default()
                        },
                    );
                });
            });
        assert!(
            h.try_run().is_ok(),
            "a label that changes every pass repaints forever"
        );
        crate::testing::capture(
            &mut h,
            "studio/a_shared_popup_id_and_an_oscillating_label_settle-2",
        );
    });
}

/// A menu is no wider than the window: a `select` in a 330 pt window with a
/// long option stays on screen.
#[test]
fn a_select_in_a_narrow_window_stays_on_screen() {
    crate::testing::both(|| {
        for win_w in [900.0_f32, 330.0] {
            let t = crate::testing::test_tokens();
            let mut done = false;
            let mut h = crate::testing::case_builder()
                .with_size(egui::vec2(win_w, 400.0))
                .with_max_steps(30)
                .build_ui(move |ui| {
                    if !themed(ui, &t, &mut done) {
                        return;
                    }
                    egui::Popup::open_id(ui.ctx(), egui::Id::unique("sel"));
                    crate::components::select(ui, &t, "sel", "No net", 180.0, |ui| {
                        crate::components::select_option(ui, &t, "No net", true);
                        crate::components::select_option(ui, &t, LONG_FIT, false);
                    });
                });
            assert!(h.try_run().is_ok());
            let row = h.get_by_label(LONG_FIT).rect();
            assert!(
                row.left() >= 0.0 && row.right() <= win_w,
                "win {win_w}: {row:?}"
            );
            crate::testing::capture(&mut h, &format!("studio/select-window-{win_w}"));
        }
    });
}

/// Facts are compact: 34 pt a line, no hairline between them, and the label
/// and value are both findable.
#[test]
fn settings_facts_are_compact() {
    crate::testing::both(|| {
        let t = crate::testing::test_tokens();
        let mut done = false;
        let mut h = crate::testing::case_builder()
        .with_size(egui::vec2(500.0, 500.0))
        .build_ui(move |ui| {
            if !themed(ui, &t, &mut done) {
                return;
            }
            ui.spacing_mut().item_spacing.y = 0.0;
            settings_card(ui, &t, |ui| {
                settings_facts(
                    ui,
                    &t,
                    &[
                        Fact::new("Release", "10.0.8"),
                        Fact::mono("Revision", "8975715167d1"),
                        Fact::new("Note", "A value long enough that it has to wrap onto a second line inside the card"),
                    ],
                );
            });
        });
        for _ in 0..3 {
            h.step();
        }
        let a = h.get_by_label("Release").rect();
        let b = h.get_by_label("Revision").rect();
        let c = h.get_by_label("Note").rect();
        assert!(
            (34.0 - 0.6..40.0).contains(&(b.top() - a.top())),
            "{a:?} {b:?}"
        );
        assert!(c.top() - b.top() >= 34.0 - 0.6, "{b:?} {c:?}");
        crate::testing::capture(&mut h, "studio/settings_facts_are_compact");
    });
}

/// A danger button is a button, and says its label.
#[test]
fn danger_button_clicks() {
    crate::testing::both(|| {
        struct S(bool);
        let t = crate::testing::test_tokens();
        let mut done = false;
        let mut h = crate::testing::case_builder().build_ui_state(
            move |ui: &mut Ui, s: &mut S| {
                if !themed(ui, &t, &mut done) {
                    return;
                }
                s.0 |= crate::components::text_button_sized(
                    ui,
                    &t,
                    crate::components::ButtonKind::Danger,
                    crate::components::ButtonSize::Sm,
                    "Uninstall now",
                )
                .clicked();
            },
            S(false),
        );
        for _ in 0..3 {
            h.step();
        }
        h.get_by_label("Uninstall now").click();
        h.run();
        assert!(h.state().0);
        crate::testing::capture(&mut h, "studio/danger_button_clicks");
    });
}

fn select_harness(n: usize, checked: usize) -> Harness<'static> {
    let t = crate::testing::test_tokens();
    let mut done = false;
    crate::testing::case_builder()
        .with_size(egui::vec2(500.0, 900.0))
        .build_ui(move |ui| {
            if !themed(ui, &t, &mut done) {
                return;
            }
            egui::Popup::open_id(ui.ctx(), egui::Id::unique("long"));
            crate::components::select(ui, &t, "long", "x", 200.0, |ui| {
                for i in 0..n {
                    crate::components::select_option(ui, &t, &format!("Option {i}"), i == checked);
                }
            });
        })
}

fn area_rect(h: &Harness<'_>) -> egui::Rect {
    egui::AreaState::load(&h.ctx, egui::Id::unique("long"))
        .expect("the popup is open")
        .rect()
}

/// A select with many options scrolls its popup instead of growing.
#[test]
fn a_long_select_is_capped_in_height() {
    crate::testing::both(|| {
        let mut h = select_harness(40, 0);
        for _ in 0..5 {
            h.step();
        }
        let height = area_rect(&h).height();
        assert!(
            height < crate::menu::MENU_SCROLL_H + 40.0,
            "the list is not capped: {height}"
        );
        crate::testing::capture(&mut h, "studio/a_long_select_is_capped_in_height");
    });
}

/// A short select has no scrollbar: its popup is no wider than the same
/// options would make it, and narrower than a list that scrolls.
#[test]
fn a_short_select_has_no_scrollbar_gutter() {
    crate::testing::both(|| {
        let mut short = select_harness(3, 0);
        let mut long = select_harness(40, 0);
        for _ in 0..6 {
            short.step();
            long.step();
        }
        let gap =
            |h: &Harness<'_>| area_rect(h).width() - h.get_by_label("Option 0").rect().width();
        let (s, l) = (gap(&short), gap(&long));
        assert!(
            s + 4.0 < l,
            "short gap {s} should be less than scrolling gap {l}"
        );
        assert!(s < 14.0, "short gap {s}");
        crate::testing::capture(&mut long, "studio/a_short_select_has_no_scrollbar_gutter-2");
        crate::testing::capture(
            &mut short,
            "studio/a_short_select_has_no_scrollbar_gutter-1",
        );
    });
}

/// Opening a long select shows the checked option.
#[test]
fn a_long_select_opens_on_its_checked_option() {
    crate::testing::both(|| {
        let mut h = select_harness(40, 30);
        for _ in 0..8 {
            h.step();
        }
        let area = area_rect(&h);
        let r = h.get_by_label("Option 30").rect();
        assert!(
            r.top() >= area.top() && r.bottom() <= area.bottom() + 1.0,
            "{r:?} not in {area:?}"
        );
        crate::testing::capture(&mut h, "studio/a_long_select_opens_on_its_checked_option");
    });
}

/// Arrowing down through a long list keeps the focused row in view.
#[test]
fn keyboard_focus_scrolls_into_view() {
    crate::testing::both(|| {
        let mut h = select_harness(40, 0);
        for _ in 0..4 {
            h.step();
        }
        h.get_by_label("Option 0").focus();
        for i in 1..=12 {
            h.key_press(egui::Key::ArrowDown);
            h.step();
            h.step();
            crate::testing::capture(&mut h, &format!("studio/select-arrow-down-{i}"));
        }
        for _ in 0..4 {
            h.step();
        }
        let area = area_rect(&h);
        let r = h.get_by_label("Option 12").rect();
        assert!(
            r.top() >= area.top() && r.bottom() <= area.bottom() + 1.0,
            "{r:?} not in {area:?}"
        );
        crate::testing::capture(&mut h, "studio/keyboard_focus_scrolls_into_view");
    });
}

fn facts_label_top(with_row_above: bool) -> f32 {
    let t = crate::testing::test_tokens();
    let mut done = false;
    let mut h = crate::testing::case_builder()
        .with_size(egui::vec2(500.0, 500.0))
        .build_ui(move |ui| {
            if !themed(ui, &t, &mut done) {
                return;
            }
            ui.spacing_mut().item_spacing.y = 0.0;
            settings_card(ui, &t, |ui| {
                if with_row_above {
                    settings_row(
                        ui,
                        &t,
                        SettingsRow {
                            label: "Above",
                            ..Default::default()
                        },
                        |_| {},
                    );
                }
                settings_facts(ui, &t, &[Fact::new("Release", "10.0.8")]);
                settings_row(
                    ui,
                    &t,
                    SettingsRow {
                        label: "Below",
                        ..Default::default()
                    },
                    |_| {},
                );
            });
        });
    for _ in 0..4 {
        h.step();
    }
    h.get_by_label("Release").rect().top()
}

/// A hairline separates facts from a row above them (1 pt), and a row after
/// facts counts the block as a row.
#[test]
fn a_row_above_facts_adds_a_row_and_a_one_point_hairline() {
    crate::testing::both(|| {
        let without = facts_label_top(false);
        let with = facts_label_top(true);
        assert!(
            (with - without - 57.0).abs() < 0.6,
            "row 56 + hairline 1, got {}",
            with - without
        );
        crate::testing::picture(
            "studio/a_row_above_facts_adds_a_row_and_a_one_point_hairline",
            [360.0, 100.0],
            |ui, t| {
                settings_card(ui, t, |ui| {
                    settings_facts(ui, t, &[Fact::new("Release", "10.0.8")]);
                });
            },
        );
    });
}

/// A mono fact value is selectable text; a plain one is named for the tree.
#[test]
fn fact_values_can_be_found_and_mono_ones_selected() {
    crate::testing::both(|| {
        let t = crate::testing::test_tokens();
        let mut done = false;
        let mut h = crate::testing::case_builder().build_ui(move |ui| {
            if !themed(ui, &t, &mut done) {
                return;
            }
            settings_card(ui, &t, |ui| {
                settings_facts(
                    ui,
                    &t,
                    &[Fact::new("Plain", "value-a"), Fact::mono("Id", "0c1f-8c3a")],
                );
            });
        });
        for _ in 0..4 {
            h.step();
        }
        h.get_by_label("value-a");
        assert!(
            h.query_all_by_value("0c1f-8c3a").next().is_some()
                || h.query_all_by_label("0c1f-8c3a").next().is_some()
        );
        crate::testing::capture(
            &mut h,
            "studio/fact_values_can_be_found_and_mono_ones_selected",
        );
    });
}

/// A row's description is in the accessibility tree.
#[test]
fn a_rows_description_is_named() {
    crate::testing::both(|| {
        let t = crate::testing::test_tokens();
        let mut done = false;
        let mut h = crate::testing::case_builder().build_ui(move |ui| {
            if !themed(ui, &t, &mut done) {
                return;
            }
            settings_card(ui, &t, |ui| {
                settings_row(
                    ui,
                    &t,
                    SettingsRow {
                        label: "Label",
                        description: Some("A long description"),
                        ..Default::default()
                    },
                    |_| {},
                );
            });
        });
        for _ in 0..4 {
            h.step();
        }
        h.get_by_label("A long description");
        crate::testing::capture(&mut h, "studio/a_rows_description_is_named");
    });
}

fn two_selects(second: bool) -> Harness<'static> {
    let t = crate::testing::test_tokens();
    let mut done = false;
    crate::testing::case_builder()
        .with_size(egui::vec2(500.0, 900.0))
        .build_ui(move |ui| {
            if !themed(ui, &t, &mut done) {
                return;
            }
            egui::Popup::open_id(ui.ctx(), egui::Id::unique("long"));
            crate::components::select(ui, &t, "long", "x", 200.0, |ui| {
                for i in 0..40 {
                    crate::components::select_option(ui, &t, &format!("Option {i}"), i == 30);
                }
            });
            if second {
                crate::components::select(ui, &t, "other", "y", 200.0, |ui| {
                    crate::components::select_option(ui, &t, "Z", true);
                });
            }
        })
}

/// With another select closed on the page, an open long select settles and
/// still scrolls with the wheel (the checked-option scroll runs once).
#[test]
fn an_open_select_settles_and_scrolls_beside_another_select() {
    crate::testing::both(|| {
        let mut h = two_selects(true);
        for _ in 0..6 {
            h.step();
        }
        h.try_run()
            .expect("a second select keeps the page repainting");
        let before = h.get_by_label("Option 30").rect().top();
        let area = egui::AreaState::load(&h.ctx, egui::Id::unique("long"))
            .unwrap()
            .rect();
        h.event(egui::Event::PointerMoved(area.center()));
        for _ in 0..3 {
            h.event(egui::Event::MouseWheel {
                source: egui::MouseWheelSource::Wheel,
                unit: egui::MouseWheelUnit::Point,
                delta: egui::vec2(0.0, -200.0),
                modifiers: Default::default(),
                phase: egui::TouchPhase::Move,
            });
            h.step();
        }
        for _ in 0..30 {
            h.step();
        }
        let after = h.get_by_label("Option 30").rect().top();
        assert!((after - before).abs() > 20.0, "{before} -> {after}");
        crate::testing::capture(
            &mut h,
            "studio/an_open_select_settles_and_scrolls_beside_another_select",
        );
    });
}

/// A mono fact value is selectable text (a label that cannot select would
/// not copy).
#[test]
fn a_mono_fact_value_is_selectable() {
    crate::testing::both(|| {
        let t = crate::testing::test_tokens();
        let mut done = false;
        let mut h = crate::testing::case_builder().build_ui(move |ui| {
            if !themed(ui, &t, &mut done) {
                return;
            }
            settings_card(ui, &t, |ui| {
                settings_facts(ui, &t, &[Fact::mono("Id", "0c1f-8c3a")]);
            });
        });
        for _ in 0..4 {
            h.step();
        }
        // A selectable label is focusable text: egui exposes it as a text run
        // with a value; a non-selectable one is named by its label only.
        let node = h
            .query_all_by_value("0c1f-8c3a")
            .next()
            .expect("a selectable text run");
        let r = node.rect();
        let drag = |h: &mut Harness<'_>, pressed: bool, at: egui::Pos2| {
            h.event(egui::Event::PointerMoved(at));
            h.event(egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Default::default(),
            });
            h.step();
        };
        drag(&mut h, true, r.left_center() + egui::vec2(2.0, 0.0));
        h.event(egui::Event::PointerMoved(
            r.right_center() - egui::vec2(2.0, 0.0),
        ));
        h.step();
        drag(&mut h, false, r.right_center() - egui::vec2(2.0, 0.0));
        for _ in 0..3 {
            h.step();
        }
        assert!(
            h.ctx
                .plugin::<egui::text_selection::LabelSelectionState>()
                .lock()
                .has_selection(),
            "dragging across the value selects text"
        );
        crate::testing::capture(&mut h, "studio/a_mono_fact_value_is_selectable");
    });
}

/// A short mono value ends where a plain one does.
#[test]
fn a_short_mono_value_is_flush_with_a_plain_one() {
    crate::testing::both(|| {
        let t = crate::testing::test_tokens();
        let mut done = false;
        let mut h = crate::testing::case_builder().build_ui(move |ui| {
            if !themed(ui, &t, &mut done) {
                return;
            }
            settings_card(ui, &t, |ui| {
                settings_facts(
                    ui,
                    &t,
                    &[
                        Fact::new("Plain", "plain-value"),
                        Fact::mono("Id", "8975715167d1"),
                    ],
                );
            });
        });
        for _ in 0..4 {
            h.step();
        }
        let plain = h.get_by_label("plain-value").rect();
        let mono = h
            .query_all_by_value("8975715167d1")
            .next()
            .expect("the mono value")
            .rect();
        assert!(
            (plain.right() - mono.right()).abs() < 0.6,
            "{plain:?} {mono:?}"
        );
        crate::testing::capture(
            &mut h,
            "studio/a_short_mono_value_is_flush_with_a_plain_one",
        );
    });
}

/// In a narrow card the value goes under its label and does not overlap it.
#[test]
fn facts_stack_in_a_narrow_card() {
    crate::testing::both(|| {
        let t = crate::testing::test_tokens();
        let mut done = false;
        let mut h = crate::testing::case_builder()
            .with_size(egui::vec2(200.0, 300.0))
            .build_ui(move |ui| {
                if !themed(ui, &t, &mut done) {
                    return;
                }
                ui.set_max_width(180.0);
                ui.spacing_mut().item_spacing.y = 0.0;
                settings_card(ui, &t, |ui| {
                    settings_facts(
                        ui,
                        &t,
                        &[Fact::new("Upstream revision", "a-longish-plain-value")],
                    );
                });
            });
        for _ in 0..4 {
            h.step();
        }
        let row = h.get_by_label("Upstream revision").rect();
        let value = h.get_by_label("a-longish-plain-value").rect();
        assert!(value.left() >= row.left() + 15.0, "{row:?} {value:?}");
        assert!(
            value.top() >= row.top() + 7.0 + 15.0,
            "value under the label: {row:?} {value:?}"
        );
        assert!(value.bottom() <= row.bottom(), "{row:?} {value:?}");
        crate::testing::capture(&mut h, "studio/facts_stack_in_a_narrow_card");
    });
}

fn many_notices(n: usize) -> &'static [crate::studio::notices::Notice<'static>] {
    let text: &'static str = Box::leak("licence text line\n".repeat(40).into_boxed_str());
    Box::leak(
        (0..n)
            .map(|i| crate::studio::notices::Notice {
                name: Box::leak(format!("crate {i}").into_boxed_str()),
                summary: Box::leak(
                    format!("MIT · Copyright (c) 2020 Holder {i}\nUsed by:\ncrate{i} 1.0 https://example.com/{i}")
                        .into_boxed_str(),
                ),
                text,
            })
            .collect::<Vec<_>>()
            .into_boxed_slice(),
    )
}

/// A scroll area at `offset` over `notices`, 700 x 400.
fn notices_harness(
    notices: &'static [crate::studio::notices::Notice<'static>],
    offset: f32,
) -> Harness<'static> {
    let t = crate::testing::test_tokens();
    let mut done = false;
    let mut h = crate::testing::case_builder()
        .with_size(egui::vec2(700.0, 400.0))
        .build_ui(move |ui| {
            if !themed(ui, &t, &mut done) {
                return;
            }
            // an offset of 0 leaves the scroll area free, so a scroll the view
            // asks for (a row gaining focus) is not undone
            let mut area = egui::ScrollArea::vertical();
            if offset > 0.0 {
                area = area.vertical_scroll_offset(offset);
            }
            area.show(ui, |ui| {
                crate::studio::settings::notices_view(ui, &t, notices)
            });
        });
    for _ in 0..4 {
        h.step();
    }
    h
}

/// A page of hundreds of notices must lay out only the rows near the viewport:
/// at the top, and scrolled deep into the list, a frame lays out a handful.
#[test]
fn the_notices_view_lays_out_only_what_is_near_the_viewport() {
    crate::testing::both(|| {
        let notices = many_notices(300);
        for offset in [0.0, 6_000.0] {
            let mut h = notices_harness(notices, offset);
            let before = crate::studio::settings::notices_laid_out(&h.ctx);
            h.step();
            h.step();
            let per_frame = (crate::studio::settings::notices_laid_out(&h.ctx) - before) / 2;
            assert!(
                per_frame > 0 && per_frame <= 20,
                "offset {offset}: {per_frame} rows laid out per frame"
            );
            crate::testing::capture(&mut h, &format!("studio/notices-offset-{offset}"));
        }
    });
}

/// A row opens on click and shows its text, and closing hides it again.
#[test]
fn a_notice_row_expands_to_its_text() {
    crate::testing::both(|| {
        let notices = many_notices(30);
        let mut h = notices_harness(notices, 0.0);
        let shows_text = |h: &Harness<'_>| {
            painted_text(h)
                .iter()
                .any(|(t, _, _)| t.contains("licence text line"))
        };
        assert!(!shows_text(&h), "collapsed rows show no licence text");
        h.get_by_label("crate 2").click();
        h.step();
        h.step();
        assert!(shows_text(&h), "the expanded row shows its text");
        assert!(painted_text(&h)
            .iter()
            .any(|(t, _, _)| t.contains("https://example.com/2")));
        h.get_by_label("crate 2").click();
        h.step();
        h.step();
        assert!(!shows_text(&h));
        crate::testing::capture(&mut h, "studio/a_notice_row_expands_to_its_text");
    });
}

/// The filter keeps the rows whose name or summary contains it, any case.
#[test]
fn the_notices_filter_matches_names_and_summaries() {
    crate::testing::both(|| {
        use crate::studio::settings::matching_notices;
        let notices = many_notices(300);
        let refs: Vec<&crate::studio::notices::Notice<'_>> = notices.iter().collect();
        assert_eq!(matching_notices(&refs, "").len(), 300);
        assert_eq!(
            matching_notices(&refs, "CRATE 17"),
            [vec![17], (170..180).collect()].concat()
        );
        assert_eq!(matching_notices(&refs, "holder 29").len(), 11);
        assert_eq!(matching_notices(&refs, "example.com/299"), vec![299]);
        assert!(matching_notices(&refs, "nonexistent").is_empty());
        crate::testing::picture(
            "studio/the_notices_filter_matches_names_and_summaries",
            [600.0, 360.0],
            |ui, t| {
                crate::studio::notices_view(ui, t, crate::studio::THIRD_PARTY_NOTICES);
            },
        );
    });
}

/// Typing in the filter field narrows the rows on screen.
#[test]
fn typing_in_the_notices_filter_narrows_the_list() {
    crate::testing::both(|| {
        let notices = many_notices(300);
        let mut h = notices_harness(notices, 0.0);
        assert!(h.query_by_label("crate 0").is_some());
        let field = h.get_by_role(egui::accesskit::Role::SearchInput);
        field.click();
        field.type_text("crate 17");
        h.step();
        h.step();
        assert!(h.query_by_label("crate 17").is_some());
        assert!(h.query_by_label("crate 0").is_none());
        assert!(painted_text(&h)
            .iter()
            .any(|(t, _, _)| t.contains("1 of 300")));
        crate::testing::capture(
            &mut h,
            "studio/typing_in_the_notices_filter_narrows_the_list",
        );
    });
}

/// A scroll area over `notices` whose offset the test can change.
fn scrollable_notices(
    notices: &'static [crate::studio::notices::Notice<'static>],
    offset: std::rc::Rc<std::cell::Cell<f32>>,
) -> Harness<'static> {
    let t = crate::testing::test_tokens();
    let mut done = false;
    let mut h = crate::testing::case_builder()
        .with_size(egui::vec2(700.0, 400.0))
        .build_ui(move |ui| {
            if !themed(ui, &t, &mut done) {
                return;
            }
            egui::ScrollArea::vertical()
                .vertical_scroll_offset(offset.get())
                .show(ui, |ui| {
                    crate::studio::settings::notices_view(ui, &t, notices)
                });
        });
    for _ in 0..4 {
        h.step();
    }
    h
}

/// A row's accessibility id is its own: it does not change when an expanded
/// row above it is painted, scrolls out of view and becomes a gap.
#[test]
fn a_notice_rows_ids_survive_scrolling_an_expanded_row_away() {
    crate::testing::both(|| {
        use egui_kittest::kittest::NodeT;
        let notices = many_notices(60);
        let offset = std::rc::Rc::new(std::cell::Cell::new(0.0));
        let mut h = scrollable_notices(notices, offset.clone());
        h.get_by_label("crate 2").click();
        for _ in 0..3 {
            h.step();
        }
        let ids = |h: &Harness<'_>| {
            ["crate 5", "crate 30"].map(|l| h.get_by_label(l).accesskit_node().id())
        };
        let near = ids(&h);
        offset.set(9_000.0);
        for _ in 0..3 {
            h.step();
        }
        assert_eq!(
            near,
            ids(&h),
            "ids moved when the expanded row left the viewport"
        );
        crate::testing::capture(
            &mut h,
            "studio/a_notice_rows_ids_survive_scrolling_an_expanded_row_away",
        );
    });
}

/// A row that gains focus is scrolled into view, even from far away.
#[test]
fn focusing_a_notice_row_scrolls_it_into_view() {
    crate::testing::both(|| {
        let notices = many_notices(300);
        let mut h = notices_harness(notices, 0.0);
        assert!(!painted_text(&h).iter().any(|(t, _, _)| t == "crate 120"));
        h.get_by_label("crate 120").focus();
        for _ in 0..4 {
            h.step();
        }
        let texts = painted_text(&h);
        let at = texts
            .iter()
            .find(|(t, _, _)| t == "crate 120")
            .unwrap_or_else(|| {
                panic!(
                    "not scrolled into view: {:?}",
                    texts.iter().take(6).collect::<Vec<_>>()
                )
            });
        assert!(at.1.y >= 0.0 && at.1.y < 400.0, "painted at {:?}", at.1);
        crate::testing::capture(&mut h, "studio/focusing_a_notice_row_scrolls_it_into_view");
    });
}

/// The focused row paints a focus state: an accent outline, and only on it.
#[test]
fn the_focused_notice_row_paints_a_focus_ring() {
    crate::testing::both(|| {
        fn accent_rects<S>(h: &Harness<'_, S>, accent: Color32) -> usize {
            fn walk(s: &egui::epaint::Shape, accent: Color32, n: &mut usize) {
                match s {
                    egui::epaint::Shape::Vec(v) => v.iter().for_each(|s| walk(s, accent, n)),
                    egui::epaint::Shape::Rect(r)
                        if r.stroke.color == accent && r.stroke.width > 1.0 =>
                    {
                        *n += 1
                    }
                    _ => {}
                }
            }
            let mut n = 0;
            for c in &h.output().shapes {
                walk(&c.shape, accent, &mut n);
            }
            n
        }
        let accent = crate::testing::test_tokens().ring;
        let notices = many_notices(30);
        let mut h = notices_harness(notices, 0.0);
        assert_eq!(accent_rects(&h, accent), 0);
        h.get_by_label("crate 3").focus();
        for _ in 0..3 {
            h.step();
        }
        assert_eq!(accent_rects(&h, accent), 1);
        crate::testing::capture(&mut h, "studio/the_focused_notice_row_paints_a_focus_ring");
    });
}

/// A collapsed row is 52 pt tall, and an expanded row that has not been laid
/// out yet is assumed to be 240 pt, or its last height scaled by the width.
#[test]
fn notice_row_and_body_heights_are_pinned() {
    crate::testing::both(|| {
        use crate::studio::settings::{expanded_body_estimate, NOTICE_BODY_GUESS, NOTICE_ROW_H};
        use egui_kittest::kittest::NodeT;
        assert_eq!(NOTICE_ROW_H, 52.0);
        assert_eq!(NOTICE_BODY_GUESS, 240.0);
        assert_eq!(expanded_body_estimate(None, 600.0), 240.0);
        assert_eq!(expanded_body_estimate(Some((300.0, 600.0)), 600.0), 300.0);
        assert_eq!(expanded_body_estimate(Some((300.0, 600.0)), 300.0), 600.0);
        assert_eq!(expanded_body_estimate(Some((300.0, 600.0)), 1200.0), 150.0);
        assert_eq!(expanded_body_estimate(Some((300.0, 600.0)), 100.0), 600.0);
        let notices = many_notices(10);
        let mut h = notices_harness(notices, 0.0);
        let a = h
            .get_by_label("crate 1")
            .accesskit_node()
            .raw_bounds()
            .unwrap();
        let b = h
            .get_by_label("crate 2")
            .accesskit_node()
            .raw_bounds()
            .unwrap();
        assert!(
            (b.y0 - a.y0 - 52.0).abs() < 0.5,
            "row pitch {}",
            b.y0 - a.y0
        );
        crate::testing::capture(&mut h, "studio/notice_row_and_body_heights_are_pinned");
    });
}

/// An expanded row's accessibility node carries the licence text and the
/// sources.
#[test]
fn an_expanded_notice_exposes_its_text_and_sources() {
    crate::testing::both(|| {
        use egui_kittest::kittest::NodeT;
        let notices = many_notices(10);
        let mut h = notices_harness(notices, 0.0);
        h.get_by_label("crate 2").click();
        for _ in 0..3 {
            h.step();
        }
        let body = h.get_by_label_contains("crate 2, licence text");
        let node = body.accesskit_node();
        let label = node.label().or_else(|| node.value()).unwrap();
        assert!(label.contains("licence text line"));
        assert!(label.contains("https://example.com/2"));
        crate::testing::capture(
            &mut h,
            "studio/an_expanded_notice_exposes_its_text_and_sources",
        );
    });
}

/// The node of the row labelled `label`: its top in content coordinates (the
/// scroll offset added back) and its id.
fn row_top_and_id(h: &Harness<'_>, label: &str, offset: f32) -> (f32, String) {
    use egui_kittest::kittest::NodeT;
    let n = h.get_by_label(label).accesskit_node();
    (
        n.raw_bounds().unwrap().y0 as f32 + offset,
        format!("{:?}", n.id()),
    )
}

/// A row sits where it sits whether the rows above it are painted or drawn as
/// gaps, including an expanded row above it, and an expanded row that is
/// off-screen keeps its accessibility node.
#[test]
fn gap_rows_take_the_space_and_nodes_of_painted_rows() {
    crate::testing::both(|| {
        use egui_kittest::kittest::NodeT;
        let notices = many_notices(60);
        let offset = std::rc::Rc::new(std::cell::Cell::new(0.0));
        let mut h = scrollable_notices(notices, offset.clone());
        h.get_by_label("crate 2").click();
        for _ in 0..4 {
            h.step();
        }
        // row 2 is painted (and expanded), rows 12 and 14 are gaps
        let painted = ["crate 12", "crate 14"].map(|l| row_top_and_id(&h, l, 0.0).0);
        offset.set(1_400.0);
        for _ in 0..4 {
            h.step();
        }
        // now row 2 and its body are gaps (far above the viewport) and 12 and 14 are painted
        let gaps = ["crate 12", "crate 14"].map(|l| row_top_and_id(&h, l, 1_400.0).0);
        for (a, b) in painted.iter().zip(gaps.iter()) {
            assert!((a - b).abs() < 0.5, "row moved: {painted:?} vs {gaps:?}");
        }
        let body = h.get_by_label_contains("crate 2, licence text");
        assert!(body
            .accesskit_node()
            .label()
            .or_else(|| body.accesskit_node().value())
            .is_some());
        crate::testing::capture(
            &mut h,
            "studio/gap_rows_take_the_space_and_nodes_of_painted_rows",
        );
    });
}

/// Filtering does not change a row's id: it comes from the row, not from its
/// place in the list.
#[test]
fn a_notice_rows_id_is_the_same_after_filtering() {
    crate::testing::both(|| {
        let notices = many_notices(300);
        let mut h = notices_harness(notices, 0.0);
        let before = row_top_and_id(&h, "crate 3", 0.0).1;
        let field = h.get_by_role(egui::accesskit::Role::SearchInput);
        field.click();
        field.type_text("crate 3");
        for _ in 0..3 {
            h.step();
        }
        // "crate 3" matches 3, 30..39 and 300+: the row moved up the list, not its id
        let after = row_top_and_id(&h, "crate 30", 0.0).1;
        assert_ne!(before, after);
        let again = row_top_and_id(&h, "crate 3", 0.0).1;
        assert_eq!(before, again, "the id changed with the filter");
        crate::testing::capture(
            &mut h,
            "studio/a_notice_rows_id_is_the_same_after_filtering",
        );
    });
}
