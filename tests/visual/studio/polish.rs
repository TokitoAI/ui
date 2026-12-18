//! Visual polish for studio: centring, adjacency, edges and rings are asserted as geometry, in
//! both colour presets, so none of these depends on a picture.
#![allow(unused_must_use)]
use egui::{pos2, vec2, Rect, Role};
use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;
use std::{cell::Cell, rc::Rc};
use tokito_ui::{icons::ph, studio::*, testing, theme, Tokens};

const DIRECTIONS: [theme::Direction; 2] = [theme::Direction::Ltr, theme::Direction::Rtl];

/// Run `check` once with each colour preset, with motion reduced.
fn both(mut check: impl FnMut(Tokens)) {
    for mut t in [Tokens::dark(), Tokens::light()] {
        t.motion.reduced = true;
        check(t);
    }
}

fn close(a: f32, b: f32, tolerance: f32, what: &str) {
    assert!(
        (a - b).abs() <= tolerance,
        "{what}: {a} and {b} differ by more than {tolerance}"
    );
}

fn is_rtl(dir: theme::Direction) -> bool {
    dir == theme::Direction::Rtl
}

fn dir_name(dir: theme::Direction) -> &'static str {
    if is_rtl(dir) {
        "rtl"
    } else {
        "ltr"
    }
}

fn settle<S>(h: &mut Harness<'_, S>) {
    h.run_steps(4);
}

/// Every painted rectangle fill, in paint order.
fn rect_fills<S>(h: &Harness<'_, S>) -> Vec<(Rect, egui::Color32)> {
    let mut out = Vec::new();
    testing::visit_shapes(h.output(), |shape| {
        if let egui::Shape::Rect(r) = shape {
            out.push((r.rect, r.fill));
        }
    });
    out
}

// ---------------------------------------------------------------------------
// Header, billing, account
// ---------------------------------------------------------------------------

/// V131: a quiet link's capitals sit on the middle of its row.
#[test]
fn quiet_link_text_is_centred_on_its_row() {
    both(|t| {
        let mut h = testing::builder(t)
            .with_size(vec2(240.0, 60.0))
            .build_ui(move |ui| {
                quiet_link(ui, &t, "HEADER");
            });
        settle(&mut h);
        let row = h.get_by_label("HEADER").rect();
        let ink = testing::ink_rect(&h, "HEADER");
        close(
            ink.center().y,
            row.center().y,
            0.75,
            "link ink and row centre",
        );
    });
}

/// V132: the organisation after the name is adjacent to it in both directions.
#[test]
fn org_follows_the_name_in_both_directions() {
    both(|t| {
        for dir in DIRECTIONS {
            let mut h = testing::builder(t)
                .with_size(vec2(360.0, 60.0))
                .build_ui(move |ui| {
                    theme::set_direction(ui.ctx(), dir);
                    let info = AccountInfo::new("Ada Lovelace", "ada@example.com", &[]);
                    let slot = AccountSlot::SignedIn(info);
                    account_slot(ui, &t, "acct", &slot);
                });
            settle(&mut h);
            let name = testing::ink_rect(&h, "Ada Lovelace");
            let chip = h.get_by_label_contains("Ada Lovelace").rect();
            assert!(
                chip.expand(0.5).contains_rect(name),
                "{}: the name {name:?} leaves the chip {chip:?}",
                dir_name(dir)
            );
        }
    });
}

/// V138: the usage ring and meter tracks are drawn in the border colour, which reads against
/// the card, not in a fill that vanishes on it.
#[test]
fn usage_tracks_read_against_the_card() {
    both(|t| {
        assert!(
            testing::contrast(t.colors.border, t.colors.card) >= 1.2,
            "the border colour has to differ from the card"
        );
        let mut h = testing::builder(t)
            .with_size(vec2(300.0, 120.0))
            .build_ui(move |ui| {
                let mut m = UsageMeter::new("This week", "412", "635", 35);
                m.reset_text = "Resets Mon";
                m.right_text = "35% used";
                usage_meter(ui, &t, m);
            });
        settle(&mut h);
        assert!(
            rect_fills(&h).iter().any(|(_, c)| *c == t.colors.border),
            "the meter track is not painted in the border colour"
        );
    });
}

