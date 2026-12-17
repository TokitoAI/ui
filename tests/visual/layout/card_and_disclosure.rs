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
fn card_variants_sizes_and_states() {
    testing::steps(|case| {
        let t = case.tokens;

        // Static grid: all 4 CardVariants x Default/Sm sizes with full slot set.
        case.render("layout/card-matrix", [640.0, 420.0], |ui, t| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = vec2(t.spacing.s3, t.spacing.s3);
                for (name, variant, size) in [
                    ("Default card", CardVariant::Default, CardSize::Default),
                    ("Outlined Sm", CardVariant::Outlined, CardSize::Sm),
                ] {
                    let _ = Card::new()
                        .id(ui, name)
                        .variant(variant)
                        .size(size)
                        .width(290.0)
                        .show(ui, t, |ui, slots| {
                            slots.header_simple(ui, name, Some("Header description"), |ui| {
                                let _ = text_button(
                                    ui,
                                    t,
                                    ButtonKind::Secondary,
                                    "Action",
                                    t.sizes.control_sm,
                                );
                            });
                            slots.content(ui, |ui| {
                                ui.label("Card body content");
                            });
                            slots.footer(ui, true, |ui| {
                                ui.label("Footer meta");
                            });
                        });
                }
            });
            ui.add_space(t.spacing.s3);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = vec2(t.spacing.s3, t.spacing.s3);
                for (name, variant, size) in [
                    ("Muted card", CardVariant::Muted, CardSize::Default),
                    ("Flush Sm", CardVariant::Flush, CardSize::Sm),
                ] {
                    let _ = Card::new()
                        .id(ui, name)
                        .variant(variant)
                        .size(size)
                        .width(290.0)
                        .show(ui, t, |ui, slots| {
                            slots.header_simple(ui, name, Some("Slot summary"), |_| {});
                            slots.content(ui, |ui| {
                                ui.label("Body slot");
                            });
                            slots.footer(ui, false, |ui| {
                                ui.label("Footer slot");
                            });
                        });
                }
            });
        });

        // Interactive Card + new_tile: focus-visible, click, and disabled states.
        #[derive(Default)]
        struct St {
            card_clicks: usize,
            disabled_clicks: usize,
            tile_clicks: usize,
        }
        let mut h = testing::builder(t)
            .with_size(vec2(520.0, 200.0))
            .build_ui_state(
                |ui, st: &mut St| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = t.spacing.s3;
                        let r = Card::new()
                            .id(ui, "icard")
                            .interactive(true)
                            .accessible_name("Active project")
                            .width(160.0)
                            .show(ui, &t, |ui, slots| {
                                slots.header_simple(ui, "Active project", Some("3 sheets"), |_| {});
                            });
                        if r.response.clicked() {
                            st.card_clicks += 1;
                        }
                        let dr = Card::new()
                            .id(ui, "dcard")
                            .interactive(true)
                            .disabled(true)
                            .accessible_name("Archived project")
                            .width(160.0)
                            .show(ui, &t, |ui, slots| {
                                slots.header_simple(
                                    ui,
                                    "Archived project",
                                    Some("Read only"),
                                    |_| {},
                                );
                            });
                        if dr.response.clicked() {
                            st.disabled_clicks += 1;
                        }
                        if new_tile(ui, &t, "New board", Some("2-layer"), vec2(150.0, 120.0))
                            .clicked()
                        {
                            st.tile_clicks += 1;
                        }
                    });
                },
                St::default(),
            );
        h.run_steps(2);
        assert_eq!(
            h.get_by_role_and_label(egui::accesskit::Role::Button, "Active project")
                .accesskit_node()
                .role(),
            egui::accesskit::Role::Button
        );
        assert!(h
            .get_by_role_and_label(egui::accesskit::Role::Button, "Archived project")
            .accesskit_node()
            .is_disabled());
        assert_eq!(
            h.get_by_label("New board, 2-layer").accesskit_node().role(),
            egui::accesskit::Role::Button
        );
        let rest_img = h.render().expect("card rest frame");
        h.key_press(Key::Tab);
        h.run_steps(2);
        assert!(
            testing::stroke_colours(&h).contains(&t.colors.ring),
            "focused card must render focus ring"
        );
        let focus_img = h.render().expect("card focus frame");
        case.snapshot(&mut h, "layout/card-interactive-focus");

        clear_focus(&mut h);
        let card_pos = h
            .get_by_role_and_label(egui::accesskit::Role::Button, "Active project")
            .rect()
            .center();
        h.hover_at(card_pos);
        h.run_steps(2);
        assert!(
            !testing::stroke_colours(&h).contains(&t.colors.ring),
            "card hover snapshot must not carry a leftover focus ring"
        );
        let hover_img = h.render().expect("card hover frame");
        assert_ne!(
            hover_img.as_raw(),
            focus_img.as_raw(),
            "card hover must differ from focus"
        );
        assert_ne!(
            hover_img.as_raw(),
            rest_img.as_raw(),
            "card hover must render visible hover styling"
        );
        case.snapshot(&mut h, "layout/card-interactive-hover");

        h.event(egui::Event::PointerButton {
            pos: card_pos,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: egui::Modifiers::NONE,
        });
        h.run_steps(2);
        let pressed_img = h.render().expect("card pressed frame");
        assert_ne!(
            pressed_img.as_raw(),
            hover_img.as_raw(),
            "card pressed must differ from hover"
        );
        case.snapshot(&mut h, "layout/card-interactive-pressed");
        h.event(egui::Event::PointerButton {
            pos: card_pos,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        });
        h.run_steps(2);
        assert_eq!(h.state().card_clicks, 1);

        h.get_by_role_and_label(egui::accesskit::Role::Button, "Archived project")
            .click();
        h.run_steps(2);
        assert_eq!(h.state().disabled_clicks, 0);
        h.get_by_label("New board, 2-layer").click();
        h.run_steps(2);
        assert_eq!(h.state().tile_clicks, 1);

        // Dedicated disabled interactive card state snapshot + click ignored assertion.
        let mut dh = testing::builder(t)
            .with_size(vec2(260.0, 130.0))
            .build_ui_state(
                |ui, clicks: &mut usize| {
                    let r = Card::new()
                        .id(ui, "dis_card_only")
                        .interactive(true)
                        .disabled(true)
                        .accessible_name("Locked project")
                        .width(220.0)
                        .show(ui, &t, |ui, s| {
                            s.header(ui, |ui, hdr| {
                                hdr.title(ui, "Locked project");
                                hdr.description(ui, "Read-only archive");
                            });
                        });
                    if r.response.clicked() {
                        *clicks += 1;
                    }
                },
                0usize,
            );
        dh.run_steps(2);
        assert!(dh
            .get_by_role_and_label(egui::accesskit::Role::Button, "Locked project")
            .accesskit_node()
            .is_disabled());
        dh.get_by_role_and_label(egui::accesskit::Role::Button, "Locked project")
            .click();
        dh.run_steps(2);
        assert_eq!(*dh.state(), 0);
        case.snapshot(&mut dh, "layout/card-interactive-disabled");
    });
}

