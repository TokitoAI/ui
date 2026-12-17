//! Studio rows and panels start at the inline start edge of the layout direction.
use egui::vec2;
use egui_kittest::kittest::Queryable;
use tokito_ui::brand::{Plan, PlanIcon};
use tokito_ui::studio::*;
use tokito_ui::{icons, testing, theme};

const DIRECTIONS: [theme::Direction; 2] = [theme::Direction::Ltr, theme::Direction::Rtl];

#[test]
fn an_action_row_starts_with_its_chip_and_ends_with_its_button() {
    testing::steps(|case| {
        let t = case.tokens;
        for dir in DIRECTIONS {
            let mut h = testing::builder(t)
                .with_size(vec2(420.0, 80.0))
                .build_ui(move |ui| {
                    theme::set_direction(ui.ctx(), dir);
                    action_row(
                        ui,
                        &t,
                        icons::ph::TRASH,
                        "Bench supply",
                        "Moved to the trash 2 days ago",
                        "Restore",
                    );
                });
            h.run_steps(3);
            let title = testing::text_span(&h, "Bench supply");
            let detail = testing::text_span(&h, "Moved to the trash 2 days ago");
            let button = h.get_by_label("Restore Bench supply").rect();
            if dir == theme::Direction::Rtl {
                assert!(
                    title.1 > 420.0 / 2.0 && title.0 > button.right(),
                    "RTL title starts at the right, after the chip: {title:?}"
                );
                assert!(
                    (title.1 - detail.1).abs() < 1.0,
                    "RTL title and detail share the right edge: {title:?} {detail:?}"
                );
                assert!(
                    button.left() < 40.0,
                    "RTL button is at the left: {button:?}"
                );
                case.snapshot(&mut h, "studio/action-row-rtl");
            } else {
                assert!(
                    title.0 < 60.0 + 40.0,
                    "LTR title starts at the left: {title:?}"
                );
                assert!(
                    (title.0 - detail.0).abs() < 1.0,
                    "LTR title and detail share the left edge: {title:?} {detail:?}"
                );
                assert!(button.right() > 420.0 - 40.0, "LTR button is at the right");
            }
        }
    });
}

#[test]
fn settings_facts_put_the_label_at_the_start_and_the_value_at_the_end() {
    testing::steps(|case| {
        let t = case.tokens;
        for dir in DIRECTIONS {
            let mut h = testing::builder(t)
                .with_size(vec2(360.0, 120.0))
                .build_ui(move |ui| {
                    theme::set_direction(ui.ctx(), dir);
                    settings_facts(
                        ui,
                        &t,
                        &[
                            Fact::new("Plan", "Professional"),
                            Fact::mono("Organization ID", "org_01HZX3"),
                        ],
                    );
                });
            h.run_steps(3);
            let label = testing::text_span(&h, "Plan");
            let value = testing::text_span(&h, "Professional");
            if dir == theme::Direction::Rtl {
                assert!(label.1 > 360.0 - 40.0, "RTL label at the right: {label:?}");
                assert!(value.0 < 40.0, "RTL value at the left: {value:?}");
                case.snapshot(&mut h, "studio/settings-facts-rtl");
            } else {
                assert!(label.0 < 40.0, "LTR label at the left: {label:?}");
                assert!(value.1 > 360.0 - 40.0, "LTR value at the right: {value:?}");
            }
        }
    });
}

#[test]
fn the_composer_and_the_activity_line_start_at_the_start_edge() {
    testing::steps(|case| {
        let t = case.tokens;
        for dir in DIRECTIONS {
            let mut h = testing::builder(t)
                .with_size(vec2(420.0, 300.0))
                .build_ui(move |ui| {
                    theme::set_direction(ui.ctx(), dir);
                    chat_activity(ui, &t, "activity", "Thinking", "");
                    let mut state = ChatComposerState::default();
                    chat_composer(ui, &t, &mut state, "Ask a question");
                });
            h.run_steps(3);
            let activity = testing::text_span(&h, "Thinking");
            let hint = testing::text_span(&h, "Ask a question");
            if dir == theme::Direction::Rtl {
                assert!(
                    activity.0 > 420.0 / 2.0,
                    "RTL activity at the right: {activity:?}"
                );
                assert!(hint.1 > 420.0 / 2.0, "RTL hint hugs the right: {hint:?}");
                case.snapshot(&mut h, "studio/composer-activity-rtl");
            } else {
                assert!(
                    activity.1 < 420.0 / 2.0,
                    "LTR activity at the left: {activity:?}"
                );
                assert!(hint.0 < 420.0 / 2.0, "LTR hint hugs the left: {hint:?}");
            }
        }
    });
}

