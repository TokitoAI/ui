//! The questionnaire's keys belong to it only while focus is inside it, Enter
//! never toggles a checkbox, radios wrap and follow Left and Right, the
//! response is the real container, and an answered draft resumes through serde.
#![allow(unused_must_use)]
use egui::accesskit::Role;
use egui::{Key, Modifiers};
use egui_kittest::kittest::{NodeT, Queryable};
use tokito_ui::{studio::*, testing, Tokens};

struct App {
    questionnaire: QuestionnaireState,
    /// A text field elsewhere in the app, such as the chat composer.
    elsewhere: String,
    container: Option<egui::Rect>,
}

fn app(active: &str) -> App {
    App {
        questionnaire: QuestionnaireState::new().with_active(active),
        elsewhere: String::new(),
        container: None,
    }
}

fn ui(
    t: Tokens,
    shortcuts: QuestionnaireShortcuts,
    rtl: bool,
) -> impl FnMut(&mut egui::Ui, &mut App) {
    move |ui, app: &mut App| {
        if rtl {
            tokito_ui::theme::set_direction(ui.ctx(), tokito_ui::theme::Direction::Rtl);
        }
        let field = ui.add(egui::TextEdit::singleline(&mut app.elsewhere).id_salt("elsewhere"));
        tokito_ui::a11y::node(&field, |n| n.set_label("Elsewhere"));
        let out = Questionnaire::new("q")
            .shortcuts(shortcuts)
            .item(
                QuestionnaireItem::new("scope", "Which files are in scope?")
                    .required(true)
                    .choice("one", "Component only")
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
            .show(ui, &t, &mut app.questionnaire);
        app.container = Some(out.response.rect);
    }
}

fn harness(
    t: Tokens,
    app: App,
    shortcuts: QuestionnaireShortcuts,
    rtl: bool,
) -> egui_kittest::Harness<'static, App> {
    testing::builder(t)
        .with_size([560.0, 460.0])
        .build_ui_state(ui(t, shortcuts, rtl), app)
}

/// The labels of every node that has focus, found by walking the whole tree.
fn focused_labels<S>(h: &egui_kittest::Harness<'_, S>) -> Vec<String> {
    fn walk(node: egui_kittest::kittest::AccessKitNode<'_>, out: &mut Vec<String>) {
        if node.is_focused() {
            out.push(node.label().unwrap_or_default().to_string());
        }
        for child in node.children() {
            walk(child, out);
        }
    }
    let mut out = Vec::new();
    walk(h.root().accesskit_node(), &mut out);
    out
}

fn focused_radio(h: &egui_kittest::Harness<'_, App>) -> Vec<String> {
    h.query_all_by_role(Role::RadioButton)
        .filter(|n| n.is_focused())
        .map(|n| n.accesskit_node().label().unwrap_or_default().to_string())
        .collect()
}

#[test]
fn keys_are_ignored_while_focus_is_in_another_text_field() {
    testing::steps(|case| {
        let mut h = harness(
            case.tokens,
            app("signals"),
            QuestionnaireShortcuts::Letters,
            false,
        );
        h.run_steps(4);
        // A reader is typing in a field elsewhere in the app.
        h.get_by_role_and_label(Role::TextInput, "Elsewhere")
            .focus();
        h.run_steps(3);
        h.key_press(Key::ArrowLeft);
        h.run_steps(3);
        assert_eq!(
            h.state().questionnaire.active(),
            Some("signals"),
            "ArrowLeft in another field does not flip the question"
        );
        h.key_press(Key::ArrowRight);
        h.run_steps(3);
        assert_eq!(h.state().questionnaire.active(), Some("signals"));
        h.key_press_modifiers(Modifiers::COMMAND, Key::Enter);
        h.run_steps(3);
        assert_eq!(
            h.state().questionnaire.active(),
            Some("signals"),
            "Cmd+Enter in another field does not continue"
        );
        // A letter shortcut must not answer the item either. On the first item
        // "b" would be choice B; check there too.
        h.state_mut().questionnaire.set_active("scope");
        h.run_steps(4);
        h.get_by_role_and_label(Role::TextInput, "Elsewhere")
            .focus();
        h.run_steps(3);
        h.key_press(Key::B);
        h.run_steps(3);
        assert_eq!(
            h.state().questionnaire.answer("scope"),
            None,
            "typing in another field never picks an answer"
        );
        h.get_by_role_and_label(Role::TextInput, "Elsewhere")
            .type_text("b");
        h.run_steps(3);
        assert_eq!(h.state().elsewhere, "b", "the other field kept its text");
        assert_eq!(h.state().questionnaire.answer("scope"), None);
        case.snapshot(&mut h, "studio/questionnaire-keys-ignored-elsewhere");
    });
}

