//! The account menu's org switcher: captions, shortcut hints, the switching
//! row, ⌃1–9 and the menu opened from code.
use egui::accesskit::Toggled;
use egui::{Key, Modifiers, Ui};
use egui_kittest::{
    kittest::{NodeT, Queryable},
    Harness,
};
use tokito_ui::components::AvatarPicture;
use tokito_ui::studio::*;
use tokito_ui::{testing, theme, Tokens};

struct OrgApp {
    orgs: usize,
    read_only: bool,
    switching: Option<&'static str>,
    last: Option<AccountAction>,
    can_create: bool,
    logo: Option<egui::TextureHandle>,
}

impl eframe::App for OrgApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let t = theme::tokens(ui.ctx());
        let mut orgs = vec![AccountOrg::new("o1", "Personal", true)];
        if self.orgs > 1 {
            orgs[0] = orgs[0].clone().caption("Owner · Free");
            orgs.push(
                AccountOrg::new("o2", "Acme Robotics", false)
                    .caption("Admin · Pro")
                    .switching(self.switching == Some("o2")),
            );
            orgs.push(
                AccountOrg::new("o3", "Lab bench", false)
                    .caption("Member · Team")
                    .switching(self.switching == Some("o3")),
            );
        }
        if let (Some(tex), true) = (self.logo.as_ref(), orgs.len() > 1) {
            orgs[1] = orgs[1].clone().logo(Some(AvatarPicture::of(tex)));
        }
        let slot = AccountSlot::SignedIn(
            AccountInfo::new("Joel Libni", "joel@x.dev", &orgs)
                .allow_org_switching(!self.read_only)
                .can_create_org(self.can_create),
        );
        if let Some(a) = account_slot(ui, &t, "acct", &slot) {
            self.last = Some(a);
        }
    }
}

fn org_harness(
    palette: Tokens,
    orgs: usize,
    switching: Option<&'static str>,
    rtl: bool,
) -> Harness<'static, OrgApp> {
    testing::builder(palette).build_eframe(move |cc| {
        if rtl {
            theme::set_direction(&cc.egui_ctx, theme::Direction::Rtl);
        }
        OrgApp {
            orgs,
            switching,
            last: None,
            read_only: false,
            can_create: false,
            logo: None,
        }
    })
}

fn open_menu(h: &mut Harness<'_, OrgApp>) {
    h.run();
    h.get_by_label("Joel Libni").click();
    h.run();
}

fn press_ctrl(h: &mut Harness<'_, OrgApp>, key: Key) {
    h.key_press_modifiers(Modifiers::CTRL, key);
    h.run();
}

fn painted(h: &Harness<'_, OrgApp>) -> Vec<String> {
    testing::painted_text(h)
        .into_iter()
        .map(|(text, ..)| text)
        .collect()
}

fn has(h: &Harness<'_, OrgApp>, text: &str) -> bool {
    painted(h).iter().any(|t| t == text)
}

fn menu_is_open(h: &Harness<'_, OrgApp>) -> bool {
    h.query_by_label_contains("joel@x.dev").is_some()
}

#[test]
fn a_single_org_shows_no_hints_and_cannot_be_picked() {
    testing::steps(|case| {
        for (rtl, name) in [
            (false, "studio/org_switcher-single"),
            (true, "studio/org_switcher-single-rtl"),
        ] {
            let mut h = org_harness(case.tokens, 1, None, rtl);
            open_menu(&mut h);
            assert!(has(&h, "Organization"));
            assert!(!has(&h, org_menu_shortcut_hint()), "no header hint");
            for n in 1..=3 {
                assert!(!has(&h, &org_row_shortcut_hint(n)), "no hint on row {n}");
            }
            h.get_by_label("Personal").click();
            h.run();
            assert_eq!(h.state().last, None);
            press_ctrl(&mut h, Key::Num1);
            press_ctrl(&mut h, Key::Num2);
            assert_eq!(h.state().last, None);
            case.snapshot(&mut h, name);
        }
    });
}

#[test]
fn three_orgs_show_the_header_hint_row_hints_and_captions() {
    testing::steps(|case| {
        for (rtl, name) in [
            (false, "studio/org_switcher-three"),
            (true, "studio/org_switcher-three-rtl"),
        ] {
            let mut h = org_harness(case.tokens, 3, None, rtl);
            open_menu(&mut h);
            assert!(has(&h, "Organizations"));
            assert!(has(&h, org_menu_shortcut_hint()));
            assert!(has(&h, &org_row_shortcut_hint(2)));
            assert!(has(&h, &org_row_shortcut_hint(3)));
            assert!(
                !has(&h, &org_row_shortcut_hint(1)),
                "none on the active row"
            );
            for caption in ["Owner · Free", "Admin · Pro", "Member · Team"] {
                assert!(has(&h, caption), "{caption} is painted");
            }
            // The header hint is at the end edge: right of the label in LTR,
            // left of it in RTL.
            let x = |text: &str| {
                testing::painted_text(&h)
                    .into_iter()
                    .find(|(t, ..)| t == text)
                    .map(|(_, pos, _)| pos.x)
                    .expect("painted")
            };
            let (label, hint) = (x("Organizations"), x(org_menu_shortcut_hint()));
            assert_eq!(hint > label, !rtl, "hint at the end edge (rtl: {rtl})");
            case.snapshot(&mut h, name);
        }
    });
}