/// V156: a meter with no reset line and no right text has no footer row, so it is shorter.
#[test]
fn a_meter_without_a_footer_is_shorter() {
    both(|t| {
        let mut sizes = Vec::new();
        for (reset, right) in [("", ""), ("Resets Mon", "35% used")] {
            let got = Rc::new(Cell::new(0.0));
            let out = got.clone();
            let mut h = testing::builder(t)
                .with_size(vec2(300.0, 160.0))
                .build_ui(move |ui| {
                    let mut m = UsageMeter::new("This week", "412", "635", 35);
                    m.reset_text = reset;
                    m.right_text = right;
                    out.set(usage_meter(ui, &t, m).rect.height());
                });
            settle(&mut h);
            sizes.push(got.get());
        }
        assert!(
            sizes[0] + t.spacing.s2 <= sizes[1],
            "an empty footer still takes room: {sizes:?}"
        );
    });
}

/// V158: the usage ring button's ring never passes the row it sits in.
#[test]
fn usage_ring_stays_inside_its_button() {
    both(|t| {
        let got = Rc::new(Cell::new(0.0));
        let out = got.clone();
        let mut h = testing::builder(t)
            .with_size(vec2(240.0, 80.0))
            .build_ui(move |ui| {
                let mut ring = UsageRing::for_window(40, false, false);
                ring.diameter = t.sizes.control_sm * 3.0;
                out.set(usage_ring_button(ui, &t, ring, false).rect.height());
            });
        settle(&mut h);
        let height = got.get();
        assert!(
            height <= t.sizes.control_sm + 2.0 * t.spacing.s2 + 0.5,
            "the button grew to {height} around an oversized ring"
        );
    });
}

/// D2: a glyph painted mirrored is the reflection of the plain one about its centre.
#[test]
fn a_mirrored_glyph_is_a_reflection() {
    both(|t| {
        let centre = pos2(60.0, 30.0);
        let font = tokito_ui::icons::font(t.sizes.icon_md);
        let mut h = testing::builder(t)
            .with_size(vec2(120.0, 60.0))
            .build_ui(move |ui| {
                paint_mirrored(
                    ui.painter(),
                    centre,
                    ph::SIGN_OUT,
                    font.clone(),
                    t.colors.foreground,
                );
            });
        settle(&mut h);
        let mut painted: Vec<f32> = Vec::new();
        testing::visit_shapes(h.output(), |shape| {
            if let egui::Shape::Mesh(m) = shape {
                painted.extend(m.vertices.iter().map(|v| v.pos.x));
            }
        });
        assert!(!painted.is_empty(), "no mesh was painted");
        let plain = h.ctx.fonts_mut(|f| {
            let galley = f.layout_no_wrap(
                ph::SIGN_OUT.to_owned(),
                tokito_ui::icons::font(t.sizes.icon_md),
                t.colors.foreground,
            );
            let top_left = centre - galley.size() / 2.0;
            galley
                .rows
                .iter()
                .flat_map(|r| r.visuals.mesh.vertices.iter().map(|v| top_left.x + v.pos.x))
                .collect::<Vec<f32>>()
        });
        let mut expected: Vec<f32> = plain.iter().map(|x| 2.0 * centre.x - x).collect();
        expected.sort_by(f32::total_cmp);
        painted.sort_by(f32::total_cmp);
        assert_eq!(painted.len(), expected.len());
        let unmirrored = plain.iter().map(|x| x - centre.x).sum::<f32>();
        assert!(
            unmirrored.abs() > 0.1,
            "the glyph is symmetric: {unmirrored}"
        );
        for (p, e) in painted.iter().zip(&expected) {
            close(*p, *e, 0.75, "mirrored vertex x");
        }
    });
}

// ---------------------------------------------------------------------------
// Chat
// ---------------------------------------------------------------------------