#[test]
fn the_settings_screen_mirrors_end_to_end() {
    const W: f32 = 640.0;
    const SIDEBAR: f32 = 180.0;
    testing::steps(|case| {
        let t = case.tokens;
        for dir in DIRECTIONS {
            let mut h = testing::builder(t)
                .with_size(vec2(W, 520.0))
                .build_ui(move |ui| {
                    theme::set_direction(ui.ctx(), dir);
                    let mut name = String::from("Ada");
                    settings_shell(
                        ui,
                        &t,
                        SIDEBAR,
                        500.0,
                        "content",
                        |ui| {
                            nav_group_label(ui, &t, "App", true);
                            let _ = nav_account_item(ui, &t, None, true);
                        },
                        |ui| {
                            settings_page(ui, &t, "General", |ui| {
                                settings_section_note(ui, &t, "Billing", "Charged monthly");
                                settings_card(ui, &t, |ui| {
                                    let mut row = SettingsRow::new("Display name");
                                    row.description = Some("Shown to your teammates.");
                                    settings_row(ui, &t, row, |ui| {
                                        settings_value(ui, &t, "Ada");
                                    });
                                    let mut row = SettingsRow::new("Plan");
                                    row.leading = Some(Leading::Glyph(icons::ph::GEAR_SIX));
                                    row.badge = Some(RowBadge::new(
                                        tokito_ui::components::BannerKind::Info,
                                        "Beta",
                                    ));
                                    row.clickable = true;
                                    settings_row(ui, &t, row, |_| {});
                                    let mut row = SettingsRow::new("Nickname");
                                    row.error = Some("Use fewer characters.");
                                    settings_row(ui, &t, row, |ui| {
                                        let _ = inline_text_field(
                                            ui,
                                            &t,
                                            "nick",
                                            &mut name,
                                            "Nickname",
                                            120.0,
                                            FieldStatus::Failed("x"),
                                        );
                                    });
                                });
                                settings_footnote(
                                    ui,
                                    &t,
                                    "Changes apply to every project you open, and can be undone from the history.",
                                );
                            });
                        },
                    );
                });
            h.run_steps(4);
            let main_left = if dir == theme::Direction::Rtl {
                0.0
            } else {
                SIDEBAR
            };
            let main_right = main_left + (W - SIDEBAR);
            let nav = h.get_by_label("Not signed in").rect();
            let group = testing::text_span(&h, "App");
            let title = testing::text_span(&h, "General");
            let section = testing::text_span(&h, "Billing");
            let note = testing::text_span(&h, "Charged monthly");
            let label = testing::text_span(&h, "Display name");
            let described = testing::text_span(&h, "Shown to your teammates.");
            let value = testing::text_span(&h, "Ada");
            let plan = testing::text_span(&h, "Plan");
            let badge = h.get_by_label("Beta").rect();
            let error = testing::text_span(&h, "Use fewer characters.");
            let field = h
                .get_by_role_and_label(egui::Role::TextInput, "Nickname")
                .rect();
            let footnote = testing::text_span(
                &h,
                "Changes apply to every project you open, and can be undone from the history.",
            );
            let near = |a: f32, b: f32| (a - b).abs() < 1.5;
            if dir == theme::Direction::Rtl {
                assert!(
                    nav.left() >= W - SIDEBAR,
                    "sidebar is on the right: {nav:?}"
                );
                assert!(
                    group.0 >= W - SIDEBAR && group.1 > W - 40.0,
                    "group label: {group:?}"
                );
                assert!(
                    title.1 > main_right - 40.0 && title.1 < main_right,
                    "title: {title:?}"
                );
                assert!(
                    near(section.1, title.1),
                    "section starts where the title does"
                );
                assert!(
                    note.0 < main_left + 80.0,
                    "section note ends the row: {note:?}"
                );
                assert!(
                    label.1 > main_right - 60.0,
                    "label starts at the right: {label:?}"
                );
                assert!(near(described.1, label.1), "description under the label");
                assert!(value.0 < main_left + 60.0, "value at the left: {value:?}");
                assert!(
                    plan.1 > main_right - 100.0 && badge.right() < plan.0,
                    "badge follows the label"
                );
                assert!(
                    near(error.1, label.1),
                    "the problem starts at the label's edge"
                );
                assert!(
                    field.left() < main_left + 100.0,
                    "field at the control end: {field:?}"
                );
                assert!(
                    footnote.1 > main_right - 40.0,
                    "footnote starts at the right: {footnote:?}"
                );
                case.snapshot(&mut h, "studio/settings-screen-rtl");
            } else {
                assert!(nav.right() <= SIDEBAR, "sidebar is on the left: {nav:?}");
                assert!(group.0 < 40.0, "group label: {group:?}");
                assert!(
                    title.0 > main_left && title.0 < main_left + 40.0,
                    "title: {title:?}"
                );
                assert!(
                    near(section.0, title.0),
                    "section starts where the title does"
                );
                assert!(
                    note.1 > main_right - 80.0,
                    "section note ends the row: {note:?}"
                );
                assert!(
                    label.0 < main_left + 60.0,
                    "label starts at the left: {label:?}"
                );
                assert!(near(described.0, label.0), "description under the label");
                assert!(value.1 > main_right - 60.0, "value at the right: {value:?}");
                assert!(
                    plan.0 < main_left + 100.0 && badge.left() > plan.1,
                    "badge follows the label"
                );
                assert!(
                    near(error.0, label.0),
                    "the problem starts at the label's edge"
                );
                assert!(
                    field.right() > main_right - 100.0,
                    "field at the control end: {field:?}"
                );
                assert!(
                    footnote.0 < main_left + 40.0,
                    "footnote starts at the left: {footnote:?}"
                );
            }
        }
    });
}

