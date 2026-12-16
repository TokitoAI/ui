use egui::Color32;
use tokito_ui::studio::*;
use tokito_ui::testing::inspect::*;
use tokito_ui::testing::painted_text;
use tokito_ui::{components::*, testing};
/// The account info used by the chip and sidebar row names the person.
#[test]
fn account_info_without_a_name_falls_back_to_the_email_local_part() {
    testing::steps(|case| {
        let orgs = [AccountOrg {
            id: "o",
            name: "Personal",
            active: true,
        }];
        let info = AccountInfo::new("", "ada@x.dev", &orgs);
        assert_eq!(info.label(), "ada");
        case.render(
            "studio/account_info_without_a_name_falls_back_to_the_email_local_part",
            [360.0, 100.0],
            |ui, t| {
                tokito_ui::studio::account_chip(ui, t, &info);
            },
        );
    });
}

/// The avatar's colour is seeded from the email, so editing the display name
/// does not change it (the initials come from the name, see
/// `AccountInfo::initials_source`).
#[test]
fn the_avatar_seed_is_the_email_not_the_name() {
    testing::steps(|case| {
        let orgs: [AccountOrg<'_>; 0] = [];
        let named = AccountInfo::new("Ada Lovelace", "ada@x.dev", &orgs);
        let unnamed = AccountInfo::new("", "ada@x.dev", &orgs);
        assert_eq!(avatar_seed(&named), avatar_seed(&unnamed));
        assert_eq!(avatar_seed(&named), "ada@x.dev");
        let no_email = AccountInfo::new("Ada", "", &orgs);
        assert_eq!(avatar_seed(&no_email), "Ada");
        case.render(
            "studio/the_avatar_seed_is_the_email_not_the_name",
            [360.0, 100.0],
            |ui, t| {
                ui.horizontal(|ui| {
                    for seed in ["Ada Lovelace", "Joel Libni", "joel@x.dev", "AL", "Tokito"] {
                        tokito_ui::components::actions::avatar::avatar(ui, t, seed, 40.0);
                    }
                });
            },
        );
    });
}

/// A named account paints its initials ("JL"), in the colour of its email.
#[test]
fn a_named_account_paints_its_initials_in_the_emails_colour() {
    testing::steps(|case| {
        let palette = case.tokens;
        let t = palette;

        let orgs = [AccountOrg {
            id: "o",
            name: "Personal",
            active: true,
        }];
        let mut h = testing::builder(palette)
            .with_size(egui::vec2(400.0, 60.0))
            .build_ui(move |ui| {
                let info = AccountInfo::new("Joel Libni", "joel@x.dev", &orgs);
                tokito_ui::studio::account::account_chip(ui, &t, &info);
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
        assert!(fills.contains(&avatar_color(&palette, "joel@x.dev")));
        case.snapshot(
            &mut h,
            "studio/a_named_account_paints_its_initials_in_the_emails_colour",
        );
    });
}

/// "Personal" lines up with the action rows: the org mark takes an icon's slot.
#[test]
fn the_org_row_label_lines_up_with_the_action_rows() {
    testing::steps(|case| {
        let palette = case.tokens;
        let t = palette;

        let orgs = [AccountOrg {
            id: "o",
            name: "Personal",
            active: true,
        }];
        let mut h = testing::builder(palette)
            .with_size(egui::vec2(500.0, 400.0))
            .build_ui(move |ui| {
                let info = AccountInfo::new("Joel", "joel@x.dev", &orgs);
                egui::Popup::open_id(ui.ctx(), egui::Id::unique("acct"));
                tokito_ui::studio::account::account_slot(
                    ui,
                    &t,
                    "acct",
                    &tokito_ui::studio::account::AccountSlot::SignedIn(info),
                );
            });
        for _ in 0..6 {
            h.step();
        }
        let text = painted_text(&h);
        let x = |s: &str| text.iter().find(|(t, ..)| t == s).unwrap().1.x;
        assert!((x("Personal") - x("Account")).abs() < 0.5);
        case.snapshot(
            &mut h,
            "studio/the_org_row_label_lines_up_with_the_action_rows",
        );
    });
}