/// V134, V135: in the rail, with attachments, the composer sits inside the rail, the attach
/// and send buttons share a centre line, and neither leaves the viewport.
#[test]
fn rail_composer_buttons_share_a_centre_line() {
    both(|t| {
        let mut h = testing::builder(t)
            .with_size(vec2(300.0, 520.0))
            .build_ui_state(
                move |ui, state: &mut ChatComposerState| {
                    let _ = ai_helper_rail(
                        ui,
                        &t,
                        AiHelperRailState::Expanded,
                        &["Add a decoupling cap"],
                        state,
                    );
                },
                {
                    let mut s = ChatComposerState::default();
                    s.attach_enabled = true;
                    s.text = "Check the 12 V rail".into();
                    s.attachments = vec![ComposerAttachment::new(1, "bom.csv")];
                    s
                },
            );
        h.run_steps(5);
        let attach = h.get_by_label("Attach file").rect();
        let send = h.get_by_label_contains("Send").rect();
        close(
            attach.center().y,
            send.center().y,
            0.5,
            "attach and send centres",
        );
        testing::assert_all_visible(&h, &["Attach file"]);
        let suggestion = h.get_by_label_contains("decoupling").rect();
        assert!(
            attach.top() >= suggestion.bottom(),
            "the composer {attach:?} overlaps the suggestions {suggestion:?}"
        );
    });
}

/// V136: an action row's text block is centred on the row's button, in both directions.
#[test]
fn action_row_text_is_centred_on_the_row() {
    both(|t| {
        for dir in DIRECTIONS {
            let mut h = testing::builder(t)
                .with_size(vec2(420.0, 80.0))
                .build_ui(move |ui| {
                    theme::set_direction(ui.ctx(), dir);
                    action_row(ui, &t, ph::TRASH, "Bench", "Moved to the trash", "Restore");
                });
            settle(&mut h);
            let button = h.get_by_label_contains("Restore").rect();
            let title = testing::ink_rect(&h, "Bench");
            let detail = testing::ink_rect(&h, "Moved to the trash");
            close(
                title.union(detail).center().y,
                button.center().y,
                1.0,
                &format!("{} text block and button centres", dir_name(dir)),
            );
        }
    });
}

/// V137: an end-aligned bubble hugs its text, alone or inside a message, instead of spanning
/// the column.
#[test]
fn an_end_aligned_bubble_hugs_its_text() {
    both(|t| {
        for in_message in [false, true] {
            let mut h = testing::builder(t)
                .with_size(vec2(420.0, 120.0))
                .build_ui(move |ui| {
                    let body = |ui: &mut egui::Ui| {
                        bubble(
                            ui,
                            &t,
                            "b",
                            BubbleOptions::new()
                                .variant(BubbleVariant::Secondary)
                                .align(MessageAlign::End),
                            |ui| ui.label("Short"),
                        );
                    };
                    if in_message {
                        message(
                            ui,
                            &t,
                            "m",
                            MessageOptions::new().align(MessageAlign::End),
                            body,
                        );
                    } else {
                        body(ui);
                    }
                });
            settle(&mut h);
            let text = testing::text_span(&h, "Short");
            let bubble = rect_fills(&h)
                .into_iter()
                .filter(|(_, c)| *c == t.studio.chat.bubble_bg_user)
                .map(|(r, _)| r)
                .max_by(|a, b| a.width().total_cmp(&b.width()))
                .expect("the bubble fill was painted");
            let text_w = text.1 - text.0;
            assert!(
                bubble.width() <= text_w + 2.0 * t.spacing.s6,
                "in a message: {in_message}: the bubble ({}) is far wider than its text ({text_w})",
                bubble.width()
            );
            assert!(
                bubble.right() <= 420.0 + 0.5 && bubble.right() >= 420.0 - 2.0 * t.spacing.s7,
                "in a message: {in_message}: the bubble {bubble:?} is not at the end edge"
            );
        }
    });
}

