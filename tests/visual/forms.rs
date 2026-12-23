use egui::{Key, Role};
use egui_kittest::kittest::{NodeT, Queryable};
use tokito_ui::{a11y, components::*, testing, theme, Tokens};

#[test]
fn segmented_skips_disabled_groups_and_mirrors_arrows() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size([360.0, 130.0])
            .build_ui_state(
                move |ui, state: &mut [usize; 2]| {
                    segmented(
                        ui,
                        &t,
                        "Number",
                        &["One", "Two", "Three"],
                        &mut state[0],
                        310.0,
                    );
                    ui.add_enabled_ui(false, |ui| {
                        segmented(
                            ui,
                            &t,
                            "Colour",
                            &["Red", "Green", "Blue"],
                            &mut state[1],
                            310.0,
                        );
                    });
                },
                [0, 0],
            );
        h.run_steps(3);
        h.get_by_label("Number");
        h.get_by_label("Colour");
        assert!(h.get_by_label("Blue").accesskit_node().is_disabled());
        h.get_by_label("Blue").click();
        h.run_steps(3);
        assert_eq!(h.state()[1], 0);
        case.snapshot(&mut h, "forms/segmented");
        h.get_by_label("One").focus();
        h.run_steps(2);
        case.snapshot(&mut h, "forms/segmented-focused");
        for (key, index) in [
            (Key::ArrowLeft, 2),
            (Key::Home, 0),
            (Key::End, 2),
            (Key::ArrowRight, 0),
        ] {
            h.key_press(key);
            h.run_steps(2);
            assert_eq!(h.state()[0], index);
            case.snapshot(&mut h, &format!("forms/segmented-{key:?}"));
        }
        h.event(egui::Event::Text("tw".into()));
        h.run_steps(2);
        assert!(h.get_by_label("Two").is_focused());
        case.snapshot(&mut h, "forms/segmented-typeahead");
        theme::set_direction(&h.ctx, theme::Direction::Rtl);
        h.key_press(Key::ArrowRight);
        h.run_steps(3);
        assert!(h.get_by_label("One").is_focused());
        assert!(h.get_by_label("One").rect().left() > h.get_by_label("Three").rect().left());
        case.snapshot(&mut h, "forms/segmented-rtl");
    });
}

#[test]
fn relationships_are_on_the_editable_node_in_the_group() {
    let targets = std::cell::Cell::new(None);
    testing::snapshot(
        "forms/relationships",
        egui::vec2(380.0, 190.0),
        |ui, t| {
            a11y::group(
                ui,
                egui::Id::unique("contact"),
                Role::Group,
                "Contact",
                |ui| {
                    let label = ui.label("Email");
                    let control =
                        text_input(ui, t, "email", &mut "a".to_string(), "Account email", 300.0);
                    let help = ui.label("Used for receipts");
                    let detail = ui.label("Required for billing");
                    let error = ui.colored_label(t.colors.destructive, "Enter a valid email");
                    targets.set(Some((
                        help.id.accesskit_id(),
                        detail.id.accesskit_id(),
                        error.id.accesskit_id(),
                    )));
                    a11y::labelled_by(&control, label.id);
                    a11y::described_by(&control, help.id);
                    a11y::set_described_by(ui.ctx(), control.id, detail.id);
                    a11y::error_message(&control, error.id);
                    a11y::required(&control);
                },
            );
        },
        |h, _| {
            let editor = h.get_by_role(Role::TextInput);
            let node = editor.accesskit_node();
            assert_eq!(node.label().as_deref(), Some("Email"));
            let (help, detail, error) = targets.get().unwrap();
            assert_eq!(node.data().described_by(), &[help, detail]);
            assert_eq!(node.data().error_message(), Some(error));
            assert!(node.data().is_required());
            assert!(node.data().invalid().is_some());
            let mut parent = node.parent();
            while let Some(p) = parent {
                if p.role() == Role::Group && p.label().as_deref() == Some("Contact") {
                    return;
                }
                parent = p.parent();
            }
            panic!("control must be a child of Contact");
        },
    );
}

#[test]
fn switch_exposes_its_state_and_keyboard_focus() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t).with_size([210.0, 80.0]).build_ui_state(
            move |ui, value: &mut bool| {
                ui.horizontal(|ui| {
                    let control = switch(ui, &t, value, "Automatic updates");
                    let label = ui.label("Automatic updates");
                    a11y::labelled_by(&control, label.id);
                });
            },
            false,
        );
        h.run_steps(3);
        let control = h.get_by_role(Role::Switch);
        assert_eq!(
            control.accesskit_node().label().as_deref(),
            Some("Automatic updates")
        );
        assert!(control.rect().size().min_elem() >= Tokens::MIN_TARGET);
        control.click();
        h.run_steps(3);
        assert!(*h.state());
        case.snapshot(&mut h, "forms/switch-pointer");
        h.get_by_role(Role::Switch).focus();
        h.key_press(Key::Space);
        h.run_steps(3);
        let control = h.get_by_role(Role::Switch);
        assert!(control.is_focused());
        assert_eq!(
            control.accesskit_node().data().toggled(),
            Some(egui::accesskit::Toggled::False)
        );
        assert!(!*h.state());
        case.snapshot(&mut h, "forms/switch-keyboard");
    });
}

