//! Conversation rows, sidebar, the AI helper rail, the help button and the
//! CAD tool rail.
#![allow(unused_must_use)]
use egui::accesskit::Role;
use egui::Key;
use egui_kittest::kittest::{NodeT, Queryable};
use tokito_ui::components::paint_phosphor_glyph;
use tokito_ui::{icons::ph, studio::*, testing, Tokens};

#[test]
fn thread_rows_every_state() {
    testing::steps(|case| {
        case.render("studio/thread-rows", [360.0, 560.0], |ui, t| {
            let rows = [
                ThreadRowOptions::new("Power budget")
                    .preview("Regulator for the 12 V rail")
                    .time("2m"),
                ThreadRowOptions::new("Selected thread")
                    .preview("The open conversation")
                    .time("1h")
                    .selected(true),
                ThreadRowOptions::new("Workshop")
                    .preview("Across every design")
                    .workshop(true),
                ThreadRowOptions::new("Unread reply")
                    .preview("A new answer is waiting")
                    .time("now")
                    .unread(true),
                ThreadRowOptions::new("Running now")
                    .preview("Checking availability")
                    .busy(true),
                ThreadRowOptions::new("Disabled thread")
                    .preview("Not available")
                    .disabled(true),
                ThreadRowOptions::new(
                    "A very long conversation title that has to be cut somewhere",
                )
                .preview("An equally long preview line that is truncated at the edge of the row")
                .time("3d"),
            ];
            for (i, row) in rows.into_iter().enumerate() {
                thread_row_with(ui, t, ("row", i), row);
                ui.add_space(t.spacing.s1);
            }
        });
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size([320.0, 250.0])
            .build_ui_state(
                move |ui, (opened, menu): &mut (Vec<String>, u32)| {
                    thread_list(ui, &t, "list", "Conversations", |list| {
                        for name in ["Alpha", "Beta", "Gamma"] {
                            let r = list.row(
                                ThreadRowOptions::new(name)
                                    .preview("preview")
                                    .selected(name == "Beta")
                                    .actions(|ui| {
                                        if ui.button("…").clicked() {
                                            *menu += 1;
                                        }
                                    }),
                            );
                            if r.response.clicked() {
                                opened.push(name.to_owned());
                            }
                        }
                    });
                },
                (Vec::new(), 0),
            );
        h.run_steps(4);
        h.get_by_role_and_label(Role::List, "Conversations");
        let beta = h.get_by_label("Beta");
        assert_eq!(
            beta.accesskit_node().data().aria_current(),
            Some(egui::accesskit::AriaCurrent::True)
        );
        assert_eq!(beta.accesskit_node().data().position_in_set(), Some(2));
        assert_eq!(beta.accesskit_node().data().size_of_set(), Some(3));
        h.get_by_label("Beta").focus();
        h.run_steps(2);
        h.key_press(Key::ArrowDown);
        h.run_steps(3);
        assert!(
            h.get_by_label("Gamma").is_focused(),
            "Down moves focus, it does not open"
        );
        assert!(h.state().0.is_empty());
        testing::assert_all_visible(&h, &["Alpha", "Beta", "Gamma"]);
        case.snapshot(&mut h, "studio/thread-list-focus-moved");
        h.key_press(Key::Enter);
        h.run_steps(3);
        assert_eq!(h.state().0, ["Gamma"]);
    });
}

