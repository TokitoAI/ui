//! Dropdown Menu: rows, checkbox and radio items, submenus, keyboard,
//! roles and states, RTL and the legacy menu helpers.
use egui::accesskit::{Role, Toggled};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;
use tokito_ui::components::*;
use tokito_ui::icons::ph;
use tokito_ui::menu::{menu_label, menu_note, menu_row, menu_scroll, menu_separator, MenuRow};
use tokito_ui::testing;

#[derive(Default)]
struct St {
    status_bar: bool,
    activity: CheckState,
    panel: bool,
    side: u8,
    picked: Vec<&'static str>,
    last: Option<DismissReason>,
    open: bool,
}

fn state() -> St {
    St {
        status_bar: true,
        activity: CheckState::Mixed,
        side: 1,
        ..St::default()
    }
}

/// The shadcn account menu: groups, shortcuts, submenus, checkbox and radio
/// items and a destructive row.
fn account_menu(m: &mut MenuUi<'_>, s: &mut St) {
    m.label("My account");
    m.separator();
    m.group(None, |m| {
        if m.item(MenuItem::new("Profile").icon(ph::USER).shortcut("⇧⌘P"))
            .clicked()
        {
            s.picked.push("Profile");
        }
        if m.item(
            MenuItem::new("Billing")
                .icon(ph::CREDIT_CARD)
                .shortcut("⌘B"),
        )
        .clicked()
        {
            s.picked.push("Billing");
        }
        m.item(MenuItem::new("Settings").icon(ph::GEAR).shortcut("⌘S"));
        m.item(MenuItem::new("Paste").inset(true).shortcut("⌘V"));
        m.item(MenuItem::new("Pasta").inset(true).disabled(true));
        m.item(MenuItem::new("Party").inset(true));
    });
    m.separator();
    m.group(Some("Team"), |m| {
        m.item(MenuItem::new("Team").inset(true));
        m.sub_menu(MenuItem::new("Invite users").icon(ph::USER_PLUS), |m| {
            if m.item(MenuItem::new("Email")).clicked() {
                s.picked.push("Email");
            }
            m.item(MenuItem::new("Message"));
            m.sub_menu(MenuItem::new("More…"), |m| {
                m.item(MenuItem::new("Slack"));
            });
        });
        m.item(MenuItem::new("New team").inset(true).shortcut("⌘+T"));
    });
    m.separator();
    m.checkbox_item("Status bar", &mut s.status_bar);
    m.checkbox_item_with(MenuItem::new("Activity bar"), &mut s.activity);
    m.checkbox_item_with(
        MenuItem::new("Panel").disabled(true),
        &mut CheckState::from(s.panel),
    );
    m.separator();
    m.label_inset("Panel position");
    m.radio_group(&mut s.side, |g| {
        g.item(0, "Top");
        g.item(1, "Bottom");
        g.item(2, "Right");
    });
    m.separator();
    m.item(MenuItem::new("API").disabled(true));
    m.item(
        MenuItem::new("Log out")
            .icon(ph::SIGN_OUT)
            .shortcut("⇧⌘Q")
            .variant(MenuItemVariant::Destructive),
    );
}

fn harness(t: tokito_ui::Tokens) -> Harness<'static, St> {
    harness_wide(t, 640.0)
}

fn harness_wide(t: tokito_ui::Tokens, width: f32) -> Harness<'static, St> {
    testing::builder(t)
        .with_size([width, 760.0])
        .build_ui_state(
            move |ui, s: &mut St| {
                ui.add_space(8.0);
                let layout = if tokito_ui::theme::is_rtl(ui.ctx()) {
                    egui::Layout::right_to_left(egui::Align::TOP)
                } else {
                    egui::Layout::left_to_right(egui::Align::TOP)
                };
                ui.with_layout(layout, |ui| {
                    let trigger = ui.button("Open");
                    let out =
                        DropdownMenu::new("account").show(&trigger, &t, |m| account_menu(m, s));
                    s.open = out.open;
                    if out.closed.is_some() {
                        s.last = out.closed;
                    }
                });
            },
            state(),
        )
}

fn toggled(h: &Harness<'_, St>, role: Role, label: &str) -> Option<Toggled> {
    h.get_by_role_and_label(role, label)
        .accesskit_node()
        .data()
        .toggled()
}