#[test]
fn the_same_keys_work_while_focus_is_inside() {
    testing::steps(|case| {
        let mut h = harness(
            case.tokens,
            app("signals"),
            QuestionnaireShortcuts::Letters,
            false,
        );
        h.run_steps(4);
        // The item's heading took focus when the item became active.
        assert!(h.get_by_role(Role::Heading).is_focused());
        h.key_press(Key::ArrowLeft);
        h.run_steps(3);
        assert_eq!(
            h.state().questionnaire.active(),
            Some("scope"),
            "ArrowLeft inside goes to the previous question"
        );
        // On the first item there is nothing before it: the key stays free.
        h.run_steps(3);
        h.key_press(Key::B);
        h.run_steps(3);
        assert_eq!(
            h.state().questionnaire.answer("scope"),
            Some(&Answer::Single("crate".into())),
            "a letter inside picks the second choice"
        );
        assert_eq!(h.state().questionnaire.active(), Some("scope"));
        case.snapshot(&mut h, "studio/questionnaire-keys-inside-picked-b");
    });
}

#[test]
fn enter_on_a_checked_checkbox_keeps_it_checked_and_continues() {
    testing::steps(|case| {
        let mut state = app("signals");
        state.questionnaire.set_answer(
            "signals",
            Answer::Multiple(vec!["progress".into(), "risks".into()]),
        );
        let mut h = harness(case.tokens, state, QuestionnaireShortcuts::None, false);
        h.run_steps(4);
        h.get_by_role_and_label(Role::CheckBox, "Progress").focus();
        h.run_steps(3);
        case.snapshot(&mut h, "studio/questionnaire-enter-on-checked");
        h.key_press(Key::Enter);
        h.run_steps(4);
        assert_eq!(
            h.state().questionnaire.answer("signals"),
            Some(&Answer::Multiple(vec!["progress".into(), "risks".into()])),
            "Enter does not uncheck a checkbox"
        );
        assert_eq!(
            h.state().questionnaire.active(),
            Some("detail"),
            "Enter continues once something is checked"
        );
    });
}

#[test]
fn enter_on_an_unchecked_checkbox_neither_checks_nor_continues() {
    testing::steps(|case| {
        let mut h = harness(
            case.tokens,
            app("signals"),
            QuestionnaireShortcuts::None,
            false,
        );
        h.run_steps(4);
        h.get_by_role_and_label(Role::CheckBox, "Progress").focus();
        h.run_steps(3);
        h.key_press(Key::Enter);
        h.run_steps(4);
        assert_eq!(h.state().questionnaire.answer("signals"), None);
        assert_eq!(h.state().questionnaire.active(), Some("signals"));
        // Space does toggle it (APG Checkbox).
        h.key_press(Key::Space);
        h.run_steps(4);
        assert_eq!(
            h.state().questionnaire.answer("signals"),
            Some(&Answer::Multiple(vec!["progress".into()]))
        );
        case.snapshot(
            &mut h,
            "studio/questionnaire-space-checks-after-enter-did-not",
        );
    });
}

#[test]
fn a_radio_group_wraps_and_follows_left_and_right() {
    testing::steps(|case| {
        let mut h = harness(
            case.tokens,
            app("scope"),
            QuestionnaireShortcuts::None,
            false,
        );
        h.run_steps(4);
        h.get_by_role_and_label(Role::RadioButton, "Component only")
            .focus();
        h.run_steps(3);
        h.key_press(Key::ArrowUp);
        h.run_steps(3);
        assert_eq!(
            focused_radio(&h),
            ["The whole crate"],
            "Up from the first wraps to the last enabled choice"
        );
        assert_eq!(
            h.state().questionnaire.answer("scope"),
            Some(&Answer::Single("crate".into()))
        );
        h.key_press(Key::ArrowDown);
        h.run_steps(3);
        assert_eq!(
            focused_radio(&h),
            ["Component only"],
            "Down from the last wraps"
        );
        h.key_press(Key::ArrowRight);
        h.run_steps(3);
        assert_eq!(focused_radio(&h), ["The whole crate"], "Right is next");
        assert_eq!(h.state().questionnaire.active(), Some("scope"));
        h.key_press(Key::ArrowLeft);
        h.run_steps(3);
        assert_eq!(focused_radio(&h), ["Component only"], "Left is previous");
        assert_eq!(
            h.state().questionnaire.active(),
            Some("scope"),
            "Left and Right move inside a radio group, not between questions"
        );
        case.snapshot(&mut h, "studio/questionnaire-radio-wrapped");
    });
}