#[test]
fn the_active_org_row_is_checked_in_accesskit() {
    testing::steps(|case| {
        for (rtl, name) in [
            (false, "studio/org_switcher-active-checked"),
            (true, "studio/org_switcher-active-checked-rtl"),
        ] {
            let mut h = org_harness(case.tokens, 3, None, rtl);
            open_menu(&mut h);
            let active = h.get_by_label_contains("Personal");
            assert_eq!(active.accesskit_node().toggled(), Some(Toggled::True));
            let other = h.get_by_label_contains("Acme Robotics");
            assert_ne!(other.accesskit_node().toggled(), Some(Toggled::True));
            case.snapshot(&mut h, name);
        }
    });
}

#[test]
fn a_switching_row_says_so_is_disabled_and_ignores_clicks_and_ctrl_digits() {
    testing::steps(|case| {
        for (rtl, name) in [
            (false, "studio/org_switcher-switching"),
            (true, "studio/org_switcher-switching-rtl"),
        ] {
            let mut h = org_harness(case.tokens, 3, Some("o2"), rtl);
            open_menu(&mut h);
            assert!(has(&h, "Switching…"));
            assert!(
                !has(&h, &org_row_shortcut_hint(2)),
                "no hint on a switching row"
            );
            assert!(h
                .get_by_label_contains("Acme Robotics")
                .accesskit_node()
                .is_disabled());
            assert!(!h
                .get_by_label_contains("Lab bench")
                .accesskit_node()
                .is_disabled());
            case.snapshot(&mut h, name);
            h.get_by_label_contains("Acme Robotics").click();
            h.run();
            assert_eq!(h.state().last, None, "a click does nothing");
            assert!(menu_is_open(&h), "and the menu stays open");
            press_ctrl(&mut h, Key::Num2);
            assert_eq!(h.state().last, None, "Ctrl+2 does nothing");
            press_ctrl(&mut h, Key::Num3);
            assert_eq!(
                h.state().last,
                Some(AccountAction::SelectOrg("o3".into())),
                "the other row still answers its digit"
            );
        }
    });
}

#[test]
fn ctrl_digit_picks_that_org_and_closes_the_menu() {
    testing::steps(|case| {
        for (rtl, name) in [
            (false, "studio/org_switcher-picked"),
            (true, "studio/org_switcher-picked-rtl"),
        ] {
            let mut h = org_harness(case.tokens, 3, None, rtl);
            open_menu(&mut h);
            press_ctrl(&mut h, Key::Num2);
            assert_eq!(h.state().last, Some(AccountAction::SelectOrg("o2".into())));
            assert!(!menu_is_open(&h), "the menu closes");
            case.snapshot(&mut h, name);
        }
    });
}

#[test]
fn ctrl_digit_does_nothing_when_closed_active_or_past_the_end() {
    testing::steps(|case| {
        let mut h = org_harness(case.tokens, 3, None, false);
        h.run();
        press_ctrl(&mut h, Key::Num2);
        assert_eq!(h.state().last, None, "menu closed");
        open_menu(&mut h);
        press_ctrl(&mut h, Key::Num1);
        assert_eq!(h.state().last, None, "the active org");
        press_ctrl(&mut h, Key::Num9);
        assert_eq!(h.state().last, None, "past the end");
        assert!(menu_is_open(&h), "the menu stays open");
        case.snapshot(&mut h, "studio/org_switcher-ctrl-ignored");
    });
}

#[test]
fn clicking_another_org_selects_it() {
    testing::steps(|case| {
        let mut h = org_harness(case.tokens, 3, None, false);
        open_menu(&mut h);
        h.get_by_label_contains("Personal").click();
        h.run();
        assert_eq!(h.state().last, None, "the active row does nothing");
        h.get_by_label_contains("Acme Robotics").click();
        h.run();
        assert_eq!(h.state().last, Some(AccountAction::SelectOrg("o2".into())));
        assert!(!menu_is_open(&h));
        case.snapshot(&mut h, "studio/org_switcher-clicked");
    });
}

#[test]
fn the_menu_opens_from_code() {
    testing::steps(|case| {
        for (rtl, name) in [
            (false, "studio/org_switcher-opened-from-code"),
            (true, "studio/org_switcher-opened-from-code-rtl"),
        ] {
            let mut h = org_harness(case.tokens, 3, None, rtl);
            h.run();
            assert!(h.query_by_label_contains("Acme Robotics").is_none());
            open_account_menu(&h.ctx, "acct");
            h.run();
            assert!(h.query_by_label_contains("Acme Robotics").is_some());
            case.snapshot(&mut h, name);
        }
    });
}

