use super::catalog::sign_in_dialog::{show, State};
use super::catalog::BlockId;
use egui::accesskit::Role;
use egui::{Event, Key};
use egui_kittest::kittest::{NodeT, Queryable};
use tokito_ui::testing;

fn shown(h: &egui_kittest::Harness<'_, State>, text: &str) -> bool {
    h.query_all_by_label_contains(text).next().is_some()
}

#[test]
fn validate_then_submit() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size(BlockId::SignInDialog.size())
            .build_ui_state(move |ui, s: &mut State| show(ui, &t, s), State::default());
        h.run_steps(8);
        h.get_by_role_and_label(Role::Dialog, "Sign in");
        assert!(
            h.get_by_role(Role::TextInput).is_focused(),
            "the email field takes focus on open"
        );

        h.get_by_label("Sign in to Workbench").click();
        h.run_steps(4);
        assert!(h.state().submitted && !h.state().busy);
        assert!(shown(&h, "Enter an email address like name@example.com"));
        assert!(shown(&h, "Enter your password"));
        let dialog = h.get_by_role(Role::Dialog).rect();
        let last = h.get_by_label("Continue with GitHub").rect();
        assert!(
            dialog.contains_rect(last),
            "the body grows with its messages instead of clipping the last button"
        );
        case.snapshot(&mut h, "blocks/sign-in-dialog-invalid");

        h.get_by_role(Role::TextInput).focus();
        h.run_steps(2);
        h.event(Event::Text("jane@acme.test".into()));
        h.run_steps(3);
        h.get_by_role(Role::PasswordInput).focus();
        h.run_steps(2);
        h.event(Event::Text("correct horse".into()));
        h.run_steps(3);
        assert_eq!(h.state().email, "jane@acme.test");
        assert_eq!(h.state().password, "correct horse");
        assert!(!shown(&h, "Enter your password"));
        assert!(!shown(&h, "Enter an email address"));

        h.key_press(Key::Enter);
        h.run_steps(4);
        assert!(h.state().busy, "a valid form starts the request");
        case.snapshot(&mut h, "blocks/sign-in-dialog-busy");

        for _ in 0..10 {
            h.key_press(Key::Tab);
            h.run_steps(2);
            assert!(
                h.query_all_by_label("Sign in")
                    .filter(|n| n.accesskit_node().role() == Role::Button)
                    .all(|n| !n.is_focused()),
                "Tab left the dialog"
            );
        }
        h.key_press(Key::Escape);
        h.run_steps(8);
        assert!(!h.state().open, "Escape closes the dialog");
        assert!(h.query_by_role(Role::Dialog).is_none());
    });
}