#[test]
fn sidebar_with_rows_collapsed_rail_and_actions() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size([300.0, 260.0])
            .build_ui_state(
                move |ui, acts: &mut Vec<String>| {
                    let out = conversation_sidebar_with(
                        ui,
                        &t,
                        "sb",
                        ConversationSidebarOptions::new(),
                        |ui| {
                            thread_list(ui, &t, "l", "Threads", |list| {
                                list.row(
                                    ThreadRowOptions::new("Power budget")
                                        .preview("12 V")
                                        .selected(true),
                                );
                                list.row(ThreadRowOptions::new("Connectors").preview("USB-C"));
                            });
                            tokito_ui::components::sidebar_divider(ui, &t);
                            thread_list(ui, &t, "w", "Workshop", |list| {
                                list.row(ThreadRowOptions::new("Workshop").workshop(true));
                            });
                        },
                    );
                    if let Some(a) = out.action {
                        acts.push(format!("{a:?}"));
                    }
                },
                Vec::new(),
            );
        h.run_steps(4);
        h.get_by_role_and_label(Role::Navigation, "Conversations");
        case.snapshot(&mut h, "studio/sidebar-expanded");
        h.get_by_label("New conversation").click();
        h.get_by_label("Collapse sidebar").click();
        h.run_steps(3);
        assert_eq!(h.state(), &["NewConversation", "Collapse"]);
        let mut rail = testing::builder(t).with_size([80.0, 120.0]).build_ui_state(
            move |ui, acts: &mut Vec<String>| {
                if let Some(a) =
                    conversation_sidebar_rail(ui, &t, "rail", ConversationSidebarOptions::new())
                {
                    acts.push(format!("{a:?}"));
                }
            },
            Vec::new(),
        );
        rail.run_steps(3);
        let b = rail.get_by_label("Show conversations");
        assert_eq!(b.accesskit_node().data().is_expanded(), Some(false));
        case.snapshot(&mut rail, "studio/sidebar-rail");
        rail.get_by_label("Show conversations").click();
        rail.run_steps(2);
        assert_eq!(rail.state(), &["Expand"]);
        let mut empty = testing::builder(t)
            .with_size([300.0, 140.0])
            .build_ui(move |ui| {
                conversation_sidebar(ui, &t, |ui| {
                    ui.label("No conversations yet");
                });
            });
        empty.run_steps(3);
        case.snapshot(&mut empty, "studio/sidebar-empty");
    });
}

#[test]
fn ai_helper_rail_states_and_names() {
    testing::steps(|case| {
        let t = case.tokens;
        for (name, state) in [
            ("collapsed", AiHelperRailState::CollapsedGlyph),
            ("expanded", AiHelperRailState::Expanded),
        ] {
            let mut h = testing::builder(t)
                .with_size([300.0, 380.0])
                .build_ui_state(
                    move |ui, (composer, acts): &mut (ChatComposerState, Vec<String>)| {
                        if let Some(a) = ai_helper_rail(
                            ui,
                            &t,
                            state,
                            &["Add a regulator", "Check the BOM"],
                            composer,
                        ) {
                            acts.push(format!("{a:?}"));
                        }
                    },
                    (ChatComposerState::default(), Vec::new()),
                );
            h.run_steps(3);
            h.get_by_role_and_label(Role::Complementary, "AI Helper");
            if state == AiHelperRailState::CollapsedGlyph {
                assert_eq!(
                    h.get_by_label("Open AI helper")
                        .accesskit_node()
                        .data()
                        .is_expanded(),
                    Some(false)
                );
            } else {
                assert_eq!(
                    h.get_by_label("Collapse AI helper")
                        .accesskit_node()
                        .data()
                        .is_expanded(),
                    Some(true)
                );
                h.get_by_label("Close AI helper");
            }
            case.snapshot(&mut h, &format!("studio/ai-rail-{name}"));
        }
        let mut streaming = testing::builder(t)
            .with_size([300.0, 380.0])
            .build_ui_state(
                move |ui, composer: &mut ChatComposerState| {
                    let _ = ai_helper_rail(
                        ui,
                        &t,
                        AiHelperRailState::Expanded,
                        &["Add a regulator"],
                        composer,
                    );
                },
                {
                    let mut c = ChatComposerState::default();
                    c.streaming = true;
                    c
                },
            );
        streaming.run_steps(3);
        streaming.get_by_label("Stop");
        case.snapshot(&mut streaming, "studio/ai-rail-streaming");
    });
}

