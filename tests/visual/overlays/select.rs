use egui::{accesskit::Role, Event, Key, Modifiers};
use egui_kittest::{
    kittest::{NodeT, Queryable},
    Harness,
};
use tokito_ui::{
    components::{overlays::set_open, *},
    testing, Tokens,
};

/// The label of the option the combobox points at with `active_descendant`.
fn highlighted<S>(h: &Harness<'_, S>) -> Option<String> {
    let combo = h.get_by_role(Role::ComboBox);
    let active = combo.accesskit_node().data().active_descendant()?;
    h.query_all_by_role(Role::ListBoxOption)
        .find(|n| (u128::from(n.accesskit_node().id()) >> 64) as u64 == active.0)
        .and_then(|n| n.accesskit_node().label())
}

fn options<S>(h: &Harness<'_, S>) -> usize {
    h.query_all_by_role(Role::ListBoxOption).count()
}

fn expanded<S>(h: &Harness<'_, S>) -> bool {
    h.get_by_role(Role::ComboBox)
        .accesskit_node()
        .data()
        .is_expanded()
        == Some(true)
}

fn fruit_list(s: &mut SelectUi<'_, &'static str>) {
    s.group("Fruits", |s| {
        s.option("apple", "Apple");
        s.option("banana", "Banana");
        s.option("blueberry", "Blueberry");
        s.option_with("cherry", SelectOption::new("Cherry").disabled(true));
    });
    s.separator();
    s.group("More", |s| {
        s.option("grape", "Grape");
        s.option("mango", "Mango");
    });
}

struct Fruit {
    value: Option<&'static str>,
    open: bool,
}

fn fruit_harness(t: Tokens, value: Option<&'static str>) -> Harness<'static, Fruit> {
    testing::builder(t)
        .with_size([340.0, 380.0])
        .build_ui_state(
            move |ui, s: &mut Fruit| {
                ui.set_width(240.0);
                let _ = Select::new("fruit", &mut s.value)
                    .label("Fruit")
                    .placeholder("Pick a fruit")
                    .position(SelectPosition::Popper)
                    .show(ui, &t, fruit_list);
            },
            Fruit { value, open: false },
        )
}

fn focus_trigger(h: &mut Harness<'_, Fruit>) {
    h.get_by_role(Role::ComboBox).focus();
    h.run_steps(3);
}

fn press(h: &mut Harness<'_, Fruit>, key: Key) {
    h.key_press(key);
    h.run_steps(4);
}

#[test]
fn select_states_grid() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size([340.0, 440.0])
            .build_ui_state(
                move |ui, v: &mut Option<&'static str>| {
                    ui.set_width(280.0);
                    ui.spacing_mut().item_spacing.y = t.spacing.s3;
                    let mut none: Option<&'static str> = None;
                    let mut picked = Some("apple");
                    let mut with_icon = Some("grape");
                    let mut other = *v;
                    let list = |s: &mut SelectUi<'_, &'static str>| {
                        s.option("apple", "Apple");
                        s.option_with(
                            "grape",
                            SelectOption::new("Grape").icon(tokito_ui::icons::ph::STAR),
                        );
                    };
                    let _ = Select::new("placeholder", &mut none)
                        .label("Placeholder")
                        .placeholder("Pick a fruit")
                        .show(ui, &t, list);
                    let _ = Select::new("value", &mut picked)
                        .label("Value")
                        .show(ui, &t, list);
                    let _ = Select::new("icon", &mut with_icon)
                        .label("Icon")
                        .show(ui, &t, list);
                    let _ = Select::new("small", &mut picked)
                        .label("Small")
                        .size(PickerSize::Sm)
                        .show(ui, &t, list);
                    let _ = Select::new("small-placeholder", &mut none)
                        .label("Small placeholder")
                        .placeholder("Pick")
                        .size(PickerSize::Sm)
                        .show(ui, &t, list);
                    let _ = Select::new("invalid", &mut none)
                        .label("Invalid")
                        .placeholder("Required")
                        .invalid(true)
                        .show(ui, &t, list);
                    let _ = Select::new("disabled", &mut picked)
                        .label("Disabled")
                        .disabled(true)
                        .show(ui, &t, list);
                    let _ = Select::new("narrow", &mut other)
                        .label("Narrow")
                        .placeholder("A very long placeholder that has to be cut short")
                        .width(160.0)
                        .show(ui, &t, list);
                },
                None,
            );
        h.run_steps(3);
        let disabled = h.get_by_role_and_label(Role::ComboBox, "Disabled");
        assert!(disabled.accesskit_node().data().is_disabled());
        assert!(!h
            .get_by_role_and_label(Role::ComboBox, "Value")
            .accesskit_node()
            .data()
            .is_disabled());
        assert_eq!(
            h.get_by_role_and_label(Role::ComboBox, "Value")
                .accesskit_node()
                .data()
                .value(),
            Some("Apple")
        );
        assert_eq!(
            h.get_by_role_and_label(Role::ComboBox, "Invalid")
                .accesskit_node()
                .data()
                .invalid(),
            Some(egui::accesskit::Invalid::True)
        );
        let small = h.get_by_role_and_label(Role::ComboBox, "Small").rect();
        let default = h.get_by_role_and_label(Role::ComboBox, "Value").rect();
        assert!(small.height() < default.height());
        assert!(small.height() >= 24.0 && small.width() >= 24.0);
        case.snapshot(&mut h, "overlays/select-states");
    });
}

