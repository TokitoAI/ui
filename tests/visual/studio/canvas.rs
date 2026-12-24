//! Parts drawn over a canvas: name tags, the hint, the follow frame and the canvas bar.
#![allow(unused_must_use)]
use egui::{
    pos2, vec2, Color32, Event, Id, Modifiers, PointerButton, Pos2, Rect, Role, Sense, Shape,
};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;
use std::time::Duration;
use tokito_ui::components::{ActionSize, Button};
use tokito_ui::studio::*;
use tokito_ui::{testing, Tokens};

/// A primary click at `pos`, as press and release frames.
fn click_at<S>(h: &mut Harness<'_, S>, pos: Pos2) {
    h.hover_at(pos);
    h.step();
    for pressed in [true, false] {
        h.event(Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        });
        h.step();
    }
}

// ---- name tag ----

const LONG: &str = "Bartholomew Featherstonehaugh-Worthington \u{b7} moving";

#[test]
fn a_name_tag_fits_its_text_and_cuts_long_names() {
    testing::steps(|case| {
        let t = case.tokens;
        let p = t.studio.presence;
        let mut h = testing::builder(t)
            .with_size(vec2(420.0, 140.0))
            .build_ui_state(
                move |ui, rects: &mut Vec<Rect>| {
                    let canvas = t.studio.schematic.canvas_bg;
                    ui.painter().rect_filled(ui.max_rect(), 0.0, canvas);
                    rects.clear();
                    rects.push(name_tag(
                        ui.painter(),
                        &t,
                        pos2(10.0, 10.0),
                        "Afnan",
                        p.slots[1],
                    ));
                    rects.push(name_tag(
                        ui.painter(),
                        &t,
                        pos2(10.0, 40.0),
                        LONG,
                        p.slots[3],
                    ));
                    rects.push(name_tag(
                        ui.painter(),
                        &t,
                        pos2(10.0, 70.0),
                        "Tokito AI \u{b7} Placing C12",
                        p.ai,
                    ));
                    rects.push(name_tag(
                        ui.painter(),
                        &t,
                        pos2(10.0, 100.0),
                        "AL",
                        p.slots[2],
                    ));
                },
                Vec::new(),
            );
        h.run_steps(3);
        let rects = h.state().clone();
        assert_eq!(rects.len(), 4);
        let mut galleys = Vec::new();
        testing::visit_shapes(h.output(), |s| {
            if let Shape::Text(tx) = s {
                galleys.push(tx.galley.clone());
            }
        });
        let short = galleys.iter().find(|g| g.text() == "Afnan").expect("Afnan");
        assert!((rects[0].width() - (short.size().x + 12.0)).abs() < 0.01);
        assert!((rects[0].height() - (short.size().y + 6.0)).abs() < 0.01);
        assert!(rects[1].width() <= p.tag_max_width + 12.0 + 0.01);
        let cut = galleys
            .iter()
            .find(|g| g.text().starts_with("Bartholomew"))
            .expect("the long name");
        let shown: String = cut.rows.iter().map(|r| r.text()).collect();
        assert!(shown.ends_with('\u{2026}'), "{shown:?}");
        assert_eq!(
            cut.job.sections[0].format.color,
            presence_ink(&t, p.slots[3])
        );
        let ai = galleys
            .iter()
            .find(|g| g.text().starts_with("Tokito AI"))
            .expect("the AI tag");
        assert_eq!(ai.job.sections[0].format.color, presence_ink(&t, p.ai));
        case.snapshot(&mut h, "studio/name-tags");
    });
}