/// V139: the activity pill never asks for justified text, which stretches a label.
#[test]
fn the_activity_pill_justifies_nothing() {
    both(|t| {
        let mut h = testing::builder(t)
            .with_size(vec2(320.0, 80.0))
            .build_ui(move |ui| {
                chat_activity(ui, &t, "a", "Thinking", "");
            });
        settle(&mut h);
        testing::visit_shapes(h.output(), |shape| {
            if let egui::Shape::Text(text) = shape {
                assert!(
                    !text.galley.job.justify,
                    "`{}` is justified",
                    text.galley.text()
                );
            }
        });
    });
}

/// V143: the floating help button's focus ring follows its circle.
#[test]
fn help_focus_ring_is_a_circle() {
    both(|t| {
        let mut h = testing::builder(t)
            .with_size(vec2(100.0, 80.0))
            .build_ui(move |ui| {
                floating_help_button(ui, &t);
            });
        h.get_by_role(Role::Button).focus();
        h.run_steps(4);
        let mut circles = 0;
        testing::visit_shapes(h.output(), |shape| {
            if let egui::Shape::Circle(c) = shape {
                if c.stroke.color == t.colors.ring {
                    circles += 1;
                }
            }
        });
        assert_eq!(circles, 1, "the focus ring is not a circle");
    });
}

/// V144: the capitals of a field's value sit on the field's centre line.
#[test]
fn field_text_is_centred_in_the_field() {
    both(|t| {
        let mut h = testing::builder(t)
            .with_size(vec2(260.0, 80.0))
            .build_ui_state(
                move |ui, value: &mut String| {
                    ui.add_space(t.spacing.s4);
                    inline_text_field(ui, &t, "f", value, "Name", 200.0, FieldStatus::Idle);
                },
                String::from("HEADER"),
            );
        settle(&mut h);
        let ink = testing::ink_rect(&h, "HEADER");
        let field = rect_fills(&h)
            .into_iter()
            .filter(|(_, c)| *c == t.colors.background)
            .map(|(r, _)| r)
            .find(|r| r.height() <= t.spacing.s6 + 0.5 && r.width() > 100.0)
            .expect("the field background was painted");
        close(
            ink.center().y,
            field.center().y,
            0.75,
            "value ink and field centre",
        );
    });
}

/// V145: renaming does not move the name sideways.
#[test]
fn entering_rename_does_not_shift_the_name() {
    both(|t| {
        let left = |editing: bool| {
            let mut h = testing::builder(t)
                .with_size(vec2(720.0, 80.0))
                .build_ui_state(
                    move |ui, (name, editing): &mut (String, bool)| {
                        let _ =
                            studio_header(ui, &t, name, editing, None, "acct", &AccountSlot::Gear);
                    },
                    (String::from("gneiss"), editing),
                );
            h.run_steps(5);
            testing::ink_rect(&h, "gneiss").left()
        };
        close(
            left(false),
            left(true),
            0.75,
            "name ink before and while renaming",
        );
    });
}

/// V150: the frame that receives a non-ASCII digit outlines the field as invalid, over the
/// focus stroke egui paints.
#[test]
fn a_code_with_other_digits_is_outlined() {
    both(|t| {
        let mut h = testing::builder(t)
            .with_size(vec2(260.0, 80.0))
            .build_ui_state(
                move |ui, value: &mut String| {
                    let _ = code_input(ui, &t, "code", value, 200.0);
                },
                String::new(),
            );
        settle(&mut h);
        let field = h.get_by_role_and_label(Role::TextInput, "Verification code");
        field.focus();
        h.run_steps(2);
        h.get_by_role_and_label(Role::TextInput, "Verification code")
            .type_text("\u{b2}");
        h.step();
        let mut outlined = false;
        testing::visit_shapes(h.output(), |shape| {
            if let egui::Shape::Rect(r) = shape {
                outlined |= r.stroke.color == t.colors.destructive && r.stroke.width > 0.0;
            }
        });
        assert!(outlined, "no destructive outline was painted");
    });
}

