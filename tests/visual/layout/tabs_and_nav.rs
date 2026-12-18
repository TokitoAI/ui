use egui::{vec2, Key};
use egui_kittest::kittest::{NodeT, Queryable};
use tokito_ui::{components::*, icons::ph, testing, theme};

fn clear_focus<S>(h: &mut egui_kittest::Harness<'_, S>) {
    h.ctx.memory_mut(|m| {
        if let Some(fid) = m.focused() {
            m.surrender_focus(fid);
        }
    });
    h.run_steps(2);
}

#[test]
fn tabs_variants_orientation_and_roving() {
    testing::steps(|case| {
        let t = case.tokens;

        // Static grid: Default / Line / Pill variants + Sm / Default / Lg + Vertical (unclipped).
        case.render("layout/tabs-matrix", [640.0, 540.0], |ui, t| {
            let defs = [
                TabDef::new("a", "Overview").icon(ph::HOUSE),
                TabDef::new("b", "BOM").badge("4"),
                TabDef::new("c", "Locked").disabled(true),
            ];
            let mut active = "a".to_owned();
            let _ = Tabs::new(ui, "tm_def")
                .variant(TabsVariant::Default)
                .size(TabsSize::Sm)
                .show(ui, t, &defs, &mut active, |ui, id| {
                    ui.label(format!("Default Sm panel: {id}"));
                });
            ui.add_space(t.spacing.s3);
            let _ = Tabs::new(ui, "tm_line")
                .variant(TabsVariant::Line)
                .size(TabsSize::Default)
                .show(ui, t, &defs, &mut active, |ui, id| {
                    ui.label(format!("Line panel: {id}"));
                });
            ui.add_space(t.spacing.s3);
            let _ = Tabs::new(ui, "tm_pill")
                .variant(TabsVariant::Pill)
                .size(TabsSize::Lg)
                .show(ui, t, &defs, &mut active, |ui, id| {
                    ui.label(format!("Pill Lg panel: {id}"));
                });
            ui.add_space(t.spacing.s3);
            let mut v_active = "b".to_owned();
            let _ = Tabs::new(ui, "tm_vert")
                .orientation(TabsOrientation::Vertical)
                .variant(TabsVariant::Line)
                .show(ui, t, &defs, &mut v_active, |ui, id| {
                    ui.label(format!("Vertical panel: {id}"));
                });
        });

        // Interactive roving focus: ArrowRight wraps past disabled tab; Home/End jump; Manual requires Enter.
        struct TState {
            active: String,
        }
        let mut h = testing::builder(t)
            .with_size(vec2(460.0, 140.0))
            .build_ui_state(
                |ui, st: &mut TState| {
                    let defs = [
                        TabDef::new("one", "General"),
                        TabDef::new("two", "Routing"),
                        TabDef::new("three", "Disabled").disabled(true),
                        TabDef::new("four", "Export"),
                    ];
                    let _ = Tabs::new(ui, "roving_tabs")
                        .accessible_label("Settings sections")
                        .show(ui, &t, &defs, &mut st.active, |ui, id| {
                            ui.label(format!("Showing {id}"));
                        });
                },
                TState {
                    active: "one".to_owned(),
                },
            );
        h.run_steps(2);
        h.get_by_label("Settings sections");
        let panel = h.get_by_role(egui::accesskit::Role::TabPanel);
        assert_eq!(
            panel.accesskit_node().role(),
            egui::accesskit::Role::TabPanel
        );
        assert_eq!(
            h.get_by_role_and_label(egui::accesskit::Role::Tab, "General")
                .accesskit_node()
                .role(),
            egui::accesskit::Role::Tab
        );
        assert_eq!(
            h.get_by_role_and_label(egui::accesskit::Role::Tab, "General")
                .accesskit_node()
                .is_selected(),
            Some(true)
        );
        assert!(h
            .get_by_role_and_label(egui::accesskit::Role::Tab, "Disabled")
            .accesskit_node()
            .is_disabled());

        // Focus, hover, pressed, and disabled per-state snapshots on Tabs.
        let tabs_rest_img = h.render().expect("tabs rest frame");
        h.get_by_role_and_label(egui::accesskit::Role::Tab, "General")
            .focus();
        h.run_steps(2);
        assert!(
            testing::stroke_colours(&h).contains(&t.colors.ring),
            "focused tab must render focus ring"
        );
        let tabs_focus_img = h.render().expect("tabs focus frame");
        case.snapshot(&mut h, "layout/tabs-focus");

        clear_focus(&mut h);
        let routing_pos = h
            .get_by_role_and_label(egui::accesskit::Role::Tab, "Routing")
            .rect()
            .center();
        h.hover_at(routing_pos);
        h.run_steps(2);
        assert!(
            !testing::stroke_colours(&h).contains(&t.colors.ring),
            "tabs hover snapshot must not carry a leftover focus ring"
        );
        let tabs_hover_img = h.render().expect("tabs hover frame");
        assert_ne!(
            tabs_hover_img.as_raw(),
            tabs_focus_img.as_raw(),
            "tabs hover must differ from focus"
        );
        assert_ne!(
            tabs_hover_img.as_raw(),
            tabs_rest_img.as_raw(),
            "tabs hover must render visible hover styling"
        );
        case.snapshot(&mut h, "layout/tabs-hover");

        h.event(egui::Event::PointerButton {
            pos: routing_pos,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: egui::Modifiers::NONE,
        });
        h.run_steps(2);
        let tabs_pressed_img = h.render().expect("tabs pressed frame");
        assert_ne!(
            tabs_pressed_img.as_raw(),
            tabs_hover_img.as_raw(),
            "tabs pressed must differ from hover"
        );
        case.snapshot(&mut h, "layout/tabs-pressed");
        h.event(egui::Event::PointerButton {
            pos: routing_pos,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        });
        h.run_steps(2);
        assert_eq!(h.state().active, "two");

        // Reset back to General and verify keyboard roving (ArrowRight skips Disabled).
        h.get_by_role_and_label(egui::accesskit::Role::Tab, "General")
            .click();
        h.run_steps(2);
        h.get_by_role_and_label(egui::accesskit::Role::Tab, "General")
            .focus();
        h.run_steps(2);
        h.key_press(Key::ArrowRight);
        h.run_steps(2);
        assert_eq!(h.state().active, "two");
        // Next ArrowRight skips Disabled and lands on Export.
        h.key_press(Key::ArrowRight);
        h.run_steps(2);
        assert_eq!(h.state().active, "four");
        case.snapshot(&mut h, "layout/tabs-roving-active");

        h.key_press(Key::Home);
        h.run_steps(2);
        assert_eq!(h.state().active, "one");
        h.key_press(Key::End);
        h.run_steps(2);
        assert_eq!(h.state().active, "four");

        // Disabled tab ignores clicks; dedicated disabled tabs snapshot.
        h.get_by_role_and_label(egui::accesskit::Role::Tab, "Disabled")
            .click();
        h.run_steps(2);
        assert_eq!(h.state().active, "four");
        let mut dh = testing::builder(t)
            .with_size(vec2(380.0, 120.0))
            .build_ui_state(
                |ui, active: &mut String| {
                    let defs = [
                        TabDef::new("a", "Active"),
                        TabDef::new("b", "Unavailable").disabled(true),
                    ];
                    let _ = Tabs::new(ui, "dis_tabs").show(ui, &t, &defs, active, |ui, id| {
                        ui.label(format!("Panel {id}"));
                    });
                },
                "a".to_owned(),
            );
        dh.run_steps(2);
        assert!(dh
            .get_by_role_and_label(egui::accesskit::Role::Tab, "Unavailable")
            .accesskit_node()
            .is_disabled());
        dh.get_by_role_and_label(egui::accesskit::Role::Tab, "Unavailable")
            .click();
        dh.run_steps(2);
        assert_eq!(dh.state().as_str(), "a");
        case.snapshot(&mut dh, "layout/tabs-disabled");

        // Manual activation: ArrowRight moves focus without changing active tab until Enter.
        let mut mh = testing::builder(t)
            .with_size(vec2(460.0, 140.0))
            .build_ui_state(
                |ui, active: &mut String| {
                    let defs = [
                        TabDef::new("one", "General"),
                        TabDef::new("two", "Routing"),
                        TabDef::new("three", "Export"),
                    ];
                    let _ = Tabs::new(ui, "manual_tabs")
                        .activation(TabsActivation::Manual)
                        .show(ui, &t, &defs, active, |ui, id| {
                            ui.label(format!("Manual panel {id}"));
                        });
                },
                "one".to_owned(),
            );
        mh.run_steps(2);
        mh.get_by_role_and_label(egui::accesskit::Role::Tab, "General")
            .focus();
        mh.run_steps(2);
        mh.key_press(Key::ArrowRight);
        mh.run_steps(2);
        assert_eq!(mh.state().as_str(), "one");
        assert!(mh
            .get_by_role_and_label(egui::accesskit::Role::Tab, "Routing")
            .accesskit_node()
            .is_focused());
        case.snapshot(&mut mh, "layout/tabs-manual-focused");
        mh.key_press(Key::Enter);
        mh.run_steps(2);
        assert_eq!(mh.state().as_str(), "two");
        case.snapshot(&mut mh, "layout/tabs-manual-activated");

        // Vertical arrow keys + Home/End + TabPanel role.
        let mut vh = testing::builder(t)
            .with_size(vec2(460.0, 180.0))
            .build_ui_state(
                |ui, active: &mut String| {
                    let defs = [
                        TabDef::new("one", "General"),
                        TabDef::new("two", "Routing"),
                        TabDef::new("three", "Export"),
                    ];
                    let _ = Tabs::new(ui, "vert_tabs")
                        .orientation(TabsOrientation::Vertical)
                        .variant(TabsVariant::Line)
                        .show(ui, &t, &defs, active, |ui, id| {
                            ui.label(format!("Vertical body {id}"));
                        });
                },
                "one".to_owned(),
            );
        vh.run_steps(2);
        assert_eq!(
            vh.get_by_role(egui::accesskit::Role::TabPanel)
                .accesskit_node()
                .role(),
            egui::accesskit::Role::TabPanel
        );
        vh.get_by_role_and_label(egui::accesskit::Role::Tab, "General")
            .focus();
        vh.run_steps(2);
        vh.key_press(Key::ArrowDown);
        vh.run_steps(2);
        assert_eq!(vh.state().as_str(), "two");
        vh.key_press(Key::End);
        vh.run_steps(2);
        assert_eq!(vh.state().as_str(), "three");
        vh.key_press(Key::ArrowUp);
        vh.run_steps(2);
        assert_eq!(vh.state().as_str(), "two");
        case.snapshot(&mut vh, "layout/tabs-vertical-active");

        // RTL tabs: inline-start sits right, ArrowLeft advances forward.
        let mut rh = testing::builder(t)
            .with_size(vec2(460.0, 200.0))
            .build_ui_state(
                |ui, active: &mut String| {
                    theme::set_direction(ui.ctx(), theme::Direction::Rtl);
                    let defs = [
                        TabDef::new("one", "First"),
                        TabDef::new("two", "Second"),
                        TabDef::new("three", "Third"),
                    ];
                    let _ = Tabs::new(ui, "rtl_tabs").show(ui, &t, &defs, active, |ui, id| {
                        ui.label(format!("RTL {id}"));
                    });
                },
                "one".to_owned(),
            );
        rh.run_steps(3);
        let first_r = rh
            .get_by_role_and_label(egui::accesskit::Role::Tab, "First")
            .rect();
        let third_r = rh
            .get_by_role_and_label(egui::accesskit::Role::Tab, "Third")
            .rect();
        assert!(first_r.left() > third_r.right());
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(460.0, 200.0));
        assert!(
            screen.contains_rect(first_r) && screen.contains_rect(third_r),
            "the RTL strip lies inside the viewport: {third_r:?} .. {first_r:?}"
        );
        assert!(
            (first_r.right() - (screen.right() - 8.0)).abs() <= 12.0,
            "the RTL strip ends at the container's right edge: {first_r:?}"
        );
        rh.get_by_role_and_label(egui::accesskit::Role::Tab, "First")
            .focus();
        rh.run_steps(2);
        rh.key_press(Key::ArrowLeft);
        rh.run_steps(2);
        assert_eq!(rh.state().as_str(), "two");
        case.snapshot(&mut rh, "layout/tabs-rtl");
    });
}