#[test]
fn select_hover_and_focus() {
    testing::steps(|case| {
        let mut h = fruit_harness(case.tokens, None);
        h.run_steps(3);
        h.get_by_role(Role::ComboBox).hover();
        h.run_steps(3);
        case.snapshot(&mut h, "overlays/select-hover");
        h.get_by_role(Role::ComboBox).focus();
        h.run_steps(3);
        assert!(h.get_by_role(Role::ComboBox).is_focused());
        case.snapshot(&mut h, "overlays/select-focus-visible");
    });
}

#[test]
fn select_opens_on_its_selected_option_with_listbox_roles() {
    testing::steps(|case| {
        let mut h = fruit_harness(case.tokens, Some("banana"));
        h.run_steps(3);
        assert!(!expanded(&h));
        assert_eq!(options(&h), 0);
        h.get_by_role(Role::ComboBox).click();
        h.run_steps(5);
        assert!(expanded(&h));
        let combo = h.get_by_role(Role::ComboBox);
        assert_eq!(
            combo.accesskit_node().data().has_popup(),
            Some(egui::accesskit::HasPopup::Listbox)
        );
        h.get_by_role(Role::ListBox);
        assert_eq!(options(&h), 6);
        assert_eq!(highlighted(&h).as_deref(), Some("Banana"));
        assert!(h
            .get_by_role_and_label(Role::ListBoxOption, "Banana")
            .accesskit_node()
            .data()
            .is_selected()
            .unwrap_or(false));
        assert!(h
            .get_by_role_and_label(Role::ListBoxOption, "Cherry")
            .accesskit_node()
            .data()
            .is_disabled());
        h.get_by_role_and_label(Role::Group, "Fruits");
        h.get_by_role_and_label(Role::Group, "More");
        case.snapshot(&mut h, "overlays/select-open-popper-groups");
    });
}

#[test]
fn select_item_aligned_covers_the_trigger() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size([340.0, 380.0])
            .build_ui_state(
                move |ui, v: &mut Option<&'static str>| {
                    ui.add_space(120.0);
                    ui.set_width(240.0);
                    let _ = Select::new("aligned", v).label("Fruit").show(ui, &t, |s| {
                        for (k, l) in [
                            ("a", "Apple"),
                            ("b", "Banana"),
                            ("c", "Cherry"),
                            ("d", "Date"),
                        ] {
                            s.option(k, l);
                        }
                    });
                },
                Some("c"),
            );
        h.run_steps(3);
        let trigger = h.get_by_role(Role::ComboBox).rect();
        h.get_by_role(Role::ComboBox).click();
        h.run_steps(8);
        let row = h
            .get_by_role_and_label(Role::ListBoxOption, "Cherry")
            .rect();
        assert!(
            (row.center().y - trigger.center().y).abs() < 2.0,
            "the selected row {row:?} lines up with the trigger {trigger:?}"
        );
        case.snapshot(&mut h, "overlays/select-open-item-aligned");
    });
}