fn lay_out<'a>(
    t: tokito_ui::Tokens,
    dir: theme::Direction,
    size: egui::Vec2,
    mut draw: impl FnMut(&mut egui::Ui, &tokito_ui::Tokens) + 'a,
) -> egui_kittest::Harness<'a> {
    let mut h = testing::builder(t).with_size(size).build_ui(move |ui| {
        theme::set_direction(ui.ctx(), dir);
        draw(ui, &t);
    });
    h.run_steps(4);
    h
}

#[test]
fn chat_bubbles_start_at_the_start_edge_and_the_person_sits_at_the_end() {
    const W: f32 = 420.0;
    let near = |a: f32, b: f32| (a - b).abs() < 1.5;
    testing::steps(|case| {
        let t = case.tokens;
        for dir in DIRECTIONS {
            let rtl = dir == theme::Direction::Rtl;
            let bodies = |ui: &mut egui::Ui| {
                ui.label("Short");
                ui.label("A longer second line of the reply");
            };
            let mut assistant = lay_out(t, dir, vec2(W, 120.0), |ui, t| {
                chat_bubble(ui, t, BubbleKind::Assistant, bodies);
            });
            let avatar = assistant.get_by_label("Assistant").rect();
            let (short, long) = (
                testing::text_span(&assistant, "Short"),
                testing::text_span(&assistant, "A longer second line of the reply"),
            );
            if rtl {
                assert!(
                    avatar.left() > W / 2.0,
                    "RTL assistant avatar at the right: {avatar:?}"
                );
                assert!(
                    near(short.1, long.1),
                    "RTL body lines share the right edge: {short:?} {long:?}"
                );
            } else {
                assert!(
                    avatar.right() < W / 2.0,
                    "LTR assistant avatar at the left: {avatar:?}"
                );
                assert!(
                    near(short.0, long.0),
                    "LTR body lines share the left edge: {short:?} {long:?}"
                );
            }
            case.snapshot(
                &mut assistant,
                if rtl {
                    "studio/chat-bubble-assistant-rtl"
                } else {
                    "studio/chat-bubble-assistant-ltr"
                },
            );

            let user = lay_out(t, dir, vec2(W, 120.0), |ui, t| {
                chat_bubble(ui, t, BubbleKind::User, bodies);
            });
            let avatar = user.get_by_label("You").rect();
            let (short, long) = (
                testing::text_span(&user, "Short"),
                testing::text_span(&user, "A longer second line of the reply"),
            );
            if rtl {
                assert!(
                    avatar.right() < W / 2.0,
                    "RTL user avatar at the left: {avatar:?}"
                );
                assert!(
                    near(short.1, long.1),
                    "RTL body lines share the right edge: {short:?} {long:?}"
                );
            } else {
                assert!(
                    avatar.left() > W / 2.0,
                    "LTR user avatar at the right: {avatar:?}"
                );
                assert!(
                    near(short.0, long.0),
                    "LTR body lines share the left edge: {short:?} {long:?}"
                );
            }

            let typed = lay_out(t, dir, vec2(W, 80.0), |ui, t| {
                chat_user_message(ui, t, "Add a 12 V rail to the board.");
            });
            let avatar = typed.get_by_label("You").rect();
            if rtl {
                assert!(
                    avatar.right() < W / 2.0,
                    "RTL typed message avatar at the left: {avatar:?}"
                );
            } else {
                assert!(
                    avatar.left() > W / 2.0,
                    "LTR typed message avatar at the right: {avatar:?}"
                );
            }

            let mut kit = lay_out(t, dir, vec2(W, 200.0), |ui, t| {
                let _ = message(
                    ui,
                    t,
                    "m",
                    MessageOptions::new().avatar(MessageAvatar::Role(BubbleKind::Assistant)),
                    |ui| {
                        let _ = bubble(ui, t, "b", BubbleOptions::new(), |ui| {
                            ui.label("Short");
                            ui.label("A longer second line of the reply");
                        });
                        let _ = bubble(
                            ui,
                            t,
                            "d",
                            BubbleOptions::new().variant(BubbleVariant::Destructive),
                            |ui| ui.label("Could not run the check."),
                        );
                    },
                );
            });
            let (short, long) = (
                testing::text_span(&kit, "Short"),
                testing::text_span(&kit, "A longer second line of the reply"),
            );
            let failure = testing::text_span(&kit, "Could not run the check.");
            if rtl {
                assert!(
                    short.1 > W / 2.0 && near(short.1, long.1),
                    "RTL kit lines share the right edge: {short:?} {long:?}"
                );
                assert!(
                    failure.1 > W / 2.0,
                    "RTL destructive text is at the right: {failure:?}"
                );
                case.snapshot(&mut kit, "studio/chat-kit-start-rtl");
            } else {
                assert!(
                    short.0 < W / 2.0 && near(short.0, long.0),
                    "LTR kit lines share the left edge: {short:?} {long:?}"
                );
                assert!(
                    failure.0 < W / 2.0,
                    "LTR destructive text is at the left: {failure:?}"
                );
            }
        }
    });
}