#[test]
fn breadcrumb_ellipsis_popup_and_rtl() {
    testing::steps(|case| {
        let t = case.tokens;

        #[derive(Default)]
        struct BState {
            last_clicked: Option<usize>,
        }
        let mut h = testing::builder(t)
            .with_size(vec2(440.0, 200.0))
            .build_ui_state(
                |ui, st: &mut BState| {
                    let items = [
                        BreadcrumbItem::new("Projects").icon(ph::FOLDER),
                        BreadcrumbItem::new("Hardware"),
                        BreadcrumbItem::new("Power"),
                        BreadcrumbItem::new("Regulators"),
                        BreadcrumbItem::new("Buck rev C"),
                    ];
                    let r1 = Breadcrumb::new(ui, "bc_full")
                        .separator(BreadcrumbSeparator::Slash)
                        .show(ui, &t, &items[..3]);
                    let _ = r1.clicked;
                    ui.add_space(t.spacing.s2);
                    let r2 = Breadcrumb::new(ui, "bc_ellip")
                        .max_items(3)
                        .show(ui, &t, &items);
                    if let Some(idx) = r2.clicked {
                        st.last_clicked = Some(idx);
                    }
                },
                BState::default(),
            );
        h.run_steps(2);
        let ellip = h.get_by_label("More breadcrumb items");
        assert!(ellip.rect().height() >= 24.0 && ellip.rect().width() >= 24.0);
        assert_eq!(
            h.get_by_label("Buck rev C")
                .accesskit_node()
                .data()
                .aria_current(),
            Some(egui::accesskit::AriaCurrent::Page)
        );
        case.snapshot(&mut h, "layout/breadcrumb-ellipsis-closed");

        // Hover state on breadcrumb link.
        let hw_pos = h
            .get_by_role_and_label(egui::accesskit::Role::Link, "Hardware")
            .rect()
            .center();
        h.hover_at(hw_pos);
        h.run_steps(2);
        case.snapshot(&mut h, "layout/breadcrumb-hover");

        // Open ellipsis popup.
        h.get_by_label("More breadcrumb items").click();
        h.run_steps(2);
        assert_eq!(
            h.get_by_label("More breadcrumb items")
                .accesskit_node()
                .data()
                .is_expanded(),
            Some(true)
        );
        case.snapshot(&mut h, "layout/breadcrumb-ellipsis-open");

        // Click a collapsed item inside the popup.
        h.get_by_role_and_label(egui::accesskit::Role::MenuItem, "Power")
            .click();
        h.run_steps(2);
        assert_eq!(h.state().last_clicked, Some(2));

        // RTL breadcrumb check.
        let mut rh = testing::builder(t)
            .with_size(vec2(380.0, 80.0))
            .build_ui(|ui| {
                theme::set_direction(ui.ctx(), theme::Direction::Rtl);
                let items = [
                    BreadcrumbItem::new("Root"),
                    BreadcrumbItem::new("Subfolder"),
                    BreadcrumbItem::new("Board"),
                ];
                let _ = Breadcrumb::new(ui, "bc_rtl").show(ui, &t, &items);
            });
        rh.run_steps(3);
        assert!(rh.get_by_label("Root").rect().left() > rh.get_by_label("Board").rect().right());
        case.snapshot(&mut rh, "layout/breadcrumb-rtl");
    });
}