#[test]
fn select_keyboard_opens_moves_and_selects() {
    testing::steps(|case| {
        let mut h = fruit_harness(case.tokens, Some("banana"));
        h.run_steps(3);
        focus_trigger(&mut h);
        // Down opens on the selected option.
        press(&mut h, Key::ArrowDown);
        assert!(expanded(&h));
        assert_eq!(highlighted(&h).as_deref(), Some("Banana"));
        // Down skips the disabled Cherry; the list does not wrap.
        press(&mut h, Key::ArrowDown);
        assert_eq!(highlighted(&h).as_deref(), Some("Blueberry"));
        press(&mut h, Key::ArrowDown);
        assert_eq!(highlighted(&h).as_deref(), Some("Grape"));
        case.snapshot(&mut h, "overlays/select-keys-down");
        press(&mut h, Key::End);
        assert_eq!(highlighted(&h).as_deref(), Some("Mango"));
        press(&mut h, Key::ArrowDown);
        assert_eq!(highlighted(&h).as_deref(), Some("Mango"), "no wrap");
        case.snapshot(&mut h, "overlays/select-keys-end");
        press(&mut h, Key::Home);
        assert_eq!(highlighted(&h).as_deref(), Some("Apple"));
        press(&mut h, Key::PageDown);
        assert_eq!(highlighted(&h).as_deref(), Some("Mango"));
        press(&mut h, Key::PageUp);
        assert_eq!(highlighted(&h).as_deref(), Some("Apple"));
        press(&mut h, Key::ArrowDown);
        press(&mut h, Key::Enter);
        assert!(!expanded(&h));
        assert_eq!(h.state().value, Some("banana"));
        case.snapshot(&mut h, "overlays/select-enter-picks");
    });
}

#[test]
fn select_closed_keys_open_at_the_right_option() {
    testing::steps(|case| {
        let mut h = fruit_harness(case.tokens, Some("grape"));
        h.run_steps(3);
        focus_trigger(&mut h);
        press(&mut h, Key::ArrowUp);
        assert!(expanded(&h));
        assert_eq!(
            highlighted(&h).as_deref(),
            Some("Apple"),
            "Up starts on the first"
        );
        press(&mut h, Key::Escape);
        assert!(!expanded(&h));
        assert_eq!(h.state().value, Some("grape"), "Escape keeps the value");
        assert!(h.get_by_role(Role::ComboBox).is_focused(), "focus returns");
        press(&mut h, Key::End);
        assert_eq!(highlighted(&h).as_deref(), Some("Mango"));
        press(&mut h, Key::Escape);
        h.key_press_modifiers(Modifiers::ALT, Key::ArrowDown);
        h.run_steps(4);
        assert_eq!(
            highlighted(&h).as_deref(),
            Some("Grape"),
            "Alt+Down opens without moving"
        );
        h.key_press_modifiers(Modifiers::ALT, Key::ArrowUp);
        h.run_steps(4);
        assert!(!expanded(&h));
        assert_eq!(h.state().value, Some("grape"), "Alt+Up picks the highlight");
        case.snapshot(&mut h, "overlays/select-closed-keys");
    });
}

#[test]
fn select_typeahead_and_tab() {
    testing::steps(|case| {
        let mut h = fruit_harness(case.tokens, Some("apple"));
        h.run_steps(3);
        focus_trigger(&mut h);
        h.event(Event::Text("b".into()));
        h.run_steps(4);
        assert!(expanded(&h), "a printable character opens the list");
        assert_eq!(highlighted(&h).as_deref(), Some("Banana"));
        h.event(Event::Text("l".into()));
        h.run_steps(4);
        assert_eq!(
            highlighted(&h).as_deref(),
            Some("Blueberry"),
            "typed text extends the prefix"
        );
        case.snapshot(&mut h, "overlays/select-typeahead");
        h.key_press(Key::Tab);
        h.run_steps(4);
        assert!(!expanded(&h));
        assert_eq!(
            h.state().value,
            Some("blueberry"),
            "Tab picks the highlight"
        );
        case.snapshot(&mut h, "overlays/select-tab-picks");
    });
}

