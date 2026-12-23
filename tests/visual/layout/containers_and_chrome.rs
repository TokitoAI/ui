use egui::{pos2, vec2, Key, Modifiers};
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
                        PanelSpec::new(40.0)
                            .min_size(20.0)
                            .max_size(70.0)
                            .collapsible(true, 0.0),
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

        // End respects max_size (70%), Home jumps to collapsed min (0%).
        h.key_press(Key::End);
        h.run_steps(2);
        assert!((h.state().sizes[0] - 70.0).abs() < 0.1);
        h.key_press(Key::Home);
        h.run_steps(2);
        assert!(h.state().sizes[0] < 0.5);

        // ArrowRight from collapsed expands cleanly to min_size (20%), then Enter collapses.
        h.key_press(Key::ArrowRight);
        h.run_steps(2);
        assert!((h.state().sizes[0] - 20.0).abs() < 0.1);
        h.key_press(Key::Enter);
        h.run_steps(2);
        assert!(h.state().sizes[0] < 0.5);
        case.snapshot(&mut h, "layout/resizable-horizontal-collapsed");

        // High #1 & Medium #6: Collapsible pane B never lands in (0, min_size);
        // AccessKit SetValue/Decrement work even while unfocused and obey legal bounds.
        let mut bh = testing::builder(t)
            .with_size(vec2(520.0, 220.0))
            .build_ui_state(
                |ui, st: &mut RState| {
                    let specs = [
                        PanelSpec::new(40.0).min_size(20.0),
                        PanelSpec::new(60.0).min_size(20.0).collapsible(true, 0.0),
                    ];
                    let snap = st.sizes;
                    let _ = ResizableGroup::new(ui, "bsplit")
                        .handle_style(HandleStyle::WithGrip)
                        .size(vec2(500.0, 200.0))
                        .show_controlled(ui, &t, &specs, &mut st.sizes, |ui, idx, collapsed| {
                            if !collapsed {
                                content_card(ui, &t, |ui| {
                                    ui.label(format!("Side {} ({:.0}%)", idx + 1, snap[idx]));
                                });
                            }
                        });
                },
                RState {
                    sizes: [40.0, 60.0],
                },
            );
        bh.run_steps(2);
        // Unfocused AccessKit SetValue(85.0) must clamp B to 20% (A=80%), never B=15%.
        let handle_ak_id = egui::accesskit::NodeId(
            (u128::from(
                bh.get_by_label("Resize panels 1 and 2")
                    .accesskit_node()
                    .id(),
            ) >> 64) as u64,
        );
        assert!(!bh
            .get_by_label("Resize panels 1 and 2")
            .accesskit_node()
            .is_focused());
        bh.event(egui::Event::AccessKitActionRequest(
            egui::accesskit::ActionRequest {
                action: egui::accesskit::Action::SetValue,
                target_tree: egui::accesskit::TreeId::ROOT,
                target_node: handle_ak_id,
                data: Some(egui::accesskit::ActionData::NumericValue(85.0)),
            },
        ));
        bh.run_steps(2);
        assert!(
            (bh.state().sizes[1] - 20.0).abs() < 0.1,
            "unfocused SetValue(85) must clamp B to 20%, got {}",
            bh.state().sizes[1]
        );
        // Unfocused AccessKit SetValue(95.0) crosses snap threshold -> B collapses cleanly to 0%.
        bh.event(egui::Event::AccessKitActionRequest(
            egui::accesskit::ActionRequest {
                action: egui::accesskit::Action::SetValue,
                target_tree: egui::accesskit::TreeId::ROOT,
                target_node: handle_ak_id,
                data: Some(egui::accesskit::ActionData::NumericValue(95.0)),
            },
        ));
        bh.run_steps(2);
        assert!(bh.state().sizes[1] < 0.5);
        // Unfocused AccessKit Decrement expands B cleanly back to min_size (20%).
        bh.event(egui::Event::AccessKitActionRequest(
            egui::accesskit::ActionRequest {
                action: egui::accesskit::Action::Decrement,
                target_tree: egui::accesskit::TreeId::ROOT,
                target_node: handle_ak_id,
                data: None,
            },
        ));
        bh.run_steps(2);
        assert!((bh.state().sizes[1] - 20.0).abs() < 0.1);

        // Reset to [40, 60] and probe Shift+ArrowRight x4: B stops at 20%, never 10%.
        bh.state_mut().sizes = [40.0, 60.0];
        bh.run_steps(2);
        bh.get_by_label("Resize panels 1 and 2").focus();
        bh.run_steps(2);
        for _ in 0..4 {
            bh.key_press_modifiers(Modifiers::SHIFT, Key::ArrowRight);
            bh.run_steps(2);
            let b = bh.state().sizes[1];
            assert!(
                b <= 0.1 || b >= 19.9,
                "collapsible pane B entered illegal dead-zone: {b}%"
            );
        }
        assert!((bh.state().sizes[1] - 20.0).abs() < 0.1);
        // One more Shift+ArrowRight reaches snap threshold -> B collapses cleanly to 0%.
        bh.key_press_modifiers(Modifiers::SHIFT, Key::ArrowRight);
        bh.run_steps(2);
        assert!(bh.state().sizes[1] < 0.5);
        case.snapshot(&mut bh, "layout/resizable-b-collapsed");

        // High #2: Pointer drag across small incremental steps collapses pane A to 0% and expands back.
        let mut dh = testing::builder(t)
            .with_size(vec2(520.0, 220.0))
            .build_ui_state(
                |ui, st: &mut RState| {
                    let specs = [
                        PanelSpec::new(30.0).min_size(20.0).collapsible(true, 0.0),
                        PanelSpec::new(70.0).min_size(20.0),
                    ];
                    let snap = st.sizes;
                    let _ = ResizableGroup::new(ui, "dsplit")
                        .handle_style(HandleStyle::WithGrip)
                        .size(vec2(500.0, 200.0))
                        .show_controlled(ui, &t, &specs, &mut st.sizes, |ui, idx, collapsed| {
                            if !collapsed {
                                content_card(ui, &t, |ui| {
                                    ui.label(format!("Drag {} ({:.0}%)", idx + 1, snap[idx]));
                                });
                            }
                        });
                },
                RState {
                    sizes: [30.0, 70.0],
                },
            );
        dh.run_steps(2);
        let start = dh.get_by_label("Resize panels 1 and 2").rect().center();
        dh.event(egui::Event::PointerMoved(start));
        dh.run_steps(1);
        dh.event(egui::Event::PointerButton {
            pos: start,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: Modifiers::NONE,
        });
        dh.run_steps(1);
        // Drag left in 12px increments (~2.4% per frame) past min_size*0.5 to trigger collapse.
        let mut cur_x = start.x;
        for _ in 0..11 {
            cur_x -= 12.0;
            dh.event(egui::Event::PointerMoved(pos2(cur_x, start.y)));
            dh.run_steps(1);
            let a = dh.state().sizes[0];
            assert!(
                a <= 0.1 || a >= 19.9,
                "drag entered illegal dead-zone for pane A: {a}%"
            );
        }
        assert!(
            dh.state().sizes[0] < 0.5,
            "drag past min*0.5 must collapse pane A to 0%, got {}",
            dh.state().sizes[0]
        );
        case.snapshot(&mut dh, "layout/resizable-drag-collapsed");
        // Drag back right past threshold -> expands cleanly to >= min_size (20%).
        for _ in 0..6 {
            cur_x += 12.0;
            dh.event(egui::Event::PointerMoved(pos2(cur_x, start.y)));
            dh.run_steps(1);
        }
        assert!(
            dh.state().sizes[0] >= 19.9,
            "dragging back right must expand pane A, got {}",
            dh.state().sizes[0]
        );
        dh.event(egui::Event::PointerButton {
            pos: pos2(cur_x, start.y),
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::NONE,
        });
        dh.run_steps(1);

        // Vertical split + vertical keyboard ArrowDown/Shift+ArrowDown.
        let mut vh = testing::builder(t)
            .with_size(vec2(400.0, 240.0))
            .build_ui_state(
                |ui, st: &mut RState| {
                    let specs = [
                        PanelSpec::new(45.0).min_size(20.0),
                        PanelSpec::new(55.0).min_size(20.0),
                    ];
                    let snap = st.sizes;
                    let _ = ResizableGroup::new(ui, "vsplit")
                        .direction(ResizableDirection::Vertical)
                        .handle_style(HandleStyle::Line)
                        .size(vec2(380.0, 220.0))
                        .show_controlled(ui, &t, &specs, &mut st.sizes, |ui, idx, _| {
                            content_card(ui, &t, |ui| {
                                ui.label(format!("Vertical pane {} ({:.0}%)", idx + 1, snap[idx]));
                            });
                        });
                },
                RState {
                    sizes: [45.0, 55.0],
                },
            );
        vh.run_steps(2);
        case.snapshot(&mut vh, "layout/resizable-vertical");
        vh.get_by_label("Resize panels 1 and 2").focus();
        vh.run_steps(2);
        vh.key_press_modifiers(Modifiers::SHIFT, Key::ArrowDown);
        vh.run_steps(2);
        assert!((vh.state().sizes[0] - 55.0).abs() < 0.1);
        case.snapshot(&mut vh, "layout/resizable-vertical-resized");

        // RTL Resizable: Pane 1 sits to the right of Pane 2 and ArrowLeft widens Pane 1.
        let mut rtl_h = testing::builder(t)
            .with_size(vec2(520.0, 160.0))
            .build_ui_state(
                |ui, st: &mut RState| {
                    theme::set_direction(ui.ctx(), theme::Direction::Rtl);
                    let specs = [
                        PanelSpec::new(40.0).min_size(20.0),
                        PanelSpec::new(60.0).min_size(20.0),
                    ];
                    let _ = ResizableGroup::new(ui, "rtl_split")
                        .handle_style(HandleStyle::WithGrip)
                        .size(vec2(500.0, 140.0))
                        .show_controlled(ui, &t, &specs, &mut st.sizes, |ui, idx, _| {
                            content_card(ui, &t, |ui| {
                                ui.label(format!("RTL pane {}", idx + 1));
                            });
                        });
                },
                RState {
                    sizes: [40.0, 60.0],
                },
            );
        rtl_h.run_steps(3);
        assert!(
            rtl_h.get_by_label("RTL pane 1").rect().left()
                > rtl_h.get_by_label("RTL pane 2").rect().right()
        );
        rtl_h.get_by_label("Resize panels 1 and 2").focus();
        rtl_h.run_steps(2);
        rtl_h.key_press_modifiers(Modifiers::SHIFT, Key::ArrowLeft);
        rtl_h.run_steps(2);
        assert!((rtl_h.state().sizes[0] - 50.0).abs() < 0.1);
        case.snapshot(&mut rtl_h, "layout/resizable-rtl");
    });
}