#[test]
fn pagination_full_compact_and_edges() {
    testing::steps(|case| {
        let t = case.tokens;

        struct PState {
            page: usize,
            compact_page: usize,
            disabled_page: usize,
        }
        let mut h = testing::builder(t)
            .with_size(vec2(580.0, 180.0))
            .build_ui_state(
                |ui, st: &mut PState| {
                    let _ = Pagination::new(ui, "pg_full")
                        .accessible_label("Full pagination")
                        .show_edges(true)
                        .show(ui, &t, &mut st.page, 10);
                    ui.add_space(t.spacing.s2);
                    let _ = Pagination::new(ui, "pg_compact")
                        .accessible_label("Compact pagination")
                        .variant(PaginationVariant::Compact)
                        .size(PaginationSize::Sm)
                        .show(ui, &t, &mut st.compact_page, 10);
                    ui.add_space(t.spacing.s2);
                    let _ = Pagination::new(ui, "pg_disabled")
                        .disabled(true)
                        .accessible_label("Disabled pagination")
                        .show(ui, &t, &mut st.disabled_page, 5);
                },
                PState {
                    page: 1,
                    compact_page: 2,
                    disabled_page: 1,
                },
            );
        h.run_steps(2);
        assert!(h.get_by_label("First page").accesskit_node().is_disabled());
        assert_eq!(
            h.get_by_label("Full pagination")
                .get_by_label("Page 1")
                .accesskit_node()
                .data()
                .aria_current(),
            Some(egui::accesskit::AriaCurrent::Page)
        );
        case.snapshot(&mut h, "layout/pagination-page1");

        // Advance full pagination to page 5 via page link (compact stays independent at 2).
        h.get_by_label("Full pagination")
            .get_by_label("Page 5")
            .click();
        h.run_steps(2);
        assert_eq!(h.state().page, 5);
        assert_eq!(h.state().compact_page, 2);
        assert_eq!(
            h.get_by_label("Full pagination")
                .get_by_label("Page 5")
                .accesskit_node()
                .data()
                .aria_current(),
            Some(egui::accesskit::AriaCurrent::Page)
        );
        case.snapshot(&mut h, "layout/pagination-page5");

        // Advance compact pagination independently via Next page.
        h.get_by_label("Compact pagination")
            .get_by_label("Next page")
            .click();
        h.run_steps(2);
        assert_eq!(h.state().compact_page, 3);
        assert_eq!(h.state().page, 5);
        case.snapshot(&mut h, "layout/pagination-compact-next");

        // Disabled pagination ignores clicks on Next and page links.
        h.get_by_label("Disabled pagination")
            .get_by_label("Next page")
            .click();
        h.get_by_label("Disabled pagination")
            .get_by_label("Page 2")
            .click();
        h.run_steps(2);
        assert_eq!(h.state().disabled_page, 1);
        case.snapshot(&mut h, "layout/pagination-disabled-after-click");
    });
}