#[test]
fn select_pointer_picks_and_reports_the_reason() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size([340.0, 380.0])
            .build_ui_state(
                move |ui, s: &mut (Option<&'static str>, Option<egui::Id>, bool, bool)| {
                    ui.set_width(240.0);
                    let r = Select::new("fruit", &mut s.0)
                        .label("Fruit")
                        .position(SelectPosition::Popper)
                        .show(ui, &t, fruit_list);
                    s.2 |= r.changed;
                    s.3 |= r.closed
                        == Some(tokito_ui::components::overlays::DismissReason::ItemSelected);
                },
                (None, None, false, false),
            );
        h.run_steps(3);
        h.get_by_role(Role::ComboBox).click();
        h.run_steps(5);
        h.get_by_role_and_label(Role::ListBoxOption, "Mango")
            .click();
        h.run_steps(5);
        assert_eq!(h.state().0, Some("mango"));
        assert!(h.state().2 && h.state().3, "changed and closed by item");
        assert!(!expanded(&h));
        assert_eq!(
            h.get_by_role(Role::ComboBox)
                .accesskit_node()
                .data()
                .value(),
            Some("Mango")
        );
        case.snapshot(&mut h, "overlays/select-picked");
    });
}

#[test]
fn select_long_list_opens_scrolled_to_the_selection() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size([340.0, 420.0])
            .build_ui_state(
                move |ui, v: &mut Option<usize>| {
                    ui.set_width(240.0);
                    let _ = Select::new("zones", v)
                        .label("Time zone")
                        .search(SelectSearch::Never)
                        .show(ui, &t, |s| {
                            for i in 0..60 {
                                s.option(i, &format!("Zone {i:02}"));
                            }
                        });
                },
                Some(45),
            );
        h.run_steps(3);
        h.get_by_role(Role::ComboBox).click();
        h.run_steps(8);
        let row = h
            .get_by_role_and_label(Role::ListBoxOption, "Zone 45")
            .rect();
        assert!(
            row.top() >= 0.0 && row.bottom() <= 420.0,
            "the selected row {row:?} is scrolled on screen"
        );
        let first = h
            .get_by_role_and_label(Role::ListBoxOption, "Zone 00")
            .rect();
        assert!(
            first.bottom() <= 0.0,
            "the top of the list scrolled away: {first:?}"
        );
        case.snapshot(&mut h, "overlays/select-long-scrolled");
        h.get_by_role(Role::ComboBox).focus();
        h.run_steps(2);
        h.key_press(Key::End);
        h.run_steps(5);
        assert_eq!(highlighted(&h).as_deref(), Some("Zone 59"));
        let last = h
            .get_by_role_and_label(Role::ListBoxOption, "Zone 59")
            .rect();
        assert!(last.bottom() <= 420.0, "{last:?}");
        case.snapshot(&mut h, "overlays/select-long-end");
    });
}

#[test]
fn select_controlled_open_follows_the_flag() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size([340.0, 300.0])
            .build_ui_state(
                move |ui, s: &mut Fruit| {
                    ui.set_width(240.0);
                    let _ = Select::new("fruit", &mut s.value)
                        .label("Fruit")
                        .position(SelectPosition::Popper)
                        .open(&mut s.open)
                        .show(ui, &t, fruit_list);
                },
                Fruit {
                    value: None,
                    open: false,
                },
            );
        h.run_steps(3);
        assert!(!expanded(&h));
        h.state_mut().open = true;
        h.run_steps(5);
        assert!(expanded(&h));
        h.key_press(Key::Escape);
        h.run_steps(5);
        assert!(!h.state().open, "Escape writes false back");
        assert!(!expanded(&h));
        case.snapshot(&mut h, "overlays/select-controlled-closed");
    });
}

#[test]
fn select_legacy_keyboard_and_look() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size([340.0, 260.0])
            .build_ui_state(
                move |ui, picked: &mut usize| {
                    let labels = ["CSV", "PDF", "SVG"];
                    select(ui, &t, "legacy", labels[*picked], 200.0, |ui| {
                        for (i, label) in labels.iter().enumerate() {
                            if select_option(ui, &t, label, i == *picked) {
                                *picked = i;
                            }
                        }
                    });
                },
                1,
            );
        h.run_steps(3);
        case.snapshot(&mut h, "overlays/select-legacy-closed");
        h.get_by_role(Role::ComboBox).focus();
        h.run_steps(3);
        h.key_press(Key::ArrowDown);
        h.run_steps(4);
        assert!(expanded(&h));
        assert_eq!(highlighted(&h).as_deref(), Some("PDF"));
        h.key_press(Key::ArrowDown);
        h.run_steps(4);
        assert_eq!(highlighted(&h).as_deref(), Some("SVG"));
        case.snapshot(&mut h, "overlays/select-legacy-open");
        h.key_press(Key::Enter);
        h.run_steps(4);
        assert_eq!(*h.state(), 2, "Enter makes select_option return true");
        assert!(!expanded(&h));
        case.snapshot(&mut h, "overlays/select-legacy-picked");
    });
}