#[test]
fn scroll_area_axes_and_modes() {
    testing::steps(|case| {
        // Matrix covering Always, Auto, and Hidden visibility modes + Both axis.
        case.render("layout/scroll-area-matrix", [520.0, 340.0], |ui, t| {
            let r_always = ScrollArea::new(ui, "sa_always")
                .axis(ScrollAxis::Both)
                .scrollbar(ScrollbarMode::Always)
                .max_height(100.0)
                .accessible_label("Always scrollbars log")
                .show(ui, t, |ui| {
                    for i in 0..8 {
                        ui.label(format!(
                            "Always {i:02}: verified routing clearance and thermal rule checks across all layers"
                        ));
                    }
                });
            assert!(r_always.content_size.y > 100.0);
            ui.add_space(t.spacing.s2);
            let _ = ScrollArea::new(ui, "sa_auto")
                .axis(ScrollAxis::Vertical)
                .scrollbar(ScrollbarMode::AutoHide)
                .max_height(80.0)
                .accessible_label("Auto scrollbar log")
                .show(ui, t, |ui| {
                    for i in 0..6 {
                        ui.label(format!("Auto mode row {i:02}"));
                    }
                });
            ui.add_space(t.spacing.s2);
            let _ = ScrollArea::new(ui, "sa_hidden")
                .axis(ScrollAxis::Vertical)
                .scrollbar(ScrollbarMode::Hidden)
                .max_height(80.0)
                .accessible_label("Hidden scrollbar log")
                .show(ui, t, |ui| {
                    for i in 0..6 {
                        ui.label(format!("Hidden mode row {i:02}"));
                    }
                });
        });

        // Dedicated Horizontal scroll axis test + snapshot.
        case.render("layout/scroll-area-horizontal", [420.0, 120.0], |ui, t| {
            let r_horiz = ScrollArea::new(ui, "sa_horiz")
                .axis(ScrollAxis::Horizontal)
                .scrollbar(ScrollbarMode::Always)
                .max_width(380.0)
                .accessible_label("Horizontal chip rail")
                .show(ui, t, |ui| {
                    ui.horizontal(|ui| {
                        for i in 1..=8 {
                            let _ = text_button(
                                ui,
                                t,
                                ButtonKind::Secondary,
                                &format!("Layer {i}"),
                                t.sizes.control_sm,
                            );
                        }
                    });
                });
            assert!(r_horiz.content_size.x > 380.0);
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
                                ui.set_width(ui.available_width());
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

        // Horizontal overlay multi-slide carousel snapshot: cards fill full 140px slide height
        // and overlay arrows are centred vertically on the viewport.
        let mut ov = testing::builder(t)
            .with_size(vec2(480.0, 170.0))
            .build_ui_state(
                |ui, st: &mut CarouselState| {
                    let _ = Carousel::new(ui, "ov_carousel")
                        .controls(CarouselControls::Overlay)
                        .items_per_view(2)
                        .loop_slides(true)
                        .height(140.0)
                        .show(ui, &t, st, 4, |ui, idx| {
                            let slide_h = ui.available_height();
                            let _ = Card::new()
                                .id(ui, ("ov_card", idx))
                                .width(ui.available_width())
                                .min_height(slide_h)
                                .size(CardSize::Sm)
                                .accessible_name(if idx == 0 {
                                    "Slide card 1"
                                } else {
                                    "Slide card 2"
                                })
                                .show(ui, &t, |ui, s| {
                                    s.header(ui, |ui, h| {
                                        h.title(ui, &format!("Card {}", idx + 1));
                                        h.description(ui, "Fills full slide height");
                                    });
                                    s.content(ui, |ui| {
                                        ui.add_space(t.spacing.s5);
                                        ui.label(format!("Revision {}", idx + 1));
                                    });
                                });
                        });
                },
                CarouselState::new(0),
            );
        ov.run_steps(3);
        let card1_r = ov
            .get_by_role_and_label(egui::accesskit::Role::Region, "Slide card 1")
            .rect();
        let prev_r = ov.get_by_label("Previous slide").rect();
        let next_r = ov.get_by_label("Next slide").rect();
        assert!(
            card1_r.height() >= 135.0,
            "slide card should fill 140px viewport height, got {}",
            card1_r.height()
        );
        assert!(
            (prev_r.center().y - card1_r.center().y).abs() <= 2.0,
            "overlay prev arrow ({}) must centre vertically on card ({})",
            prev_r.center().y,
            card1_r.center().y
        );
        assert!(
            (next_r.center().y - card1_r.center().y).abs() <= 2.0,
            "overlay next arrow ({}) must centre vertically on card ({})",
            next_r.center().y,
            card1_r.center().y
        );
        case.snapshot(&mut ov, "layout/carousel-overlay-multi");

        // Non-English CarouselLabels override + AccessKit name verification.
        let mut loc = testing::builder(t)
            .with_size(vec2(480.0, 210.0))
            .build_ui_state(
                |ui, st: &mut CarouselState| {
                    let mut labels = CarouselLabels::english();
                    labels.previous_slide = "Diapositiva anterior";
                    labels.next_slide = "Siguiente diapositiva";
                    labels.start_autoplay = "Iniciar presentación automática";
                    labels.stop_autoplay = "Detener presentación automática";
                    labels.go_to_slide_prefix = "Ir a la diapositiva";
                    labels.slide_pagination = "Paginación de diapositivas";
                    let _ = Carousel::new(ui, "loc_carousel")
                        .accessible_label("Carrusel destacado")
                        .labels(labels)
                        .height(130.0)
                        .show_dots(true)
                        .loop_slides(true)
                        .autoplay(1.0)
                        .show(ui, &t, st, 3, |ui, idx| {
                            let _ = Card::new()
                                .width(ui.available_width())
                                .min_height(ui.available_height())
                                .size(CardSize::Sm)
                                .show(ui, &t, |ui, s| {
                                    s.header(ui, |ui, h| {
                                        h.title(ui, &format!("Diapositiva {}", idx + 1));
                                    });
                                });
                        });
                },
                CarouselState::new(0),
            );
        loc.run_steps(2);
        loc.get_by_label("Carrusel destacado");
        loc.get_by_label("Diapositiva anterior");
        loc.get_by_label("Siguiente diapositiva");
        loc.get_by_label("Iniciar presentación automática");
        loc.get_by_label("Paginación de diapositivas");
        loc.get_by_label("Ir a la diapositiva 1");
        case.snapshot(&mut loc, "layout/carousel-custom-labels");
        loc.get_by_label("Iniciar presentación automática").click();
        loc.run_steps(2);
        loc.get_by_label("Detener presentación automática");
        loc.get_by_label("Siguiente diapositiva").click();
        loc.run_steps(3);
        assert_eq!(loc.state().index, 1);

        // Non-English CarouselLabels on Vertical Outside placement (carousel.rs vertical_centered).
        let mut vloc = testing::builder(t)
            .with_size(vec2(380.0, 260.0))
            .build_ui_state(
                |ui, st: &mut CarouselState| {
                    let mut labels = CarouselLabels::english();
                    labels.previous_slide = "Diapositiva anterior";
                    labels.next_slide = "Siguiente diapositiva";
                    let _ = Carousel::new(ui, "vloc_carousel")
                        .accessible_label("Carrusel vertical")
                        .orientation(CarouselOrientation::Vertical)
                        .controls(CarouselControls::Outside)
                        .labels(labels)
                        .height(120.0)
                        .show_dots(false)
                        .loop_slides(true)
                        .show(ui, &t, st, 3, |ui, idx| {
                            let _ = Card::new()
                                .width(ui.available_width())
                                .min_height(ui.available_height())
                                .size(CardSize::Sm)
                                .show(ui, &t, |ui, s| {
                                    s.header(ui, |ui, h| {
                                        h.title(ui, &format!("Vertical {}", idx + 1));
                                    });
                                });
                        });
                },
                CarouselState::new(0),
            );
        vloc.run_steps(2);
        vloc.get_by_label("Carrusel vertical");
        vloc.get_by_label("Diapositiva anterior");
        vloc.get_by_label("Siguiente diapositiva").click();
        vloc.run_steps(3);
        assert_eq!(vloc.state().index, 1);
        vloc.get_by_label("Diapositiva anterior").click();
        vloc.run_steps(3);
        assert_eq!(vloc.state().index, 0);

        // Non-English CarouselLabels on Overlay placement.
        let mut oloc = testing::builder(t)
            .with_size(vec2(420.0, 170.0))
            .build_ui_state(
                |ui, st: &mut CarouselState| {
                    let mut labels = CarouselLabels::english();
                    labels.previous_slide = "Diapositiva anterior";
                    labels.next_slide = "Siguiente diapositiva";
                    let _ = Carousel::new(ui, "oloc_carousel")
                        .accessible_label("Carrusel superpuesto")
                        .controls(CarouselControls::Overlay)
                        .labels(labels)
                        .height(120.0)
                        .show_dots(false)
                        .loop_slides(true)
                        .show(ui, &t, st, 3, |ui, idx| {
                            let _ = Card::new()
                                .width(ui.available_width())
                                .min_height(ui.available_height())
                                .size(CardSize::Sm)
                                .show(ui, &t, |ui, s| {
                                    s.header(ui, |ui, h| {
                                        h.title(ui, &format!("Superpuesto {}", idx + 1));
                                    });
                                });
                        });
                },
                CarouselState::new(0),
            );
        oloc.run_steps(2);
        oloc.get_by_label("Carrusel superpuesto");
        oloc.get_by_label("Diapositiva anterior");
        oloc.get_by_label("Siguiente diapositiva").click();
        oloc.run_steps(3);
        assert_eq!(oloc.state().index, 1);
        oloc.get_by_label("Diapositiva anterior").click();
        oloc.run_steps(3);
        assert_eq!(oloc.state().index, 0);
    });
}

#[test]
fn carousel_autoplay_and_pause() {
    testing::steps(|case| {
        let t = case.tokens;

        struct AState {
            c: CarouselState,
            active: bool,
        }
        // 1. Under reduced motion (default in testing::steps), autoplay stays paused until Play is clicked.
        let mut rm = testing::builder(t)
            .with_size(vec2(480.0, 210.0))
            .build_ui_state(
                |ui, st: &mut AState| {
                    let r = Carousel::new(ui, "rm_auto")
                        .height(130.0)
                        .show_dots(true)
                        .loop_slides(true)
                        .autoplay(0.5)
                        .show(ui, &t, &mut st.c, 3, |ui, idx| {
                            let _ = Card::new()
                                .width(ui.available_width())
                                .size(CardSize::Sm)
                                .show(ui, &t, |ui, s| {
                                    s.header(ui, |ui, h| {
                                        h.title(ui, &format!("Auto slide {}", idx + 1));
                                    });
                                });
                        });
                    st.active = r.autoplay_active;
                },
                AState {
                    c: CarouselState::new(0),
                    active: false,
                },
            );
        rm.run_steps(2);
        // Starts paused under reduced motion with "Start automatic slide show".
        rm.get_by_label("Start automatic slide show");
        assert!(!rm.state().active);
        rm.run_steps(40); // > 0.5s at 60fps
        assert_eq!(rm.state().c.index, 0);
        case.snapshot(&mut rm, "layout/carousel-autoplay-paused");

        // Clicking Play starts autoplay even if reduced motion was active.
        rm.get_by_label("Start automatic slide show").click();
        rm.run_steps(2);
        rm.get_by_label("Stop automatic slide show");
        // Move pointer off the button so pause_on_hover doesn't hold it, and clear focus.
        rm.hover_at(pos2(0.0, 0.0));
        rm.ctx.memory_mut(|m| {
            if let Some(fid) = m.focused() {
                m.surrender_focus(fid);
            }
        });
        rm.run_steps(40);
        assert_eq!(rm.state().c.index, 1);
        case.snapshot(&mut rm, "layout/carousel-autoplay-running");

        // Hover over viewport pauses autoplay across another interval.
        let vp_center = rm
            .get_by_role_and_label(egui::accesskit::Role::Heading, "Auto slide 2")
            .rect()
            .center();
        rm.hover_at(vp_center);
        rm.run_steps(40);
        assert_eq!(rm.state().c.index, 1);

        // Move pointer away, focus Next slide -> focus pauses autoplay.
        rm.hover_at(pos2(0.0, 0.0));
        rm.get_by_label("Next slide").focus();
        rm.run_steps(40);
        assert_eq!(rm.state().c.index, 1);

        // Manual click advances slide and pauses autoplay permanently until resumed.
        rm.get_by_label("Next slide").click();
        rm.run_steps(3);
        assert_eq!(rm.state().c.index, 2);
        assert!(rm.state().c.is_autoplay_paused());
        rm.get_by_label("Start automatic slide show");
    });
}

#[test]
fn toolbar_tab_order_and_variants() {
    testing::steps(|case| {
        let t = case.tokens;

        // 1. Legacy toolbar_labeled: Role::Toolbar + custom label + Left-before-Right Tab order.
        let mut h = testing::builder(t)
            .with_size(vec2(520.0, 140.0))
            .build_ui(|ui| {
                let _ = toolbar_labeled(
                    ui,
                    &t,
                    Some("Legacy actions"),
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
                        |slot| {
                            let _ = slot.add(|ui| {
                                text_button(
                                    ui,
                                    &t,
                                    ButtonKind::Secondary,
                                    "StartAction",
                                    t.sizes.control_sm,
                                )
                            });
                        },
                        |slot| {
                            let _ = slot.add(|ui| {
                                text_button(
                                    ui,
                                    &t,
                                    ButtonKind::Secondary,
                                    "EndA",
                                    t.sizes.control_sm,
                                )
                            });
                            let _ = slot.add(|ui| {
                                text_button(ui, &t, ButtonKind::Primary, "EndB", t.sizes.control_sm)
                            });
                        },
                    );
            });
        h.run_steps(3);
        assert_eq!(
            h.get_by_label("Legacy actions").accesskit_node().role(),
            egui::accesskit::Role::Toolbar
        );
        assert_eq!(
            h.get_by_label("Editor tools").accesskit_node().role(),
            egui::accesskit::Role::Toolbar
        );
        // Verify visual order in builder_tb end slot: EndA sits to the left of EndB.
        assert!(h.get_by_label("EndA").rect().right() <= h.get_by_label("EndB").rect().left());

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

        // 2. High #3: Toolbar APG single Tab stop + Left/Right + Home/End + disabled skip.
        let mut rh = testing::builder(t)
            .with_size(vec2(520.0, 170.0))
            .build_ui(|ui| {
                let _ = text_button(ui, &t, ButtonKind::Secondary, "Before", t.sizes.control_sm);
                ui.add_space(t.spacing.s2);
                let _ = Toolbar::new(ui, "roving_tb")
                    .bordered(true)
                    .accessible_label("Formatting toolbar")
                    .show(
                        ui,
                        &t,
                        |slot| {
                            let _ = slot.add(|ui| {
                                text_button(
                                    ui,
                                    &t,
                                    ButtonKind::Secondary,
                                    "Cut",
                                    t.sizes.control_sm,
                                )
                            });
                            let _ = slot.add(|ui| {
                                text_button(
                                    ui,
                                    &t,
                                    ButtonKind::Secondary,
                                    "Copy",
                                    t.sizes.control_sm,
                                )
                            });
                            let locked = slot
                                .ui()
                                .add_enabled_ui(false, |ui| {
                                    text_button(
                                        ui,
                                        &t,
                                        ButtonKind::Secondary,
                                        "Locked",
                                        t.sizes.control_sm,
                                    )
                                })
                                .inner;
                            let _ = slot.item(locked);
                        },
                        |slot| {
                            let _ = slot.add(|ui| {
                                text_button(
                                    ui,
                                    &t,
                                    ButtonKind::Primary,
                                    "Paste",
                                    t.sizes.control_sm,
                                )
                            });
                        },
                    );
                ui.add_space(t.spacing.s2);
                let _ = text_button(ui, &t, ButtonKind::Secondary, "After", t.sizes.control_sm);
            });
        rh.run_steps(3);
        // Single Tab stop: Before -> Cut -> After (never lands on Copy or Paste via Tab).
        rh.key_press(Key::Tab);
        rh.run_steps(1);
        assert!(rh.get_by_label("Before").accesskit_node().is_focused());
        rh.key_press(Key::Tab);
        rh.run_steps(1);
        assert!(rh.get_by_label("Cut").accesskit_node().is_focused());
        rh.key_press(Key::Tab);
        rh.run_steps(1);
        assert!(rh.get_by_label("After").accesskit_node().is_focused());

        // ArrowRight moves Cut -> Copy -> Paste (skipping Locked) -> wraps to Cut; End -> Paste; Home -> Cut.
        rh.get_by_label("Cut").focus();
        rh.run_steps(2);
        rh.key_press(Key::ArrowRight);
        rh.run_steps(2);
        assert!(rh.get_by_label("Copy").accesskit_node().is_focused());
        rh.key_press(Key::ArrowRight);
        rh.run_steps(2);
        assert!(rh.get_by_label("Paste").accesskit_node().is_focused());
        case.snapshot(&mut rh, "layout/toolbar-roving-focus");
        rh.key_press(Key::ArrowRight);
        rh.run_steps(2);
        assert!(rh.get_by_label("Cut").accesskit_node().is_focused());
        rh.key_press(Key::End);
        rh.run_steps(2);
        assert!(rh.get_by_label("Paste").accesskit_node().is_focused());
        rh.key_press(Key::Home);
        rh.run_steps(2);
        assert!(rh.get_by_label("Cut").accesskit_node().is_focused());

        // 3. Vertical Toolbar orientation + Up/Down/Home/End roving.
        let mut vh = testing::builder(t)
            .with_size(vec2(180.0, 220.0))
            .build_ui(|ui| {
                let _ = Toolbar::new(ui, "vert_tb")
                    .orientation(ToolbarOrientation::Vertical)
                    .bordered(true)
                    .accessible_label("Drawing tools")
                    .show(
                        ui,
                        &t,
                        |slot| {
                            let _ = slot.add(|ui| {
                                text_button(
                                    ui,
                                    &t,
                                    ButtonKind::Secondary,
                                    "Select",
                                    t.sizes.control_sm,
                                )
                            });
                            let _ = slot.add(|ui| {
                                text_button(
                                    ui,
                                    &t,
                                    ButtonKind::Secondary,
                                    "Wire",
                                    t.sizes.control_sm,
                                )
                            });
                        },
                        |slot| {
                            let _ = slot.add(|ui| {
                                text_button(
                                    ui,
                                    &t,
                                    ButtonKind::Primary,
                                    "Route",
                                    t.sizes.control_sm,
                                )
                            });
                        },
                    );
            });
        vh.run_steps(3);
        assert_eq!(
            vh.get_by_label("Drawing tools").accesskit_node().role(),
            egui::accesskit::Role::Toolbar
        );
        vh.get_by_label("Select").focus();
        vh.run_steps(2);
        vh.key_press(Key::ArrowDown);
        vh.run_steps(2);
        assert!(vh.get_by_label("Wire").accesskit_node().is_focused());
        vh.key_press(Key::End);
        vh.run_steps(2);
        assert!(vh.get_by_label("Route").accesskit_node().is_focused());
        vh.key_press(Key::ArrowUp);
        vh.run_steps(2);
        assert!(vh.get_by_label("Wire").accesskit_node().is_focused());
        case.snapshot(&mut vh, "layout/toolbar-vertical");

        // 4. RTL horizontal Toolbar mirrors roving arrows (ArrowLeft moves forward).
        let mut rtl_h = testing::builder(t)
            .with_size(vec2(440.0, 80.0))
            .build_ui(|ui| {
                theme::set_direction(ui.ctx(), theme::Direction::Rtl);
                let _ = Toolbar::new(ui, "rtl_tb")
                    .bordered(true)
                    .accessible_label("RTL tools")
                    .show(
                        ui,
                        &t,
                        |slot| {
                            let _ = slot.add(|ui| {
                                text_button(
                                    ui,
                                    &t,
                                    ButtonKind::Secondary,
                                    "First",
                                    t.sizes.control_sm,
                                )
                            });
                            let _ = slot.add(|ui| {
                                text_button(
                                    ui,
                                    &t,
                                    ButtonKind::Secondary,
                                    "Second",
                                    t.sizes.control_sm,
                                )
                            });
                        },
                        |slot| {
                            let _ = slot.add(|ui| {
                                text_button(
                                    ui,
                                    &t,
                                    ButtonKind::Primary,
                                    "Third",
                                    t.sizes.control_sm,
                                )
                            });
                        },
                    );
            });
        rtl_h.run_steps(3);
        assert!(
            rtl_h.get_by_label("First").rect().left() > rtl_h.get_by_label("Third").rect().right()
        );
        rtl_h.get_by_label("First").focus();
        rtl_h.run_steps(2);
        rtl_h.key_press(Key::ArrowLeft);
        rtl_h.run_steps(2);
        assert!(rtl_h.get_by_label("Second").accesskit_node().is_focused());
        case.snapshot(&mut rtl_h, "layout/toolbar-rtl");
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

        // Interactive Item hover + pressed snapshots.
        let mut ih = testing::builder(t)
            .with_size(vec2(420.0, 120.0))
            .build_ui(|ui| {
                let _ = Item::new("Interactive part")
                    .id(ui, "hover_item")
                    .variant(ItemVariant::Outline)
                    .media_icon(ph::CPU, ItemMediaVariant::Icon)
                    .description("Hover and press coverage")
                    .interactive(true)
                    .show(ui, &t);
            });
        ih.run_steps(2);
        let item_rest_img = ih.render().expect("item rest frame");
        let ipos = ih
            .get_by_role_and_label(
                egui::accesskit::Role::Button,
                "Interactive part, Hover and press coverage",
            )
            .rect()
            .center();
        ih.hover_at(ipos);
        ih.run_steps(2);
        let item_hover_img = ih.render().expect("item hover frame");
        assert_ne!(
            item_hover_img.as_raw(),
            item_rest_img.as_raw(),
            "item hover must render visible hover styling"
        );
        case.snapshot(&mut ih, "layout/item-hover");
        ih.event(egui::Event::PointerButton {
            pos: ipos,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: Modifiers::NONE,
        });
        ih.run_steps(2);
        let item_pressed_img = ih.render().expect("item pressed frame");
        assert_ne!(
            item_pressed_img.as_raw(),
            item_hover_img.as_raw(),
            "item pressed must differ from hover"
        );
        case.snapshot(&mut ih, "layout/item-pressed");

        // Empty variants + legacy empty_state.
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

#[test]
fn list_row_states_and_rtl() {
    testing::steps(|case| {
        let t = case.tokens;

        #[derive(Default)]
        struct LState {
            selected: usize,
            disabled_clicks: usize,
        }
        let mut h = testing::builder(t)
            .with_size(vec2(360.0, 220.0))
            .build_ui_state(
                |ui, st: &mut LState| {
                    let job0 = tokito_ui::icons::icon_text(
                        ph::CPU,
                        t.sizes.icon_base,
                        "LM2596S-3.3",
                        t.typography.label,
                        t.colors.foreground,
                    );
                    if list_row(ui, &t, job0, st.selected == 0).clicked() {
                        st.selected = 0;
                    }
                    let job1 = tokito_ui::icons::icon_text(
                        ph::LIGHTNING,
                        t.sizes.icon_base,
                        "TPS62130A",
                        t.typography.label,
                        t.colors.foreground,
                    );
                    if list_row(ui, &t, job1, st.selected == 1).clicked() {
                        st.selected = 1;
                    }
                    ui.add_enabled_ui(false, |ui| {
                        let job2 = tokito_ui::icons::icon_text(
                            ph::ARCHIVE,
                            t.sizes.icon_base,
                            "Discontinued",
                            t.typography.label,
                            t.colors.disabled_foreground,
                        );
                        if list_row(ui, &t, job2, false).clicked() {
                            st.disabled_clicks += 1;
                        }
                    });
                },
                LState::default(),
            );
        h.run_steps(2);
        assert!(h
            .get_by_label("Discontinued")
            .accesskit_node()
            .is_disabled());
        assert!(h.get_by_label("LM2596S-3.3").rect().height() >= 24.0);
        let lr_rest_img = h.render().expect("list-row rest frame");
        case.snapshot(&mut h, "layout/list-row-states");

        h.key_press(Key::Tab);
        h.run_steps(2);
        assert!(h.get_by_label("LM2596S-3.3").accesskit_node().is_focused());
        assert!(
            testing::stroke_colours(&h).contains(&t.colors.ring),
            "focused list_row must render focus ring"
        );
        let lr_focus_img = h.render().expect("list-row focus frame");
        case.snapshot(&mut h, "layout/list-row-focus");

        h.ctx.memory_mut(|m| {
            if let Some(fid) = m.focused() {
                m.surrender_focus(fid);
            }
        });
        h.run_steps(2);
        let pos = h.get_by_label("TPS62130A").rect().center();
        h.hover_at(pos);
        h.run_steps(2);
        assert!(
            !testing::stroke_colours(&h).contains(&t.colors.ring),
            "list-row hover snapshot must not carry a leftover focus ring"
        );
        let lr_hover_img = h.render().expect("list-row hover frame");
        assert_ne!(
            lr_hover_img.as_raw(),
            lr_focus_img.as_raw(),
            "list-row hover must differ from focus"
        );
        assert_ne!(
            lr_hover_img.as_raw(),
            lr_rest_img.as_raw(),
            "list-row hover must render visible hover styling"
        );
        case.snapshot(&mut h, "layout/list-row-hover");

        h.event(egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: Modifiers::NONE,
        });
        h.run_steps(2);
        let lr_pressed_img = h.render().expect("list-row pressed frame");
        assert_ne!(
            lr_pressed_img.as_raw(),
            lr_hover_img.as_raw(),
            "list-row pressed must differ from hover"
        );
        case.snapshot(&mut h, "layout/list-row-pressed");
        h.event(egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::NONE,
        });
        h.run_steps(2);
        assert_eq!(h.state().selected, 1);

        h.get_by_label("Discontinued").click();
        h.run_steps(2);
        assert_eq!(h.state().disabled_clicks, 0);

        // Dedicated disabled list_row snapshot + click-ignored assertion.
        let mut dh = testing::builder(t)
            .with_size(vec2(320.0, 72.0))
            .build_ui_state(
                |ui, clicks: &mut usize| {
                    ui.add_enabled_ui(false, |ui| {
                        let job = tokito_ui::icons::icon_text(
                            ph::ARCHIVE,
                            t.sizes.icon_base,
                            "Discontinued",
                            t.typography.label,
                            t.colors.disabled_foreground,
                        );
                        if list_row(ui, &t, job, false).clicked() {
                            *clicks += 1;
                        }
                    });
                },
                0usize,
            );
        dh.run_steps(2);
        assert!(dh
            .get_by_label("Discontinued")
            .accesskit_node()
            .is_disabled());
        dh.get_by_label("Discontinued").click();
        dh.run_steps(2);
        assert_eq!(*dh.state(), 0);
        case.snapshot(&mut dh, "layout/list-row-disabled");

        // RTL list_row renders text right-aligned.
        let mut rh = testing::builder(t)
            .with_size(vec2(360.0, 90.0))
            .build_ui(|ui| {
                theme::set_direction(ui.ctx(), theme::Direction::Rtl);
                let job = tokito_ui::icons::icon_text(
                    ph::FOLDER,
                    t.sizes.icon_base,
                    "RTL Row",
                    t.typography.label,
                    t.colors.foreground,
                );
                let _ = list_row(ui, &t, job, true);
            });
        rh.run_steps(3);
        let texts = testing::painted_text(&rh);
        let title_x = texts
            .iter()
            .find(|(s, _, _)| s.contains("RTL Row"))
            .map(|(_, p, _)| p.x)
            .expect("RTL list_row title painted");
        assert!(
            title_x > 180.0,
            "RTL list_row title ({title_x}) should align toward right edge"
        );
        case.snapshot(&mut rh, "layout/list-row-rtl");
    });
}

#[test]
fn list_row_static_is_a_wrapping_label_not_a_control() {
    for tokens in [tokito_ui::Tokens::dark(), tokito_ui::Tokens::light()] {
        let t = tokens;
        let ctx = egui::Context::default();
        let mut sense = None;
        let output = testing::measure(&ctx, Default::default(), |ui| {
            ui.set_width(160.0);
            let job = tokito_ui::icons::icon_text(
                ph::WARNING,
                14.0,
                "Footprint asset for U3 is missing from this build",
                13.0,
                t.colors.warning,
            );
            let resp = list_row_static(ui, &t, job);
            sense = Some(resp.sense);
        });
        let text = output
            .shapes
            .iter()
            .find_map(|clipped| match &clipped.shape {
                egui::epaint::Shape::Text(text) if text.galley.job.text.contains("Footprint") => {
                    Some(text.clone())
                }
                _ => None,
            })
            .expect("row paints its text");
        assert!(text.galley.rows.len() >= 2, "text should wrap at 160");
        assert!(
            !sense.expect("row was drawn").senses_click(),
            "a static row must not sense clicks"
        );
    }
}

/// Where a row painted: its rect, then the icon and the text shapes.
struct RowPaint {
    rect: egui::Rect,
    icon: egui::epaint::TextShape,
    text: egui::epaint::TextShape,
}

fn paint_row(
    t: tokito_ui::Tokens,
    statik: bool,
    rtl: bool,
    width: f32,
    text: &str,
    needle: &str,
) -> RowPaint {
    let ctx = egui::Context::default();
    let mut rect = None;
    let output = testing::measure(&ctx, Default::default(), |ui| {
        if rtl {
            theme::set_direction(ui.ctx(), theme::Direction::Rtl);
        }
        ui.set_width(width);
        let job = tokito_ui::icons::icon_text(ph::WARNING, 14.0, text, 13.0, t.colors.warning);
        let resp = if statik {
            list_row_static(ui, &t, job)
        } else {
            list_row(ui, &t, job, false)
        };
        rect = Some(resp.rect);
    });
    let shapes: Vec<egui::epaint::TextShape> = output
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::epaint::Shape::Text(text) => Some(text.clone()),
            _ => None,
        })
        .collect();
    let text = shapes
        .iter()
        .find(|s| s.galley.job.text.contains(needle))
        .expect("row paints its text")
        .clone();
    let icon = shapes
        .iter()
        .find(|s| s.galley.job.text.contains(ph::WARNING))
        .expect("row paints its icon")
        .clone();
    RowPaint {
        rect: rect.expect("row was drawn"),
        icon,
        text,
    }
}

#[test]
fn a_static_row_lines_up_with_a_list_row() {
    for t in [tokito_ui::Tokens::dark(), tokito_ui::Tokens::light()] {
        let live = paint_row(t, false, false, 320.0, "Short finding", "Short");
        let fixed = paint_row(t, true, false, 320.0, "Short finding", "Short");
        let near = |a: f32, b: f32, what: &str| {
            assert!((a - b).abs() < 0.5, "{what}: list_row {a} vs static {b}");
        };
        near(
            live.text.pos.y - live.rect.top(),
            fixed.text.pos.y - fixed.rect.top(),
            "text top",
        );
        near(
            live.icon.pos.y - live.rect.top(),
            fixed.icon.pos.y - fixed.rect.top(),
            "icon top",
        );
        near(
            live.text.pos.x - live.rect.left(),
            fixed.text.pos.x - fixed.rect.left(),
            "text x",
        );
        assert_eq!(live.rect.height(), fixed.rect.height());
    }
}

#[test]
fn a_long_list_row_wraps_inside_its_row() {
    const LONG: &str =
        "drc.invalid_outline · a finding title far too long for one line of this narrow row";
    let rect = std::rc::Rc::new(std::cell::Cell::new(egui::Rect::NOTHING));
    let (draw_rect, check_rect) = (rect.clone(), rect);
    testing::snapshot(
        "layout/list-row-long-wraps",
        vec2(260.0, 200.0),
        move |ui, t| {
            let job = tokito_ui::icons::icon_text(
                ph::WARNING_CIRCLE,
                t.sizes.icon_base,
                LONG,
                t.typography.label,
                t.colors.foreground,
            );
            draw_rect.set(list_row(ui, t, job, false).rect);
        },
        move |h, t| {
            let rect = check_rect.get();
            for (text, pos, width) in testing::painted_text(h) {
                assert!(
                    pos.x + width <= rect.right() - t.spacing.s2_5 + 0.5,
                    "`{text}` ends at {} past the row padding at {}",
                    pos.x + width,
                    rect.right() - t.spacing.s2_5
                );
            }
            assert!(
                rect.height() > t.spacing.s6 + 1.0,
                "row is {} tall, a one-line row is {}",
                rect.height(),
                t.spacing.s6
            );
        },
    );
}

#[test]
fn a_detail_line_starts_at_its_rows_text() {
    const DETAIL: &str = "The board outline does not form a closed loop, so the fab cannot cut the board from the panel. Close the gap between the two end points.";
    let ui_right = std::rc::Rc::new(std::cell::Cell::new(0.0_f32));
    let (draw_right, check_right) = (ui_right.clone(), ui_right);
    let ui_left = std::rc::Rc::new(std::cell::Cell::new(0.0_f32));
    let (draw_left, check_left) = (ui_left.clone(), ui_left);
    testing::snapshot(
        "layout/list-row-detail",
        vec2(260.0, 260.0),
        move |ui, t| {
            ui.set_width(260.0);
            draw_right.set(ui.max_rect().right());
            draw_left.set(ui.max_rect().left());
            let job = |title: &str| {
                tokito_ui::icons::icon_text(
                    ph::WARNING_CIRCLE,
                    t.sizes.icon_base,
                    title,
                    t.typography.label,
                    t.colors.foreground,
                )
            };
            list_row(ui, t, job("Clickable title"), false);
            list_row_detail(ui, t, DETAIL);
            list_row_static(ui, t, job("Static title"));
            list_row_detail(ui, t, DETAIL);
        },
        move |h, t| {
            let painted = testing::painted_text(h);
            let title_x = |needle: &str| {
                painted
                    .iter()
                    .find(|(text, ..)| text.contains(needle))
                    .unwrap_or_else(|| panic!("`{needle}` was not painted"))
                    .1
                    .x
            };
            let details: Vec<_> = painted
                .iter()
                .filter(|(text, ..)| text.contains("board outline"))
                .collect();
            assert_eq!(details.len(), 2, "both detail lines are painted");
            for (title, (_, pos, width)) in ["Clickable title", "Static title"].iter().zip(details)
            {
                let title_x = title_x(title);
                assert!(
                    (pos.x - title_x).abs() <= 0.5,
                    "detail starts at {} but `{title}` starts at {title_x}",
                    pos.x
                );
                let want_x = check_left.get() + list_row_detail_indent(t);
                assert!(
                    (pos.x - want_x).abs() <= 0.5,
                    "detail starts at {} but the row's detail indent puts it at {want_x}",
                    pos.x
                );
                assert!(
                    pos.x + width <= check_right.get() - t.spacing.s2_5 + 0.5,
                    "detail ends at {} past the row padding",
                    pos.x + width
                );
            }
        },
    );
}

#[test]
fn a_wrapped_static_row_grows() {
    for t in [tokito_ui::Tokens::dark(), tokito_ui::Tokens::light()] {
        let long = "Footprint asset for U3 is missing from this build";
        let one = paint_row(t, true, false, 320.0, "Short finding", "Short");
        let wrapped = paint_row(t, true, false, 160.0, long, "Footprint");
        assert!(wrapped.text.galley.rows.len() >= 2, "text should wrap");
        assert!(
            wrapped.rect.height() > one.rect.height(),
            "wrapped {} vs one-line {}",
            wrapped.rect.height(),
            one.rect.height()
        );
    }
}

#[test]
fn a_wrapped_static_row_keeps_rtl_rows_at_the_start_edge() {
    for t in [tokito_ui::Tokens::dark(), tokito_ui::Tokens::light()] {
        let long = "Footprint asset for U3 is missing from this build";
        let p = paint_row(t, true, true, 160.0, long, "Footprint");
        assert!(p.text.galley.rows.len() >= 2, "text should wrap");
        let edges: Vec<f32> = p
            .text
            .galley
            .rows
            .iter()
            .map(|r| {
                // The last visible glyph's right edge: a row's logical rect is not pixel-snapped
                // like its glyphs, so it can sit up to a pixel off the painted text.
                let last = r
                    .glyphs
                    .iter()
                    .rev()
                    .find(|g| !g.chr.is_whitespace())
                    .expect("a wrapped row has a visible glyph");
                p.text.pos.x + r.pos.x + last.logical_rect().max.x
            })
            .collect();
        let expected = p.rect.right() - t.spacing.s2_5 - (p.icon.galley.size().x + t.spacing.s2);
        for edge in &edges {
            assert!(
                // egui snaps each wrapped row's left edge to a pixel and keeps its unrounded width, so a row's end can sit up to about 0.6 px off.
                (edge - expected).abs() < 1.0,
                "row edge {edge} should sit at the start edge {expected}: {edges:?}"
            );
        }
    }
}

/// Arrow presses keep reaching a focused resize handle. Without a focus lock egui moves
/// focus to the next widget after the first press, so a keyboard resize took one step.
#[test]
fn a_resize_handle_keeps_focus_across_arrow_presses() {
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
                        PanelSpec::new(30.0).min_size(10.0),
                        PanelSpec::new(70.0).min_size(10.0),
                    ];
                    let _ = ResizableGroup::new(ui, "keys")
                        .size(vec2(500.0, 200.0))
                        .show_controlled(ui, &t, &specs, &mut st.sizes, |ui, idx, _| {
                            // Widgets beside the handle for egui to move focus to.
                            let _ = ui.button(format!("Pane {}", idx + 1));
                        });
                },
                RState {
                    sizes: [30.0, 70.0],
                },
            );
        h.run_steps(2);
        h.get_by_label("Resize panels 1 and 2").focus();
        h.run_steps(2);
        let start = h.state().sizes[0];
        for _ in 0..5 {
            h.key_press(Key::ArrowRight);
            h.run_steps(2);
        }
        assert!(
            (h.state().sizes[0] - (start + 10.0)).abs() < 0.01,
            "five ArrowRight presses move the handle 2% each: {} -> {}",
            start,
            h.state().sizes[0]
        );
        assert!(
            h.get_by_label("Resize panels 1 and 2").is_focused(),
            "focus stays on the handle"
        );
        h.key_press(Key::ArrowLeft);
        h.run_steps(2);
        assert!(
            (h.state().sizes[0] - (start + 8.0)).abs() < 0.01,
            "ArrowLeft still resizes after five presses"
        );
        case.snapshot(&mut h, "layout/resizable-repeated-arrows");
    });
}