#[test]
fn the_switching_label_can_be_translated() {
    testing::steps(|case| {
        let mut h = org_harness(case.tokens, 3, Some("o2"), false);
        let mut labels = StudioLabels::default();
        labels.switching = "Changement…".to_owned();
        StudioLabels::set(&h.ctx, labels);
        open_menu(&mut h);
        assert!(has(&h, "Changement…"));
        assert!(!has(&h, "Switching…"));
        let mut spinner_left = None;
        testing::visit_shapes(h.output(), |shape| {
            if let egui::Shape::Circle(circle) = shape {
                if circle.stroke.color
                    == case
                        .tokens
                        .colors
                        .primary
                        .gamma_multiply(case.tokens.opacity.spinner_track)
                {
                    spinner_left =
                        Some(circle.center.x - circle.radius - circle.stroke.width * 0.5);
                }
            }
        });
        let gap =
            spinner_left.expect("switching spinner") - testing::text_span(&h, "Acme Robotics").1;
        assert!(gap >= case.tokens.spacing.s3 - 0.5, "org gap {gap}");
        case.snapshot(&mut h, "studio/org_switcher-switching-translated");
    });
}

#[test]
fn a_quiet_line_wraps_and_is_a_label() {
    testing::steps(|case| {
        const TEXT: &str = "Projects are in your personal organization for now.";
        let mut one_line = 0.0;
        let mut h = testing::builder(case.tokens)
            .with_size(egui::vec2(400.0, 80.0))
            .build_ui(|ui| {
                one_line = quiet_line(ui, &theme::tokens(ui.ctx()), TEXT).rect.height();
            });
        h.run();
        drop(h);
        let mut wrapped = 0.0;
        let mut h = testing::builder(case.tokens)
            .with_size(egui::vec2(120.0, 200.0))
            .build_ui(|ui| {
                wrapped = quiet_line(ui, &theme::tokens(ui.ctx()), TEXT).rect.height();
            });
        h.run_steps(3);
        assert_eq!(
            h.get_by_label(TEXT).accesskit_node().role(),
            egui::accesskit::Role::Label
        );
        case.snapshot(&mut h, "studio/quiet_line-narrow");
        drop(h);
        assert!(wrapped > one_line * 1.5, "{wrapped} vs {one_line}");
    });
}

#[test]
fn read_only_memberships_keep_the_check_without_offering_switches() {
    for rtl in [false, true] {
        let mut h = org_harness(Tokens::dark(), 3, None, rtl);
        h.state_mut().read_only = true;
        open_menu(&mut h);
        assert!(has(&h, "Organizations"));
        assert!(has(&h, "Lab bench"));
        assert_eq!(
            h.get_by_label_contains("Personal")
                .accesskit_node()
                .toggled(),
            Some(Toggled::True)
        );
        assert!(!has(&h, org_menu_shortcut_hint()));
        assert!(!has(&h, &org_row_shortcut_hint(2)));
        h.get_by_label_contains("Acme Robotics").click();
        h.run();
        assert_eq!(h.state().last, None);
        assert!(menu_is_open(&h));
        press_ctrl(&mut h, Key::Num2);
        assert_eq!(h.state().last, None);
        assert!(menu_is_open(&h));
    }
}

#[test]
fn create_organization_row_exists_only_when_allowed_and_reports_the_action() {
    testing::steps(|case| {
        let mut h = org_harness(case.tokens, 1, None, false);
        open_menu(&mut h);
        assert!(h.query_by_label("Create organization").is_none());
        assert!(has(&h, "Organization"));

        let mut h = org_harness(case.tokens, 1, None, false);
        h.state_mut().can_create = true;
        open_menu(&mut h);
        assert!(has(&h, "Organizations"), "one org plus create is plural");
        let row = h.get_by_label("Create organization");
        assert_eq!(row.accesskit_node().role(), egui::accesskit::Role::MenuItem);
        case.snapshot(&mut h, "studio/org_switcher-create");
        h.get_by_label("Create organization").click();
        h.run();
        assert_eq!(h.state().last, Some(AccountAction::CreateOrg));
        assert!(!menu_is_open(&h), "the menu closes");
    });
}

#[test]
fn an_org_logo_is_painted_in_its_row() {
    testing::steps(|case| {
        let mut h = org_harness(case.tokens, 3, None, false);
        h.run();
        let tex = h.ctx.load_texture(
            "org-logo",
            egui::ColorImage::filled([32, 16], egui::Color32::from_rgb(200, 30, 30)),
            egui::TextureOptions::LINEAR,
        );
        let id = tex.id();
        h.state_mut().logo = Some(tex);
        h.state_mut().can_create = true;
        open_menu(&mut h);
        h.run_steps(3);
        let mut found = false;
        testing::visit_shapes(h.output(), |shape| {
            if let egui::Shape::Rect(r) = shape {
                found |= r.fill_texture_id() == id;
            }
        });
        assert!(found, "the logo is painted as a textured tile");
        assert!(!has(&h, "A"), "no letter under the logo");
        case.snapshot(&mut h, "studio/org_switcher-logo");
    });
}
