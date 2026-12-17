use super::catalog::settings::{show, Section, State};
use super::catalog::BlockId;
use egui::accesskit::{Role, Toggled};
use egui::Key;
use egui_kittest::kittest::{NodeT, Queryable};
use tokito_ui::testing;

#[test]
fn keyboard_toggle_and_section() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size(BlockId::Settings.size())
            .build_ui_state(move |ui, s: &mut State| show(ui, &t, s), State::default());
        h.run_steps(3);

        h.get_by_role(Role::Switch).focus();
        h.run_steps(2);
        h.key_press(Key::Space);
        h.run_steps(3);
        assert!(h.state().reduce_motion);
        assert_eq!(
            h.get_by_role(Role::Switch).accesskit_node().toggled(),
            Some(Toggled::True)
        );
        case.snapshot(&mut h, "blocks/settings-reduce-motion");

        h.get_by_label("Save changes").click();
        h.run_steps(3);
        assert!(h.state().saved);
        assert!(h.query_by_label("All changes saved").is_some());
        case.snapshot(&mut h, "blocks/settings-saved");

        h.get_by_role(Role::Switch).focus();
        h.key_press(Key::Space);
        h.run_steps(3);
        assert!(!h.state().saved, "a change clears the saved notice");
        assert!(h.query_by_label("All changes saved").is_none());

        h.get_by_label("Notifications").click();
        h.run_steps(3);
        assert_eq!(h.state().section, Section::Notifications);
        h.get_by_label("Weekly summary").focus();
        h.key_press(Key::Space);
        h.run_steps(3);
        assert!(h.state().weekly);
        assert_eq!(
            h.get_by_label("Weekly summary").accesskit_node().toggled(),
            Some(Toggled::True)
        );
        case.snapshot(&mut h, "blocks/settings-notifications");

        h.get_by_label("Reset").click();
        h.run_steps(3);
        assert!(!h.state().weekly);
        assert_eq!(h.state().section, Section::Notifications);
        assert!(!h.state().reduce_motion);
    });
}
