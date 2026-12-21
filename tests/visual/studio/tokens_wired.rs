//! Studio tokens that a widget reads: change the value and the render or the
//! measurement changes with it.

use egui::{vec2, Role};
use egui_kittest::kittest::Queryable;
use tokito_ui::studio::*;
use tokito_ui::{testing, Tokens};

/// The width the AI helper rail takes in a 300 pt wide host.
fn rail_width(t: Tokens, state: AiHelperRailState) -> f32 {
    let mut h = testing::builder(t)
        .with_size([300.0, 380.0])
        .build_ui_state(
            move |ui, (composer, width): &mut (ChatComposerState, f32)| {
                let _ = ai_helper_rail(ui, &t, state, &["Add a regulator"], composer);
                *width = ui.min_rect().width();
            },
            (ChatComposerState::default(), 0.0),
        );
    h.run_steps(3);
    h.state().1
}

/// The room a 300 pt wide host leaves inside its own margin.
fn host_room(t: Tokens) -> f32 {
    let mut h = testing::builder(t)
        .with_size([300.0, 380.0])
        .build_ui_state(|ui, room: &mut f32| *room = ui.available_width(), 0.0);
    h.run_steps(2);
    *h.state()
}

#[test]
fn the_rail_is_as_wide_as_its_tokens_say() {
    testing::steps(|case| {
        let mut t = case.tokens;
        let k = t.studio.kit;
        assert_eq!(
            rail_width(t, AiHelperRailState::CollapsedGlyph),
            k.rail_collapsed_width
        );
        assert_eq!(
            rail_width(t, AiHelperRailState::Expanded),
            k.rail_expanded_width
        );
        t.studio.kit.rail_collapsed_width = 96.0;
        t.studio.kit.rail_expanded_width = 220.0;
        assert_eq!(rail_width(t, AiHelperRailState::CollapsedGlyph), 96.0);
        assert_eq!(rail_width(t, AiHelperRailState::Expanded), 220.0);
        // A host narrower than the token gives the rail what it has.
        t.studio.kit.rail_expanded_width = 900.0;
        let room = host_room(t);
        assert!(room < 300.0 && room > 200.0, "{room}");
        assert_eq!(rail_width(t, AiHelperRailState::Expanded), room);
        t.studio.kit.rail_expanded_width = 260.0;
        let mut h = testing::builder(t)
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
                ChatComposerState::default(),
            );
        h.run_steps(3);
        h.get_by_role_and_label(Role::Complementary, "AI Helper");
        case.snapshot(&mut h, "studio/ai-rail-expanded-260");
    });
}

#[test]
fn the_chat_avatar_and_its_gutter_follow_avatar_sm() {
    testing::steps(|case| {
        let mut t = case.tokens;
        let side = |t: Tokens| {
            let mut h = testing::builder(t)
                .with_size([300.0, 120.0])
                .build_ui_state(
                    move |ui, out: &mut (f32, f32)| {
                        out.0 = chat_avatar(ui, &t, BubbleKind::Assistant).rect.width();
                        let left = ui.cursor().left();
                        let _ = message(
                            ui,
                            &t,
                            "m",
                            MessageOptions::new()
                                .avatar(MessageAvatar::Role(BubbleKind::Assistant)),
                            |ui| {
                                out.1 = ui.cursor().left() - left;
                                ui.label("Hello");
                            },
                        );
                    },
                    (0.0, 0.0),
                );
            h.run_steps(3);
            *h.state()
        };
        let (disc, gutter) = side(t);
        assert_eq!((disc, gutter), (28.0, 28.0 + t.spacing.s3));
        t.studio.kit.avatar_sm = 40.0;
        let (disc, gutter) = side(t);
        assert_eq!(disc, 40.0);
        assert_eq!(gutter, 40.0 + t.spacing.s3);
        let mut h = testing::builder(t)
            .with_size([300.0, 120.0])
            .build_ui(move |ui| {
                let _ = message(
                    ui,
                    &t,
                    "m",
                    MessageOptions::new().avatar(MessageAvatar::Role(BubbleKind::User)),
                    |ui| {
                        ui.label("Add a 12 V rail.");
                    },
                );
            });
        h.run_steps(3);
        case.snapshot(&mut h, "studio/message-avatar-sm-40");
    });
}