fn focused(h: &Harness<'_, St>, label: &str) -> bool {
    if label == "Open" {
        return h.get_by_role_and_label(Role::Button, label).is_focused();
    }
    h.get_by_label(label).is_focused()
}

/// Whether the menu row `label` has focus (a submenu surface carries its
/// trigger's name, so look the row up by role).
fn item_focused(h: &Harness<'_, St>, label: &str) -> bool {
    h.get_by_role_and_label(Role::MenuItem, label).is_focused()
}

fn open_with_click(h: &mut Harness<'_, St>) {
    h.get_by_role_and_label(Role::Button, "Open").click();
    h.run_steps(6);
}

#[test]
fn dropdown_menu_items_roles_and_states() {
    testing::steps(|case| {
        let mut h = harness(case.tokens);
        h.run_steps(3);
        case.snapshot(&mut h, "overlays/dropdown-closed");
        let trigger = h.get_by_role_and_label(Role::Button, "Open");
        assert_eq!(
            trigger.accesskit_node().data().is_expanded(),
            Some(false),
            "closed trigger reports expanded=false"
        );
        open_with_click(&mut h);
        assert!(h.state().open);
        let trigger = h.get_by_role_and_label(Role::Button, "Open");
        let data = trigger.accesskit_node().data();
        assert_eq!(data.is_expanded(), Some(true));
        assert_eq!(data.has_popup(), Some(egui::accesskit::HasPopup::Menu));
        assert_eq!(data.controls().len(), 1, "trigger controls the menu");
        h.get_by_role(Role::Menu);
        for label in ["Profile", "Billing", "Settings", "Paste", "Team", "Log out"] {
            h.get_by_role_and_label(Role::MenuItem, label);
        }
        assert!(h
            .get_by_role_and_label(Role::MenuItem, "Pasta")
            .accesskit_node()
            .data()
            .is_disabled());
        assert!(h
            .get_by_role_and_label(Role::MenuItem, "API")
            .accesskit_node()
            .data()
            .is_disabled());
        assert!(h
            .get_by_role_and_label(Role::MenuItemCheckBox, "Panel")
            .accesskit_node()
            .data()
            .is_disabled());
        assert_eq!(
            h.get_all_by_role(Role::Splitter).count(),
            5,
            "separators are splitters"
        );
        assert!(
            h.get_all_by_role(Role::Group).count() >= 1,
            "groups have a role"
        );
        assert_eq!(
            toggled(&h, Role::MenuItemCheckBox, "Status bar"),
            Some(Toggled::True)
        );
        assert_eq!(
            toggled(&h, Role::MenuItemCheckBox, "Activity bar"),
            Some(Toggled::Mixed)
        );
        assert_eq!(
            toggled(&h, Role::MenuItemCheckBox, "Panel"),
            Some(Toggled::False)
        );
        assert_eq!(
            toggled(&h, Role::MenuItemRadio, "Bottom"),
            Some(Toggled::True)
        );
        assert_eq!(
            toggled(&h, Role::MenuItemRadio, "Top"),
            Some(Toggled::False)
        );
        assert!(h.query_by_role(Role::RadioGroup).is_some());
        let sub = h.get_by_role_and_label(Role::MenuItem, "Invite users");
        let data = sub.accesskit_node().data();
        assert_eq!(data.has_popup(), Some(egui::accesskit::HasPopup::Menu));
        assert_eq!(data.is_expanded(), Some(false));
        case.snapshot(&mut h, "overlays/dropdown-open");
    });
}

#[test]
fn dropdown_menu_checkbox_and_radio_items_toggle_and_close() {
    testing::steps(|case| {
        let mut h = harness(case.tokens);
        h.run_steps(3);
        open_with_click(&mut h);
        h.get_by_label("Status bar").click();
        h.run_steps(6);
        assert!(!h.state().status_bar, "click flips the checkbox");
        assert!(!h.state().open, "choosing an item closes the menu");
        assert_eq!(h.state().last, Some(DismissReason::ItemSelected));
        assert!(focused(&h, "Open"), "focus returns to the trigger");
        open_with_click(&mut h);
        assert_eq!(
            toggled(&h, Role::MenuItemCheckBox, "Status bar"),
            Some(Toggled::False)
        );
        case.snapshot(&mut h, "overlays/dropdown-checkbox-off");
        h.get_by_label("Activity bar").click();
        h.run_steps(6);
        assert_eq!(h.state().activity, CheckState::On, "mixed turns on");
        open_with_click(&mut h);
        h.get_by_label("Right").click();
        h.run_steps(6);
        assert_eq!(h.state().side, 2);
        open_with_click(&mut h);
        assert_eq!(
            toggled(&h, Role::MenuItemRadio, "Right"),
            Some(Toggled::True)
        );
        assert_eq!(
            toggled(&h, Role::MenuItemRadio, "Bottom"),
            Some(Toggled::False)
        );
        case.snapshot(&mut h, "overlays/dropdown-radio-right");
    });
}

