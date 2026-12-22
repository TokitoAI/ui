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
            disabled_clicks: usize,
            active_route: usize,
        }
        let mut h = testing::builder(t)
            .with_size(vec2(640.0, 380.0))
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
                                            let hr = m.item(
                                                SidebarMenuItem::new("Templates")
                                                    .icon(ph::SQUARES_FOUR)
                                                    .action(ph::PLUS, "New template")
                                                    .show_action_on_hover(true),
                                            );
                                            if hr.action_response.is_some_and(|a| a.clicked()) {
                                                st.action_clicks += 1;
                                            }
                                            let dr = m.item(
                                                SidebarMenuItem::new("Archived")
                                                    .icon(ph::ARCHIVE)
                                                    .disabled(true),
                                            );
                                            if dr.response.clicked() {
                                                st.disabled_clicks += 1;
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
                    disabled_clicks: 0,
                    active_route: 0,
                },
            );
        h.run_steps(3);
        assert_eq!(
            h.get_by_label("Sidebar navigation").accesskit_node().role(),
            egui::accesskit::Role::Navigation
        );
        assert_eq!(
            h.get_by_label("Projects")
                .accesskit_node()
                .data()
                .aria_current(),
            Some(egui::accesskit::AriaCurrent::Page)
        );
        assert!(h.get_by_label("Archived").accesskit_node().is_disabled());
        case.snapshot(&mut h, "layout/sidebar-inset-expanded");

        // Disabled item ignores clicks.
        h.get_by_label("Archived").click();
        h.run_steps(2);
        assert_eq!(h.state().disabled_clicks, 0);

        // Hover row with show_action_on_hover reveals its trailing action.
        let tpl_pos = h.get_by_label("Templates").rect().center();
        h.hover_at(tpl_pos);
        h.run_steps(2);
        case.snapshot(&mut h, "layout/sidebar-action-hover");

        // Trigger independent trailing action on Projects item.
        h.get_by_label("Project options").click();
        h.run_steps(2);
        assert_eq!(h.state().action_clicks, 1);

        // Collapse to icon rail via Ctrl+B shortcut.
        h.key_press_modifiers(Modifiers::COMMAND, Key::B);
        h.run_steps(3);
        assert!(!h.state().sb.open);
        case.snapshot(&mut h, "layout/sidebar-icon-rail");

        // Hover icon-rail button shows tooltip.
        let project_icon = h.get_by_label("Projects").rect();
        h.hover_at(project_icon.center());
        h.run_steps(
            (tokito_ui::components::overlay_tokens(&h.ctx).tooltip_delay / testing::STEP_SECONDS)
                .ceil() as usize
                + 28,
        );
        let tip = testing::ink_rect(&h, "Projects");
        assert!(tip.left() > project_icon.right());
        case.snapshot(&mut h, "layout/sidebar-icon-rail-tooltip");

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
                            ui.horizontal(|ui| {
                                let _ = sidebar_trigger(ui, &t, state);
                                let _ = text_button(
                                    ui,
                                    &t,
                                    ButtonKind::Secondary,
                                    "Outside action",
                                    t.sizes.control_sm,
                                );
                            });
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

        // Focus trigger before opening so FocusTrap captures it as return point.
        h.get_by_label("Toggle sidebar").focus();
        h.run_steps(1);
        h.key_press(Key::Enter);
        h.run_steps(3);
        assert!(h.state().open_mobile);
        assert_eq!(
            h.get_by_role_and_label(egui::accesskit::Role::Dialog, "Sidebar navigation")
                .accesskit_node()
                .role(),
            egui::accesskit::Role::Dialog
        );
        assert!(h.get_by_label("Home").accesskit_node().is_focused());
        case.snapshot(&mut h, "layout/sidebar-mobile-open");

        // Tab wraps inside the modal sheet and never escapes to Outside action.
        h.key_press(Key::Tab);
        h.run_steps(2);
        assert!(h
            .get_by_label("Close sidebar")
            .accesskit_node()
            .is_focused());
        case.snapshot(&mut h, "layout/sidebar-mobile-trap-tab");
        h.key_press(Key::Tab);
        h.run_steps(2);
        assert!(h.get_by_label("Home").accesskit_node().is_focused());
        assert!(!h
            .get_by_label("Outside action")
            .accesskit_node()
            .is_focused());

        // Escape closes the sheet and restores focus to the Toggle sidebar trigger.
        h.key_press(Key::Escape);
        h.run_steps(3);
        assert!(!h.state().open_mobile);
        assert!(h
            .get_by_label("Toggle sidebar")
            .accesskit_node()
            .is_focused());
    });
}

