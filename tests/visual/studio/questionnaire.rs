//! The questionnaire: choices, freeform, skipping, validation, shortcuts,
//! resume, keyboard navigation and submission.
#![allow(unused_must_use)]
use egui::accesskit::Role;
use egui::{Key, Modifiers};
use egui_kittest::kittest::{NodeT, Queryable};
use tokito_ui::{studio::*, testing, Tokens};

type St = (QuestionnaireState, Option<Vec<(String, Answer)>>, bool);

fn ui(
    t: Tokens,
    shortcuts: QuestionnaireShortcuts,
    rtl: bool,
) -> impl FnMut(&mut egui::Ui, &mut St) {
    move |ui, st: &mut St| {
        if rtl {
            tokito_ui::theme::set_direction(ui.ctx(), tokito_ui::theme::Direction::Rtl);
        }
        let out = Questionnaire::new("q")
            .shortcuts(shortcuts)
            .item(
                QuestionnaireItem::new("scope", "Which files are in scope?")
                    .description("Choose how broadly the agent can work.")
                    .required(true)
                    .choice_described("one", "Component only", "Just the file you named")
                    .choice("crate", "The whole crate")
                    .choice_disabled("repo", "Every repository"),
            )
            .item(
                QuestionnaireItem::new("signals", "What should every update include?")
                    .multiple(true)
                    .required(true)
                    .choice("progress", "Progress")
                    .choice("risks", "Risks"),
            )
            .item(
                QuestionnaireItem::new("detail", "Anything else?")
                    .input("Other instructions", "Type another answer…")
                    .choice("none", "Nothing else"),
            )
            .item(
                QuestionnaireItem::new("hidden", "Never shown")
                    .disabled(true)
                    .choice("x", "X"),
            )
            .show(ui, &t, &mut st.0);
        if let Some(a) = out.submitted {
            st.1 = Some(a);
        }
        if out.validation_failed.is_some() {
            st.2 = true;
        }
    }
}

fn harness(
    t: Tokens,
    shortcuts: QuestionnaireShortcuts,
    rtl: bool,
) -> egui_kittest::Harness<'static, St> {
    testing::builder(t)
        .with_size([560.0, 420.0])
        .build_ui_state(
            ui(t, shortcuts, rtl),
            (QuestionnaireState::new(), None, false),
        )
}

#[test]
fn single_choice_arrow_keys_select_and_progress_is_named() {
    testing::steps(|case| {
        let mut h = harness(case.tokens, QuestionnaireShortcuts::None, false);
        h.run_steps(3);
        let progress = h.get_by_role_and_label(Role::ProgressIndicator, "Questionnaire progress");
        assert_eq!(progress.accesskit_node().data().numeric_value(), Some(1.0));
        assert_eq!(
            progress.accesskit_node().data().max_numeric_value(),
            Some(3.0)
        );
        assert_eq!(
            h.get_by_role(Role::Heading)
                .accesskit_node()
                .label()
                .as_deref(),
            Some("Which files are in scope?")
        );
        assert!(
            h.query_by_label("Never shown").is_none(),
            "a disabled item is not shown"
        );
        assert!(h
            .get_by_role_and_label(Role::RadioButton, "Every repository")
            .accesskit_node()
            .data()
            .is_disabled());
        case.snapshot(&mut h, "studio/questionnaire-single");
        h.get_by_role_and_label(Role::RadioButton, "Component only")
            .focus();
        h.run_steps(2);
        h.key_press(Key::ArrowDown);
        h.run_steps(3);
        assert_eq!(
            h.state().0.answer("scope"),
            Some(&Answer::Single("crate".into()))
        );
        let focused: Vec<String> = h
            .query_all_by_role(Role::RadioButton)
            .filter(|n| n.is_focused())
            .map(|n| n.accesskit_node().label().unwrap_or_default().to_string())
            .collect();
        let any = h.ctx.memory(|m| m.focused());
        assert_eq!(
            focused,
            ["The whole crate"],
            "focus follows the arrow; egui focus {any:?}"
        );
        case.snapshot(&mut h, "studio/questionnaire-single-arrow-selected");
    });
}

#[test]
fn validation_shows_an_alert_and_moves_focus_to_an_answer() {
    testing::steps(|case| {
        let mut h = harness(case.tokens, QuestionnaireShortcuts::None, false);
        h.run_steps(3);
        h.get_by_label("Next").click();
        h.run_steps(4);
        assert!(h.state().2);
        h.get_by_role(Role::Alert);
        assert!(h
            .get_by_role_and_label(Role::RadioButton, "Component only")
            .is_focused());
        case.snapshot(&mut h, "studio/questionnaire-invalid");
    });
}

