//! Tab walks past each control that asks egui to ignore focus for some of its widgets.
//!
//! When such a widget registered as focusable first, Tab handed focus to it and the ignore then
//! dropped focus, so Tab wrapped to the start of the page and nothing after the control could be
//! reached. Each test puts a button on both sides of the control and walks Tab from the first to
//! the second.
use egui::Id;
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;
use tokito_ui::components::*;
use tokito_ui::{testing, Tokens};

/// Presses Tab from the button named "Before" and returns what had focus after each press, up to and
/// including the button named "After". Panics when focus is dropped or "After" is not reached.
fn walk<S>(h: &mut Harness<'_, S>) -> Vec<Id> {
    h.run_steps(3);
    h.get_by_label("Before").focus();
    h.run_steps(3);
    walk_from_here(h)
}

/// Like [`walk`], from whatever has focus now.
fn walk_from_here<S>(h: &mut Harness<'_, S>) -> Vec<Id> {
    let mut trail = Vec::new();
    for press in 0..16 {
        h.key_press(egui::Key::Tab);
        h.run_steps(3);
        let focused = h.ctx.memory(|m| m.focused());
        let Some(id) = focused else {
            panic!("Tab press {press} dropped focus after {trail:?}");
        };
        trail.push(id);
        if h.get_by_label("After").accesskit_node().is_focused() {
            return trail;
        }
    }
    panic!("Tab never reached the button after the control; it visited {trail:?}");
}

fn harness<S: 'static>(
    t: Tokens,
    state: S,
    mut control: impl FnMut(&mut egui::Ui, &Tokens, &mut S) + 'static,
) -> Harness<'static, S> {
    testing::builder(t)
        .with_size([420.0, 260.0])
        .build_ui_state(
            move |ui, state: &mut S| {
                let _ = Button::new("Before").show(ui, &t);
                control(ui, &t, state);
                let _ = Button::new("After").show(ui, &t);
            },
            state,
        )
}

#[test]
fn tab_passes_a_field_label() {
    for t in [Tokens::dark(), Tokens::light()] {
        let mut h = harness(t, String::new(), |ui, t, text| {
            let control = Control::new(ui.scope_id().with("name"), "Project name");
            let _ = field(ui, t, FieldOptions::new(control), |ui, control| {
                input(ui, t, InputOptions::new(control), text)
            });
        });
        let trail = walk(&mut h);
        assert_eq!(trail.len(), 2, "the input, then the button: {trail:?}");
    }
}

#[test]
fn tab_passes_a_slider_field() {
    for t in [Tokens::dark(), Tokens::light()] {
        let mut h = harness(t, 4.0_f64, |ui, t, value| {
            let control = Control::new(ui.scope_id().with("radius"), "Corner radius");
            let _ = field(ui, t, FieldOptions::new(control), |ui, control| {
                slider_field(
                    ui,
                    t,
                    SliderOptions::new(control, 0.0..=16.0).step(1.0),
                    value,
                )
            });
        });
        let trail = walk(&mut h);
        assert_eq!(trail.len(), 2, "the thumb, then the button: {trail:?}");
    }
}

#[test]
fn tab_passes_a_slider_without_a_field() {
    for t in [Tokens::dark(), Tokens::light()] {
        let mut h = harness(t, 4.0_f64, |ui, t, value| {
            let control = Control::new(ui.scope_id().with("radius"), "Corner radius");
            let _ = slider_field(
                ui,
                t,
                SliderOptions::new(control, 0.0..=16.0).step(1.0),
                value,
            );
        });
        let trail = walk(&mut h);
        assert_eq!(trail.len(), 2, "the thumb, then the button: {trail:?}");
    }
}

#[test]
fn tab_passes_a_range_slider() {
    for t in [Tokens::dark(), Tokens::light()] {
        let mut h = harness(t, (20.0_f64, 80.0_f64), |ui, t, (lo, hi)| {
            let control = Control::new(ui.scope_id().with("range"), "Range");
            let _ = range_slider(
                ui,
                t,
                SliderOptions::new(control, 0.0..=100.0),
                "Minimum",
                "Maximum",
                lo,
                hi,
            );
        });
        let trail = walk(&mut h);
        assert_eq!(trail.len(), 3, "both thumbs, then the button: {trail:?}");
    }
}

#[test]
fn tab_passes_a_toggle_group() {
    for t in [Tokens::dark(), Tokens::light()] {
        let mut h = harness(t, 1_usize, |ui, t, selected| {
            let items = ["Day", "Week", "Month", "Year"].map(ToggleGroupItem::new);
            let _ = ToggleGroup::new("range", "Range", &items).show_single(ui, t, selected);
        });
        let _ = walk(&mut h);
    }
}

#[test]
fn tab_passes_a_segmented_control_in_one_stop() {
    for t in [Tokens::dark(), Tokens::light()] {
        let mut h = harness(t, 1_usize, |ui, t, selected| {
            segmented(ui, t, "Number", &["One", "Two", "Three"], selected, 300.0);
        });
        let trail = walk(&mut h);
        assert_eq!(
            trail.len(),
            2,
            "the selected segment, then the button: {trail:?}"
        );
    }
}