#[path = "forms/multiline_input.rs"]
mod multiline_input;

#[path = "forms/tier_slider.rs"]
mod tier_slider;

#[test]
fn number_input_commits_once_after_the_configured_pause() {
    testing::steps(|case| {
        let mut t = case.tokens;
        t.motion.number_input_debounce = std::time::Duration::from_millis(200);
        let mut h = testing::builder(t)
            .with_size([200.0, 110.0])
            .with_step_dt(0.025)
            .build_ui_state(
                move |ui, commits: &mut Vec<u64>| {
                    let value = commits.last().copied().unwrap_or(1);
                    let edit = number_input(
                        ui,
                        &t,
                        "boards",
                        "Quantity",
                        value,
                        1,
                        100,
                        140.0,
                        NumberInputStyle::Field,
                    );
                    if let Some(new) = edit.committed {
                        commits.push(new);
                    }
                    ui.label(format!("Saved quantity: {value}"));
                },
                Vec::new(),
            );
        h.run_steps(2);
        h.get_by_label("Quantity").focus();
        h.run_steps(2);
        case.snapshot(&mut h, "forms/quantity-focused");
        h.key_press_modifiers(egui::Modifiers::COMMAND, Key::A);
        h.run_steps(2);
        case.snapshot(&mut h, "forms/quantity-selected");
        h.event(egui::Event::Text("7".into()));
        h.run_steps(6);
        assert!(h.state().is_empty());
        case.snapshot(&mut h, "forms/quantity-editing");
        h.run_steps(5);
        assert_eq!(h.state(), &[7]);
        case.snapshot(&mut h, "forms/quantity-committed");
        h.run_steps(10);
        assert_eq!(h.state(), &[7]);
    });
}

struct QuantityField {
    value: u64,
    commits: Vec<u64>,
}

fn quantity_harness<'a>(focus_and_type: Option<&str>) -> egui_kittest::Harness<'a, QuantityField> {
    let mut t = Tokens::dark();
    t.motion.number_input_debounce = std::time::Duration::from_millis(200);
    let mut h = testing::builder(t)
        .with_size([200.0, 110.0])
        .with_step_dt(0.025)
        .build_ui_state(
            move |ui, state: &mut QuantityField| {
                let edit = number_input(
                    ui,
                    &t,
                    "boards",
                    "Quantity",
                    state.value,
                    1,
                    100,
                    140.0,
                    NumberInputStyle::Field,
                );
                if let Some(new) = edit.committed {
                    state.commits.push(new);
                    state.value = new;
                }
                ui.label("elsewhere");
            },
            QuantityField {
                value: 1,
                commits: Vec::new(),
            },
        );
    h.run_steps(2);
    h.get_by_label("Quantity").focus();
    h.run_steps(2);
    if let Some(text) = focus_and_type {
        h.key_press_modifiers(egui::Modifiers::COMMAND, Key::A);
        h.run_steps(2);
        h.event(egui::Event::Text(text.into()));
    }
    h
}

/// Joel's flow up to the moment before the click: 3 typed and committed by
/// the debounce with focus kept, then 5 lands from another client.
fn quantity_after_a_landing<'a>() -> egui_kittest::Harness<'a, QuantityField> {
    let mut h = quantity_harness(Some("3"));
    h.run_steps(11);
    assert_eq!(h.state().commits, [3]);
    assert!(h.get_by_label("Quantity").is_focused());
    h.state_mut().value = 5;
    h.run_steps(2);
    h
}

#[test]
fn number_input_follows_a_value_changed_elsewhere_while_focused() {
    let h = quantity_after_a_landing();
    assert_eq!(
        h.get_by_label("Quantity").accesskit_node().numeric_value(),
        Some(5.0)
    );
}

#[test]
fn number_input_commits_nothing_on_click_away_after_a_change_elsewhere() {
    let mut h = quantity_after_a_landing();
    h.get_by_label("elsewhere").click();
    h.run_steps(4);
    assert_eq!(h.state().commits, [3]);
    assert_eq!(h.state().value, 5);
}

