use egui::{accesskit::Role, Event, Key, Modifiers};
use egui_kittest::{
    kittest::{NodeT, Queryable},
    Harness,
};
use tokito_ui::{
    components::{
        command_shortcut_pressed, Command, CommandDialog, CommandItem, CommandResponse, CommandUi,
        PickerLabels,
    },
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

fn commands(c: &mut CommandUi) {
    c.group("File", |c| {
        c.item(CommandItem::new("new", "New file").shortcut("Ctrl+N"));
        c.item(CommandItem::new("open", "Open folder").shortcut("Ctrl+O"));
        c.item(CommandItem::new("save", "Save").shortcut("Ctrl+S"));
    });
    c.separator();
    c.group("Edit", |c| {
        c.item(CommandItem::new("find", "Find in files").keywords(&["search"]));
        c.item(CommandItem::new("format", "Format document").disabled(true));
        c.item(CommandItem::new("undo", "Undo"));
    });
}

#[derive(Default)]
struct State {
    query: String,
    picked: Vec<String>,
    open: bool,
}

fn inline(t: Tokens, loop_nav: bool, loading: bool) -> Harness<'static, State> {
    testing::builder(t)
        .with_size([420.0, 380.0])
        .build_ui_state(
            move |ui, s: &mut State| {
                let r: CommandResponse = Command::new("palette", &mut s.query)
                    .placeholder("Type a command or search")
                    .label("Commands")
                    .loop_navigation(loop_nav)
                    .loading(loading)
                    .width(380.0)
                    .show(ui, &t, commands);
                if let Some(k) = r.selected {
                    s.picked.push(k);
                }
            },
            State::default(),
        )
}

fn type_text(h: &mut Harness<'_, State>, text: &str) {
    h.get_by_role(Role::ComboBox).focus();
    h.run_steps(2);
    h.event(Event::Text(text.into()));
    h.run_steps(4);
}

fn press(h: &mut Harness<'_, State>, key: Key) {
    h.key_press(key);
    h.run_steps(4);
}

#[test]
fn command_inline_groups_and_roles() {
    testing::steps(|case| {
        let mut h = inline(case.tokens, false, false);
        h.run_steps(4);
        assert_eq!(
            labels(&h),
            [
                "New file",
                "Open folder",
                "Save",
                "Find in files",
                "Format document",
                "Undo"
            ]
        );
        h.get_by_role_and_label(Role::Group, "File");
        h.get_by_role_and_label(Role::Group, "Edit");
        h.get_by_role(Role::ListBox);
        assert!(h
            .get_by_role_and_label(Role::ListBoxOption, "Format document")
            .accesskit_node()
            .data()
            .is_disabled());
        let input = h.get_by_role(Role::ComboBox);
        assert_eq!(
            input.accesskit_node().data().is_expanded(),
            Some(true),
            "an inline palette is always expanded"
        );
        case.snapshot(&mut h, "overlays/command-inline");
    });
}

#[test]
fn command_filters_ranks_and_reports_the_query() {
    testing::steps(|case| {
        let mut h = inline(case.tokens, false, false);
        h.run_steps(3);
        type_text(&mut h, "fi");
        assert_eq!(h.state().query, "fi");
        let shown = labels(&h);
        assert_eq!(
            shown.first().map(String::as_str),
            Some("Find in files"),
            "a word start outranks a scattered match: {shown:?}"
        );
        assert!(!shown.contains(&"Save".to_string()));
        assert_eq!(highlighted(&h).as_deref(), Some(shown[0].as_str()));
        case.snapshot(&mut h, "overlays/command-filtered");
        h.event(Event::Text("n".into()));
        h.run_steps(4);
        assert_eq!(labels(&h)[0], "Find in files");
        // Keywords match, and the list reflows in the same frame.
        h.state_mut().query = "search".into();
        h.run_steps(4);
        assert_eq!(labels(&h), ["Find in files"]);
        case.snapshot(&mut h, "overlays/command-keyword");
    });
}

#[test]
fn command_exact_prefix_beats_substring() {
    testing::steps(|case| {
        let mut h = inline(case.tokens, false, false);
        h.run_steps(3);
        h.state_mut().query = "o".into();
        h.run_steps(4);
        let shown = labels(&h);
        let open = shown.iter().position(|l| l == "Open folder").unwrap();
        let save = shown.iter().position(|l| l == "Format document");
        assert_eq!(open, 0, "a prefix match is first: {shown:?}");
        assert!(save.is_none_or(|s| s > open));
        case.snapshot(&mut h, "overlays/command-prefix-rank");
    });
}

