use egui::{vec2, Key, Modifiers};
use egui_kittest::kittest::{NodeT, Queryable};
use tokito_ui::{components::*, icons::ph, testing, theme};

#[test]
fn resizable_horizontal_vertical_keyboard_and_collapse() {
    testing::steps(|case| {
        let t = case.tokens;

        struct RState {
            sizes: [f32; 2],
        }
        let mut h = testing::builder(t)
            .with_size(vec2(520.0, 220.0))
            .build_ui_state(
                |ui, st: &mut RState| {
                    let specs = [
                        PanelSpec::new(40.0).min_size(20.0).collapsible(true, 0.0),
                        PanelSpec::new(60.0).min_size(20.0),
                    ];
                    let snap = st.sizes;
                    let _ = ResizableGroup::new(ui, "hsplit")
                        .handle_style(HandleStyle::WithGrip)
                        .size(vec2(500.0, 200.0))
                        .show_controlled(ui, &t, &specs, &mut st.sizes, |ui, idx, collapsed| {
                            if !collapsed {
                                content_card(ui, &t, |ui| {
                                    ui.label(format!("Pane {} ({:.0}%)", idx + 1, snap[idx]));
                                });
                            }
                        });
                },
                RState {
                    sizes: [40.0, 60.0],
                },
            );
        h.run_steps(2);
        let splitter = h.get_by_label("Resize panels 1 and 2");
        assert_eq!(
            splitter.accesskit_node().role(),
            egui::accesskit::Role::Splitter
        );
        assert_eq!(splitter.accesskit_node().numeric_value(), Some(40.0));
        case.snapshot(&mut h, "layout/resizable-horizontal-initial");

        // Keyboard Shift+ArrowRight widens first pane by 10%.
        h.get_by_label("Resize panels 1 and 2").focus();
        h.run_steps(2);
        h.key_press_modifiers(Modifiers::SHIFT, Key::ArrowRight);
        h.run_steps(2);
        assert!((h.state().sizes[0] - 50.0).abs() < 0.1);
        case.snapshot(&mut h, "layout/resizable-horizontal-resized");

        // Enter collapses collapsible pane 1.
        h.key_press(Key::Enter);
        h.run_steps(2);
        assert!(h.state().sizes[0] < 0.5);
        case.snapshot(&mut h, "layout/resizable-horizontal-collapsed");

        // Vertical split snapshot.
        case.render("layout/resizable-vertical", [400.0, 240.0], |ui, t| {
            let specs = [PanelSpec::new(45.0), PanelSpec::new(55.0)];
            let _ = ResizableGroup::new(ui, "vsplit")
                .direction(ResizableDirection::Vertical)
                .handle_style(HandleStyle::Line)
                .size(vec2(380.0, 220.0))
                .show(ui, t, &specs, |ui, idx, _| {
                    content_card(ui, t, |ui| {
                        ui.label(format!("Vertical pane {}", idx + 1));
                    });
                });
        });
    });
}

#[test]
fn scroll_area_axes_and_modes() {
    testing::steps(|case| {
        case.render("layout/scroll-area-matrix", [480.0, 220.0], |ui, t| {
            let resp = ScrollArea::new(ui, "sa_both")
                .axis(ScrollAxis::Both)
                .scrollbar(ScrollbarMode::Always)
                .max_height(180.0)
                .accessible_label("Diagnostic log")
                .show(ui, t, |ui| {
                    for i in 0..12 {
                        ui.label(format!(
                            "Log entry {i:02}: verified routing clearance and thermal rule checks across all layers"
                        ));
                    }
                });
            assert!(resp.content_size.y > 180.0);
        });
    });
}