#[test]
fn help_button_names_focus_and_anchoring() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t).with_size([120.0, 80.0]).build_ui_state(
            move |ui, n: &mut u32| {
                if floating_help_button(ui, &t).clicked() {
                    *n += 1;
                }
            },
            0,
        );
        h.run_steps(3);
        case.snapshot(&mut h, "studio/help-rest");
        h.get_by_role_and_label(Role::Button, "Help").focus();
        h.run_steps(2);
        case.snapshot(&mut h, "studio/help-focused");
        h.key_press(Key::Enter);
        h.run_steps(2);
        assert_eq!(*h.state(), 1);
        let mut anchored = testing::builder(t)
            .with_size([240.0, 160.0])
            .build_ui(move |ui| {
                floating_help_button_anchored(ui.ctx(), &t, "help");
            });
        anchored.run_steps(3);
        let right = anchored.get_by_label("Help").rect();
        assert!(right.right() > 200.0, "bottom right: {right:?}");
        case.snapshot(&mut anchored, "studio/help-anchored");
        let mut rtl = testing::builder(t)
            .with_size([240.0, 160.0])
            .build_ui(move |ui| {
                tokito_ui::theme::set_direction(ui.ctx(), tokito_ui::theme::Direction::Rtl);
                floating_help_button_anchored(ui.ctx(), &t, "help");
            });
        rtl.run_steps(3);
        assert!(
            rtl.get_by_label("Help").rect().left() < 40.0,
            "mirrors under RTL"
        );
        case.snapshot(&mut rtl, "studio/help-anchored-rtl");
    });
}

fn tool_grid(ui: &mut egui::Ui, t: &Tokens) {
    for variant in [CadToolVariant::Default, CadToolVariant::Outline] {
        ui.horizontal(|ui| {
            for (i, size) in [CadToolSize::Sm, CadToolSize::Md, CadToolSize::Lg]
                .into_iter()
                .enumerate()
            {
                for (j, (selected, disabled)) in [(false, false), (true, false), (false, true)]
                    .into_iter()
                    .enumerate()
                {
                    cad_tool_button_with(
                        ui,
                        t,
                        (variant as u8, i, j),
                        CadToolButtonOptions::new("Wire")
                            .variant(variant)
                            .size(size)
                            .selected(selected)
                            .disabled(disabled),
                        paint_phosphor_glyph(ph::PEN_NIB),
                    );
                }
            }
        });
    }
}

#[test]
fn cad_tool_buttons_variants_sizes_states_and_the_rail() {
    testing::steps(|case| {
        case.render("studio/cad-tool-grid", [440.0, 120.0], |ui, t| {
            tool_grid(ui, t)
        });
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size([120.0, 260.0])
            .build_ui_state(
                move |ui, picked: &mut Vec<&'static str>| {
                    cad_tool_rail(
                        ui,
                        &t,
                        "rail",
                        "Schematic tools",
                        tokito_ui::keyboard::Axis::Vertical,
                        |rail| {
                            for (name, key, glyph) in [
                                ("Select", "Q", ph::CURSOR),
                                ("Wire", "W", ph::PEN_NIB),
                                ("Net label", "N", ph::TAG),
                            ] {
                                let r = rail.button(
                                    CadToolButtonOptions::new(name)
                                        .shortcut(key)
                                        .variant(CadToolVariant::Outline)
                                        .selected(name == "Select"),
                                    paint_phosphor_glyph(glyph),
                                );
                                if r.clicked() {
                                    picked.push(name);
                                }
                            }
                        },
                    );
                },
                Vec::new(),
            );
        h.run_steps(4);
        h.get_by_role_and_label(Role::Toolbar, "Schematic tools");
        let select = h.get_by_role_and_label(Role::Button, "Select");
        assert_eq!(
            select.accesskit_node().data().toggled(),
            Some(egui::accesskit::Toggled::True)
        );
        assert_eq!(
            h.get_by_role_and_label(Role::Button, "Wire")
                .accesskit_node()
                .data()
                .keyboard_shortcut(),
            Some("W")
        );
        h.get_by_role_and_label(Role::Button, "Select").focus();
        h.run_steps(2);
        case.snapshot(&mut h, "studio/cad-rail-focus-tooltip");
        h.key_press(Key::ArrowDown);
        h.run_steps(3);
        assert!(h.get_by_role_and_label(Role::Button, "Wire").is_focused());
        h.key_press(Key::Enter);
        h.run_steps(2);
        assert_eq!(h.state(), &["Wire"]);
        case.snapshot(&mut h, "studio/cad-rail-after-keys");
        // A legacy call still gets a name from its tooltip.
        let mut legacy = testing::builder(t)
            .with_size([120.0, 80.0])
            .build_ui(move |ui| {
                cad_tool_button(
                    ui,
                    &t,
                    38.0,
                    false,
                    "Place part",
                    paint_phosphor_glyph(ph::PLUS),
                );
            });
        legacy.run_steps(3);
        legacy.get_by_role_and_label(Role::Button, "Place part");
    });
}