#[test]
fn multiple_choice_freeform_skip_resume_and_submit() {
    testing::steps(|case| {
        let mut h = harness(case.tokens, QuestionnaireShortcuts::None, false);
        h.run_steps(3);
        h.get_by_role_and_label(Role::RadioButton, "Component only")
            .click();
        h.get_by_role_and_label(Role::RadioButton, "Component only")
            .focus();
        h.run_steps(2);
        h.key_press_modifiers(Modifiers::COMMAND, Key::Enter);
        h.run_steps(4);
        assert_eq!(h.state().0.active(), Some("signals"));
        assert!(
            h.get_by_role(Role::Heading).is_focused(),
            "navigation focuses the new item"
        );
        h.get_by_role_and_label(Role::CheckBox, "Progress").click();
        h.get_by_role_and_label(Role::CheckBox, "Risks").click();
        h.run_steps(2);
        assert_eq!(
            h.state().0.answer("signals"),
            Some(&Answer::Multiple(vec!["progress".into(), "risks".into()]))
        );
        assert_eq!(
            h.get_by_role_and_label(Role::CheckBox, "Risks")
                .accesskit_node()
                .data()
                .toggled(),
            Some(egui::accesskit::Toggled::True)
        );
        case.snapshot(&mut h, "studio/questionnaire-multiple");
        // ArrowRight on an answered item moves on when focus is not in a radio.
        h.get_by_role_and_label(Role::CheckBox, "Risks").focus();
        h.run_steps(2);
        h.key_press(Key::ArrowRight);
        h.run_steps(4);
        assert_eq!(h.state().0.active(), Some("detail"));
        // The last item is optional: Skip submits the rest.
        case.snapshot(&mut h, "studio/questionnaire-last-optional");
        h.get_by_label("Skip").click();
        h.run_steps(3);
        let submitted = h.state().1.clone().expect("submitted");
        let names: Vec<&str> = submitted.iter().map(|(n, _)| n.as_str()).collect();
        assert_eq!(names, ["scope", "signals"], "a skipped item is absent");
        assert_eq!(h.state().0.status("detail"), ItemStatus::Skipped);
        case.snapshot(&mut h, "studio/questionnaire-submitted");
    });
}

#[test]
fn freeform_answer_and_resume() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut state = QuestionnaireState::new().with_active("detail");
        state.set_answer("scope", Answer::Single("one".into()));
        state.set_answer("signals", Answer::Multiple(vec!["risks".into()]));
        let mut h = testing::builder(t)
            .with_size([560.0, 420.0])
            .build_ui_state(
                ui(t, QuestionnaireShortcuts::None, false),
                (state, None, false),
            );
        h.run_steps(3);
        assert_eq!(
            h.get_by_role(Role::Heading)
                .accesskit_node()
                .label()
                .as_deref(),
            Some("Anything else?")
        );
        h.get_by_role_and_label(Role::TextInput, "Other instructions")
            .focus();
        h.run_steps(2);
        h.get_by_role_and_label(Role::TextInput, "Other instructions")
            .type_text("Run the tests");
        h.run_steps(3);
        assert_eq!(
            h.state().0.answer("detail"),
            Some(&Answer::Freeform("Run the tests".into()))
        );
        case.snapshot(&mut h, "studio/questionnaire-freeform-resume");
        h.key_press(Key::Enter);
        h.run_steps(4);
        assert_eq!(
            h.state().1.as_ref().map(Vec::len),
            Some(3),
            "Enter in a filled input submits the last item"
        );
        let mut reset = h.state().0.clone();
        reset.reset();
        assert_eq!(reset.active(), None);
    });
}

#[test]
fn letter_and_number_shortcuts_select_without_advancing() {
    testing::steps(|case| {
        for (shortcuts, key, name) in [
            (QuestionnaireShortcuts::Letters, Key::B, "letters"),
            (QuestionnaireShortcuts::Numbers, Key::Num2, "numbers"),
        ] {
            let mut h = harness(case.tokens, shortcuts, false);
            h.run_steps(3);
            // Shortcuts work while focus is inside the questionnaire.
            h.get_by_role(Role::Heading).focus();
            h.run_steps(2);
            let heading = h.get_by_role(Role::Heading).rect();
            let ink = testing::ink_rect(&h, "Which files are in scope?");
            let rings = testing::ring_rects(&h);
            assert!(
                rings.iter().any(|(ring, clip)| {
                    ring.contains_rect(heading)
                        && ring
                            .shrink(case.tokens.sizes.ring_width + case.tokens.spacing.half)
                            .contains_rect(ink)
                        && clip.contains_rect(*ring)
                }),
                "heading ring {rings:?} must clear {ink:?}"
            );
            case.snapshot(&mut h, &format!("studio/questionnaire-shortcuts-{name}"));
            h.key_press(key);
            h.run_steps(3);
            assert_eq!(
                h.state().0.answer("scope"),
                Some(&Answer::Single("crate".into()))
            );
            assert_eq!(h.state().0.active(), None, "a shortcut never advances");
            case.snapshot(
                &mut h,
                &format!("studio/questionnaire-shortcuts-{name}-selected"),
            );
        }
    });
}

#[test]
fn questionnaire_mirrors_under_rtl() {
    testing::steps(|case| {
        let mut h = harness(case.tokens, QuestionnaireShortcuts::Letters, true);
        h.run_steps(4);
        case.snapshot(&mut h, "studio/questionnaire-rtl");
    });
}