#[test]
fn select_opens_from_code_and_an_outside_press_closes_it() {
    testing::steps(|case| {
        let mut h = fruit_harness(case.tokens, Some("apple"));
        h.run_steps(3);
        set_open(&h.ctx, egui::Id::unique("fruit"), true);
        h.run_steps(5);
        assert!(expanded(&h));
        h.hover_at(egui::pos2(320.0, 360.0));
        h.event(Event::PointerButton {
            pos: egui::pos2(320.0, 360.0),
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: Modifiers::NONE,
        });
        h.run_steps(4);
        assert!(!expanded(&h));
        assert_eq!(h.state().value, Some("apple"));
        case.snapshot(&mut h, "overlays/select-outside-press");
    });
}

#[test]
fn select_inside_a_popover_closes_alone_on_escape() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size([420.0, 380.0])
            .build_ui_state(
                move |ui, v: &mut Option<&'static str>| {
                    let trigger = ui.button("Filters");
                    popover(&trigger, "filters", 260.0, |ui| {
                        ui.label("Narrow the list");
                        let _ = Select::new("inner", v)
                            .label("Fruit")
                            .position(SelectPosition::Popper)
                            .show(ui, &t, fruit_list);
                    });
                },
                None,
            );
        h.run_steps(3);
        h.get_by_label("Filters").click();
        h.run_steps(5);
        h.get_by_role(Role::ComboBox).click();
        h.run_steps(5);
        assert!(expanded(&h));
        case.snapshot(&mut h, "overlays/select-in-popover-open");
        h.key_press(Key::Escape);
        h.run_steps(5);
        assert!(
            h.query_by_role(Role::ListBox).is_none(),
            "the select closed"
        );
        h.get_by_label("Narrow the list");
        case.snapshot(&mut h, "overlays/select-in-popover-escaped");
        h.key_press(Key::Escape);
        h.run_steps(5);
        assert!(
            h.query_by_label("Narrow the list").is_none(),
            "the next Escape closes the popover"
        );
    });
}

#[test]
fn select_mirrors_under_right_to_left() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size([340.0, 300.0])
            .build_ui_state(
                move |ui, v: &mut Option<&'static str>| {
                    tokito_ui::theme::set_direction(ui.ctx(), tokito_ui::theme::Direction::Rtl);
                    ui.set_width(240.0);
                    let _ = Select::new("rtl", v)
                        .label("Fruit")
                        .position(SelectPosition::Popper)
                        .show(ui, &t, fruit_list);
                },
                Some("banana"),
            );
        h.run_steps(3);
        h.get_by_role(Role::ComboBox).click();
        h.run_steps(5);
        assert!(expanded(&h));
        let trigger = h.get_by_role(Role::ComboBox).rect();
        let row = h
            .get_by_role_and_label(Role::ListBoxOption, "Banana")
            .rect();
        assert!(
            (row.right() - trigger.right()).abs() < 12.0 && row.left() > trigger.left() - 12.0,
            "the list hangs from the start edge, which is the right one"
        );
        case.snapshot(&mut h, "overlays/select-rtl-open");
    });
}