#[test]
fn billing_and_account_parts_start_at_the_start_edge() {
    const W: f32 = 420.0;
    testing::steps(|case| {
        let t = case.tokens;
        for dir in DIRECTIONS {
            let rtl = dir == theme::Direction::Rtl;

            let mut meter = lay_out(t, dir, vec2(W, 140.0), |ui, t| {
                settings_card(ui, t, |ui| {
                    let mut m = UsageMeter::new("This week", "120", "635", 40);
                    m.reset_text = "Resets Monday";
                    m.right_text = "40% used";
                    usage_meter(ui, t, m);
                });
            });
            let label = testing::text_span(&meter, "This week");
            let count = testing::text_span(&meter, "120 left of 635");
            let reset = testing::text_span(&meter, "Resets Monday");
            let used = testing::text_span(&meter, "40% used");
            if rtl {
                assert!(
                    label.1 > W - 40.0 && count.0 < 40.0,
                    "RTL meter: {label:?} {count:?}"
                );
                assert!(
                    reset.1 > W - 40.0 && used.0 < 40.0,
                    "RTL meter footer: {reset:?} {used:?}"
                );
                case.snapshot(&mut meter, "studio/usage-meter-start-rtl");
            } else {
                assert!(
                    label.0 < 40.0 && count.1 > W - 40.0,
                    "LTR meter: {label:?} {count:?}"
                );
                assert!(
                    reset.0 < 40.0 && used.1 > W - 40.0,
                    "LTR meter footer: {reset:?} {used:?}"
                );
            }

            let pill = lay_out(t, dir, vec2(160.0, 60.0), |ui, t| {
                let _ = pill_link(ui, t, PillLink::new("Pro plan", PillTone::Neutral));
            });
            let text = testing::text_span(&pill, "Pro plan");
            let caret = testing::painted_text(&pill)
                .into_iter()
                .find(|(s, ..)| s == icons::ph::CARET_RIGHT || s == icons::ph::CARET_LEFT)
                .expect("the pill paints a caret");
            let caret_x = caret.1.x + caret.2 / 2.0;
            if rtl {
                assert_eq!(caret.0, icons::ph::CARET_LEFT, "RTL caret points left");
                assert!(
                    caret_x < text.0,
                    "RTL caret is after the text: {caret_x} {text:?}"
                );
            } else {
                assert_eq!(caret.0, icons::ph::CARET_RIGHT, "LTR caret points right");
                assert!(
                    caret_x > text.1,
                    "LTR caret is after the text: {caret_x} {text:?}"
                );
            }

            let ring = lay_out(t, dir, vec2(160.0, 60.0), |ui, t| {
                let mut r = UsageRing::for_window(40, false, false);
                r.label = Some("40%");
                let _ = usage_ring_button(ui, t, r, false);
            });
            let button = ring.get_by_role(egui::Role::Button).rect();
            let text = testing::text_span(&ring, "40%");
            let centre = (text.0 + text.1) / 2.0;
            if rtl {
                assert!(
                    centre < button.center().x,
                    "RTL ring is first, the label after it: {centre} {button:?}"
                );
            } else {
                assert!(
                    centre > button.center().x,
                    "LTR ring is first, the label after it: {centre} {button:?}"
                );
            }

            let info = AccountInfo::new("Ada Lovelace", "ada@example.com", &[]);
            let chip = lay_out(t, dir, vec2(200.0, 60.0), |ui, t| {
                let _ = account_chip(ui, t, &info);
            });
            let name = testing::text_span(&chip, "Ada Lovelace");
            let initials = testing::text_span(&chip, "AL");
            if rtl {
                assert!(
                    initials.0 > name.1,
                    "RTL avatar is before the name: {initials:?} {name:?}"
                );
            } else {
                assert!(
                    initials.1 < name.0,
                    "LTR avatar is before the name: {initials:?} {name:?}"
                );
            }

            let note = lay_out(t, dir, vec2(W, 40.0), |ui, t| {
                ui.with_layout(theme::horizontal(ui.ctx(), egui::Align::Min), |ui| {
                    let _ = usage_note(
                        ui,
                        t,
                        UsageRing::for_window(90, false, false),
                        "Credits are low.",
                        "Top up to keep going.",
                    );
                });
            });
            let ring_glyph_side =
                testing::text_span(&note, "Credits are low.Top up to keep going.");
            if rtl {
                assert!(
                    ring_glyph_side.1 < W - 10.0,
                    "RTL note text sits left of its ring: {ring_glyph_side:?}"
                );
            } else {
                assert!(
                    ring_glyph_side.0 > 10.0,
                    "LTR note text sits right of its ring: {ring_glyph_side:?}"
                );
            }

            let mut plan = lay_out(t, dir, vec2(260.0, 300.0), |ui, t| {
                let mut o = PlanOption::new(
                    PlanIcon::Bundled(Plan::Pro),
                    "Pro",
                    "$25",
                    "a month",
                    PlanButton::new(tokito_ui::components::ButtonKind::Primary, "Upgrade"),
                );
                o.features = &["Weekly credits", "Priority queue"];
                o.badge = Some("Popular");
                let _ = plan_option(ui, t, o);
            });
            let name = testing::text_span(&plan, "Pro");
            let price = testing::text_span(&plan, "$25");
            let unit = testing::text_span(&plan, "a month");
            let feature = testing::text_span(&plan, "Weekly credits");
            let badge = plan.get_by_label("Popular").rect();
            if rtl {
                assert!(
                    name.1 > 130.0 && badge.left() < 40.0,
                    "RTL plan header: {name:?} {badge:?}"
                );
                assert!(
                    price.1 > 260.0 - 60.0 && unit.1 < price.0,
                    "RTL price then unit: {price:?} {unit:?}"
                );
                assert!(
                    feature.1 > 260.0 - 60.0,
                    "RTL feature starts at the right: {feature:?}"
                );
                case.snapshot(&mut plan, "studio/plan-option-start-rtl");
            } else {
                assert!(
                    name.0 < 130.0 && badge.right() > 260.0 - 60.0,
                    "LTR plan header: {name:?} {badge:?}"
                );
                assert!(
                    price.0 < 40.0 && unit.0 > price.1,
                    "LTR price then unit: {price:?} {unit:?}"
                );
                assert!(
                    feature.0 < 60.0,
                    "LTR feature starts at the left: {feature:?}"
                );
            }
        }
    });
}

