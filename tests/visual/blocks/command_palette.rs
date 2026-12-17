use super::catalog::command_palette::{show, State};
use super::catalog::BlockId;
use egui::accesskit::Role;
use egui::{Event, Key, Modifiers};
use egui_kittest::kittest::Queryable;
use tokito_ui::testing;

#[test]
fn open_filter_run() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size(BlockId::CommandPalette.size())
            .build_ui_state(move |ui, s: &mut State| show(ui, &t, s), State::default());
        h.run_steps(3);
        assert!(h.query_by_role(Role::Dialog).is_none());
        assert!(h.query_by_label("No command run yet").is_some());

        h.key_press_modifiers(Modifiers::COMMAND, Key::K);
        h.run_steps(8);
        assert!(h.state().open);
        h.get_by_role_and_label(Role::Dialog, "Command palette");
        assert_eq!(h.query_all_by_role(Role::ListBoxOption).count(), 8);
        case.snapshot(&mut h, "blocks/command-palette-open");

        h.event(Event::Text("export".into()));
        h.run_steps(4);
        assert_eq!(h.state().query, "export");
        assert_eq!(h.query_all_by_role(Role::ListBoxOption).count(), 2);
        case.snapshot(&mut h, "blocks/command-palette-filtered");

        h.key_press(Key::ArrowDown);
        h.run_steps(3);
        h.key_press(Key::Enter);
        h.run_steps(8);
        assert!(!h.state().open, "running a command closes the palette");
        let last = h.state().last.clone().expect("a command ran");
        assert!(last.starts_with("Export"), "ran {last}");
        assert!(h.query_by_label(&format!("Last command: {last}")).is_some());
        assert!(h.query_by_role(Role::Dialog).is_none());
        case.snapshot(&mut h, "blocks/command-palette-ran");

        h.get_by_label("Search commands").click();
        h.run_steps(8);
        assert!(h.state().open, "the button opens the palette too");
    });
}