#[test]
fn name_tag_size_is_the_size_name_tag_paints() {
    for t in [Tokens::dark(), Tokens::light()] {
        let p = t.studio.presence;
        let mut h = testing::builder(t)
            .with_size(vec2(420.0, 140.0))
            .build_ui_state(
                move |ui, pairs: &mut Vec<(egui::Vec2, egui::Vec2)>| {
                    pairs.clear();
                    for (y, text, fill) in [
                        (10.0, "Afnan", p.slots[1]),
                        (40.0, LONG, p.slots[3]),
                        (70.0, "AL", p.slots[2]),
                    ] {
                        let measured = name_tag_size(ui.ctx(), &t, text, fill);
                        let painted = name_tag(ui.painter(), &t, pos2(10.0, y), text, fill).size();
                        pairs.push((measured, painted));
                    }
                },
                Vec::new(),
            );
        h.run_steps(3);
        let pairs = h.state().clone();
        assert_eq!(pairs.len(), 3);
        for (measured, painted) in &pairs {
            assert!(
                (*measured - *painted).abs().max_elem() < 0.01,
                "measured {measured:?} but painted {painted:?}"
            );
        }
        assert!(
            pairs[1].0.x <= p.tag_max_width + 2.0 * t.spacing.s1_5 + 0.01,
            "long name is {:?} wide",
            pairs[1].0
        );
    }
}

// ---- hint ----

#[derive(Default)]
struct HintScene {
    last: CanvasHintResponse,
    dismissed: u32,
    actions: u32,
    canvas_clicks: u32,
    show: bool,
    focused_once: bool,
}

fn anchor() -> Rect {
    Rect::from_min_size(pos2(200.0, 100.0), vec2(40.0, 20.0))
}

fn canvas_id() -> Id {
    Id::unique("canvas")
}

fn hint_harness(
    t: Tokens,
    anchor: Rect,
    view_of: fn() -> CanvasHintView<'static>,
    step_dt: f32,
    focus_canvas: bool,
) -> Harness<'static, HintScene> {
    let mut h = testing::builder(t)
        .with_size(vec2(420.0, 200.0))
        .with_step_dt(step_dt)
        .build_ui_state(
            move |ui, st: &mut HintScene| {
                let canvas = ui.interact(ui.max_rect(), canvas_id(), Sense::click());
                ui.painter()
                    .rect_filled(ui.max_rect(), 0.0, t.studio.schematic.canvas_bg);
                if canvas.clicked() {
                    st.canvas_clicks += 1;
                }
                // Focus the canvas once; the hint opening must not move it.
                if focus_canvas && !st.focused_once {
                    st.focused_once = true;
                    canvas.request_focus();
                }
                if canvas.has_focus() {
                    ui.painter().rect_stroke(
                        ui.max_rect().shrink(2.0),
                        0.0,
                        egui::Stroke::new(2.0, t.colors.ring),
                        egui::StrokeKind::Inside,
                    );
                }
                let r = canvas_hint(ui.ctx(), &t, "hint", anchor, &view_of());
                st.last = r;
                st.dismissed += u32::from(r.dismissed);
                st.actions += u32::from(r.action);
            },
            HintScene::default(),
        );
    h.run_steps(1);
    h
}

#[test]
fn an_open_hint_leaves_the_keyboard_to_the_host() {
    for t in [Tokens::dark(), Tokens::light()] {
        let mut h = hint_harness(
            t,
            anchor(),
            || CanvasHintView::new("Afnan moved this"),
            0.05,
            false,
        );
        h.run_steps(10);
        assert!(h.state().last.open, "the hint is open");
        assert!(
            !tokito_ui::components::any_open(&h.ctx),
            "a hint must not count as a keyboard-owning overlay"
        );
    }
}

#[test]
fn a_hint_closes_on_its_timer() {
    testing::steps(|case| {
        let mut h = hint_harness(
            case.tokens,
            anchor(),
            || CanvasHintView::new("Afnan moved this").ttl(Some(Duration::from_secs(1))),
            0.05,
            false,
        );
        h.run_steps(10);
        assert!(h.state().last.open, "open at about 0.5 s");
        assert_eq!(h.state().dismissed, 0);
        case.snapshot(&mut h, "studio/canvas-hint");
        h.run_steps(14);
        assert_eq!(h.state().dismissed, 1, "dismissed exactly once");
        assert!(!h.state().last.open);
        h.run_steps(10);
        assert_eq!(h.state().dismissed, 1, "never dismissed again");
        assert!(!h.state().last.open);
    });
}

