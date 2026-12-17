use super::catalog::empty_states::{show, Action};
use super::catalog::BlockId;
use super::harness;
use egui::accesskit::{Role, Toggled};
use egui::{Event, Key};
use egui_kittest::kittest::{NodeT, Queryable};
use tokito_ui::testing;

fn has<S>(h: &egui_kittest::Harness<'_, S>, label: &str) -> bool {
    h.query_all_by_label(label).next().is_some()
}

#[test]
fn screens_and_actions() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = harness(t, BlockId::EmptyStates, show);
        h.run_steps(3);
        assert!(has(&h, "2 of 4 done"));

        h.get_by_label("Draw your first schematic").focus();
        h.run_steps(2);
        h.key_press(Key::Space);
        h.run_steps(3);
        assert!(h.state().steps[2]);
        assert!(has(&h, "3 of 4 done"));
        assert_eq!(
            h.get_by_label("Draw your first schematic")
                .accesskit_node()
                .toggled(),
            Some(Toggled::True)
        );
        case.snapshot(&mut h, "blocks/empty-states-welcome-progress");

        h.get_by_label("No projects").click();
        h.run_steps(3);
        assert_eq!(h.state().screen, 1);
        assert!(has(&h, "No projects yet"));
        h.get_by_label("New project").click();
        h.run_steps(2);
        h.get_by_label("Import").click();
        h.run_steps(2);
        assert_eq!(
            h.state_mut().take(),
            [Action::NewProject, Action::ImportProject]
        );
        case.snapshot(&mut h, "blocks/empty-states-no-projects");

        h.get_by_label("No results").click();
        h.run_steps(3);
        assert_eq!(h.state().screen, 2);
        assert_eq!(h.state().query, "", "the search starts empty");
        assert_eq!(h.query_all_by_role(Role::ListItem).count(), 6);

        h.get_by_label("Search parts").focus();
        h.run_steps(2);
        h.event(Event::Text("zzz".into()));
        h.run_steps(3);
        assert!(has(&h, "No parts match \"zzz\""));
        assert_eq!(h.query_all_by_role(Role::ListItem).count(), 0);
        case.snapshot(&mut h, "blocks/empty-states-no-results");

        h.get_by_role_and_label(Role::Link, "Clear search").click();
        h.run_steps(3);
        assert_eq!(h.state().query, "");
        assert_eq!(h.state_mut().take(), [Action::ClearSearch]);
        assert!(!has(&h, "No parts match \"\""));
        assert_eq!(h.query_all_by_role(Role::ListItem).count(), 6);

        h.get_by_label("Search parts").focus();
        h.run_steps(2);
        h.event(Event::Text("flash".into()));
        h.run_steps(3);
        assert_eq!(h.query_all_by_role(Role::ListItem).count(), 1);

        h.get_by_label("Offline").click();
        h.run_steps(3);
        assert_eq!(h.state().screen, 3);
        assert!(has(&h, "You're offline"));
        h.get_by_label("Try again").click();
        h.run_steps(2);
        assert_eq!(h.state_mut().take(), [Action::TryAgain]);
        case.snapshot(&mut h, "blocks/empty-states-offline");
    });
}