#[test]
fn select_click_opened_list_takes_keys() {
    for t in [Tokens::dark(), Tokens::light()] {
        let mut h = fruit_harness(t, Some("apple"));
        h.run_steps(3);
        h.get_by_role(Role::ComboBox).click();
        h.run_steps(5);
        assert!(expanded(&h));
        assert_eq!(highlighted(&h).as_deref(), Some("Apple"));
        press(&mut h, Key::ArrowDown);
        assert_eq!(
            highlighted(&h).as_deref(),
            Some("Banana"),
            "an arrow key after a click moves the highlight"
        );
        press(&mut h, Key::Enter);
        assert!(!expanded(&h), "Enter after a click closes the list");
        assert_eq!(h.state().value, Some("banana"));

        let mut h = fruit_harness(t, Some("apple"));
        h.run_steps(3);
        h.get_by_role(Role::ComboBox).click();
        h.run_steps(5);
        h.event(Event::Text("m".into()));
        h.run_steps(4);
        assert_eq!(
            highlighted(&h).as_deref(),
            Some("Mango"),
            "a key typed after a click reaches the list"
        );
    }
}

const STATES: [&str; 37] = [
    "Jammu and Kashmir",
    "Himachal Pradesh",
    "Punjab",
    "Chandigarh",
    "Uttarakhand",
    "Haryana",
    "Delhi",
    "Rajasthan",
    "Uttar Pradesh",
    "Bihar",
    "Sikkim",
    "Arunachal Pradesh",
    "Nagaland",
    "Manipur",
    "Mizoram",
    "Tripura",
    "Meghalaya",
    "Assam",
    "West Bengal",
    "Jharkhand",
    "Odisha",
    "Chhattisgarh",
    "Madhya Pradesh",
    "Gujarat",
    "Dadra and Nagar Haveli and Daman and Diu",
    "Maharashtra",
    "Karnataka",
    "Goa",
    "Lakshadweep",
    "Kerala",
    "Tamil Nadu",
    "Puducherry",
    "Andaman and Nicobar",
    "Telangana",
    "Andhra Pradesh",
    "Ladakh",
    "Other Territory",
];

type Picked = Option<&'static str>;

fn state_harness(
    t: Tokens,
    value: Picked,
    search: SelectSearch,
    n: usize,
) -> Harness<'static, Picked> {
    let mut h = testing::builder(t)
        .with_size([360.0, 480.0])
        .build_ui_state(
            move |ui, v: &mut Picked| {
                ui.set_width(240.0);
                let _ = Select::new("state", v)
                    .label("State")
                    .placeholder("Pick a state")
                    .search(search)
                    .show(ui, &t, |s| {
                        for name in &STATES[..n] {
                            s.option(*name, name);
                        }
                    });
            },
            value,
        );
    h.run_steps(3);
    h
}

fn trigger<'h, S>(h: &'h Harness<'_, S>) -> egui_kittest::Node<'h> {
    h.get_by_role_and_label(Role::ComboBox, "State")
}

fn search_field<'h, S>(h: &'h Harness<'_, S>) -> egui_kittest::Node<'h> {
    h.get_by_role_and_label(Role::ComboBox, "Search")
}

fn search_highlighted<S>(h: &Harness<'_, S>) -> Option<String> {
    let active = search_field(h)
        .accesskit_node()
        .data()
        .active_descendant()?;
    h.query_all_by_role(Role::ListBoxOption)
        .find(|n| (u128::from(n.accesskit_node().id()) >> 64) as u64 == active.0)
        .and_then(|n| n.accesskit_node().label())
}

fn listed<S>(h: &Harness<'_, S>) -> Vec<String> {
    let mut rows: Vec<_> = h
        .query_all_by_role(Role::ListBoxOption)
        .map(|n| {
            (
                n.rect().top(),
                n.accesskit_node().label().unwrap_or_default(),
            )
        })
        .collect();
    rows.sort_by(|a, b| a.0.total_cmp(&b.0));
    rows.into_iter().map(|r| r.1).collect()
}

fn field_text<S>(h: &Harness<'_, S>) -> String {
    search_field(h)
        .accesskit_node()
        .data()
        .value()
        .unwrap_or_default()
        .to_owned()
}

fn state_press<S>(h: &mut Harness<'_, S>, key: Key) {
    h.key_press(key);
    h.run_steps(4);
}

fn state_type<S>(h: &mut Harness<'_, S>, text: &str) {
    h.event(Event::Text(text.into()));
    h.run_steps(4);
}

fn open_by_click<S>(h: &mut Harness<'_, S>) {
    trigger(h).click();
    h.run_steps(6);
}