#[test]
fn number_input_focus_out_without_an_edit_commits_nothing() {
    let mut h = quantity_harness(None);
    h.state_mut().value = 4;
    h.run_steps(2);
    h.get_by_label("elsewhere").click();
    h.run_steps(4);
    assert!(h.state().commits.is_empty());
}

#[test]
fn number_input_a_typed_value_still_wins_over_a_change_elsewhere() {
    let mut h = quantity_harness(Some("8"));
    h.run_steps(3);
    h.state_mut().value = 5;
    h.run_steps(1);
    h.get_by_label("elsewhere").click();
    h.run_steps(4);
    assert_eq!(h.state().commits, [8]);
}

/// A cleared field is an edit in progress: a pause past the debounce, or a
/// value changed elsewhere, doesn't put the old number back while the person
/// is about to type the new one.
#[test]
fn number_input_keeps_a_cleared_field_through_the_pause_and_a_change_elsewhere() {
    let mut h = quantity_harness(None);
    h.key_press_modifiers(egui::Modifiers::COMMAND, Key::A);
    h.run_steps(2);
    h.key_press(Key::Backspace);
    h.run_steps(11);
    let shown = |h: &egui_kittest::Harness<'_, QuantityField>| {
        h.get_by_label("Quantity").accesskit_node().numeric_value()
    };
    assert_eq!(shown(&h), None, "the cleared text stays through the pause");
    assert!(h.state().commits.is_empty());
    h.state_mut().value = 5;
    h.run_steps(2);
    assert_eq!(
        shown(&h),
        None,
        "an edit in progress wins over a change elsewhere"
    );
    h.get_by_label("elsewhere").click();
    h.run_steps(4);
    assert!(h.state().commits.is_empty(), "no number, nothing committed");
    assert_eq!(
        shown(&h),
        Some(5.0),
        "away from the field it shows the value"
    );
}

#[test]
fn number_input_is_named_by_the_caller() {
    let t = Tokens::dark();
    let mut h = testing::builder(t)
        .with_size([200.0, 60.0])
        .build_ui(move |ui| {
            let _ = number_input(
                ui,
                &t,
                "boards",
                "Boards",
                2,
                1,
                9,
                80.0,
                NumberInputStyle::Field,
            );
        });
    h.run_steps(2);
    h.get_by_role_and_label(Role::NumberInput, "Boards");
    assert!(
        h.query_by_label("Quantity").is_none(),
        "the old fixed name is gone"
    );
}

/// `Typeahead::push` read the default timeout, so a longer
/// `keyboard.typeahead_timeout` in the live tokens changed nothing.
#[test]
fn typeahead_push_follows_the_live_timeout_token() {
    let buffer_after_pause = |timeout: f64| {
        let mut t = Tokens::dark();
        t.keyboard.typeahead_timeout = timeout;
        let h = testing::builder(t).build_ui(|_| {});
        let mut search = tokito_ui::keyboard::Typeahead::default();
        search.push(&h.ctx, "b", 0.0);
        search.push(&h.ctx, "l", 1.0).to_owned()
    };
    assert_eq!(buffer_after_pause(2.0), "bl", "within 2 s \"l\" extends");
    assert_eq!(buffer_after_pause(0.5), "l", "after 0.5 s \"l\" restarts");
}

/// `keyboard::typeahead` reads the live timeout token on every frame.
#[test]
fn typeahead_follows_the_live_timeout_token() {
    let labels = ["Apple", "Berry", "Blueberry", "Bread"];
    let run = |timeout: f64| {
        let mut t = Tokens::dark();
        t.keyboard.typeahead_timeout = timeout;
        let id = egui::Id::unique("fruit");
        let mut h = testing::builder(t)
            .with_size([100.0, 40.0])
            .with_step_dt(0.25)
            .build_ui_state(
                move |ui, found: &mut Option<usize>| {
                    *found = tokito_ui::keyboard::typeahead(ui.ctx(), id, &labels, 0);
                },
                None,
            );
        h.run_steps(1);
        h.event(egui::Event::Text("b".into()));
        h.run_steps(1);
        assert_eq!(*h.state(), Some(1), "\"b\" finds the next B label");
        // One second passes, then "l" arrives.
        h.run_steps(3);
        h.event(egui::Event::Text("l".into()));
        h.run_steps(1);
        *h.state()
    };
    assert_eq!(run(2.0), Some(2), "within 2 s \"l\" extends to \"bl\"");
    assert_eq!(
        run(0.5),
        None,
        "after 0.5 s \"l\" restarts and matches nothing"
    );
}

#[path = "forms/family.rs"]
mod family;

#[path = "forms/field_label.rs"]
mod field_label;

#[path = "forms/polish.rs"]
mod polish;

#[path = "forms/native_select_engine.rs"]
mod native_select_engine;

#[path = "forms/tab_order.rs"]
mod tab_order;
