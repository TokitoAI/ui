use super::catalog::command_palette::{show, Action, Command};
use super::catalog::BlockId;
use super::harness;
use egui::accesskit::Role;
use egui::{Event, Key, Modifiers};
use egui_kittest::kittest::Queryable;
use tokito_ui::testing;

#[test]
fn open_filter_run() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = harness(t, BlockId::CommandPalette, show);
        h.run_steps(3);
        assert!(h.query_by_role(Role::Dialog).is_none());
        assert!(h.query_by_label("No command run yet").is_some());

        h.key_press_modifiers(Modifiers::COMMAND, Key::K);
        h.run_steps(8);
        assert!(h.state().palette.open);
        h.get_by_role_and_label(Role::Dialog, "Command palette");
        assert_eq!(h.query_all_by_role(Role::ListBoxOption).count(), 8);
        let field_top = h.get_by_role(Role::ComboBox).rect().top();
        case.snapshot(&mut h, "blocks/command-palette-open");

        h.event(Event::Text("export".into()));
        h.run_steps(4);
        assert_eq!(h.state().palette.query, "export");
        assert_eq!(h.query_all_by_role(Role::ListBoxOption).count(), 2);
        assert!(
            (h.get_by_role(Role::ComboBox).rect().top() - field_top).abs() <= 0.5,
            "the search field stays put as the results narrow"
        );
        case.snapshot(&mut h, "blocks/command-palette-filtered");

        h.key_press(Key::ArrowDown);
        h.run_steps(3);
        h.key_press(Key::Enter);
        h.run_steps(8);
        assert!(
            !h.state().palette.open,
            "running a command closes the palette"
        );
        let last = h.state().last.expect("a command ran");
        assert_eq!(last, Command::ExportBomCsv);
        assert_eq!(h.state_mut().take(), [Action::Run(last)]);
        assert!(h
            .query_by_label(&format!("Last command: {}", last.label()))
            .is_some());
        assert!(h.query_by_role(Role::Dialog).is_none());
        case.snapshot(&mut h, "blocks/command-palette-ran");

        h.get_by_label("Search commands").click();
        h.run_steps(8);
        assert!(h.state().palette.open, "the button opens the palette too");
    });
}