#[test]
fn dropdown_menu_keyboard_follows_the_menu_button_pattern() {
    testing::steps(|case| {
        let mut h = harness(case.tokens);
        h.run_steps(3);
        h.get_by_role_and_label(Role::Button, "Open").focus();
        h.run_steps(2);
        h.key_press(egui::Key::Enter);
        h.run_steps(6);
        assert!(h.state().open, "Enter opens");
        assert!(focused(&h, "Profile"), "and focuses the first item");
        h.key_press(egui::Key::ArrowDown);
        h.run_steps(3);
        assert!(focused(&h, "Billing"));
        h.key_press(egui::Key::ArrowUp);
        h.key_press(egui::Key::ArrowUp);
        h.run_steps(3);
        assert!(focused(&h, "Log out"), "Up wraps to the last item");
        h.key_press(egui::Key::ArrowDown);
        h.run_steps(3);
        assert!(focused(&h, "Profile"), "Down wraps to the first");
        h.key_press(egui::Key::End);
        h.run_steps(3);
        assert!(focused(&h, "Log out"), "End");
        h.key_press(egui::Key::Home);
        h.run_steps(3);
        assert!(focused(&h, "Profile"), "Home");
        h.event(egui::Event::Text("p".into()));
        h.run_steps(2);
        h.event(egui::Event::Text("a".into()));
        h.run_steps(3);
        assert!(focused(&h, "Paste"), "typeahead 'pa' jumps to Paste");
        h.key_press(egui::Key::ArrowDown);
        h.run_steps(3);
        assert!(
            focused(&h, "Party"),
            "the disabled Pasta is skipped by roving"
        );
        case.snapshot(&mut h, "overlays/dropdown-keyboard-focus");
        h.key_press(egui::Key::Space);
        h.run_steps(6);
        assert!(!h.state().open, "Space activates and closes");
        h.get_by_role_and_label(Role::Button, "Open").focus();
        h.run_steps(2);
        h.key_press(egui::Key::ArrowUp);
        h.run_steps(6);
        assert!(focused(&h, "Log out"), "Up on the trigger focuses the last");
        h.key_press(egui::Key::Escape);
        h.run_steps(6);
        assert!(!h.state().open);
        assert_eq!(h.state().last, Some(DismissReason::Escape));
        assert!(focused(&h, "Open"), "Escape returns focus to the trigger");
        h.key_press(egui::Key::ArrowDown);
        h.run_steps(6);
        assert!(focused(&h, "Profile"), "Down on the trigger opens");
        h.key_press(egui::Key::Tab);
        h.run_steps(6);
        assert!(!h.state().open, "Tab closes the menu");
        assert!(h.query_by_label("Profile").is_none());
        case.snapshot(&mut h, "overlays/dropdown-tab-closed");
    });
}

#[test]
fn dropdown_menu_pointer_outside_closes_it() {
    testing::steps(|case| {
        let mut h = harness(case.tokens);
        h.run_steps(3);
        open_with_click(&mut h);
        assert!(h.state().open);
        let far = egui::pos2(440.0, 700.0);
        h.hover_at(far);
        h.event(egui::Event::PointerButton {
            pos: far,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: egui::Modifiers::NONE,
        });
        h.run_steps(2);
        h.event(egui::Event::PointerButton {
            pos: far,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        });
        h.run_steps(6);
        assert!(!h.state().open);
        assert_eq!(h.state().last, Some(DismissReason::PointerOutside));
        case.snapshot(&mut h, "overlays/dropdown-outside-closed");
    });
}