#[test]
fn carousel_controls_keyboard_and_dots() {
    testing::steps(|case| {
        let t = case.tokens;

        struct CState {
            c: CarouselState,
        }
        let mut h = testing::builder(t)
            .with_size(vec2(480.0, 210.0))
            .build_ui_state(
                |ui, st: &mut CState| {
                    let _ = Carousel::new(ui, "demo_carousel")
                        .height(140.0)
                        .show_dots(true)
                        .accessible_label("Featured boards")
                        .show(ui, &t, &mut st.c, 3, |ui, idx| {
                            content_card(ui, &t, |ui| {
                                ui.label(format!("Board revision {}", idx + 1));
                            });
                        });
                },
                CState {
                    c: CarouselState::new(0),
                },
            );
        h.run_steps(2);
        assert!(h
            .get_by_label("Previous slide")
            .accesskit_node()
            .is_disabled());
        assert!(!h.get_by_label("Next slide").accesskit_node().is_disabled());
        assert!(h.get_by_label("Go to slide 1").rect().height() >= 24.0);
        case.snapshot(&mut h, "layout/carousel-slide1");

        h.get_by_label("Next slide").click();
        h.run_steps(3);
        assert_eq!(h.state().c.index, 1);
        case.snapshot(&mut h, "layout/carousel-slide2");

        // Keyboard End jumps to last slide.
        h.get_by_label("Next slide").focus();
        h.run_steps(1);
        h.key_press(Key::End);
        h.run_steps(3);
        assert_eq!(h.state().c.index, 2);
        assert!(h.get_by_label("Next slide").accesskit_node().is_disabled());

        // Vertical overlay multi-slide carousel snapshot.
        case.render("layout/carousel-overlay-multi", [480.0, 170.0], |ui, t| {
            let mut st = CarouselState::new(0);
            let _ = Carousel::new(ui, "ov_carousel")
                .controls(CarouselControls::Overlay)
                .items_per_view(2)
                .loop_slides(true)
                .height(140.0)
                .show(ui, t, &mut st, 4, |ui, idx| {
                    content_card(ui, t, |ui| {
                        ui.label(format!("Card {}", idx + 1));
                    });
                });
        });
    });
}

#[test]
fn toolbar_tab_order_and_variants() {
    testing::steps(|case| {
        let t = case.tokens;

        // WCAG 2.4.3 proof: Tab visits Left controls BEFORE Right controls in legacy `toolbar`.
        let mut h = testing::builder(t)
            .with_size(vec2(520.0, 140.0))
            .build_ui(|ui| {
                let _ = toolbar(
                    ui,
                    &t,
                    t.sizes.control_md,
                    |ui| {
                        let _ = text_button(
                            ui,
                            &t,
                            ButtonKind::Secondary,
                            "LeftFirst",
                            t.sizes.control_sm,
                        );
                        let _ = text_button(
                            ui,
                            &t,
                            ButtonKind::Secondary,
                            "LeftSecond",
                            t.sizes.control_sm,
                        );
                    },
                    |ui| {
                        let _ = text_button(
                            ui,
                            &t,
                            ButtonKind::Primary,
                            "RightPrimary",
                            t.sizes.control_sm,
                        );
                    },
                );
                ui.add_space(t.spacing.s3);
                let _ = Toolbar::new(ui, "builder_tb")
                    .bordered(true)
                    .accessible_label("Editor tools")
                    .show(
                        ui,
                        &t,
                        |ui| {
                            let _ = text_button(
                                ui,
                                &t,
                                ButtonKind::Secondary,
                                "StartAction",
                                t.sizes.control_sm,
                            );
                        },
                        |ui| {
                            let _ = text_button(
                                ui,
                                &t,
                                ButtonKind::Secondary,
                                "EndA",
                                t.sizes.control_sm,
                            );
                            let _ = text_button(
                                ui,
                                &t,
                                ButtonKind::Primary,
                                "EndB",
                                t.sizes.control_sm,
                            );
                        },
                    );
            });
        h.run_steps(3);
        h.get_by_label("Editor tools");
        // Verify visual order in builder_tb end slot: EndA sits to the left of EndB.
        assert!(h.get_by_label("EndA").rect().right() <= h.get_by_label("EndB").rect().left());

        // Step Tab through first toolbar and prove LeftFirst comes before LeftSecond comes before RightPrimary.
        let mut visited = Vec::new();
        for _ in 0..3 {
            h.key_press(Key::Tab);
            h.run_steps(1);
            for name in ["LeftFirst", "LeftSecond", "RightPrimary"] {
                if h.get_by_label(name).accesskit_node().is_focused() {
                    visited.push(name);
                }
            }
        }
        assert_eq!(visited, vec!["LeftFirst", "LeftSecond", "RightPrimary"]);
        case.snapshot(&mut h, "layout/toolbar-tab-order");
    });
}

