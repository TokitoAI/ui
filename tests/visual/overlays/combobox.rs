use egui::{accesskit::Role, Event, Key};
use egui_kittest::{
    kittest::{NodeT, Queryable},
    Harness,
};
use tokito_ui::{
    components::{ComboItem, ComboTrigger, Combobox, PickerLabels, PickerSize},
    testing, Tokens,
};

fn highlighted<S>(h: &Harness<'_, S>) -> Option<String> {
    let active = h
        .get_by_role(Role::ComboBox)
        .accesskit_node()
        .data()
        .active_descendant()?;
    h.query_all_by_role(Role::ListBoxOption)
        .find(|n| (u128::from(n.accesskit_node().id()) >> 64) as u64 == active.0)
        .and_then(|n| n.accesskit_node().label())
}

fn labels<S>(h: &Harness<'_, S>) -> Vec<String> {
    h.query_all_by_role(Role::ListBoxOption)
        .filter_map(|n| n.accesskit_node().label())
        .collect()
}

fn expanded<S>(h: &Harness<'_, S>) -> bool {
    h.get_by_role(Role::ComboBox)
        .accesskit_node()
        .data()
        .is_expanded()
        == Some(true)
}

fn items() -> Vec<ComboItem<&'static str>> {
    vec![
        ComboItem::new("rust", "Rust").keywords(&["systems"]),
        ComboItem::new("ruby", "Ruby"),
        ComboItem::new("go", "Go").keywords(&["golang"]),
        ComboItem::new("zig", "Zig").disabled(true),
        ComboItem::new("swift", "Swift").group("Apple"),
        ComboItem::new("objc", "Objective-C").group("Apple"),
    ]
}

#[derive(Default)]
struct Single {
    value: Option<&'static str>,
    query: String,
    created: Vec<String>,
    changed: u32,
    loading: bool,
}