#[test]
fn dropdown_menu_clicking_its_trigger_again_closes_it() {
    testing::steps(|case| {
        let mut h = harness(case.tokens);
        h.run_steps(3);
        open_with_click(&mut h);
        assert!(h.state().open);
        h.get_by_role_and_label(Role::Button, "Open").click();
        h.run_steps(8);
        assert!(!h.state().open, "a second click on the trigger closes");
        case.snapshot(&mut h, "overlays/dropdown-trigger-toggled-closed");
    });
}

#[test]
fn dropdown_submenu_opens_with_arrows_and_closes_with_escape() {
    testing::steps(|case| {
        let mut h = harness(case.tokens);
        h.run_steps(3);
        h.get_by_role_and_label(Role::Button, "Open").focus();
        h.run_steps(2);
        h.key_press(egui::Key::ArrowDown);
        h.run_steps(6);
        h.event(egui::Event::Text("i".into()));
        h.run_steps(3);
        assert!(focused(&h, "Invite users"));
        h.key_press(egui::Key::ArrowRight);
        h.run_steps(8);
        assert!(
            h.query_by_label("Email").is_some(),
            "Right opens the submenu"
        );
        assert!(focused(&h, "Email"), "and focuses its first item");
        assert_eq!(
            h.get_by_role_and_label(Role::MenuItem, "Invite users")
                .accesskit_node()
                .data()
                .is_expanded(),
            Some(true)
        );
        let trigger = h.get_by_role_and_label(Role::MenuItem, "Invite users");
        let submenu = h.get_by_role_and_label(Role::Menu, "Invite users");
        assert_eq!(
            trigger
                .accesskit_node()
                .controls()
                .map(|node| node.id())
                .collect::<Vec<_>>(),
            &[submenu.accesskit_node().id()]
        );
        case.snapshot(&mut h, "overlays/dropdown-submenu-open");
        h.key_press(egui::Key::ArrowDown);
        h.key_press(egui::Key::ArrowDown);
        h.run_steps(3);
        assert!(focused(&h, "More…"));
        h.key_press(egui::Key::ArrowRight);
        h.run_steps(8);
        assert!(focused(&h, "Slack"), "a submenu of a submenu opens");
        case.snapshot(&mut h, "overlays/dropdown-submenu-nested");
        h.key_press(egui::Key::Escape);
        h.run_steps(6);
        assert!(
            h.query_by_label("Slack").is_none(),
            "Escape closes only the top"
        );
        assert!(h.query_by_label("Email").is_some());
        assert!(focused(&h, "More…"), "and focuses its trigger");
        h.key_press(egui::Key::ArrowLeft);
        h.run_steps(6);
        assert!(
            h.query_by_label("Email").is_none(),
            "Left closes the submenu"
        );
        assert!(focused(&h, "Invite users"));
        assert!(h.state().open, "the parent menu stays open");
        h.key_press(egui::Key::ArrowRight);
        h.run_steps(8);
        h.get_by_label("Email").click();
        h.run_steps(8);
        assert_eq!(h.state().picked, vec!["Email"]);
        assert!(
            !h.state().open,
            "choosing a submenu item closes the whole chain"
        );
        assert!(focused(&h, "Open"));
        case.snapshot(&mut h, "overlays/dropdown-submenu-chosen");
    });
}

#[test]
fn dropdown_submenu_opens_on_hover_and_switches_rows() {
    testing::steps(|case| {
        let mut h = harness(case.tokens);
        h.run_steps(3);
        open_with_click(&mut h);
        let trigger = h
            .get_by_role_and_label(Role::MenuItem, "Invite users")
            .rect()
            .center();
        h.hover_at(trigger - egui::vec2(20.0, 0.0));
        h.run_steps(2);
        h.hover_at(trigger);
        h.run_steps(8);
        assert!(
            h.query_by_label("Email").is_some(),
            "hover opens the submenu"
        );
        case.snapshot(&mut h, "overlays/dropdown-submenu-hover");
        let other = h.get_by_label("Billing").rect().center();
        h.hover_at(other);
        h.run_steps(2);
        h.hover_at(other + egui::vec2(0.0, 1.0));
        h.run_steps(8);
        assert!(
            h.query_by_label("Email").is_none(),
            "moving onto another row closes it"
        );
    });
}