#[test]
fn nav_item_variants_and_states() {
    testing::steps(|case| {
        let t = case.tokens;

        #[derive(Default)]
        struct NState {
            disabled_clicks: usize,
        }
        let mut h = testing::builder(t)
            .with_size(vec2(300.0, 260.0))
            .build_ui_state(
                |ui, st: &mut NState| {
                    let _ = NavItem::new("General")
                        .icon(ph::GEAR_SIX)
                        .size(NavItemSize::Sm)
                        .selected(true)
                        .show(ui, &t);
                    let _ = NavItem::new("Plan & billing")
                        .icon(ph::CREDIT_CARD)
                        .variant(NavItemVariant::Accent)
                        .badge("Pro")
                        .dot(t.colors.warning, Some("Action required"))
                        .selected(true)
                        .show(ui, &t);
                    if NavItem::new("Archived")
                        .icon(ph::ARCHIVE)
                        .size(NavItemSize::Lg)
                        .disabled(true)
                        .show(ui, &t)
                        .clicked()
                    {
                        st.disabled_clicks += 1;
                    }
                    let _ = nav_item(ui, &t, "Legacy nav", false);
                },
                NState::default(),
            );
        h.run_steps(2);
        assert_eq!(
            h.get_by_label("General")
                .accesskit_node()
                .data()
                .aria_current(),
            Some(egui::accesskit::AriaCurrent::Page)
        );
        assert!(h.get_by_label("Archived").accesskit_node().is_disabled());
        assert!(h.get_by_label("General").rect().height() >= 24.0);
        let nav_rest_img = h.render().expect("nav-item rest frame");
        h.key_press(Key::Tab);
        h.run_steps(2);
        assert!(
            testing::stroke_colours(&h).contains(&t.colors.ring),
            "focused nav-item must render focus ring"
        );
        let nav_focus_img = h.render().expect("nav-item focus frame");
        case.snapshot(&mut h, "layout/nav-item-matrix-focus");

        clear_focus(&mut h);
        let legacy_pos = h.get_by_label("Legacy nav").rect().center();
        h.hover_at(legacy_pos);
        h.run_steps(2);
        assert!(
            !testing::stroke_colours(&h).contains(&t.colors.ring),
            "nav-item hover snapshot must not carry a leftover focus ring"
        );
        let nav_hover_img = h.render().expect("nav-item hover frame");
        assert_ne!(
            nav_hover_img.as_raw(),
            nav_focus_img.as_raw(),
            "nav-item hover must differ from focus"
        );
        assert_ne!(
            nav_hover_img.as_raw(),
            nav_rest_img.as_raw(),
            "nav-item hover must render visible hover styling"
        );
        case.snapshot(&mut h, "layout/nav-item-hover");

        h.event(egui::Event::PointerButton {
            pos: legacy_pos,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: egui::Modifiers::NONE,
        });
        h.run_steps(2);
        let nav_pressed_img = h.render().expect("nav-item pressed frame");
        assert_ne!(
            nav_pressed_img.as_raw(),
            nav_hover_img.as_raw(),
            "nav-item pressed must differ from hover"
        );
        case.snapshot(&mut h, "layout/nav-item-pressed");
        h.event(egui::Event::PointerButton {
            pos: legacy_pos,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        });
        h.run_steps(2);

        h.get_by_label("Archived").click();
        h.run_steps(2);
        assert_eq!(h.state().disabled_clicks, 0);

        // Dedicated disabled NavItem snapshot + click-ignored assertion.
        let mut dh = testing::builder(t)
            .with_size(vec2(260.0, 72.0))
            .build_ui_state(
                |ui, clicks: &mut usize| {
                    if NavItem::new("Archived")
                        .icon(ph::ARCHIVE)
                        .disabled(true)
                        .show(ui, &t)
                        .clicked()
                    {
                        *clicks += 1;
                    }
                },
                0usize,
            );
        dh.run_steps(2);
        assert!(dh.get_by_label("Archived").accesskit_node().is_disabled());
        dh.get_by_label("Archived").click();
        dh.run_steps(2);
        assert_eq!(*dh.state(), 0);
        case.snapshot(&mut dh, "layout/nav-item-disabled");
    });
}