#[test]
fn a_radio_group_is_one_tab_stop_on_the_chosen_answer() {
    testing::steps(|case| {
        let mut state = app("scope");
        state
            .questionnaire
            .set_answer("scope", Answer::Single("crate".into()));
        let mut h = harness(case.tokens, state, QuestionnaireShortcuts::None, false);
        h.run_steps(4);
        h.get_by_role_and_label(Role::TextInput, "Elsewhere")
            .focus();
        h.run_steps(2);
        let mut seen: Vec<String> = Vec::new();
        for _ in 0..4 {
            h.key_press(Key::Tab);
            h.run_steps(2);
            seen.extend(focused_labels(&h));
        }
        let radios: Vec<&String> = seen
            .iter()
            .filter(|l| {
                ["Component only", "The whole crate", "Every repository"].contains(&l.as_str())
            })
            .collect();
        assert_eq!(
            radios,
            ["The whole crate"],
            "Tab visits the chosen radio once and skips the others: {seen:?}"
        );
        assert!(
            seen.iter().any(|l| l == "Next"),
            "and goes on to Next: {seen:?}"
        );
        case.snapshot(&mut h, "studio/questionnaire-radio-tab-stop");
    });
}

#[test]
fn left_and_right_swap_in_a_right_to_left_radio_group() {
    testing::steps(|case| {
        let mut h = harness(
            case.tokens,
            app("scope"),
            QuestionnaireShortcuts::None,
            true,
        );
        h.run_steps(4);
        h.get_by_role_and_label(Role::RadioButton, "Component only")
            .focus();
        h.run_steps(3);
        h.key_press(Key::ArrowLeft);
        h.run_steps(3);
        assert_eq!(
            focused_radio(&h),
            ["The whole crate"],
            "under RTL, Left is next"
        );
        h.key_press(Key::ArrowRight);
        h.run_steps(3);
        assert_eq!(
            focused_radio(&h),
            ["Component only"],
            "and Right is previous"
        );
        case.snapshot(&mut h, "studio/questionnaire-radio-rtl-keys");
    });
}

#[test]
fn the_response_is_the_container_not_an_empty_rect() {
    testing::steps(|case| {
        let mut h = harness(
            case.tokens,
            app("scope"),
            QuestionnaireShortcuts::None,
            false,
        );
        h.run_steps(4);
        let rect = h.state().container.expect("shown");
        let heading = h.get_by_role(Role::Heading).rect();
        assert!(
            rect.contains_rect(heading),
            "the response covers the card: {rect:?} vs {heading:?}"
        );
        assert!(rect.width() > 200.0 && rect.height() > 100.0);
        case.snapshot(&mut h, "studio/questionnaire-container");
    });
}

#[cfg(feature = "serde")]
#[test]
fn a_draft_resumes_through_serde() {
    let mut state = QuestionnaireState::new().with_active("detail");
    state.set_answer("scope", Answer::Single("one".into()));
    state.set_answer(
        "signals",
        Answer::Multiple(vec!["progress".into(), "risks".into()]),
    );
    state.set_skipped("detail");
    assert_eq!(state.status("detail"), ItemStatus::Skipped);
    let json = serde_json::to_string(&state).expect("serialises");
    let back: QuestionnaireState = serde_json::from_str(&json).expect("deserialises");
    assert_eq!(back.active(), Some("detail"));
    assert_eq!(back.answer("scope"), Some(&Answer::Single("one".into())));
    assert_eq!(
        back.answer("signals"),
        Some(&Answer::Multiple(vec!["progress".into(), "risks".into()]))
    );
    assert_eq!(back.status("detail"), ItemStatus::Skipped);
    assert_eq!(back.skipped().collect::<Vec<_>>(), ["detail"]);
    assert_eq!(
        back.answers().map(|(n, _)| n).collect::<Vec<_>>(),
        ["scope", "signals"]
    );
    // Freeform text and an unknown item survive too, and a message that
    // belongs to one session is not saved.
    let mut other = QuestionnaireState::new();
    other.set_answer("note", Answer::Freeform("Run the tests".into()));
    let json = serde_json::to_string(&other).unwrap();
    assert!(
        !json.contains("errors") && !json.contains("focus"),
        "{json}"
    );
    let back: QuestionnaireState = serde_json::from_str(&json).unwrap();
    assert_eq!(
        back.answer("note"),
        Some(&Answer::Freeform("Run the tests".into()))
    );
}

#[cfg(feature = "serde")]
#[test]
fn a_resumed_draft_shows_its_answers() {
    testing::steps(|case| {
        let mut state = QuestionnaireState::new().with_active("signals");
        state.set_answer("scope", Answer::Single("crate".into()));
        state.set_answer("signals", Answer::Multiple(vec!["risks".into()]));
        let json = serde_json::to_string(&state).unwrap();
        let resumed: QuestionnaireState = serde_json::from_str(&json).unwrap();
        let mut h = harness(
            case.tokens,
            App {
                questionnaire: resumed,
                elsewhere: String::new(),
                container: None,
            },
            QuestionnaireShortcuts::None,
            false,
        );
        h.run_steps(4);
        assert_eq!(
            h.get_by_role_and_label(Role::CheckBox, "Risks")
                .accesskit_node()
                .data()
                .toggled(),
            Some(egui::accesskit::Toggled::True)
        );
        case.snapshot(&mut h, "studio/questionnaire-resumed-from-serde");
    });
}