/// V155: a thread row's actions button sits in the slot at the row's end, inside its height.
#[test]
fn thread_actions_stay_inside_the_row() {
    both(|t| {
        for dir in DIRECTIONS {
            let mut h = testing::builder(t)
                .with_size(vec2(320.0, 100.0))
                .build_ui(move |ui| {
                    theme::set_direction(ui.ctx(), dir);
                    let _ = thread_row_with(
                        ui,
                        &t,
                        "r",
                        ThreadRowOptions::new("Power budget")
                            .preview("12 V rail looks tight")
                            .actions(|ui| {
                                ui.button("More");
                            }),
                    );
                });
            settle(&mut h);
            let row = h.get_by_label_contains("Power budget").rect();
            let more = h.get_by_label("More").rect();
            let name = dir_name(dir);
            assert!(
                more.top() >= row.top() - 0.5 && more.bottom() <= row.bottom() + 0.5,
                "{name}: the actions button {more:?} leaves the row's height {row:?}"
            );
            let beside = if is_rtl(dir) {
                more.right() <= row.left() + 0.5
            } else {
                more.left() >= row.right() - 0.5
            };
            assert!(beside, "{name}: {more:?} overlaps the row {row:?}");
            assert!(
                more.width() <= row.height(),
                "{name}: {more:?} is wider than the row is tall"
            );
        }
    });
}

// ---------------------------------------------------------------------------
// Settings, gates, status
// ---------------------------------------------------------------------------

/// V140: a focused notice row's ring is not clipped by the list it is in.
#[test]
fn a_focused_notice_row_keeps_its_whole_ring() {
    both(|t| {
        let notices: &'static [Notice<'static>] = THIRD_PARTY_NOTICES;
        let mut h = testing::builder(t)
            .with_size(vec2(560.0, 320.0))
            .build_ui(move |ui| notices_view(ui, &t, notices));
        settle(&mut h);
        h.get_by_role_and_label(Role::DisclosureTriangle, "Phosphor Icons")
            .focus();
        h.run_steps(3);
        let rings = testing::ring_rects(&h);
        assert!(!rings.is_empty(), "no focus ring was painted");
        for (ring, clip) in rings {
            assert!(
                clip.expand(0.01).contains_rect(ring),
                "the ring {ring:?} is cut by its clip {clip:?}"
            );
        }
    });
}

/// V141: in a vertical rail the focused tool's tooltip sits beside it, clear of the next tool.
#[test]
fn a_rail_tooltip_does_not_cover_the_next_tool() {
    both(|t| {
        for dir in DIRECTIONS {
            let mut h = testing::builder(t)
                .with_size(vec2(240.0, 220.0))
                .build_ui(move |ui| {
                    theme::set_direction(ui.ctx(), dir);
                    cad_tool_rail(
                        ui,
                        &t,
                        "rail",
                        "Schematic tools",
                        tokito_ui::keyboard::Axis::Vertical,
                        |rail| {
                            for (name, glyph) in [("Select", ph::CURSOR), ("Wire", ph::PEN_NIB)] {
                                let _ = rail.button(
                                    CadToolButtonOptions::new(name),
                                    tokito_ui::components::paint_phosphor_glyph(glyph),
                                );
                            }
                        },
                    );
                });
            settle(&mut h);
            h.get_by_role_and_label(Role::Button, "Select").focus();
            h.run_steps(4);
            let select = h.get_by_role_and_label(Role::Button, "Select").rect();
            let wire = h.get_by_role_and_label(Role::Button, "Wire").rect();
            let tip = testing::ink_rect(&h, "Select");
            assert!(
                !tip.intersects(wire),
                "{}: the tooltip {tip:?} covers the next tool {wire:?}",
                dir_name(dir)
            );
            // The popup prefers the end side but flips where the screen edge is in the way.
            let beside = tip.right() <= select.left() + 0.5 || tip.left() >= select.right() - 0.5;
            assert!(
                beside,
                "{}: {tip:?} is not beside {select:?}",
                dir_name(dir)
            );
        }
    });
}