#[test]
fn collapsible_and_accordion_keyboard() {
    testing::steps(|case| {
        let t = case.tokens;

        // Collapsible: closed -> keyboard Space opens -> disabled stays closed + RTL.
        #[derive(Default)]
        struct CState {
            open: bool,
            disabled_open: bool,
        }
        let mut ch = testing::builder(t)
            .with_size(vec2(380.0, 200.0))
            .build_ui_state(
                |ui, st: &mut CState| {
                    let _ = Collapsible::new(ui, "c1").show_controlled(
                        ui,
                        &t,
                        &mut st.open,
                        "Thermal margins",
                        |ui| {
                            ui.label("Junction peak 78 C");
                        },
                    );
                    ui.add_space(t.spacing.s2);
                    let _ = Collapsible::new(ui, "c2").disabled(true).show_controlled(
                        ui,
                        &t,
                        &mut st.disabled_open,
                        "Locked notes",
                        |ui| {
                            ui.label("Hidden");
                        },
                    );
                },
                CState::default(),
            );
        ch.run_steps(2);
        assert_eq!(
            ch.get_by_label("Thermal margins")
                .accesskit_node()
                .data()
                .is_expanded(),
            Some(false)
        );
        assert!(ch
            .get_by_label("Locked notes")
            .accesskit_node()
            .is_disabled());
        case.snapshot(&mut ch, "layout/collapsible-closed");

        ch.key_press(Key::Tab);
        ch.run_steps(2);
        ch.key_press(Key::Space);
        ch.run_steps(3);
        assert!(ch.state().open);
        assert_eq!(
            ch.get_by_role_and_label(egui::accesskit::Role::DisclosureTriangle, "Thermal margins",)
                .accesskit_node()
                .data()
                .is_expanded(),
            Some(true)
        );
        case.snapshot(&mut ch, "layout/collapsible-open");

        // Accordion: Single collapsible + Multiple + Bordered + Separated + keyboard Up/Down/Home/End.
        struct AState {
            single: AccordionState,
            multi: AccordionState,
        }
        let mut ah = testing::builder(t)
            .with_size(vec2(440.0, 420.0))
            .build_ui_state(
                |ui, st: &mut AState| {
                    let _ = Accordion::new(ui, "acc_single")
                        .variant(AccordionVariant::Bordered)
                        .show_controlled(ui, &t, &mut st.single, |acc| {
                            acc.item("s1", "First section", |ui| {
                                ui.label("Single body 1");
                            });
                            acc.item("s2", "Second section", |ui| {
                                ui.label("Single body 2");
                            });
                            acc.item_disabled("s3", "Disabled section", true, |ui| {
                                ui.label("Never shown");
                            });
                        });
                    ui.add_space(t.spacing.s3);
                    let _ = Accordion::new(ui, "acc_multi")
                        .kind(AccordionType::Multiple)
                        .variant(AccordionVariant::Separated)
                        .show_controlled(ui, &t, &mut st.multi, |acc| {
                            acc.item("m1", "Multi A", |ui| {
                                ui.label("Multi content A");
                            });
                            acc.item("m2", "Multi B", |ui| {
                                ui.label("Multi content B");
                            });
                        });
                },
                AState {
                    single: AccordionState::single(Some("s1".into())),
                    multi: AccordionState::multiple(["m1", "m2"]),
                },
            );
        ah.run_steps(2);
        assert_eq!(
            ah.get_by_role_and_label(egui::accesskit::Role::Button, "First section")
                .accesskit_node()
                .data()
                .is_expanded(),
            Some(true)
        );
        assert_eq!(
            ah.get_by_role_and_label(egui::accesskit::Role::Button, "Second section")
                .accesskit_node()
                .data()
                .is_expanded(),
            Some(false)
        );
        assert!(ah
            .get_by_role_and_label(egui::accesskit::Role::Button, "Disabled section")
            .accesskit_node()
            .is_disabled());
        case.snapshot(&mut ah, "layout/accordion-initial");

        // Focus first header -> capture focus-visible snapshot -> ArrowDown moves focus to Second section -> Enter toggles it open and closes First.
        ah.get_by_role_and_label(egui::accesskit::Role::Button, "First section")
            .focus();
        ah.run_steps(2);
        case.snapshot(&mut ah, "layout/accordion-focus");
        ah.key_press(Key::ArrowDown);
        ah.run_steps(2);
        ah.key_press(Key::Enter);
        ah.run_steps(3);
        assert!(!ah.state().single.is_open("s1"));
        assert!(ah.state().single.is_open("s2"));
        case.snapshot(&mut ah, "layout/accordion-after-arrow-enter");

        // Home/End jump across enabled headers (skipping Disabled section).
        ah.key_press(Key::Home);
        ah.run_steps(2);
        assert!(ah
            .get_by_role_and_label(egui::accesskit::Role::Button, "First section")
            .accesskit_node()
            .is_focused());
        ah.key_press(Key::End);
        ah.run_steps(2);
        assert!(ah
            .get_by_role_and_label(egui::accesskit::Role::Button, "Second section")
            .accesskit_node()
            .is_focused());

        // Multiple accordion toggles items independently.
        ah.get_by_role_and_label(egui::accesskit::Role::Button, "Multi A")
            .click();
        ah.run_steps(3);
        assert!(!ah.state().multi.is_open("m1"));
        assert!(ah.state().multi.is_open("m2"));
        case.snapshot(&mut ah, "layout/accordion-multiple-toggled");

        // Hover and pressed states on First section (focus cleared so hover is isolated).
        clear_focus(&mut ah);
        let acc_rest_img = ah.render().expect("accordion rest frame");
        let acc_pos = ah
            .get_by_role_and_label(egui::accesskit::Role::Button, "First section")
            .rect()
            .center();
        ah.hover_at(acc_pos);
        ah.run_steps(2);
        assert!(
            !testing::stroke_colours(&ah).contains(&t.colors.ring),
            "accordion hover snapshot must not carry a focus ring"
        );
        let acc_hover_img = ah.render().expect("accordion hover frame");
        assert_ne!(
            acc_hover_img.as_raw(),
            acc_rest_img.as_raw(),
            "accordion hover must render visible hover styling"
        );
        case.snapshot(&mut ah, "layout/accordion-hover");
        ah.event(egui::Event::PointerButton {
            pos: acc_pos,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: egui::Modifiers::NONE,
        });
        ah.run_steps(2);
        let acc_pressed_img = ah.render().expect("accordion pressed frame");
        assert_ne!(
            acc_pressed_img.as_raw(),
            acc_hover_img.as_raw(),
            "accordion pressed must differ from hover"
        );
        case.snapshot(&mut ah, "layout/accordion-pressed");
        ah.event(egui::Event::PointerButton {
            pos: acc_pos,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        });
        ah.run_steps(2);

        // Dedicated disabled accordion snapshot + click-ignored assertion.
        let mut dah = testing::builder(t)
            .with_size(vec2(380.0, 120.0))
            .build_ui_state(
                |ui, st: &mut AccordionState| {
                    let _ = Accordion::new(ui, "acc_dis_only")
                        .variant(AccordionVariant::Bordered)
                        .show_controlled(ui, &t, st, |acc| {
                            acc.item_disabled("d1", "Read-only rules", true, |ui| {
                                ui.label("Cannot expand");
                            });
                        });
                },
                AccordionState::single(None),
            );
        dah.run_steps(2);
        assert!(dah
            .get_by_role_and_label(egui::accesskit::Role::Button, "Read-only rules")
            .accesskit_node()
            .is_disabled());
        dah.get_by_role_and_label(egui::accesskit::Role::Button, "Read-only rules")
            .click();
        dah.run_steps(2);
        assert!(!dah.state().is_open("d1"));
        case.snapshot(&mut dah, "layout/accordion-disabled");

        // RTL collapsible verification with geometry + click assertion.
        let mut rh = testing::builder(t)
            .with_size(vec2(320.0, 120.0))
            .build_ui_state(
                |ui, open: &mut bool| {
                    theme::set_direction(ui.ctx(), theme::Direction::Rtl);
                    let _ = Collapsible::new(ui, "rtl_c").show_controlled(
                        ui,
                        &t,
                        open,
                        "RTL disclosure",
                        |ui| {
                            ui.label("RTL body");
                        },
                    );
                },
                false,
            );
        rh.run_steps(3);
        let texts = testing::painted_text(&rh);
        let label_x = texts
            .iter()
            .find(|(s, _, _)| s == "RTL disclosure")
            .map(|(_, pos, _)| pos.x)
            .expect("RTL disclosure label painted");
        let caret_x = texts
            .iter()
            .find(|(s, _, _)| s == ph::CARET_LEFT)
            .map(|(_, pos, _)| pos.x)
            .expect("mirrored RTL caret painted");
        assert!(
            caret_x > label_x,
            "RTL caret ({caret_x}) should sit to the right of label ({label_x})"
        );
        case.snapshot(&mut rh, "layout/collapsible-rtl");
        rh.get_by_role_and_label(egui::accesskit::Role::DisclosureTriangle, "RTL disclosure")
            .click();
        rh.run_steps(3);
        assert!(*rh.state());
    });
}

