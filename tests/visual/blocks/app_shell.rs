use super::catalog::app_shell::{show, Action, Route};
use super::catalog::command_palette::Command;
use super::catalog::BlockId;
use super::harness;
use egui::accesskit::Role;
use egui::{Event, Key, Modifiers};
use egui_kittest::kittest::Queryable;
use tokito_ui::testing;
use tokito_ui::theme::{self, Direction};

#[test]
fn rail_expand_and_navigate() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = harness(t, BlockId::AppShell, show);
        h.run_steps(3);
        let rail_width = h.get_by_role_and_label(Role::Button, "Home").rect().width();
        case.snapshot(&mut h, "blocks/app-shell-rail");

        h.get_by_label("Toggle sidebar").click();
        h.run_steps(3);
        assert!(h.state().sidebar.open);
        let wide = h.get_by_role_and_label(Role::Button, "Home").rect().width();
        assert!(
            wide > rail_width * 2.0,
            "expanded rows are wider than the rail"
        );
        case.snapshot(&mut h, "blocks/app-shell-expanded");

        h.get_by_label("Toggle sidebar").focus();
        h.run_steps(2);
        h.key_press(Key::Space);
        h.run_steps(3);
        assert!(!h.state().sidebar.open, "Space on the trigger collapses");
        h.key_press(Key::Space);
        h.run_steps(3);
        assert!(h.state().sidebar.open, "Space on the trigger expands again");

        h.get_by_role_and_label(Role::Button, "Parts").click();
        h.run_steps(3);
        assert_eq!(h.state().route, Route::Parts);
        assert_eq!(h.state_mut().take(), [Action::Navigate(Route::Parts)]);
        assert!(h.query_by_label("TPS54331 buck regulator").is_some());
        assert!(h.query_by_label("Buck converter rev C").is_none());
        case.snapshot(&mut h, "blocks/app-shell-parts");

        theme::set_direction(&h.ctx, Direction::Rtl);
        h.run_steps(3);
        let nav = h.get_by_role_and_label(Role::Button, "Parts").rect();
        let page = h.get_by_label("TPS54331 buck regulator").rect();
        assert!(nav.left() > page.left(), "sidebar mirrors to the right");
        case.snapshot(&mut h, "blocks/app-shell-rtl");
    });
}

#[test]
fn ctrl_k_opens_the_palette_in_the_shell() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = harness(t, BlockId::AppShell, show);
        h.run_steps(3);
        assert!(h.query_by_role(Role::Dialog).is_none());
        h.get_by_label_contains("Ctrl");

        h.key_press_modifiers(Modifiers::COMMAND, Key::K);
        h.run_steps(8);
        h.get_by_role_and_label(Role::Dialog, "Command palette");
        assert!(h.state().palette.open);
        case.snapshot(&mut h, "blocks/app-shell-palette");

        h.event(Event::Text("bom".into()));
        h.run_steps(4);
        h.key_press(Key::ArrowDown);
        h.run_steps(3);
        h.key_press(Key::Enter);
        h.run_steps(8);
        assert!(!h.state().palette.open, "running a command closes it");
        assert_eq!(
            h.state_mut().take(),
            [Action::Command(Command::GoBom)],
            "the shell reports the command to its host"
        );
        assert!(h.query_by_role(Role::Dialog).is_none());
    });
}