fn single(t: Tokens, value: Option<&'static str>, creatable: bool) -> Harness<'static, Single> {
    testing::builder(t)
        .with_size([360.0, 400.0])
        .build_ui_state(
            move |ui, s: &mut Single| {
                ui.set_width(280.0);
                let items = items();
                let mut create = None;
                let mut c = Combobox::single("lang", &mut s.value)
                    .items(&items)
                    .query(&mut s.query)
                    .label("Language")
                    .placeholder("Select language")
                    .empty_text("No language found.")
                    .loading(s.loading);
                if creatable {
                    c = c.creatable(&mut create);
                }
                let r = c.show(ui, &t);
                s.changed += u32::from(r.changed);
                if let Some(name) = r.created.or(create) {
                    s.created.push(name);
                }
            },
            Single {
                value,
                ..Single::default()
            },
        )
}

fn focus(h: &mut Harness<'_, Single>) {
    h.get_by_role(Role::ComboBox).focus();
    h.run_steps(3);
}

fn press(h: &mut Harness<'_, Single>, key: Key) {
    h.key_press(key);
    h.run_steps(4);
}

#[test]
fn combobox_closed_states() {
    testing::steps(|case| {
        let mut h = single(case.tokens, None, false);
        h.run_steps(4);
        assert!(!expanded(&h));
        assert!(h.query_by_role(Role::ListBox).is_none());
        case.snapshot(&mut h, "overlays/combobox-empty");
        let mut h = single(case.tokens, Some("go"), false);
        h.run_steps(4);
        assert_eq!(
            h.get_by_role(Role::ComboBox)
                .accesskit_node()
                .data()
                .value(),
            Some("Go")
        );
        case.snapshot(&mut h, "overlays/combobox-selected");
    });
}

#[test]
fn combobox_typing_filters_and_enter_picks() {
    testing::steps(|case| {
        let mut h = single(case.tokens, None, false);
        h.run_steps(3);
        focus(&mut h);
        h.event(Event::Text("r".into()));
        h.run_steps(5);
        assert!(expanded(&h), "typing opens the list");
        let shown = labels(&h);
        assert!(shown.contains(&"Rust".to_string()) && shown.contains(&"Ruby".to_string()));
        assert!(!shown.contains(&"Go".to_string()), "{shown:?}");
        h.get_by_role(Role::ListBox);
        assert_eq!(highlighted(&h).as_deref(), Some(shown[0].as_str()));
        case.snapshot(&mut h, "overlays/combobox-filtered");
        press(&mut h, Key::ArrowDown);
        let second = labels(&h)[1].clone();
        assert_eq!(highlighted(&h).as_deref(), Some(second.as_str()));
        press(&mut h, Key::Enter);
        assert!(!expanded(&h));
        assert_eq!(
            h.state().value,
            Some(if second == "Ruby" { "ruby" } else { "rust" })
        );
        assert_eq!(h.state().changed, 1);
        assert!(
            h.get_by_role(Role::ComboBox).is_focused(),
            "focus stays in the field"
        );
        case.snapshot(&mut h, "overlays/combobox-picked");
    });
}

#[test]
fn combobox_page_keys_move_the_highlight_and_home_end_stay_with_the_field() {
    testing::steps(|case| {
        let mut h = single(case.tokens, None, false);
        h.run_steps(3);
        focus(&mut h);
        press(&mut h, Key::ArrowDown);
        assert!(expanded(&h), "Down opens the list");
        let shown = labels(&h);
        let first = highlighted(&h).expect("the list opens with a highlight");
        assert_eq!(first, shown[0], "{shown:?}");

        press(&mut h, Key::PageDown);
        let last = shown.last().unwrap().clone();
        assert_eq!(
            highlighted(&h).as_deref(),
            Some(last.as_str()),
            "Page Down moves the highlight a page, to the end of a short list"
        );
        case.snapshot(&mut h, "overlays/combobox-page-down");

        press(&mut h, Key::PageUp);
        assert_eq!(
            highlighted(&h).as_deref(),
            Some(first.as_str()),
            "Page Up moves it back"
        );

        press(&mut h, Key::ArrowDown);
        let second = highlighted(&h);
        press(&mut h, Key::End);
        press(&mut h, Key::Home);
        assert_eq!(
            highlighted(&h),
            second,
            "Home and End stay with the text field's caret"
        );
    });
}

#[test]
fn combobox_keywords_disabled_and_groups() {
    testing::steps(|case| {
        let mut h = single(case.tokens, None, false);
        h.run_steps(3);
        focus(&mut h);
        press(&mut h, Key::ArrowDown);
        assert!(expanded(&h), "Down opens the list");
        h.get_by_role_and_label(Role::Group, "Apple");
        assert!(h
            .get_by_role_and_label(Role::ListBoxOption, "Zig")
            .accesskit_node()
            .data()
            .is_disabled());
        case.snapshot(&mut h, "overlays/combobox-open-groups");
        h.event(Event::Text("golang".into()));
        h.run_steps(5);
        assert_eq!(labels(&h), ["Go"], "a keyword matches");
    });
}

#[test]
fn combobox_empty_state_and_escape_twice_clears() {
    testing::steps(|case| {
        let mut h = single(case.tokens, None, false);
        h.run_steps(3);
        focus(&mut h);
        h.event(Event::Text("qqq".into()));
        h.run_steps(5);
        assert!(labels(&h).is_empty());
        h.get_by_role_and_label(Role::Status, "No language found.");
        case.snapshot(&mut h, "overlays/combobox-empty-state");
        press(&mut h, Key::Escape);
        assert!(!expanded(&h), "the first Escape closes");
        assert_eq!(h.state().query, "qqq");
        press(&mut h, Key::Escape);
        assert_eq!(h.state().query, "", "the second clears the text");
        assert_eq!(h.state().value, None);
    });
}

#[test]
fn combobox_loading_row() {
    testing::steps(|case| {
        let mut h = single(case.tokens, None, false);
        h.state_mut().loading = true;
        h.run_steps(3);
        focus(&mut h);
        press(&mut h, Key::ArrowDown);
        h.get_by_role_and_label(Role::ProgressIndicator, "Loading");
        case.snapshot(&mut h, "overlays/combobox-loading");
    });
}

#[test]
fn combobox_create_row_reports_the_new_text() {
    testing::steps(|case| {
        let mut h = single(case.tokens, None, true);
        h.run_steps(3);
        focus(&mut h);
        h.event(Event::Text("Elixir".into()));
        h.run_steps(5);
        let create = "Create \u{201c}Elixir\u{201d}";
        h.get_by_role_and_label(Role::ListBoxOption, create);
        case.snapshot(&mut h, "overlays/combobox-create");
        h.get_by_role_and_label(Role::ListBoxOption, create).click();
        h.run_steps(5);
        assert_eq!(h.state().created, ["Elixir"]);
        assert_eq!(h.state().value, None, "the caller adds the item");
    });
}

#[test]
fn combobox_click_and_chevron_open_and_pick() {
    testing::steps(|case| {
        let mut h = single(case.tokens, Some("rust"), false);
        h.run_steps(3);
        h.get_by_role_and_label(Role::Button, "Toggle options")
            .click();
        h.run_steps(5);
        assert!(expanded(&h));
        assert!(h
            .get_by_role_and_label(Role::ListBoxOption, "Rust")
            .accesskit_node()
            .data()
            .is_selected()
            .unwrap_or(false));
        h.get_by_role_and_label(Role::ListBoxOption, "Go").click();
        h.run_steps(5);
        assert_eq!(h.state().value, Some("go"));
        assert!(!expanded(&h));
        assert_eq!(
            h.get_by_role(Role::ComboBox)
                .accesskit_node()
                .data()
                .value(),
            Some("Go")
        );
        case.snapshot(&mut h, "overlays/combobox-chevron-picked");
    });
}

struct Multi {
    values: Vec<&'static str>,
    query: String,
    removed: Vec<&'static str>,
}

fn multi(t: Tokens) -> Harness<'static, Multi> {
    testing::builder(t)
        .with_size([360.0, 400.0])
        .build_ui_state(
            move |ui, s: &mut Multi| {
                ui.set_width(300.0);
                let items = items();
                let r = Combobox::multiple("langs", &mut s.values)
                    .items(&items)
                    .query(&mut s.query)
                    .label("Languages")
                    .placeholder("Select languages")
                    .show(ui, &t);
                if let Some(v) = r.removed {
                    s.removed.push(v);
                }
            },
            Multi {
                values: vec!["rust", "go"],
                query: String::new(),
                removed: vec![],
            },
        )
}