#[test]
fn select_search_shows_only_past_eight_options() {
    for t in [Tokens::dark(), Tokens::light()] {
        let mut h = state_harness(t, None, SelectSearch::Auto, 8);
        open_by_click(&mut h);
        assert_eq!(h.query_all_by_role(Role::ComboBox).count(), 1);
        assert!(h.query_by_label("Search").is_none());

        let mut h = state_harness(t, None, SelectSearch::Auto, 9);
        open_by_click(&mut h);
        assert_eq!(h.query_all_by_role(Role::ComboBox).count(), 2);
        assert_eq!(options(&h), 9);
        state_type(&mut h, "a");
        assert_eq!(field_text(&h), "a", "the field takes the typed text");

        let mut h = state_harness(t, None, SelectSearch::Always, 3);
        open_by_click(&mut h);
        assert!(h.query_by_label("Search").is_some());

        let mut h = state_harness(t, None, SelectSearch::Never, 37);
        open_by_click(&mut h);
        assert!(h.query_by_label("Search").is_none());
    }
}

#[test]
fn select_search_ranks_the_best_match_first() {
    for t in [Tokens::dark(), Tokens::light()] {
        let mut h = state_harness(t, None, SelectSearch::Auto, 37);
        open_by_click(&mut h);
        state_type(&mut h, "mah");
        assert_eq!(listed(&h)[0], "Maharashtra");
        assert_eq!(search_highlighted(&h).as_deref(), Some("Maharashtra"));
        state_press(&mut h, Key::Enter);
        assert_eq!(*h.state(), Some("Maharashtra"));
        assert!(h.query_all_by_role(Role::ListBoxOption).next().is_none());
        assert!(trigger(&h).is_focused(), "focus returns to the trigger");
    }
}

#[test]
fn select_first_key_on_a_closed_searchable_select_starts_the_search() {
    for t in [Tokens::dark(), Tokens::light()] {
        let mut h = state_harness(t, None, SelectSearch::Auto, 37);
        // The option count is known after the first pass.
        trigger(&h).focus();
        h.run_steps(3);
        state_type(&mut h, "m");
        assert_eq!(field_text(&h), "m", "the opening key is not lost");
        state_type(&mut h, "a");
        state_type(&mut h, "h");
        assert_eq!(field_text(&h), "mah");
        assert_eq!(search_highlighted(&h).as_deref(), Some("Maharashtra"));
    }
}

#[test]
fn select_search_keyboard() {
    for t in [Tokens::dark(), Tokens::light()] {
        let mut h = state_harness(t, None, SelectSearch::Auto, 37);
        trigger(&h).focus();
        h.run_steps(3);
        state_press(&mut h, Key::ArrowDown);
        h.run_steps(4);
        assert!(h.query_by_label("Search").is_some(), "Down opens the list");
        state_type(&mut h, "pradesh");
        assert_eq!(
            listed(&h),
            [
                "Uttar Pradesh",
                "Madhya Pradesh",
                "Andhra Pradesh",
                "Himachal Pradesh",
                "Arunachal Pradesh"
            ]
        );
        assert_eq!(search_highlighted(&h).as_deref(), Some("Uttar Pradesh"));
        state_press(&mut h, Key::ArrowDown);
        assert_eq!(search_highlighted(&h).as_deref(), Some("Madhya Pradesh"));
        state_press(&mut h, Key::End);
        assert_eq!(search_highlighted(&h).as_deref(), Some("Arunachal Pradesh"));
        state_press(&mut h, Key::Home);
        assert_eq!(search_highlighted(&h).as_deref(), Some("Uttar Pradesh"));
        state_type(&mut h, " ");
        assert_eq!(h.state(), &None, "Space types into the query");
        assert!(h.query_by_label("Search").is_some());
        // Back to the unspaced query.
        state_press(&mut h, Key::Backspace);
        state_press(&mut h, Key::Home);
        state_press(&mut h, Key::ArrowDown);
        state_press(&mut h, Key::Enter);
        assert_eq!(*h.state(), Some("Madhya Pradesh"));
        assert!(trigger(&h).is_focused());

        state_press(&mut h, Key::ArrowDown);
        h.run_steps(4);
        assert_eq!(field_text(&h), "", "the query starts empty");
        assert_eq!(
            search_highlighted(&h).as_deref(),
            Some("Madhya Pradesh"),
            "it opens on the selection"
        );
        state_type(&mut h, "kera");
        state_press(&mut h, Key::Tab);
        assert_eq!(*h.state(), Some("Kerala"), "Tab picks the highlight");
        assert!(h.query_all_by_role(Role::ListBoxOption).next().is_none());
        assert!(trigger(&h).is_focused());

        state_press(&mut h, Key::ArrowDown);
        h.run_steps(4);
        state_type(&mut h, "goa");
        state_press(&mut h, Key::Escape);
        assert_eq!(*h.state(), Some("Kerala"), "Escape keeps the value");
        assert!(h.query_all_by_role(Role::ListBoxOption).next().is_none());
        assert!(trigger(&h).is_focused());

        state_press(&mut h, Key::ArrowDown);
        h.run_steps(4);
        state_type(&mut h, "zzz");
        state_press(&mut h, Key::Tab);
        assert_eq!(*h.state(), Some("Kerala"));
        assert!(h.query_all_by_role(Role::ListBoxOption).next().is_none());
    }
}