#[test]
fn sidebar_rail_collapsible_group_offcanvas_resizable_rtl_and_breakpoint() {
    testing::steps(|case| {
        let t = case.tokens;

        // 1. Collapsible group + sub_menu state persists across desktop <-> mobile breakpoint resize.
        let mut bh = testing::builder(t)
            .with_size(vec2(640.0, 320.0))
            .build_ui_state(
                |ui, sb: &mut SidebarState| {
                    let _ = Sidebar::new(ui, "bp_sb")
                        .collapsible(SidebarCollapsible::Offcanvas)
                        .mobile_breakpoint(480.0)
                        .show(
                            ui,
                            &t,
                            sb,
                            |s| {
                                s.content(|c| {
                                    c.collapsible_group("tools", "Tools", false, |g| {
                                        g.menu(|m| {
                                            let _ = m.item(
                                                SidebarMenuItem::new("DRC check").icon(ph::CHECK),
                                            );
                                        });
                                    });
                                    c.group(Some("Refs"), |g| {
                                        g.menu(|m| {
                                            let _ = m.sub_menu(
                                                "docs",
                                                SidebarMenuItem::new("Guides").icon(ph::BOOKS),
                                                false,
                                                |sub| {
                                                    let _ = sub.sub_item("Stackup", false, false);
                                                },
                                            );
                                        });
                                    });
                                });
                            },
                            |ui, state| {
                                let _ = sidebar_trigger(ui, &t, state);
                                ui.label("Workspace");
                            },
                        );
                },
                SidebarState::new(true),
            );
        bh.run_steps(2);
        assert!(!bh.state().is_mobile);
        assert_eq!(
            bh.get_by_role_and_label(egui::accesskit::Role::DisclosureTriangle, "Tools")
                .accesskit_node()
                .data()
                .is_expanded(),
            Some(false)
        );
        // Open both the collapsible group and the submenu on desktop.
        bh.get_by_role_and_label(egui::accesskit::Role::DisclosureTriangle, "Tools")
            .click();
        bh.run_steps(3);
        bh.get_by_role_and_label(egui::accesskit::Role::Button, "Guides")
            .click();
        bh.run_steps(3);
        assert_eq!(
            bh.get_by_role_and_label(egui::accesskit::Role::DisclosureTriangle, "Tools")
                .accesskit_node()
                .data()
                .is_expanded(),
            Some(true)
        );
        assert_eq!(
            bh.get_by_role_and_label(egui::accesskit::Role::Button, "Guides")
                .accesskit_node()
                .data()
                .is_expanded(),
            Some(true)
        );
        case.snapshot(&mut bh, "layout/sidebar-collapsible-group");

        // Resize below mobile breakpoint -> open mobile sheet -> both states MUST still be expanded.
        bh.set_size(vec2(360.0, 320.0));
        bh.run_steps(2);
        assert!(bh.state().is_mobile);
        bh.get_by_label("Toggle sidebar").click();
        bh.run_steps(3);
        assert!(bh.state().open_mobile);
        assert_eq!(
            bh.get_by_role_and_label(egui::accesskit::Role::DisclosureTriangle, "Tools")
                .accesskit_node()
                .data()
                .is_expanded(),
            Some(true)
        );
        assert_eq!(
            bh.get_by_role_and_label(egui::accesskit::Role::Button, "Guides")
                .accesskit_node()
                .data()
                .is_expanded(),
            Some(true)
        );
        // Resize back to desktop -> desktop open state + group/submenu remain preserved.
        bh.key_press(Key::Escape);
        bh.run_steps(2);
        bh.set_size(vec2(640.0, 320.0));
        bh.run_steps(3);
        assert!(!bh.state().is_mobile);
        assert!(bh.state().open);
        assert_eq!(
            bh.get_by_role_and_label(egui::accesskit::Role::DisclosureTriangle, "Tools")
                .accesskit_node()
                .data()
                .is_expanded(),
            Some(true)
        );

        // 2. rail() hover + click collapses Offcanvas sidebar completely.
        let mut rh = testing::builder(t)
            .with_size(vec2(560.0, 240.0))
            .build_ui_state(
                |ui, sb: &mut SidebarState| {
                    let mut rail_state = sb.clone();
                    let _ = Sidebar::new(ui, "rail_sb")
                        .collapsible(SidebarCollapsible::Offcanvas)
                        .mobile_breakpoint(320.0)
                        .show(
                            ui,
                            &t,
                            sb,
                            |s| {
                                s.content(|c| {
                                    c.group(Some("Nav"), |g| {
                                        g.menu(|m| {
                                            let _ = m.item(
                                                SidebarMenuItem::new("Overview")
                                                    .icon(ph::HOUSE)
                                                    .active(true),
                                            );
                                        });
                                    });
                                });
                                let _ = s.rail(&mut rail_state);
                            },
                            |ui, _| {
                                ui.label("Offcanvas main");
                            },
                        );
                },
                SidebarState::new(true),
            );
        rh.run_steps(3);
        let rail_pos = rh.get_by_label("Toggle sidebar").rect().center();
        rh.hover_at(rail_pos);
        rh.run_steps(2);
        case.snapshot(&mut rh, "layout/sidebar-rail-hover");
        rh.get_by_label("Toggle sidebar").click();
        rh.run_steps(3);
        assert!(!rh.state().open);
        case.snapshot(&mut rh, "layout/sidebar-offcanvas-collapsed");

        // 3. Resizable sidebar snapshot.
        case.render("layout/sidebar-resizable", [600.0, 240.0], |ui, t| {
            let mut sb = SidebarState::new(true);
            let _ = Sidebar::new(ui, "res_sb")
                .resizable(true)
                .mobile_breakpoint(320.0)
                .show(
                    ui,
                    t,
                    &mut sb,
                    |s| {
                        s.content(|c| {
                            c.group(Some("Resizable"), |g| {
                                g.menu(|m| {
                                    let _ = m.item(
                                        SidebarMenuItem::new("Schematics")
                                            .icon(ph::CPU)
                                            .active(true),
                                    );
                                });
                            });
                        });
                    },
                    |ui, _| {
                        ui.label("Resizable main view");
                    },
                );
        });

        // 4. RTL sidebar mirrors Left side to the right edge.
        let mut rtl_h = testing::builder(t)
            .with_size(vec2(600.0, 240.0))
            .build_ui(|ui| {
                theme::set_direction(ui.ctx(), theme::Direction::Rtl);
                let mut sb = SidebarState::new(true);
                let _ = Sidebar::new(ui, "rtl_sb")
                    .side(SidebarSide::Left)
                    .mobile_breakpoint(320.0)
                    .show(
                        ui,
                        &t,
                        &mut sb,
                        |s| {
                            s.content(|c| {
                                c.group(Some("RTL Nav"), |g| {
                                    g.menu(|m| {
                                        let _ = m.item(
                                            SidebarMenuItem::new("Boards")
                                                .icon(ph::FOLDER)
                                                .active(true),
                                        );
                                    });
                                });
                            });
                        },
                        |ui, _| {
                            ui.label("RTL Canvas");
                        },
                    );
            });
        rtl_h.run_steps(3);
        let nav_r = rtl_h.get_by_label("Boards").rect();
        let main_r = rtl_h.get_by_label("RTL Canvas").rect();
        assert!(
            nav_r.left() > main_r.right(),
            "RTL Left sidebar item ({nav_r:?}) should sit right of main ({main_r:?})"
        );
        case.snapshot(&mut rtl_h, "layout/sidebar-rtl");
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
        assert_eq!(
            h.get_by_label("Workspace bar").accesskit_node().role(),
            egui::accesskit::Role::Banner
        );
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