#[test]
fn a_hint_action_reports_and_closes() {
    testing::steps(|case| {
        let mut h = hint_harness(
            case.tokens,
            anchor(),
            || CanvasHintView::new("Afnan moved this").action(Some("Put it back")),
            0.05,
            false,
        );
        h.run_steps(4);
        assert!(h.state().last.open);
        case.snapshot(&mut h, "studio/canvas-hint-action");
        h.get_by_label("Put it back").click();
        h.run_steps(2);
        assert_eq!(h.state().actions, 1);
        assert_eq!(
            h.state().dismissed,
            1,
            "the action and the close are one frame"
        );
        assert!(!h.state().last.open);
    });
}

#[test]
fn a_press_outside_closes_the_hint_and_still_reaches_the_canvas() {
    testing::steps(|case| {
        let mut h = hint_harness(
            case.tokens,
            anchor(),
            || CanvasHintView::new("Afnan moved this"),
            0.05,
            false,
        );
        h.run_steps(4);
        assert!(h.state().last.open);
        click_at(&mut h, pos2(40.0, 180.0));
        h.run_steps(3);
        assert_eq!(h.state().canvas_clicks, 1, "the canvas got the click");
        assert_eq!(h.state().dismissed, 1, "and the hint closed");
        case.snapshot(&mut h, "studio/canvas-hint-closed");
    });
}

#[test]
fn a_press_in_the_first_frame_does_not_dismiss_the_hint() {
    let t = Tokens::dark();
    let mut h = testing::builder(t)
        .with_size(vec2(420.0, 200.0))
        .with_step_dt(0.05)
        .build_ui_state(
            move |ui, st: &mut HintScene| {
                if st.show {
                    st.last = canvas_hint(
                        ui.ctx(),
                        &t,
                        "hint",
                        anchor(),
                        &CanvasHintView::new("Afnan moved this"),
                    );
                }
            },
            HintScene::default(),
        );
    h.run_steps(3);
    let pos = pos2(40.0, 180.0);
    h.hover_at(pos);
    h.step();
    // The press and the hint's first frame are the same frame.
    h.state_mut().show = true;
    h.event(Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed: true,
        modifiers: Modifiers::NONE,
    });
    h.step();
    assert!(h.state().last.open, "shown after a first-frame press");
    assert!(!h.state().last.dismissed);
    h.event(Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed: false,
        modifiers: Modifiers::NONE,
    });
    h.run_steps(2);
    assert!(h.state().last.open, "still open");
    // A press in a later frame closes it.
    click_at(&mut h, pos);
    h.run_steps(2);
    assert!(!h.state().last.open, "closed by a later press");
}

#[test]
fn escape_in_the_first_frame_does_not_dismiss_the_hint() {
    let t = Tokens::dark();
    let mut h = testing::builder(t)
        .with_size(vec2(420.0, 200.0))
        .with_step_dt(0.05)
        .build_ui_state(
            move |ui, st: &mut HintScene| {
                if st.show {
                    st.last = canvas_hint(
                        ui.ctx(),
                        &t,
                        "hint",
                        anchor(),
                        &CanvasHintView::new("Afnan moved this"),
                    );
                }
            },
            HintScene::default(),
        );
    h.run_steps(3);
    h.state_mut().show = true;
    h.key_press(egui::Key::Escape);
    h.step();
    assert!(h.state().last.open, "shown after a first-frame Escape");
    assert!(!h.state().last.dismissed);
    h.key_press(egui::Key::Escape);
    h.run_steps(2);
    assert!(!h.state().last.open, "closed by a later Escape");
}

#[test]
fn the_hint_takes_no_focus() {
    testing::steps(|case| {
        let mut h = hint_harness(
            case.tokens,
            anchor(),
            || CanvasHintView::new("Afnan moved this").action(Some("Put it back")),
            0.05,
            true,
        );
        h.run_steps(6);
        assert!(h.state().last.open);
        let focused = h.ctx.memory(|m| m.focused());
        assert_eq!(focused, Some(canvas_id()));
        case.snapshot(&mut h, "studio/canvas-hint-unfocused");
    });
}