#[test]
fn select_search_flattens_groups_and_keeps_disabled_rows_dim() {
    for t in [Tokens::dark(), Tokens::light()] {
        let mut h = testing::builder(t)
            .with_size([340.0, 380.0])
            .build_ui_state(
                move |ui, v: &mut Picked| {
                    ui.set_width(240.0);
                    let _ = Select::new("fruit", v)
                        .label("Fruit")
                        .position(SelectPosition::Popper)
                        .search(SelectSearch::Always)
                        .show(ui, &t, fruit_list);
                },
                None,
            );
        h.run_steps(3);
        h.get_by_role(Role::ComboBox).click();
        h.run_steps(6);
        assert_eq!(h.query_all_by_role(Role::Group).count(), 2);
        h.event(Event::Text("an".into()));
        h.run_steps(4);
        assert_eq!(h.query_all_by_role(Role::Group).count(), 0);
        assert_eq!(listed(&h), ["Banana", "Mango"]);
        press_any(&mut h, Key::Backspace);
        press_any(&mut h, Key::Backspace);
        assert_eq!(h.query_all_by_role(Role::Group).count(), 2);

        h.event(Event::Text("cher".into()));
        h.run_steps(4);
        assert_eq!(listed(&h), ["Cherry"]);
        assert_eq!(
            search_highlighted_any(&h),
            None,
            "a disabled row is skipped"
        );
        press_any(&mut h, Key::Enter);
        assert_eq!(*h.state(), None);
    }
}

fn press_any<S>(h: &mut Harness<'_, S>, key: Key) {
    h.key_press(key);
    h.run_steps(4);
}

fn search_highlighted_any<S>(h: &Harness<'_, S>) -> Option<String> {
    let active = h
        .get_by_role_and_label(Role::ComboBox, "Search")
        .accesskit_node()
        .data()
        .active_descendant()?;
    h.query_all_by_role(Role::ListBoxOption)
        .find(|n| (u128::from(n.accesskit_node().id()) >> 64) as u64 == active.0)
        .and_then(|n| n.accesskit_node().label())
}

#[test]
fn select_search_empty_state_and_accessibility() {
    for t in [Tokens::dark(), Tokens::light()] {
        let mut h = state_harness(t, None, SelectSearch::Auto, 37);
        open_by_click(&mut h);
        let field = search_field(&h);
        assert_eq!(field.accesskit_node().data().role(), Role::ComboBox);
        assert_eq!(field.accesskit_node().data().is_expanded(), Some(true));
        assert!(search_highlighted(&h).is_some());
        assert_eq!(h.query_all_by_role(Role::ListBox).count(), 1);
        assert_eq!(
            trigger(&h).accesskit_node().data().is_expanded(),
            Some(true)
        );
        state_type(&mut h, "zzz");
        assert_eq!(options(&h), 0);
        assert!(h
            .query_by_role_and_label(Role::Status, "No results.")
            .is_some());
        assert!(testing::painted_text(&h)
            .iter()
            .any(|(s, _, _)| s.contains("No results.")));
        for _ in 0..3 {
            state_press(&mut h, Key::Backspace);
        }
        assert_eq!(options(&h), 37);
    }
}
