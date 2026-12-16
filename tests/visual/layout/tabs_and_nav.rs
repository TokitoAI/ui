use egui::{vec2, Key};
use egui_kittest::kittest::{NodeT, Queryable};
use tokito_ui::{components::*, icons::ph, testing, theme};

#[test]
fn tabs_variants_orientation_and_roving() {
    testing::steps(|case| {
        let t = case.tokens;

        // Static grid: Default / Line / Pill variants + Sm / Default / Lg + Vertical.
        case.render("layout/tabs-matrix", [640.0, 420.0], |ui, t| {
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
                        .show(ui, &t, &mut st.page, 10);
                    ui.add_space(t.spacing.s2);
                    let mut disabled_page = 1;
                    let _ = Pagination::new(ui, "pg_disabled")
                        .disabled(true)
                        .accessible_label("Disabled pagination")
                        .show(ui, &t, &mut disabled_page, 5);
                },
                PState { page: 1 },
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

        // Advance to page 5 via page link.
        h.get_by_label("Full pagination")
            .get_by_label("Page 5")
            .click();
        h.run_steps(2);
        assert_eq!(h.state().page, 5);
        assert_eq!(
            h.get_by_label("Full pagination")
                .get_by_label("Page 5")
                .accesskit_node()
                .data()
                .aria_current(),
            Some(egui::accesskit::AriaCurrent::Page)
        );
        case.snapshot(&mut h, "layout/pagination-page5");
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
        h.key_press(Key::Tab);
        h.run_steps(2);
        case.snapshot(&mut h, "layout/nav-item-matrix-focus");

        h.get_by_label("Archived").click();
        h.run_steps(2);
        assert_eq!(h.state().disabled_clicks, 0);
    });
}