#[test]
fn the_hint_sits_above_its_anchor() {
    let mut h = hint_harness(
        Tokens::dark(),
        anchor(),
        || CanvasHintView::new("Afnan moved this"),
        0.05,
        false,
    );
    h.run_steps(6);
    let card = h
        .get_by_role_and_label(Role::Dialog, "Afnan moved this")
        .rect();
    assert!(
        card.bottom() <= anchor().top(),
        "hint {card:?} is above the anchor {:?}",
        anchor()
    );
}

#[test]
fn the_hint_flips_below_near_the_top() {
    let near_top = Rect::from_min_size(pos2(200.0, 4.0), vec2(40.0, 20.0));
    let mut h = hint_harness(
        Tokens::dark(),
        near_top,
        || CanvasHintView::new("Afnan moved this"),
        0.05,
        false,
    );
    h.run_steps(6);
    let card = h
        .get_by_role_and_label(Role::Dialog, "Afnan moved this")
        .rect();
    assert!(
        card.top() >= near_top.bottom(),
        "hint {card:?} is below the anchor {near_top:?}"
    );
}

#[test]
fn a_new_text_replaces_the_hint_under_the_same_id() {
    let t = Tokens::dark();
    let mut h = testing::builder(t)
        .with_size(vec2(420.0, 200.0))
        .with_step_dt(0.05)
        .build_ui_state(
            move |ui, st: &mut (bool, CanvasHintResponse)| {
                let text = if st.0 {
                    "Ada moved this"
                } else {
                    "Afnan moved this"
                };
                st.1 = canvas_hint(ui.ctx(), &t, "hint", anchor(), &CanvasHintView::new(text));
            },
            (false, CanvasHintResponse::default()),
        );
    h.run_steps(4);
    assert!(h.query_all_by_label("Afnan moved this").next().is_some());
    h.state_mut().0 = true;
    h.run_steps(4);
    assert!(h.state().1.open);
    assert!(h.query_all_by_label("Afnan moved this").next().is_none());
    assert!(h.query_all_by_label("Ada moved this").next().is_some());
}

/// State for the key and Escape tests: whether to call, the key, the last
/// response and whether Escape was still unconsumed after the call.
#[derive(Default)]
struct KeyScene {
    show: bool,
    key: u64,
    last: CanvasHintResponse,
    esc_left_for_host: bool,
}