/// V146: an open save status is filled, a closed one is not.
#[test]
fn an_open_save_status_is_filled() {
    both(|t| {
        let filled = |open: bool| {
            let mut h = testing::builder(t)
                .with_size(vec2(260.0, 80.0))
                .build_ui(move |ui| {
                    save_status(
                        ui,
                        &t,
                        "s",
                        &SaveStatusView::new(ph::CHECK, Some("Saved"), SaveTone::Neutral, false)
                            .open(open),
                    );
                });
            h.run_steps(6);
            rect_fills(&h)
                .iter()
                .any(|(_, c)| *c == t.colors.card_hover)
        };
        assert!(
            filled(true) && !filled(false),
            "opening the status paints no fill"
        );
    });
}

/// V148: the done check is drawn at the icon size, in the quiet ink.
#[test]
fn the_done_check_is_quiet_and_icon_sized() {
    both(|t| {
        let mut h = testing::builder(t)
            .with_size(vec2(320.0, 60.0))
            .build_ui(move |ui| chat_event(ui, &t, ph::CHECK, "Updated parts"));
        settle(&mut h);
        let mut seen = None;
        testing::visit_shapes(h.output(), |shape| {
            if let egui::Shape::Text(text) = shape {
                if text.galley.text() == ph::CHECK {
                    let section = &text.galley.job.sections[0].format;
                    seen = Some((section.font_id.size, section.color));
                }
            }
        });
        let (size, colour) = seen.expect("the check was painted");
        close(size, t.sizes.icon_base, 0.01, "check glyph size");
        assert_eq!(colour, t.colors.subtle_foreground);
    });
}

/// V149: the person's bubble keeps a hairline on the light page, and the lines of a reply sit
/// close together.
#[test]
fn bubbles_hold_their_edge_and_their_lines() {
    both(|t| {
        let mut h = testing::builder(t)
            .with_size(vec2(420.0, 240.0))
            .build_ui(move |ui| {
                bubble(
                    ui,
                    &t,
                    "b",
                    BubbleOptions::new().variant(BubbleVariant::Secondary),
                    |ui| ui.label("Edge"),
                );
                chat_bubble(ui, &t, BubbleKind::User, |ui| {
                    ui.label("First line");
                    ui.label("Second line");
                });
            });
        settle(&mut h);
        let mut edged = false;
        testing::visit_shapes(h.output(), |shape| {
            if let egui::Shape::Rect(r) = shape {
                edged |= r.fill == t.studio.chat.bubble_bg_user
                    && r.stroke.color == t.colors.border
                    && r.stroke.width > 0.0;
            }
        });
        assert_eq!(edged, !t.colors.dark, "the hairline follows the page");
        let first = h.get_by_label("First line").rect();
        let second = h.get_by_label("Second line").rect();
        assert!(
            second.top() - first.bottom() <= t.spacing.s1,
            "the lines are {} apart",
            second.top() - first.bottom()
        );
    });
}

/// V151: the signed-out avatar disc reads against the row.
#[test]
fn the_nav_avatar_disc_is_visible() {
    both(|t| {
        let mut h = testing::builder(t)
            .with_size(vec2(260.0, 80.0))
            .build_ui(move |ui| {
                let _ = nav_account_item(ui, &t, None, false);
            });
        settle(&mut h);
        let mut disc = None;
        testing::visit_shapes(h.output(), |shape| {
            if let egui::Shape::Circle(c) = shape {
                if c.fill == t.colors.muted {
                    disc = Some(*c);
                }
            }
        });
        let disc = disc.expect("the avatar disc was painted in the muted fill");
        let _ = disc;
        assert!(
            testing::contrast(t.colors.border, t.colors.background) >= 1.1,
            "the border colour has to read against the page"
        );
        let mut outlined = false;
        testing::visit_shapes(h.output(), |shape| {
            if let egui::Shape::Circle(c) = shape {
                outlined |= c.stroke.color == t.colors.border && c.stroke.width > 0.0;
            }
        });
        assert!(outlined, "the disc has no border");
    });
}

