use egui::{vec2, Key, Modifiers};
use egui_kittest::kittest::{NodeT, Queryable};
use tokito_ui::{components::*, icons::ph, testing, theme};

#[test]
fn sidebar_desktop_variants_and_icon_rail() {
    testing::steps(|case| {
        let t = case.tokens;

        struct SState {
            sb: SidebarState,
            action_clicks: usize,
            active_route: usize,
        }
        let mut h = testing::builder(t)
            .with_size(vec2(640.0, 340.0))
            .build_ui_state(
                |ui, st: &mut SState| {
                    let _ = Sidebar::new(ui, "desk_sb")
                        .collapsible(SidebarCollapsible::Icon)
                        .variant(SidebarVariant::Inset)
                        .mobile_breakpoint(400.0)
                        .show(
                            ui,
                            &t,
                            &mut st.sb,
                            |sb| {
                                let icon_only = sb.is_icon_collapsed();
                                sb.header(|ui| {
                                    if !icon_only {
                                        ui.strong("Tokito Studio");
                                    }
                                });
                                sb.content(|content| {
                                    content.group(Some("Workspace"), |g| {
                                        if let Some(ar) = g.group_action(ph::PLUS, "New workspace")
                                        {
                                            if ar.clicked() {
                                                st.action_clicks += 1;
                                            }
                                        }
                                        g.menu(|m| {
                                            let r = m.item(
                                                SidebarMenuItem::new("Projects")
                                                    .icon(ph::FOLDER)
                                                    .active(st.active_route == 0)
                                                    .badge("5")
                                                    .action(ph::DOTS_THREE, "Project options"),
                                            );
                                            if r.action_response.is_some_and(|a| a.clicked()) {
                                                st.action_clicks += 1;
                                            } else if r.response.clicked() {
                                                st.active_route = 0;
                                            }
                                            let _ = m.sub_menu(
                                                "libs",
                                                SidebarMenuItem::new("Libraries")
                                                    .icon(ph::BOOKS)
                                                    .active(st.active_route == 1),
                                                true,
                                                |sub| {
                                                    if sub
                                                        .sub_item(
                                                            "Symbols",
                                                            st.active_route == 1,
                                                            false,
                                                        )
                                                        .clicked()
                                                    {
                                                        st.active_route = 1;
                                                    }
                                                    let _ = sub.sub_item("Footprints", false, true);
                                                },
                                            );
                                        });
                                    });
                                });
                                sb.footer(|ui| {
                                    if !icon_only {
                                        ui.label("v1.0");
                                    }
                                });
                            },
                            |ui, sb_state| {
                                ui.horizontal(|ui| {
                                    let _ = sidebar_trigger(ui, &t, sb_state);
                                    ui.label("Inset canvas");
                                });
                            },
                        );
                },
                SState {
                    sb: SidebarState::new(true),
                    action_clicks: 0,
                    active_route: 0,
                },
            );
        h.run_steps(3);
        h.get_by_label("Sidebar navigation");
        assert_eq!(
            h.get_by_label("Projects")
                .accesskit_node()
                .data()
                .aria_current(),
            Some(egui::accesskit::AriaCurrent::Page)
        );
        case.snapshot(&mut h, "layout/sidebar-inset-expanded");

        // Trigger independent trailing action on Projects item.
        h.get_by_label("Project options").click();
        h.run_steps(2);
        assert_eq!(h.state().action_clicks, 1);

        // Collapse to icon rail via Ctrl+B shortcut.
        h.key_press_modifiers(Modifiers::COMMAND, Key::B);
        h.run_steps(3);
        assert!(!h.state().sb.open);
        case.snapshot(&mut h, "layout/sidebar-icon-rail");

        // Floating variant on Right side.
        case.render("layout/sidebar-floating-right", [640.0, 260.0], |ui, t| {
            let mut sb = SidebarState::new(true);
            let _ = Sidebar::new(ui, "float_sb")
                .side(SidebarSide::Right)
                .variant(SidebarVariant::Floating)
                .mobile_breakpoint(400.0)
                .show(
                    ui,
                    t,
                    &mut sb,
                    |s| {
                        s.content(|c| {
                            c.group(Some("Inspector"), |g| {
                                g.menu(|m| {
                                    let _ = m.item(
                                        SidebarMenuItem::new("Properties")
                                            .icon(ph::SLIDERS_HORIZONTAL)
                                            .active(true),
                                    );
                                });
                            });
                        });
                    },
                    |ui, _| {
                        ui.label("Main editor view");
                    },
                );
        });
    });
}