#[test]
fn card_slots_follow_the_layout_direction() {
    testing::steps(|case| {
        let t = case.tokens;
        for dir in [theme::Direction::Ltr, theme::Direction::Rtl] {
            let mut h = testing::builder(t)
                .with_size([360.0, 230.0])
                .build_ui(move |ui| {
                    theme::set_direction(ui.ctx(), dir);
                    let _ = Card::new()
                        .id(ui, "slots")
                        .width(340.0)
                        .show(ui, &t, |ui, slots| {
                            slots.header_simple(ui, "Card title", Some("Card description"), |ui| {
                                let _ = text_button(
                                    ui,
                                    &t,
                                    ButtonKind::Secondary,
                                    "Action",
                                    t.sizes.control_sm,
                                );
                            });
                            slots.content(ui, |ui| {
                                ui.label("Card body");
                            });
                            slots.footer(ui, true, |ui| {
                                ui.label("Footer note");
                                ui.label("Second note");
                            });
                        });
                });
            h.run_steps(3);

            let title = testing::text_span(&h, "Card title");
            let description = testing::text_span(&h, "Card description");
            let body = testing::text_span(&h, "Card body");
            let first = testing::text_span(&h, "Footer note");
            let second = testing::text_span(&h, "Second note");
            let action = testing::text_span(&h, "Action");
            let same = |a: f32, b: f32| (a - b).abs() < 1.0;
            if dir == theme::Direction::Rtl {
                assert!(
                    same(title.1, description.1) && same(title.1, body.1) && same(title.1, first.1),
                    "RTL slots share the right edge: {title:?} {description:?} {body:?} {first:?}"
                );
                assert!(second.1 < first.0, "RTL footer items run right to left");
                assert!(action.1 < title.0, "RTL action sits at the end (left) edge");
                case.snapshot(&mut h, "layout/card-slots-rtl");
            } else {
                assert!(
                    same(title.0, description.0) && same(title.0, body.0) && same(title.0, first.0),
                    "LTR slots share the left edge: {title:?} {description:?} {body:?} {first:?}"
                );
                assert!(second.0 > first.1, "LTR footer items run left to right");
                assert!(
                    action.0 > title.1,
                    "LTR action sits at the end (right) edge"
                );
            }
        }
    });
}
