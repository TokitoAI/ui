//! The account menu's presence rows: "Hide my cursor" and "Ask everyone to
//! follow me". They show only when the host passes `AccountExtras::presence`,
//! sit between the org rows and Account, and report one action each.
#![allow(unused_must_use)]
use egui::Ui;
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;
use tokito_ui::studio::*;
use tokito_ui::{testing, theme, Tokens};

const HIDE: &str = "Hide my cursor";
const CAPTION: &str = "Others still see what you select.";
const ASK: &str = "Ask everyone to follow me";

struct App {
    presence: Option<AccountPresence>,
    last: Option<AccountAction>,
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let t = theme::tokens(ui.ctx());
        let orgs = [AccountOrg::new("o1", "Personal", true)];
        let info = AccountInfo::new("Joel Libni", "joel@x.dev", &orgs);
        let mut extras = AccountExtras::default();
        extras.presence = self.presence;
        ui.painter()
            .rect_filled(ui.max_rect(), 0.0, t.colors.background);
        let out = account_slot_with(
            ui,
            &t,
            "acct",
            &AccountSlot::SignedIn(info),
            f32::INFINITY,
            &extras,
        );
        if let Some(a) = out.action {
            self.last = Some(a);
        }
    }
}

fn open(t: Tokens, presence: Option<AccountPresence>) -> Harness<'static, App> {
    let mut h = testing::builder(t)
        .with_size([420.0, 380.0])
        .build_eframe(move |_| App {
            presence,
            last: None,
        });
    h.run();
    h.get_by_label_contains("Joel Libni").click();
    h.run();
    h
}

#[test]
fn presence_rows_show_only_with_presence() {
    testing::steps(|case| {
        let h = open(case.tokens, None);
        assert!(h.query_by_label_contains(HIDE).is_none());
        assert!(h.query_by_label_contains(ASK).is_none());

        let mut h = open(case.tokens, Some(AccountPresence::new(false, true)));
        assert!(h.query_by_label_contains(HIDE).is_some());
        assert!(h.query_by_label_contains(ASK).is_some());
        assert!(
            testing::painted_text(&h).iter().any(|(s, ..)| s == CAPTION),
            "the caption is painted"
        );
        case.snapshot(&mut h, "studio/account-menu-presence");
    });
}

#[test]
fn hide_my_cursor_reports_the_toggle() {
    let mut h = open(Tokens::dark(), Some(AccountPresence::new(false, true)));
    let row = h.get_by_label_contains(HIDE);
    assert_eq!(
        row.accesskit_node().role(),
        egui::accesskit::Role::MenuItemCheckBox
    );
    assert_eq!(
        row.accesskit_node().toggled(),
        Some(egui::accesskit::Toggled::False),
        "unchecked while the cursor is shown"
    );
    row.click();
    h.run();
    assert_eq!(h.state().last, Some(AccountAction::HideMyCursor(true)));

    let mut h = open(Tokens::dark(), Some(AccountPresence::new(true, true)));
    let row = h.get_by_label_contains(HIDE);
    assert_eq!(
        row.accesskit_node().role(),
        egui::accesskit::Role::MenuItemCheckBox
    );
    assert_eq!(
        row.accesskit_node().toggled(),
        Some(egui::accesskit::Toggled::True),
        "checked while the cursor is hidden"
    );
    row.click();
    h.run();
    assert_eq!(h.state().last, Some(AccountAction::HideMyCursor(false)));
}

#[test]
fn ask_to_follow_is_disabled_until_allowed() {
    let mut h = open(Tokens::dark(), Some(AccountPresence::new(false, false)));
    assert!(h.get_by_label_contains(ASK).accesskit_node().is_disabled());
    h.get_by_label_contains(ASK).click();
    h.run();
    assert_eq!(h.state().last, None, "a disabled row reports nothing");

    let mut h = open(Tokens::dark(), Some(AccountPresence::new(false, true)));
    assert!(!h.get_by_label_contains(ASK).accesskit_node().is_disabled());
    h.get_by_label_contains(ASK).click();
    h.run();
    assert_eq!(h.state().last, Some(AccountAction::AskToFollow));
}

/// The org row in the menu: the lowest node labelled "Personal" (the chip
/// above also carries the org's name).
fn org_row_bottom(h: &Harness<'static, App>) -> f32 {
    h.get_all_by_label_contains("Personal")
        .map(|n| n.rect().max.y)
        .fold(f32::MIN, f32::max)
}

#[test]
fn the_rows_sit_between_the_org_rows_and_account() {
    let h = open(Tokens::dark(), Some(AccountPresence::new(false, true)));
    let y = |label: &str| h.get_by_label_contains(label).rect().min.y;
    let org = org_row_bottom(&h);
    let hide = y(HIDE);
    let ask = y(ASK);
    let account = h.get_by_label("Account").rect().min.y;
    assert!(
        org < hide && hide < ask && ask < account,
        "{org} {hide} {ask} {account}"
    );
}

#[test]
fn a_menu_without_presence_has_nothing_between_the_org_rows_and_account() {
    let gap =
        |h: &Harness<'static, App>| h.get_by_label("Account").rect().min.y - org_row_bottom(h);
    let without = open(Tokens::dark(), None);
    let with = open(Tokens::dark(), Some(AccountPresence::new(false, true)));
    // The rows add a separator, a captioned row and a row: more than 60 pt.
    assert!(
        gap(&with) > gap(&without) + 60.0,
        "{} vs {}",
        gap(&with),
        gap(&without)
    );
    assert!(gap(&without) < 20.0, "org rows, one separator, Account");
}