#[test]
fn chat_events_and_gates_start_at_the_start_edge() {
    const W: f32 = 420.0;
    testing::steps(|case| {
        let t = case.tokens;
        for dir in DIRECTIONS {
            let rtl = dir == theme::Direction::Rtl;
            let mut events = lay_out(t, dir, vec2(W, 120.0), |ui, t| {
                chat_event(ui, t, icons::ph::MAGNIFYING_GLASS, "Searched the catalog");
                chat_live_event(ui, t, "Checking availability", Some("47s"));
            });
            let done = testing::text_span(&events, "Searched the catalog");
            let live = testing::text_span(&events, "Checking availability · 47s");
            let glyph = testing::painted_text(&events)
                .into_iter()
                .find(|(s, ..)| s == icons::ph::MAGNIFYING_GLASS)
                .expect("the event paints its glyph");
            let glyph_x = glyph.1.x + glyph.2 / 2.0;
            if rtl {
                assert!(
                    done.1 > W / 2.0 && live.1 > W / 2.0,
                    "RTL events end at the right: {done:?} {live:?}"
                );
                assert!(
                    glyph_x > done.1,
                    "RTL glyph is at the start: {glyph_x} {done:?}"
                );
                case.snapshot(&mut events, "studio/events-start-rtl");
            } else {
                assert!(
                    done.0 < W / 2.0 && live.0 < W / 2.0,
                    "LTR events begin at the left: {done:?} {live:?}"
                );
                assert!(
                    glyph_x < done.0,
                    "LTR glyph is at the start: {glyph_x} {done:?}"
                );
            }

            let mut gate = lay_out(t, dir, vec2(W, 200.0), |ui, t| {
                let mut g = InlineGate::new("Upgrade needed", "Your plan has no credits left.");
                g.button = Some((tokito_ui::components::ButtonKind::Primary, "Upgrade"));
                g.link = Some("Not now");
                let _ = inline_gate_with(ui, t, g);
            });
            let title = testing::text_span(&gate, "Upgrade needed");
            let body = testing::text_span(&gate, "Your plan has no credits left.");
            let button = gate
                .get_by_role_and_label(egui::Role::Button, "Upgrade")
                .rect();
            if rtl {
                assert!(
                    title.1 > W - 40.0 && body.1 > W - 40.0 && button.max.x > W - 40.0,
                    "RTL gate starts at the right: {title:?} {body:?} {button:?}"
                );
                case.snapshot(&mut gate, "studio/inline-gate-start-rtl");
            } else {
                assert!(
                    title.0 < 40.0 && body.0 < 40.0 && button.min.x < 40.0,
                    "LTR gate starts at the left: {title:?} {body:?} {button:?}"
                );
            }
        }
    });
}