/// A submenu that hover opened leaves Up/Down to its parent menu: focus moves
/// to the next parent row and the submenu closes (APG menu pattern).
#[test]
fn arrows_on_a_hover_opened_submenu_trigger_stay_in_the_parent_menu() {
    testing::steps(|case| {
        let mut h = harness(case.tokens);
        h.run_steps(3);
        open_with_click(&mut h);
        let trigger = h
            .get_by_role_and_label(Role::MenuItem, "Invite users")
            .rect()
            .center();
        h.hover_at(trigger - egui::vec2(20.0, 0.0));
        h.run_steps(2);
        h.hover_at(trigger);
        h.run_steps(8);
        assert!(
            h.query_by_label("Email").is_some(),
            "hover opened the submenu"
        );
        assert!(
            item_focused(&h, "Invite users"),
            "hover focused the parent row"
        );
        h.key_press(egui::Key::ArrowDown);
        h.run_steps(8);
        assert!(
            item_focused(&h, "New team"),
            "Down moved within the parent menu"
        );
        assert!(
            h.query_by_role_and_label(Role::MenuItem, "Email").is_none(),
            "focus left the submenu's row, so the submenu closed"
        );
        case.snapshot(&mut h, "overlays/dropdown-submenu-hover-arrow-down");
        h.key_press(egui::Key::ArrowUp);
        h.run_steps(8);
        assert!(
            item_focused(&h, "Invite users"),
            "Up moved back within the parent menu"
        );
    });
}

#[test]
fn dropdown_menu_rtl_mirrors_rows_and_submenu_keys() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = harness_wide(t, 640.0);
        tokito_ui::theme::set_direction(&h.ctx, tokito_ui::theme::Direction::Rtl);
        h.run_steps(3);
        h.get_by_role_and_label(Role::Button, "Open").focus();
        h.run_steps(2);
        h.key_press(egui::Key::ArrowDown);
        h.run_steps(6);
        h.event(egui::Event::Text("i".into()));
        h.run_steps(3);
        h.key_press(egui::Key::ArrowRight);
        h.run_steps(4);
        assert!(
            h.query_by_label("Email").is_none(),
            "Right does not open a submenu under RTL"
        );
        h.key_press(egui::Key::ArrowLeft);
        h.run_steps(8);
        assert!(focused(&h, "Email"), "Left opens it");
        let parent = h
            .get_by_role_and_label(Role::MenuItem, "Invite users")
            .rect();
        let sub = h.get_by_label("Email").rect();
        assert!(
            sub.right() <= parent.left() + 1.0,
            "the submenu opens on the left"
        );
        case.snapshot(&mut h, "overlays/dropdown-rtl-submenu");
        h.key_press(egui::Key::ArrowRight);
        h.run_steps(6);
        assert!(
            h.query_by_label("Email").is_none(),
            "Right closes it under RTL"
        );
    });
}

#[test]
fn dropdown_menu_scrolls_long_lists_and_shows_notes() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size([420.0, 460.0])
            .build_ui(move |ui| {
                let trigger = ui.button("Timezone");
                let _ = DropdownMenu::new("zones").show(&trigger, &t, |m| {
                    m.label("Timezones");
                    m.scroll("zone_scroll", |m| {
                        for i in 0..30 {
                            m.item(MenuItem::new(&format!("UTC+{i:02}:00")));
                        }
                    });
                    m.separator();
                    m.note("Times follow your device clock.");
                });
            });
        h.run_steps(3);
        h.get_by_role_and_label(Role::Button, "Timezone").click();
        h.run_steps(8);
        assert!(h.query_by_label("UTC+00:00").is_some());
        assert!(
            h.query_by_label("UTC+29:00").is_none()
                || h.get_by_label("UTC+29:00").rect().top() > 400.0,
            "later rows scroll"
        );
        case.snapshot(&mut h, "overlays/dropdown-scrolling");
    });
}

#[test]
fn dropdown_menu_widths() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size([520.0, 260.0])
            .build_ui(move |ui| {
                ui.horizontal(|ui| {
                    for (name, width) in [
                        ("auto", MenuWidth::Auto),
                        ("px", MenuWidth::Px(180.0)),
                        ("anchor", MenuWidth::MatchAnchor),
                    ] {
                        let trigger = ui.button(format!("Width {name}"));
                        let _ = DropdownMenu::new(("w", name))
                            .width(width)
                            .default_open(name == "px")
                            .show(&trigger, &t, |m| {
                                m.item(MenuItem::new("One"));
                                m.item(MenuItem::new("Two"));
                            });
                    }
                });
            });
        h.run_steps(8);
        let one = h.get_by_label("One").rect();
        assert!(
            (one.width() - (180.0 - 10.0)).abs() < 1.0,
            "Px(180) is 180 wide in all"
        );
        case.snapshot(&mut h, "overlays/dropdown-width-px");
    });
}