#[test]
fn tab_passes_a_radio_group() {
    for t in [Tokens::dark(), Tokens::light()] {
        let mut h = harness(t, Some(1_u8), |ui, t, selected| {
            let control = Control::new(ui.scope_id().with("plan"), "Plan");
            let choices = [
                Choice::new(0_u8, "Free"),
                Choice::new(1, "Team"),
                Choice::new(2, "Pro"),
            ];
            let _ = radio_group(
                ui,
                t,
                control,
                tokito_ui::keyboard::Axis::Vertical,
                &choices,
                selected,
            );
        });
        let _ = walk(&mut h);
    }
}

#[test]
fn tab_passes_tabs() {
    for t in [Tokens::dark(), Tokens::light()] {
        let mut h = harness(t, "b".to_owned(), |ui, t, active| {
            let defs = [
                TabDef::new("a", "Overview"),
                TabDef::new("b", "Parts"),
                TabDef::new("c", "Notes"),
            ];
            let _ = Tabs::new(ui, "tab_order").show(ui, t, &defs, active, |ui, id| {
                ui.label(format!("Panel {id}"));
            });
        });
        let _ = walk(&mut h);
    }
}

#[test]
fn tab_leaves_an_open_native_select() {
    for t in [Tokens::dark(), Tokens::light()] {
        let mut h = harness(t, Some(0_u8), |ui, t, selected| {
            let control = Control::new(ui.scope_id().with("format"), "Format");
            let choices = [
                Choice::new(0_u8, "Alpha"),
                Choice::new(1, "Beta"),
                Choice::new(2, "Gamma"),
            ];
            let _ = native_select(ui, t, NativeSelectOptions::new(control), &choices, selected);
        });
        h.run_steps(3);
        h.get_by_role(egui::accesskit::Role::ComboBox).focus();
        h.run_steps(3);
        h.key_press(egui::Key::Enter);
        h.run_steps(4);
        assert!(
            h.query_all_by_role(egui::accesskit::Role::ListBoxOption)
                .next()
                .is_some(),
            "the list is open"
        );
        let _ = walk_from_here(&mut h);
    }
}

/// A label above a text input, drawn from one [`Control`].
fn labelled_input(ui: &mut egui::Ui, t: &Tokens, text: &mut String) {
    let control = Control::new(ui.scope_id().with("name"), "Project name");
    let _ = field(ui, t, FieldOptions::new(control), |ui, control| {
        input(ui, t, InputOptions::new(control), text)
    });
}

#[test]
fn field_label_has_bounds_and_a_click_action() {
    for t in [Tokens::dark(), Tokens::light()] {
        let mut h = harness(t, String::new(), labelled_input);
        h.run_steps(3);
        let label = h.get_by_role_and_label(egui::accesskit::Role::Label, "Project name");
        let bounds = label
            .accesskit_node()
            .bounding_box()
            .expect("the label node has bounds");
        assert!(bounds.width() > 0.0 && bounds.height() > 0.0, "{bounds:?}");
        assert!(
            label
                .accesskit_node()
                .data()
                .supports_action(egui::accesskit::Action::Click),
            "the label node accepts Click"
        );
        label.click();
        h.run_steps(3);
    }
}

#[test]
fn clicking_a_field_label_focuses_its_control() {
    for t in [Tokens::dark(), Tokens::light()] {
        let mut h = harness(t, String::new(), labelled_input);
        h.run_steps(3);
        assert!(
            h.ctx.memory(|m| m.focused()).is_none(),
            "nothing has focus before the click"
        );
        h.get_by_role_and_label(egui::accesskit::Role::Label, "Project name")
            .click();
        h.run_steps(4);
        assert!(
            h.get_by_role(egui::accesskit::Role::TextInput)
                .accesskit_node()
                .is_focused(),
            "the input has focus after its label is clicked"
        );
    }
}

#[test]
fn shift_tab_walks_back_over_a_slider_a_segmented_control_and_a_field() {
    for t in [Tokens::dark(), Tokens::light()] {
        let mut h = harness(t, (4.0_f64, 1_usize, String::new()), |ui, t, state| {
            let (radius, number, name) = state;
            let control = Control::new(ui.scope_id().with("radius"), "Corner radius");
            let _ = field(ui, t, FieldOptions::new(control), |ui, control| {
                slider_field(
                    ui,
                    t,
                    SliderOptions::new(control, 0.0..=16.0).step(1.0),
                    radius,
                )
            });
            segmented(ui, t, "Number", &["One", "Two", "Three"], number, 300.0);
            labelled_input(ui, t, name);
        });
        h.run_steps(3);
        h.get_by_label("After").focus();
        h.run_steps(3);
        let mut trail = Vec::new();
        for press in 0..16 {
            h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::Tab);
            h.run_steps(3);
            let Some(id) = h.ctx.memory(|m| m.focused()) else {
                panic!("Shift+Tab press {press} dropped focus after {trail:?}");
            };
            trail.push(id);
            if h.get_by_label("Before").accesskit_node().is_focused() {
                break;
            }
        }
        assert!(
            h.get_by_label("Before").accesskit_node().is_focused(),
            "Shift+Tab never reached the button before the controls: {trail:?}"
        );
        assert_eq!(
            trail.len(),
            4,
            "the input, the selected segment, the slider thumb, then the button: {trail:?}"
        );
    }
}