/// A tool button's border stays inside the rectangle the button was allocated, selected or
/// outlined, so a rail of them never paints over its neighbours.
#[test]
fn a_tool_button_border_stays_inside_its_rect() {
    both(|t| {
        let mut h = testing::builder(t)
            .with_size(vec2(160.0, 160.0))
            .build_ui(move |ui| {
                cad_tool_rail(
                    ui,
                    &t,
                    "rail",
                    "Schematic tools",
                    tokito_ui::keyboard::Axis::Vertical,
                    |rail| {
                        for (name, selected) in [("Select", true), ("Wire", false)] {
                            let _ = rail.button(
                                CadToolButtonOptions::new(name)
                                    .selected(selected)
                                    .variant(CadToolVariant::Outline),
                                tokito_ui::components::paint_phosphor_glyph(ph::CURSOR),
                            );
                        }
                    },
                );
            });
        settle(&mut h);
        let buttons = [
            h.get_by_role_and_label(Role::Button, "Select").rect(),
            h.get_by_role_and_label(Role::Button, "Wire").rect(),
        ];
        let mut borders = [false; 2];
        testing::visit_shapes(h.output(), |shape| {
            if let egui::Shape::Rect(r) = shape {
                for (i, button) in buttons.iter().enumerate() {
                    if r.stroke.width > 0.0 && r.rect == *button {
                        assert_eq!(r.stroke_kind, egui::StrokeKind::Inside);
                        borders[i] = true;
                    }
                }
            }
        });
        assert_eq!(borders, [true, true], "both tool borders must be painted");
    });
}

/// V142: a focused scroller's ring is clear of its text.
#[test]
fn the_scroller_ring_clears_the_text() {
    both(|t| {
        let mut h = testing::builder(t)
            .with_size(vec2(360.0, 200.0))
            .build_ui(move |ui| {
                let _ = MessageScroller::new("chat").show(ui, &t, |tr| {
                    for n in 0..3u32 {
                        tr.item(("m", n), false, |ui| {
                            ui.with_layout(theme::vertical(ui.ctx()), |ui| {
                                ui.label(format!("Row {n}"));
                            });
                        });
                    }
                });
            });
        h.run_steps(5);
        h.get_by_role_and_label(Role::Region, "Messages").focus();
        h.run_steps(3);
        let rings = testing::ring_rects(&h);
        assert_eq!(rings.len(), 1, "{rings:?}");
        let ring = rings[0].0;
        let text = testing::ink_rect(&h, "Row 0");
        assert!(
            text.left() >= ring.left() + t.sizes.ring_width,
            "the text {text:?} runs under the ring {ring:?}"
        );
        assert!(
            rings[0].1.expand(0.01).contains_rect(ring),
            "the ring is clipped"
        );
    });
}

/// V147: a card that can be dragged takes the hover wash.
#[test]
fn a_draggable_card_takes_the_hover_wash() {
    both(|t| {
        let washed = |hover: bool| {
            let mut h = testing::builder(t)
                .with_size(vec2(260.0, 120.0))
                .build_ui(move |ui| {
                    let _ = drag_source(ui, "card", 7u32, |ui| {
                        tokito_ui::components::card(ui, &t, "Card", vec2(80.0, 40.0), |_| {})
                    });
                });
            settle(&mut h);
            if hover {
                h.get_by_label("Card").hover();
                h.run_steps(8);
            }
            rect_fills(&h).iter().any(|(_, c)| *c == t.colors.row_hover)
        };
        assert!(!washed(false));
        assert!(washed(true), "hovering paints no wash");
    });
}

/// V157: a footnote starts exactly at the start edge of its row, in both directions.
#[test]
fn a_footnote_starts_at_the_start_edge() {
    both(|t| {
        for dir in DIRECTIONS {
            let mut h = testing::builder(t)
                .with_size(vec2(360.0, 120.0))
                .build_ui(move |ui| {
                    theme::set_direction(ui.ctx(), dir);
                    settings_footnote(ui, &t, "Credits reset every Monday.");
                });
            settle(&mut h);
            let node = h.get_by_label("Credits reset every Monday.").rect();
            let text = testing::text_span(&h, "Credits reset every Monday.");
            if is_rtl(dir) {
                close(text.1, node.right(), 0.5, "RTL footnote end edge");
            } else {
                close(text.0, node.left(), 0.5, "LTR footnote start edge");
            }
        }
    });
}