#[test]
fn command_arrows_skip_disabled_and_enter_selects() {
    testing::steps(|case| {
        let mut h = inline(case.tokens, false, false);
        h.run_steps(3);
        h.get_by_role(Role::ComboBox).focus();
        h.run_steps(3);
        assert_eq!(highlighted(&h).as_deref(), Some("New file"));
        press(&mut h, Key::ArrowDown);
        assert_eq!(highlighted(&h).as_deref(), Some("Open folder"));
        press(&mut h, Key::End);
        assert_eq!(highlighted(&h).as_deref(), Some("Undo"));
        press(&mut h, Key::ArrowDown);
        assert_eq!(
            highlighted(&h).as_deref(),
            Some("Undo"),
            "no loop by default"
        );
        press(&mut h, Key::ArrowUp);
        assert_eq!(
            highlighted(&h).as_deref(),
            Some("Find in files"),
            "the disabled row is skipped"
        );
        case.snapshot(&mut h, "overlays/command-highlight");
        press(&mut h, Key::Enter);
        assert_eq!(h.state().picked, ["find"]);
    });
}

#[test]
fn command_loop_navigation_wraps() {
    testing::steps(|case| {
        let mut h = inline(case.tokens, true, false);
        h.run_steps(3);
        h.get_by_role(Role::ComboBox).focus();
        h.run_steps(3);
        press(&mut h, Key::ArrowUp);
        assert_eq!(
            highlighted(&h).as_deref(),
            Some("Undo"),
            "Up from the first wraps"
        );
        press(&mut h, Key::ArrowDown);
        assert_eq!(highlighted(&h).as_deref(), Some("New file"));
        case.snapshot(&mut h, "overlays/command-loop");
    });
}

#[test]
fn command_click_selects_and_the_empty_state_announces() {
    testing::steps(|case| {
        let mut h = inline(case.tokens, false, false);
        h.run_steps(3);
        h.get_by_role_and_label(Role::ListBoxOption, "Save").click();
        h.run_steps(4);
        assert_eq!(h.state().picked, ["save"]);
        type_text(&mut h, "zzzz");
        assert!(labels(&h).is_empty());
        h.get_by_role_and_label(Role::Status, "No results.");
        assert_eq!(highlighted(&h), None);
        case.snapshot(&mut h, "overlays/command-empty");
    });
}

#[test]
fn command_loading_shows_a_busy_row() {
    testing::steps(|case| {
        let mut h = inline(case.tokens, false, true);
        h.run_steps(4);
        h.get_by_role_and_label(Role::ProgressIndicator, "Loading");
        case.snapshot(&mut h, "overlays/command-loading");
    });
}

fn dialog(t: Tokens) -> Harness<'static, State> {
    testing::builder(t)
        .with_size([640.0, 460.0])
        .build_ui_state(
            move |ui, s: &mut State| {
                ui.label("Page behind the palette");
                if command_shortcut_pressed(ui.ctx()) {
                    s.open = !s.open;
                }
                let State {
                    query,
                    picked,
                    open,
                } = s;
                let r = CommandDialog::new("cmdk", open, query)
                    .title("Command palette")
                    .placeholder("Type a command or search")
                    .show(ui.ctx(), &t, commands);
                if let Some(k) = r.selected {
                    picked.push(k);
                }
            },
            State::default(),
        )
}

#[test]
fn command_dialog_opens_on_ctrl_k_and_picks() {
    testing::steps(|case| {
        let mut h = dialog(case.tokens);
        h.run_steps(3);
        assert!(h.query_by_role(Role::Dialog).is_none());
        h.key_press_modifiers(Modifiers::COMMAND, Key::K);
        h.run_steps(8);
        assert!(h.state().open);
        let surface = h
            .get_by_role_and_label(Role::Dialog, "Command palette")
            .rect();
        // The ring is inside the card, clear of its border, not flush with it.
        let rings = testing::ring_rects(&h);
        assert!(!rings.is_empty(), "the search field shows its ring");
        for (outer, _) in rings {
            assert!(
                surface
                    .shrink(case.tokens.sizes.stroke)
                    .contains_rect(outer),
                "the ring {outer:?} touches the palette's border {surface:?}"
            );
        }
        case.snapshot(&mut h, "overlays/command-dialog-open");
        // Text reaches the field without a click: it took focus on open.
        h.event(Event::Text("sav".into()));
        h.run_steps(4);
        assert_eq!(h.state().query, "sav");
        assert_eq!(labels(&h), ["Save"]);
        case.snapshot(&mut h, "overlays/command-dialog-filtered");
        press_d(&mut h, Key::Enter);
        assert_eq!(h.state().picked, ["save"]);
        assert!(!h.state().open, "picking closes the dialog");
        h.run_steps(8);
        assert!(h.query_by_role(Role::Dialog).is_none());
        case.snapshot(&mut h, "overlays/command-dialog-picked");
    });
}