#[test]
fn headers_items_and_empty() {
    testing::steps(|case| {
        let t = case.tokens;

        case.render("layout/headers-and-items", [560.0, 520.0], |ui, t| {
            PageHeader::new("Design overview")
                .subtitle("Schematic, layout, and manufacturing checks")
                .show(ui, t);
            ui.add_space(t.spacing.s2);
            let _ = SectionHeader::new("Components")
                .description("Verified footprints and stock")
                .action("View all")
                .show(ui, t);
            ui.add_space(t.spacing.s2);
            TabHeader::new("Bill of materials")
                .meta("12 lines · 28 parts")
                .show(ui, t, |ui| {
                    let _ = text_button(ui, t, ButtonKind::Primary, "Export", t.sizes.control_sm);
                });
            ui.add_space(t.spacing.s2);
            list_section_label(ui, t, "Parts", 3);
            let _ = item_group(ui, t, "ig", Some("Parts list"), |ui| {
                let _ = Item::new("LM2596S-3.3")
                    .id(ui, "i1")
                    .variant(ItemVariant::Outline)
                    .media_icon(ph::CPU, ItemMediaVariant::Icon)
                    .description("3 A step-down regulator")
                    .interactive(true)
                    .selected(true)
                    .show(ui, t);
                item_separator(ui, t);
                let _ = Item::new("TPS62130A")
                    .id(ui, "i2")
                    .variant(ItemVariant::Muted)
                    .size(ItemSize::Sm)
                    .media_icon(ph::LIGHTNING, ItemMediaVariant::Accent)
                    .description("Synchronous buck")
                    .interactive(true)
                    .show(ui, t);
                item_separator(ui, t);
                let _ = Item::new("Obsolete part")
                    .id(ui, "i3")
                    .size(ItemSize::Xs)
                    .interactive(true)
                    .disabled(true)
                    .show(ui, t);
            });
            ui.add_space(t.spacing.s2);
            ui.horizontal(|ui| {
                let _ = label_tile(ui, t, "QFN-16", ph::CPU, t.sizes.control_tall);
                let _ = label_tile(ui, t, "", ph::CPU, t.sizes.control_tall);
            });
        });

        // Empty variants + legacy empty_state + empty_panel.
        case.render("layout/empty-variants", [560.0, 480.0], |ui, t| {
            let _ = Empty::new(ui, "e1", "No boards yet")
                .variant(EmptyVariant::Dashed)
                .size(EmptySize::Sm)
                .media_icon(ph::CPU, EmptyMediaVariant::Icon)
                .description("Create a schematic first, then sync it to a board.")
                .show_with_content(ui, t, |ui| {
                    let _ = text_button(
                        ui,
                        t,
                        ButtonKind::Primary,
                        "New schematic",
                        t.sizes.control_sm,
                    );
                });
            ui.add_space(t.spacing.s2);
            let _ = Empty::new(ui, "e2", "No search matches")
                .variant(EmptyVariant::Card)
                .size(EmptySize::Sm)
                .media_icon(ph::MAGNIFYING_GLASS, EmptyMediaVariant::Default)
                .description("Try broadening your filter criteria.")
                .show(ui, t);
            ui.add_space(t.spacing.s2);
            empty_state(ui, t, "No recent items");
        });

        // RTL inspector_row check.
        let mut rh = testing::builder(t)
            .with_size(vec2(360.0, 80.0))
            .build_ui(|ui| {
                theme::set_direction(ui.ctx(), theme::Direction::Rtl);
                inspector_row(ui, &t, "Package", "VQFN-16");
            });
        rh.run_steps(3);
        assert!(
            rh.get_by_label("Package").rect().left() > rh.get_by_label("VQFN-16").rect().right()
        );
        case.snapshot(&mut rh, "layout/inspector-row-rtl");
    });
}
