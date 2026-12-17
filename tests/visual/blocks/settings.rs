use super::catalog::settings::{show, Action, Section, State, Theme};
use super::catalog::BlockId;
use super::harness;
use egui::accesskit::{Role, Toggled};
use egui::{Event, Key};
use egui_kittest::kittest::{NodeT, Queryable};
use tokito_ui::testing;
use tokito_ui::theme::{self, Direction};

#[test]
fn keyboard_toggle_and_section() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = harness(t, BlockId::Settings, show);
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
        assert_eq!(h.state_mut().take(), [Action::Save]);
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

        h.get_by_label("Mentions").click();
        h.get_by_label("Build results").click();
        h.run_steps(3);
        assert!(!h.state().mentions && !h.state().builds);

        h.get_by_label("General").click();
        h.run_steps(3);
        h.get_by_role_and_label(Role::TextInput, "Workspace name")
            .focus();
        h.run_steps(2);
        h.event(Event::Text(" Labs".into()));
        h.run_steps(3);
        assert_eq!(h.state().workspace, "Acme Hardware Labs");

        h.get_by_label("Appearance").click();
        h.run_steps(3);
        h.get_by_role_and_label(Role::ComboBox, "Density").click();
        h.run_steps(8);
        h.get_by_label("Compact").click();
        h.run_steps(8);
        assert_eq!(h.state().density, Some(0));
        h.get_by_label("Dark").click();
        h.run_steps(3);
        assert_eq!(h.state().theme, Theme::Dark);
        assert_eq!(h.state_mut().take(), [Action::Theme(Theme::Dark)]);

        h.get_by_label("Notifications").click();
        h.run_steps(3);
        h.get_by_label("Reset").click();
        h.run_steps(3);
        assert_eq!(h.state_mut().take(), [Action::Reset]);
        let state = &**h.state();
        let fresh = State::default();
        assert_eq!(state.workspace, fresh.workspace);
        assert_eq!(state.theme, fresh.theme);
        assert_eq!(state.reduce_motion, fresh.reduce_motion);
        assert_eq!(state.density, fresh.density);
        assert_eq!(state.mentions, fresh.mentions);
        assert_eq!(state.builds, fresh.builds);
        assert_eq!(state.weekly, fresh.weekly);
        assert_eq!(state.saved, fresh.saved);
        assert_eq!(state.section, Section::Notifications, "the page stays put");
        assert!(
            h.query_by_label("All changes saved").is_none(),
            "Reset clears the saved notice"
        );
    });
}

#[test]
fn mirrors_in_rtl() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = harness(t, BlockId::Settings, show);
        theme::set_direction(&h.ctx, Direction::Rtl);
        h.run_steps(4);
        let nav = h.get_by_label("Notifications").rect();
        let page = h.get_by_label("Reduce motion").rect();
        assert!(
            nav.center().x > page.center().x,
            "the sections sit at the start edge"
        );
        case.snapshot(&mut h, "blocks/settings-rtl");
        let switch = h.get_by_role(Role::Switch).rect();
        let caption = testing::painted_text(&h)
            .into_iter()
            .find(|(text, _, _)| text == "Reduce motion")
            .expect("the switch label is painted");
        assert!(
            caption.1.x + caption.2 < switch.right() - t.spacing.s4,
            "the label ends before the switch, which comes first at the start edge: {caption:?} vs {switch:?}"
        );
        assert!(
            nav.left() - switch.right() < t.sizes.sidebar_width,
            "the page content starts at the start edge, next to the sections"
        );
    });
}