fn key_harness(text: &'static str) -> Harness<'static, KeyScene> {
    let t = Tokens::dark();
    testing::builder(t)
        .with_size(vec2(420.0, 200.0))
        .with_step_dt(0.05)
        .build_ui_state(
            move |ui, st: &mut KeyScene| {
                if st.show {
                    st.last = canvas_hint(
                        ui.ctx(),
                        &t,
                        "hint",
                        anchor(),
                        &CanvasHintView::new(text).key(st.key),
                    );
                    if ui.ctx().input(|i| i.key_pressed(egui::Key::Escape)) {
                        st.esc_left_for_host = true;
                    }
                }
            },
            KeyScene::default(),
        )
}

#[test]
fn a_new_key_reopens_a_dismissed_hint_with_the_same_text() {
    let mut h = key_harness("Afnan moved this");
    h.state_mut().show = true;
    h.run_steps(4);
    assert!(h.state().last.open);
    h.key_press(egui::Key::Escape);
    h.run_steps(2);
    assert!(!h.state().last.open, "dismissed");
    // The host stops calling for a frame, then shows the same text again.
    h.state_mut().show = false;
    h.run_steps(1);
    h.state_mut().show = true;
    h.state_mut().key = 1;
    h.run_steps(3);
    assert!(h.state().last.open, "a new key is a new hint");
}

#[test]
fn the_same_key_and_text_stays_closed_after_a_dismissal() {
    let mut h = key_harness("Afnan moved this");
    h.state_mut().show = true;
    h.run_steps(4);
    h.key_press(egui::Key::Escape);
    h.run_steps(2);
    assert!(!h.state().last.open);
    h.state_mut().show = false;
    h.run_steps(1);
    h.state_mut().show = true;
    h.run_steps(3);
    assert!(!h.state().last.open, "same key, same text: still closed");
}

#[test]
fn escape_dismisses_the_hint_and_is_left_for_the_host() {
    let mut h = key_harness("Afnan moved this");
    h.state_mut().show = true;
    h.run_steps(4);
    assert!(h.state().last.open);
    h.state_mut().esc_left_for_host = false;
    h.key_press(egui::Key::Escape);
    h.step();
    assert!(!h.state().last.open, "Escape closed it");
    assert!(
        h.state().esc_left_for_host,
        "and the press was not consumed"
    );
}

#[test]
fn a_long_hint_wraps_inside_its_max_width() {
    let t = Tokens::dark();
    let mut h = key_harness(
        "Afnan moved this resistor and then the capacitor next to it and then the whole power section of the board",
    );
    h.state_mut().show = true;
    h.run_steps(6);
    let card = h
        .get_by_role_and_label(
            Role::Dialog,
            "Afnan moved this resistor and then the capacitor next to it and then the whole power section of the board",
        )
        .rect();
    let limit = t.studio.presence.hint_max_width + 2.0 * t.spacing.s3 + 2.0 * t.sizes.stroke;
    assert!(
        card.width() <= limit + 0.5,
        "card {card:?} is wider than {limit}"
    );
}

// ---- follow ----

#[derive(Default)]
struct FollowScene {
    seen: FollowResponse,
    ws: Option<Rect>,
}

fn follow_harness(
    t: Tokens,
    variant: FollowVariant,
    colour: Color32,
) -> Harness<'static, FollowScene> {
    let mut h = testing::builder(t)
        .with_size(vec2(640.0, 300.0))
        .build_ui_state(
            move |ui, st: &mut FollowScene| {
                ui.painter()
                    .rect_filled(ui.max_rect(), 0.0, t.studio.schematic.canvas_bg);
                let ws = ui.max_rect().shrink(20.0);
                st.ws = Some(ws);
                let r = follow_frame(
                    ui.ctx(),
                    &t,
                    "follow",
                    ws,
                    &FollowView::new("Afnan Khan", colour, variant),
                );
                st.seen.stop |= r.stop;
                st.seen.follow_again |= r.follow_again;
                st.seen.back |= r.back;
                st.seen.accept |= r.accept;
                st.seen.decline |= r.decline;
            },
            FollowScene::default(),
        );
    h.run_steps(4);
    h
}

#[test]
fn following_draws_the_frame_and_the_pill() {
    testing::steps(|case| {
        let t = case.tokens;
        let colour = t.studio.presence.slots[1];
        let mut h = follow_harness(t, FollowVariant::Following, colour);
        assert!(testing::stroke_colours(&h).contains(&colour), "frame drawn");
        let mut width = None;
        testing::visit_shapes(h.output(), |s| {
            if let Shape::Rect(r) = s {
                if r.stroke.color == colour {
                    width = Some(r.stroke.width);
                }
            }
        });
        assert_eq!(width, Some(t.studio.presence.follow_frame));
        // The frame is the workspace rect, and the pill sits at its centre.
        let ws = h.state().ws.expect("ws");
        let mut frame_rect = None;
        testing::visit_shapes(h.output(), |s| {
            if let Shape::Rect(r) = s {
                if r.stroke.color == colour {
                    frame_rect = Some(r.rect);
                }
            }
        });
        assert_eq!(frame_rect, Some(ws), "the frame is exactly the workspace");
        let mut pill = None;
        testing::visit_shapes(h.output(), |s| {
            if let Shape::Rect(r) = s {
                if r.fill == t.colors.popover {
                    pill = Some(r.rect);
                }
            }
        });
        let pill = pill.expect("the pill's surface");
        assert!(
            (pill.center().x - ws.center().x).abs() < 1.0,
            "the pill {pill:?} is centred on {ws:?}"
        );
        assert_eq!(
            h.get_by_role_and_label(Role::Group, "Following Afnan Khan")
                .accesskit_node()
                .role(),
            Role::Group
        );
        assert!(testing::painted_text(&h)
            .iter()
            .any(|(s, ..)| s == "Esc to stop"));
        case.snapshot(&mut h, "studio/follow-following");
        h.get_by_label("Stop following").click();
        h.run_steps(3);
        assert!(h.state().seen.stop);
    });
}