#[test]
fn combobox_multiple_chips_toggle_and_remove() {
    testing::steps(|case| {
        let mut h = multi(case.tokens);
        h.run_steps(4);
        h.get_by_role_and_label(Role::Button, "Remove Rust");
        h.get_by_role_and_label(Role::Button, "Remove Go");
        let x = h.get_by_role_and_label(Role::Button, "Remove Go").rect();
        assert!(
            x.width() >= 24.0 && x.height() >= 24.0,
            "24px target: {x:?}"
        );
        case.snapshot(&mut h, "overlays/combobox-multiple");
        h.get_by_role_and_label(Role::Button, "Remove Go").click();
        h.run_steps(4);
        assert_eq!(h.state().values, ["rust"]);
        assert_eq!(h.state().removed, ["go"]);
        h.get_by_role(Role::ComboBox).focus();
        h.run_steps(3);
        h.key_press(Key::ArrowDown);
        h.run_steps(4);
        assert!(h
            .get_by_role_and_label(Role::ListBoxOption, "Rust")
            .accesskit_node()
            .data()
            .is_selected()
            .unwrap_or(false));
        h.get_by_role_and_label(Role::ListBoxOption, "Ruby").click();
        h.run_steps(4);
        assert_eq!(h.state().values, ["rust", "ruby"]);
        assert!(expanded(&h), "a multiple list stays open after a pick");
        case.snapshot(&mut h, "overlays/combobox-multiple-open");
        h.get_by_role_and_label(Role::ListBoxOption, "Rust").click();
        h.run_steps(4);
        assert_eq!(
            h.state().values,
            ["ruby"],
            "picking a chosen item removes it"
        );
    });
}

#[test]
fn combobox_backspace_on_an_empty_field_removes_the_last_chip() {
    testing::steps(|case| {
        let mut h = multi(case.tokens);
        h.run_steps(3);
        h.get_by_role(Role::ComboBox).focus();
        h.run_steps(3);
        h.key_press(Key::Backspace);
        h.run_steps(4);
        assert_eq!(h.state().values, ["rust"]);
        assert_eq!(h.state().removed, ["go"]);
        case.snapshot(&mut h, "overlays/combobox-multiple-backspace");
    });
}