#[test]
fn legacy_menus_keep_their_looks_and_roles() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size([420.0, 520.0])
            .build_ui(move |ui| {
                let trigger = ui.button("Legacy");
                popup_menu(&trigger, &t, "legacy", |ui| {
                    menu_label(ui, &t, "Organization");
                    menu_row(ui, &t, MenuRow::new("Acme").mark("Acme").checked(true));
                    menu_row(ui, &t, MenuRow::new("Settings").icon(ph::GEAR).hint("⌘,"));
                    menu_row(ui, &t, MenuRow::new("Aligned").indent(true));
                    menu_row(
                        ui,
                        &t,
                        MenuRow::new("412 credits left").hint_ink(t.colors.muted_foreground),
                    );
                    menu_row(
                        ui,
                        &t,
                        MenuRow::new("Activating").hint("…").hint_spinner(true),
                    );
                    menu_row(ui, &t, MenuRow::new("Shortcut only").interactive(false));
                    menu_row(ui, &t, MenuRow::new("Disabled").disabled(true));
                    menu_row(
                        ui,
                        &t,
                        MenuRow::new("Delete").icon(ph::TRASH).destructive(true),
                    );
                    menu_row(ui, &t, MenuRow::new("More").submenu(true));
                    menu_separator(ui, &t);
                    menu_note(ui, &t, "Rows are read from the previous frame.");
                    menu_scroll(ui, &t, "legacy_scroll", |ui| {
                        menu_row(ui, &t, MenuRow::new("Scrolled"));
                    });
                });
            });
        h.run_steps(3);
        h.get_by_role_and_label(Role::Button, "Legacy").click();
        h.run_steps(8);
        h.get_by_role_and_label(Role::MenuItem, "Settings");
        assert!(h
            .get_by_role_and_label(Role::MenuItem, "Disabled")
            .accesskit_node()
            .data()
            .is_disabled());
        assert_eq!(
            h.get_by_role_and_label(Role::Button, "Legacy")
                .accesskit_node()
                .data()
                .has_popup(),
            Some(egui::accesskit::HasPopup::Menu)
        );
        case.snapshot(&mut h, "overlays/legacy-menu-rows");
        h.get_by_label("Settings").click();
        h.run_steps(6);
        assert!(
            h.query_by_label("Settings").is_none(),
            "a click closes a legacy popup"
        );
    });
}

#[test]
fn menu_labels_name_every_separator_including_a_submenus() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size([420.0, 420.0])
            .build_ui(move |ui| {
                let trigger = ui.button("Account");
                let mut labels = MenuLabels::default();
                labels.separator = "Séparateur".to_owned();
                let _ = DropdownMenu::new("acct")
                    .labels(labels)
                    .show(&trigger, &t, |m| {
                        m.item(MenuItem::new("Profile"));
                        m.separator();
                        m.group(None, |m| {
                            m.item(MenuItem::new("Billing"));
                            m.separator();
                            m.item(MenuItem::new("Invoices"));
                        });
                        m.scroll("rows", |m| {
                            m.item(MenuItem::new("Scrolled"));
                            m.separator();
                            m.item(MenuItem::new("Archived"));
                        });
                        m.sub_menu(MenuItem::new("Invite"), |m| {
                            m.item(MenuItem::new("Email"));
                            m.separator();
                            m.item(MenuItem::new("Phone"));
                        });
                    });
            });
        h.run_steps(3);
        h.get_by_role_and_label(Role::Button, "Account").click();
        h.run_steps(8);
        h.get_by_role_and_label(Role::MenuItem, "Invite").click();
        h.run_steps(8);
        h.get_by_role_and_label(Role::MenuItem, "Email");
        let named = h
            .get_all_by_role_and_label(Role::Splitter, "Séparateur")
            .count();
        assert_eq!(named, 4, "top level, group, scroll and submenu");
        assert!(
            h.query_all_by_role_and_label(Role::Splitter, "Separator")
                .next()
                .is_none(),
            "no separator keeps the default name"
        );
        case.snapshot(&mut h, "overlays/dropdown-labels");
    });
}