/// The ellipsis menu is an overlay on the engine: the overlay queries see it,
/// and inside a dialog Escape and a pick close the menu but keep the dialog.
#[test]
fn breadcrumb_ellipsis_menu_runs_on_the_overlay_engine() {
    testing::steps(|case| {
        let t = case.tokens;

        struct S {
            open: bool,
            picked: Option<usize>,
        }
        let mut h = testing::builder(t)
            .with_size(vec2(520.0, 360.0))
            .build_ui_state(
                move |ui, s: &mut S| {
                    let S { open, picked } = s;
                    let _ = Dialog::new("crumbs", "Move file")
                        .size(DialogSize::Sm)
                        .open(open)
                        .show(ui.ctx(), &t, |ui| {
                            let items = [
                                BreadcrumbItem::new("Projects"),
                                BreadcrumbItem::new("Hardware"),
                                BreadcrumbItem::new("Power"),
                                BreadcrumbItem::new("Regulators"),
                                BreadcrumbItem::new("Buck rev C"),
                            ];
                            let r = Breadcrumb::new(ui, "bc_dialog")
                                .max_items(3)
                                .show(ui, &t, &items);
                            if r.clicked.is_some() {
                                *picked = r.clicked;
                            }
                        });
                },
                S {
                    open: true,
                    picked: None,
                },
            );
        h.run_steps(4);
        assert!(overlays::any_open(&h.ctx), "the dialog is open");
        let menus = |h: &egui_kittest::Harness<'_, S>| {
            h.query_all_by_role(egui::accesskit::Role::MenuItem).count()
        };

        h.get_by_label("More breadcrumb items").click();
        h.run_steps(4);
        assert_eq!(menus(&h), 2, "the two hidden items are menu rows");
        case.snapshot(&mut h, "layout/breadcrumb-in-dialog-open");

        h.key_press(egui::Key::Escape);
        h.run_steps(4);
        assert_eq!(menus(&h), 0, "Escape closed the menu");
        assert!(
            h.state().open,
            "Escape closed only the menu, not the dialog"
        );

        h.get_by_label("More breadcrumb items").click();
        h.run_steps(4);
        h.get_by_role_and_label(egui::accesskit::Role::MenuItem, "Power")
            .click();
        h.run_steps(4);
        assert_eq!(h.state().picked, Some(2));
        assert_eq!(menus(&h), 0, "a pick closes the menu");
        assert!(h.state().open, "a pick in the menu keeps the dialog open");
        case.snapshot(&mut h, "layout/breadcrumb-in-dialog-picked");

        h.get_by_label("More breadcrumb items").click();
        h.run_steps(4);
        assert_eq!(menus(&h), 2);
        overlays::close_all(&h.ctx);
        h.run_steps(4);
        assert_eq!(menus(&h), 0, "close_all reaches the breadcrumb menu");
    });
}