fn press_d(h: &mut Harness<'_, State>, key: Key) {
    h.key_press(key);
    h.run_steps(4);
}

#[test]
fn command_dialog_escape_clears_then_closes() {
    testing::steps(|case| {
        let mut h = dialog(case.tokens);
        h.run_steps(3);
        h.state_mut().open = true;
        h.run_steps(8);
        h.event(Event::Text("fo".into()));
        h.run_steps(4);
        assert_eq!(h.state().query, "fo");
        press_d(&mut h, Key::Escape);
        assert!(h.state().open, "the first Escape clears the query");
        assert_eq!(h.state().query, "");
        press_d(&mut h, Key::Escape);
        assert!(!h.state().open, "the second closes");
        h.run_steps(8);
        assert!(h.query_by_role(Role::Dialog).is_none());
        case.snapshot(&mut h, "overlays/command-dialog-escaped");
    });
}

#[test]
fn command_shortcut_stays_quiet_under_another_modal() {
    testing::steps(|case| {
        let mut h = dialog(case.tokens);
        h.run_steps(3);
        h.state_mut().open = true;
        h.run_steps(8);
        h.key_press_modifiers(Modifiers::COMMAND, Key::K);
        h.run_steps(6);
        assert!(
            h.state().open,
            "Ctrl+K does not toggle while the dialog is open"
        );
        case.snapshot(&mut h, "overlays/command-dialog-shortcut-quiet");
    });
}

#[test]
fn picker_labels_name_and_paint_the_command_loading_row() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size([420.0, 380.0])
            .build_ui_state(
                move |ui, query: &mut String| {
                    let mut labels = PickerLabels::default();
                    labels.loading = "Chargement".to_owned();
                    let _ = Command::new("palette", query)
                        .loading(true)
                        .labels(labels)
                        .width(380.0)
                        .show(ui, &t, commands);
                },
                String::new(),
            );
        h.run_steps(4);
        h.get_by_role_and_label(Role::ProgressIndicator, "Chargement");
        let painted = testing::painted_text(&h);
        assert!(painted.iter().any(|(text, _, _)| text == "Chargement"));
        assert!(painted.iter().all(|(text, _, _)| text != "Loading"));
        assert!(h.query_by_label("Loading").is_none());
        case.snapshot(&mut h, "overlays/command-labels");
    });
}

/// The search field zoomed to two pixels per point, cropped to its row.
fn zoomed_row(t: Tokens) -> Harness<'static, State> {
    testing::builder(t)
        .with_size([320.0, 96.0])
        .with_pixels_per_point(2.0)
        .build_ui_state(
            move |ui, s: &mut State| {
                let _ = Command::new("palette", &mut s.query)
                    .placeholder("Type a command or search")
                    .label("Commands")
                    .width(300.0)
                    .show(ui, &t, commands);
            },
            State::default(),
        )
}

/// The row of device pixels, in column `x`, where the hairline sits: the one that differs
/// most from the row above it (the first one down the image), below the card's top edge and above the list.
fn hairline_row(image: &image::RgbaImage, x: u32) -> u32 {
    (40..100)
        .rev()
        .max_by_key(|&y| {
            let (a, b) = (image.get_pixel(x, y).0, image.get_pixel(x, y - 1).0);
            (0..3).map(|c| a[c].abs_diff(b[c]) as u32).sum::<u32>()
        })
        .expect("an image with rows")
}

/// The focus ring marks the field's edge itself, so the full-width hairline under the
/// row gives way to it. Left in place, the hairline showed as a second line just below the
/// ring and poked out past its rounded corners.
#[test]
fn a_focused_search_field_has_the_ring_and_no_hairline() {
    testing::steps(|case| {
        let t = case.tokens;
        // Column 19 is inside the card's left edge and left of the ring's rounded corner.
        let x = 19;
        let mut idle = zoomed_row(t);
        idle.run_steps(3);
        let idle_image = idle.render().expect("render the idle row");
        let line = hairline_row(&idle_image, x);
        assert_ne!(
            idle_image.get_pixel(x, line),
            idle_image.get_pixel(x, line.saturating_sub(8)),
            "the idle field lost its hairline"
        );

        let mut h = zoomed_row(t);
        h.run_steps(2);
        h.get_by_role(Role::ComboBox).focus();
        h.run_steps(4);
        let image = h.render().expect("render the focused row");
        assert_eq!(
            image.get_pixel(x, line),
            image.get_pixel(x, line.saturating_sub(8)),
            "a hairline shows under the focus ring"
        );
        // The ring runs under the field, so a column through its middle changes above the hairline row.
        assert!(
            (40..line).any(|y| image.get_pixel(300, y) != idle_image.get_pixel(300, y)),
            "the focus ring is not painted"
        );
        case.snapshot(&mut h, "overlays/command-search-focused-row");
    });
}