#[test]
fn sidebar_mobile_sheet_and_focus_trap() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size(vec2(360.0, 320.0))
            .build_ui_state(
                |ui, sb: &mut SidebarState| {
                    let _ = Sidebar::new(ui, "mob_sb").mobile_breakpoint(500.0).show(
                        ui,
                        &t,
                        sb,
                        |s| {
                            s.content(|c| {
                                c.group(Some("Menu"), |g| {
                                    g.menu(|m| {
                                        let _ = m.item(
                                            SidebarMenuItem::new("Home")
                                                .icon(ph::HOUSE)
                                                .active(true),
                                        );
                                    });
                                });
                            });
                        },
                        |ui, state| {
                            let _ = sidebar_trigger(ui, &t, state);
                            ui.label("Narrow viewport content");
                        },
                    );
                },
                SidebarState::new(true),
            );
        h.run_steps(2);
        assert!(h.state().is_mobile);
        assert!(!h.state().open_mobile);
        case.snapshot(&mut h, "layout/sidebar-mobile-closed");

        h.get_by_label("Toggle sidebar").click();
        h.run_steps(3);
        assert!(h.state().open_mobile);
        assert_eq!(
            h.get_by_label("Sidebar navigation").accesskit_node().role(),
            egui::accesskit::Role::Dialog
        );
        case.snapshot(&mut h, "layout/sidebar-mobile-open");

        h.key_press(Key::Escape);
        h.run_steps(3);
        assert!(!h.state().open_mobile);
    });
}

#[test]
fn app_header_and_editable_title() {
    testing::steps(|case| {
        let t = case.tokens;

        struct HState {
            title: String,
            editing: bool,
            committed: usize,
            cancelled: usize,
        }
        let mut h = testing::builder(t)
            .with_size(vec2(520.0, 120.0))
            .build_ui_state(
                |ui, st: &mut HState| {
                    let _ = AppHeader::new(ui, "app_hdr", "Workspace bar")
                        .bordered(true)
                        .show(
                            ui,
                            &t,
                            |ui| {
                                ui.label("Files");
                            },
                            |ui| {
                                let r = editable_title(
                                    ui,
                                    &t,
                                    "doc_name",
                                    &mut st.title,
                                    &mut st.editing,
                                    220.0,
                                    "Document",
                                );
                                if r.committed {
                                    st.committed += 1;
                                }
                                if r.cancelled {
                                    st.cancelled += 1;
                                }
                            },
                            |ui| {
                                let _ = text_button(
                                    ui,
                                    &t,
                                    ButtonKind::Primary,
                                    "Save",
                                    t.sizes.control_sm,
                                );
                            },
                        );
                },
                HState {
                    title: "Power rev A".to_owned(),
                    editing: false,
                    committed: 0,
                    cancelled: 0,
                },
            );
        h.run_steps(2);
        h.get_by_label("Workspace bar");
        case.snapshot(&mut h, "layout/app-header-rest");

        h.get_by_label("Rename Document: Power rev A").click();
        h.run_steps(2);
        assert!(h.state().editing);
        case.snapshot(&mut h, "layout/app-header-editing");

        h.key_press(Key::Escape);
        h.run_steps(2);
        assert!(!h.state().editing);
        assert_eq!(h.state().cancelled, 1);

        // RTL AppHeader check.
        let mut rh = testing::builder(t)
            .with_size(vec2(480.0, 90.0))
            .build_ui(|ui| {
                theme::set_direction(ui.ctx(), theme::Direction::Rtl);
                let _ = AppHeader::new(ui, "rtl_hdr", "RTL bar")
                    .bordered(true)
                    .show(
                        ui,
                        &t,
                        |ui| {
                            ui.label("Start");
                        },
                        |ui| {
                            ui.label("Centre");
                        },
                        |ui| {
                            let _ = text_button(
                                ui,
                                &t,
                                ButtonKind::Secondary,
                                "End",
                                t.sizes.control_sm,
                            );
                        },
                    );
            });
        rh.run_steps(3);
        assert!(rh.get_by_label("Start").rect().left() > rh.get_by_label("End").rect().right());
        case.snapshot(&mut rh, "layout/app-header-rtl");
    });
}