#[test]
fn themed_scrollbars_hover_and_drag_on_both_axes() {
    use egui::accesskit::Role;
    testing::steps(|case| {
        let t = case.tokens;
        for horizontal in [true, false] {
            let mut h = testing::builder(t)
                .with_size(vec2(320.0, 180.0))
                .build_ui_state(
                    |ui, offset: &mut egui::Vec2| {
                        let out = egui::ScrollArea::new([horizontal, !horizontal])
                            .auto_shrink(false)
                            .show_themed(ui, &t, |ui| {
                                ui.set_min_size(if horizontal {
                                    vec2(640.0, 100.0)
                                } else {
                                    vec2(240.0, 360.0)
                                });
                                ui.label("Scrollable content");
                            });
                        *offset = out.state.clamped_offset();
                    },
                    egui::Vec2::ZERO,
                );
            h.run_steps(5);
            let bar = h.get_by_role(Role::ScrollBar).rect();
            assert_eq!(bar.width().min(bar.height()), t.sizes.scrollbar_width);
            let start = bar.min + bar.size() * 0.25;
            h.event(egui::Event::PointerMoved(start));
            h.run_steps(12);
            let thumb_at = |output: &egui::FullOutput, point, fill| {
                let mut found = false;
                testing::visit_shapes(output, |shape| {
                    if let egui::Shape::Rect(rect) = shape {
                        found |= rect.rect.contains(point) && rect.fill == fill;
                    }
                });
                found
            };
            assert!(thumb_at(h.output(), start, t.colors.border_strong));
            let name = if horizontal {
                "layout/scroll-hover-horizontal"
            } else {
                "layout/scroll-hover-vertical"
            };
            case.snapshot(&mut h, name);
            h.event(egui::Event::PointerButton {
                pos: start,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: Modifiers::NONE,
            });
            h.run_steps(2);
            h.event(egui::Event::PointerMoved(bar.center()));
            h.run_steps(4);
            assert!(thumb_at(h.output(), bar.center(), t.colors.primary));
            assert!(if horizontal {
                h.state().x > 0.0
            } else {
                h.state().y > 0.0
            });
        }
    });
}