/// The pill is announced through one live region that keeps its node while
/// the variant holds (so it is read once, not every frame), and is empty
/// while following.
#[test]
fn the_follow_pill_is_announced_once_per_variant_change() {
    let t = Tokens::dark();
    let colour = t.studio.presence.slots[1];
    let mut h = testing::builder(t)
        .with_size(vec2(640.0, 300.0))
        .build_ui_state(
            move |ui, st: &mut FollowVariant| {
                let ws = ui.max_rect().shrink(20.0);
                let _ = follow_frame(
                    ui.ctx(),
                    &t,
                    "follow",
                    ws,
                    &FollowView::new("Afnan Khan", colour, *st),
                );
            },
            FollowVariant::Following,
        );
    const SAID: &str = "Afnan Khan wants to show you something";
    h.run_steps(3);
    assert!(h.query_by_role_and_label(Role::Status, SAID).is_none());
    *h.state_mut() = FollowVariant::Invite;
    h.run_steps(1);
    let first = h
        .get_by_role_and_label(Role::Status, SAID)
        .accesskit_node()
        .id();
    h.run_steps(3);
    let later = h
        .get_by_role_and_label(Role::Status, SAID)
        .accesskit_node()
        .id();
    assert_eq!(first, later, "the same live node, so it is not read again");
    *h.state_mut() = FollowVariant::Left;
    h.run_steps(2);
    assert!(h.query_by_role_and_label(Role::Status, SAID).is_none());
    assert!(h
        .query_by_role_and_label(Role::Status, "Afnan Khan left")
        .is_some());
}

#[test]
fn stopped_offers_follow_again_and_back() {
    testing::steps(|case| {
        let t = case.tokens;
        let colour = t.studio.presence.slots[1];
        let mut h = follow_harness(t, FollowVariant::Stopped { back: false }, colour);
        assert!(h.query_by_label("Back to where I was").is_none());
        assert!(h.query_by_label("Follow again").is_some());
        case.snapshot(&mut h, "studio/follow-stopped");
        let mut h = follow_harness(t, FollowVariant::Stopped { back: true }, colour);
        assert!(
            !testing::stroke_colours(&h).contains(&colour),
            "no frame when stopped"
        );
        case.snapshot(&mut h, "studio/follow-stopped-back");
        h.get_by_label("Follow again").click();
        h.run_steps(3);
        assert!(h.state().seen.follow_again);
        h.get_by_label("Back to where I was").click();
        h.run_steps(3);
        assert!(h.state().seen.back);
    });
}

#[test]
fn left_and_invite_pills() {
    testing::steps(|case| {
        let t = case.tokens;
        let colour = t.studio.presence.slots[1];
        let mut h = follow_harness(t, FollowVariant::Left, colour);
        assert!(h.query_all_by_label("Afnan Khan left").next().is_some());
        assert!(!testing::stroke_colours(&h).contains(&colour));
        case.snapshot(&mut h, "studio/follow-left");
        let mut h = follow_harness(t, FollowVariant::Invite, colour);
        assert!(!testing::stroke_colours(&h).contains(&colour), "no frame");
        case.snapshot(&mut h, "studio/follow-invite");
        h.get_by_label("Follow").click();
        h.run_steps(3);
        assert!(h.state().seen.accept);
        assert!(!h.state().seen.decline);
        h.get_by_label("Not now").click();
        h.run_steps(3);
        assert!(h.state().seen.decline);
    });
}