#[test]
fn a_dragged_card_is_drawn_at_drag_grab_alpha() {
    testing::steps(|case| {
        let mut t = case.tokens;
        for alpha in [case.tokens.studio.kit.drag_grab_alpha, 0.2] {
            t.studio.kit.drag_grab_alpha = alpha;
            let mut h = testing::builder(t)
                .with_size(vec2(260.0, 140.0))
                .build_ui(|ui| {
                    let _ = drag_source(ui, "card", 7_u32, |ui| {
                        ui.add(egui::Label::new("Bench supply").selectable(false))
                    });
                });
            h.run_steps(2);
            let at = h.get_by_label("Bench supply").rect().center();
            let opacity = |h: &egui_kittest::Harness<'_, ()>| {
                let mut found = None;
                testing::visit_shapes(h.output(), |shape| {
                    if let egui::Shape::Text(text) = shape {
                        if text.galley.text() == "Bench supply" {
                            found = Some(f32::from(text.fallback_color.a()) / 255.0);
                        }
                    }
                });
                found.expect("the card text is painted")
            };
            assert!(opacity(&h) > 0.99, "at rest the card is opaque");
            h.hover_at(at);
            h.run_steps(1);
            h.drag_at(at);
            h.run_steps(1);
            for step in 1..=4 {
                h.hover_at(at + vec2(10.0 * step as f32, 20.0));
                h.run_steps(1);
            }
            assert!(
                (opacity(&h) - alpha).abs() < 0.01,
                "{alpha}: {}",
                opacity(&h)
            );
            if alpha == 0.2 {
                case.snapshot(&mut h, "studio/drag-source-lifted-alpha-02");
            }
        }
    });
}

#[test]
fn a_settings_row_starts_from_its_label() {
    let t = Tokens::dark();
    let mut h = testing::builder(t)
        .with_size([320.0, 140.0])
        .build_ui(move |ui| {
            settings_card(ui, &t, |ui| {
                let mut row = SettingsRow::new("Language");
                row.description = Some("Shown in the menus.");
                settings_row(ui, &t, row, |ui| {
                    settings_value(ui, &t, "English");
                });
            });
        });
    h.run_steps(3);
    h.get_by_role_and_label(Role::Label, "Language");
    h.get_by_label("Shown in the menus.");
}

#[test]
fn presence_sizes_and_colours_are_read_from_the_tokens() {
    use egui::{Color32, Shape};
    let ring_colours = |t: Tokens, d: f32| {
        let afnan = PresenceMember::person(2, "Afnan Khan", t.studio.presence.slots[1]);
        let mut h = testing::builder(t)
            .with_size([120.0, 60.0])
            .build_ui(move |ui| {
                let _ = presence_avatar(ui, &t, &afnan, d);
            });
        h.run_steps(3);
        let width = h.get_by_label("Afnan Khan").rect().width();
        let mut rings = Vec::new();
        testing::visit_shapes(h.output(), |shape| {
            if let Shape::Circle(c) = shape {
                rings.push((c.stroke.color, c.stroke.width));
            }
        });
        (width, rings)
    };
    let mut t = Tokens::dark();
    let (width, rings) = ring_colours(t, t.studio.presence.avatar);
    assert_eq!(width, 30.0);
    assert!(rings.contains(&(t.studio.presence.slots[1], 2.0)));
    t.studio.presence.slots[1] = Color32::RED;
    t.studio.presence.ring = 3.0;
    let (_, rings) = ring_colours(t, 40.0);
    assert!(rings.contains(&(Color32::RED, 3.0)), "{rings:?}");
}

#[test]
fn history_sizes_are_read_from_the_tokens() {
    use egui::Shape;
    let measure_two = |t: Tokens| {
        let mut h = testing::builder(t)
            .with_size([320.0, 120.0])
            .build_ui(move |ui| {
                let view =
                    HistoryRowView::new(HistoryMark::Named, "Sent to fab v1").line(Some("Joel"));
                let _ = history_row(ui, &t, "row", &view);
            });
        h.run_steps(3);
        h.get_by_role_and_label(egui::Role::ListBoxOption, "Sent to fab v1")
            .rect()
            .height()
    };
    let mut two = Tokens::dark();
    assert_eq!(measure_two(two), 48.0);
    two.studio.history.row_two_line = 60.0;
    assert_eq!(measure_two(two), 60.0);
    let measure = |t: Tokens| {
        let mut h = testing::builder(t)
            .with_size([320.0, 120.0])
            .build_ui(move |ui| {
                let view = HistoryRowView::new(HistoryMark::Named, "Sent to fab v1");
                let _ = history_row(ui, &t, "row", &view);
            });
        h.run_steps(3);
        let mut radius = 0.0;
        testing::visit_shapes(h.output(), |shape| {
            if let Shape::Circle(c) = shape {
                if c.fill == t.colors.muted {
                    radius = c.radius;
                }
            }
        });
        let height = h
            .get_by_role_and_label(egui::Role::ListBoxOption, "Sent to fab v1")
            .rect()
            .height();
        (radius, height)
    };
    let mut t = Tokens::dark();
    assert_eq!(measure(t), (10.0, 34.0));
    t.studio.history.mark = 28.0;
    t.studio.history.row_one_line = 40.0;
    assert_eq!(measure(t), (14.0, 40.0));
}