#[test]
fn combobox_sizes_invalid_and_disabled() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size([360.0, 420.0])
            .build_ui_state(
                move |ui, _: &mut ()| {
                    ui.set_width(280.0);
                    ui.spacing_mut().item_spacing.y = t.spacing.s3;
                    let items = items();
                    let (mut a, mut b, mut c, mut d) = (None, Some("go"), None, Some("rust"));
                    let _ = Combobox::single("default", &mut a)
                        .items(&items)
                        .label("Default")
                        .placeholder("Default size")
                        .show(ui, &t);
                    let _ = Combobox::single("small", &mut b)
                        .items(&items)
                        .label("Small")
                        .size(PickerSize::Sm)
                        .show(ui, &t);
                    let _ = Combobox::single("invalid", &mut c)
                        .items(&items)
                        .label("Invalid")
                        .placeholder("Required")
                        .invalid(true)
                        .show(ui, &t);
                    let (mut e, mut f) = (Some("go"), Some("go"));
                    let _ = Combobox::single("btn-default", &mut e)
                        .items(&items)
                        .label("Button default")
                        .trigger(ComboTrigger::Button)
                        .show(ui, &t);
                    let _ = Combobox::single("btn-small", &mut f)
                        .items(&items)
                        .label("Button small")
                        .trigger(ComboTrigger::Button)
                        .size(PickerSize::Sm)
                        .show(ui, &t);
                    let _ = Combobox::single("disabled", &mut d)
                        .items(&items)
                        .label("Disabled")
                        .disabled(true)
                        .show(ui, &t);
                },
                (),
            );
        h.run_steps(4);
        let default = h
            .get_by_role_and_label(Role::ComboBox, "Button default")
            .rect();
        let small = h
            .get_by_role_and_label(Role::ComboBox, "Button small")
            .rect();
        assert_eq!(default.height(), t.sizes.control_md);
        assert_eq!(small.height(), t.sizes.control_sm);
        assert!(
            h.get_by_role_and_label(Role::ComboBox, "Small")
                .rect()
                .height()
                >= 24.0
        );
        assert!(h
            .get_by_role_and_label(Role::ComboBox, "Disabled")
            .accesskit_node()
            .data()
            .is_disabled());
        assert_eq!(
            h.get_by_role_and_label(Role::ComboBox, "Invalid")
                .accesskit_node()
                .data()
                .invalid(),
            Some(egui::accesskit::Invalid::True)
        );
        case.snapshot(&mut h, "overlays/combobox-sizes");
    });
}

#[test]
fn combobox_button_trigger_opens_a_searchable_popover() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size([360.0, 400.0])
            .build_ui_state(
                move |ui, s: &mut Single| {
                    ui.set_width(240.0);
                    let items = items();
                    let _ = Combobox::single("btn", &mut s.value)
                        .items(&items)
                        .query(&mut s.query)
                        .label("Language")
                        .placeholder("Select language")
                        .trigger(ComboTrigger::Button)
                        .show(ui, &t);
                },
                Single::default(),
            );
        h.run_steps(4);
        case.snapshot(&mut h, "overlays/combobox-button");
        h.get_by_role_and_label(Role::ComboBox, "Language").click();
        h.run_steps(6);
        h.get_by_role_and_label(Role::ComboBox, "Select language");
        assert_eq!(labels(&h).len(), 6);
        case.snapshot(&mut h, "overlays/combobox-button-open");
        h.event(Event::Text("sw".into()));
        h.run_steps(5);
        assert_eq!(labels(&h), ["Swift"], "the search field has focus on open");
        h.key_press(Key::Enter);
        h.run_steps(5);
        assert_eq!(h.state().value, Some("swift"));
        assert!(h.query_by_role(Role::ListBox).is_none());
        case.snapshot(&mut h, "overlays/combobox-button-picked");
    });
}

#[test]
fn picker_labels_name_the_chevron_and_the_loading_row() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size([360.0, 400.0])
            .build_ui_state(
                move |ui, value: &mut Option<&'static str>| {
                    ui.set_width(280.0);
                    let items = items();
                    let mut labels = PickerLabels::default();
                    labels.loading = "Chargement".to_owned();
                    labels.toggle_options = "Basculer les options".to_owned();
                    let _ = Combobox::single("lang", value)
                        .items(&items)
                        .label("Langage")
                        .loading(true)
                        .labels(labels)
                        .show(ui, &t);
                },
                None,
            );
        h.run_steps(3);
        h.get_by_role_and_label(Role::Button, "Basculer les options")
            .click();
        h.run_steps(5);
        h.get_by_role_and_label(Role::ProgressIndicator, "Chargement");
        let painted = testing::painted_text(&h);
        assert!(painted.iter().any(|(text, _, _)| text == "Chargement"));
        assert!(
            painted.iter().all(|(text, _, _)| text != "Loading"),
            "the default is not painted"
        );
        assert!(h.query_by_label("Toggle options").is_none());
        assert!(h.query_by_label("Loading").is_none());
        case.snapshot(&mut h, "overlays/combobox-labels");
    });
}