#[test]
fn the_follow_dot_and_frame_read_their_tokens() {
    let mut t = Tokens::dark();
    t.studio.presence.follow_frame = 6.0;
    t.studio.presence.follow_dot = 14.0;
    let colour = t.studio.presence.slots[1];
    let h = follow_harness(t, FollowVariant::Following, colour);
    let mut frame = None;
    let mut dot = None;
    testing::visit_shapes(h.output(), |s| match s {
        Shape::Rect(r) if r.stroke.color == colour => frame = Some(r.stroke.width),
        Shape::Circle(c) if c.fill == colour => dot = Some(c.radius * 2.0),
        _ => {}
    });
    assert_eq!(frame, Some(6.0));
    assert_eq!(dot, Some(14.0));
}

// ---- canvas bar ----

struct Bar {
    rect: Rect,
}

fn bar_harness(t: Tokens, size: [f32; 2]) -> Harness<'static, Bar> {
    let mut h = testing::builder(t)
        .with_size(vec2(size[0], size[1]))
        .build_ui_state(
            move |ui, bar: &mut Bar| {
                let r = canvas_top_bar(
                    ui,
                    &t,
                    "bar",
                    "Version preview",
                    |ui| {
                        ui.label("Viewing Tuesday, 2:14 PM");
                    },
                    |ui| {
                        let _ = Button::new("Restore").size(ActionSize::Sm).show(ui, &t);
                    },
                );
                bar.rect = r.rect;
            },
            Bar {
                rect: Rect::NOTHING,
            },
        );
    h.run_steps(4);
    h
}

#[test]
fn the_canvas_top_bar_is_36_tall_with_a_line_under_it() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = bar_harness(t, [640.0, 60.0]);
        let node = h.get_by_role_and_label(Role::Toolbar, "Version preview");
        // The bar's own node reports its rect (hover-only responses carry none).
        assert_eq!(node.rect().height(), t.studio.canvas_top_bar_height);
        assert_eq!(node.rect().height(), 36.0);
        let rect = h.state().rect;
        assert!(
            node.rect().contains_rect(rect),
            "the bar node {:?} holds its row {rect:?}",
            node.rect()
        );
        assert_eq!(node.rect().bottom(), rect.bottom());
        let mut found = false;
        testing::visit_shapes(h.output(), |s| {
            if let Shape::LineSegment { points, stroke } = s {
                let y = rect.bottom() - 0.5;
                if stroke.color == t.colors.border
                    && (points[0].y - y).abs() < 0.01
                    && (points[1].y - y).abs() < 0.01
                {
                    found = true;
                }
            }
        });
        assert!(found, "a border line just inside the bottom of {rect:?}");
        case.snapshot(&mut h, "studio/canvas-top-bar");
    });
}

#[test]
fn the_canvas_top_bar_text_stays_on_one_line() {
    let t = Tokens::dark();
    let long = format!("Viewing {}", "x".repeat(200));
    let mut h = testing::builder(t)
        .with_size(vec2(240.0, 60.0))
        .build_ui_state(
            move |ui, bar: &mut Bar| {
                let r = canvas_top_bar(
                    ui,
                    &t,
                    "text_bar",
                    "Version preview",
                    |ui| {
                        let _ = canvas_top_bar_text(ui, &t, &long);
                    },
                    |ui| {
                        let _ = Button::new("Restore").size(ActionSize::Sm).show(ui, &t);
                    },
                );
                bar.rect = r.rect;
            },
            Bar {
                rect: Rect::NOTHING,
            },
        );
    h.run_steps(4);
    let node = h.get_by_label_contains("Viewing");
    assert_eq!(node.accesskit_node().role(), Role::Label);
    let bar = h
        .get_by_role_and_label(Role::Toolbar, "Version preview")
        .rect();
    assert!(
        node.rect().height() <= t.studio.canvas_top_bar_height,
        "one line: {:?}",
        node.rect()
    );
    assert!(
        node.rect().right() <= bar.right(),
        "{:?} stays inside the bar {bar:?}",
        node.rect()
    );
}

#[test]
fn the_canvas_top_bar_controls_are_tab_stops() {
    let mut h = bar_harness(Tokens::dark(), [640.0, 60.0]);
    h.key_press(egui::Key::Tab);
    h.run_steps(2);
    assert!(h.get_by_label("Restore").is_focused());
}
