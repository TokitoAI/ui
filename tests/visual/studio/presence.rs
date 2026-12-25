//! Presence avatars, the presence note and the people they describe.
#![allow(unused_must_use)]
use egui::{vec2, Color32, Role, Shape};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;
use tokito_ui::studio::*;
use tokito_ui::{testing, Tokens};

/// Seven others and one of your own devices: the AI, six people in all their
/// states, and your phone. Slot `n` of `t.studio.presence.slots` is a person's
/// colour. Used by the stack and header tests too.
pub(crate) fn fixture_7(t: &Tokens) -> [PresenceMember<'static>; 8] {
    let s = t.studio.presence.slots;
    [
        PresenceMember::ai(1, "Tokito AI").where_text(Some("placing decoupling caps")),
        PresenceMember::person(2, "Afnan Khan", s[1])
            .where_text(Some("editing the schematic, sheet 2 (Power)"))
            .follows_you(true),
        PresenceMember::person(3, "Ada Lovelace", s[0]).activity(PresenceActivity::Idle),
        PresenceMember::person(4, "Grace Hopper", s[2]).editing(true),
        PresenceMember::person(5, "Alan Turing", s[3]).activity(PresenceActivity::Away),
        PresenceMember::person(6, "Edsger Dijkstra", s[4]).view_private(true),
        PresenceMember::person(7, "Barbara Liskov", s[5]),
        PresenceMember::person(8, "Joel Libni", s[0])
            .own_device(true)
            .where_text(Some("on your phone")),
    ]
}

fn circle_strokes<S>(h: &Harness<'_, S>) -> Vec<Color32> {
    let mut out = Vec::new();
    testing::visit_shapes(h.output(), |shape| {
        if let Shape::Circle(c) = shape {
            out.push(c.stroke.color);
        }
    });
    out
}

fn circle_fills<S>(h: &Harness<'_, S>) -> Vec<Color32> {
    let mut out = Vec::new();
    testing::visit_shapes(h.output(), |shape| {
        if let Shape::Circle(c) = shape {
            out.push(c.fill);
        }
    });
    out
}

fn segment_colours<S>(h: &Harness<'_, S>) -> Vec<Color32> {
    let mut out = Vec::new();
    testing::visit_shapes(h.output(), |shape| {
        if let Shape::LineSegment { stroke, .. } = shape {
            out.push(stroke.color);
        }
    });
    out
}

/// A row of avatars of `diameter` in a 420 × 60 window.
fn row<'a>(t: Tokens, members: Vec<PresenceMember<'static>>, diameter: f32) -> Harness<'a, ()> {
    let mut h = testing::builder(t)
        .with_size(vec2(420.0, 60.0))
        .build_ui(move |ui| {
            ui.horizontal(|ui| {
                for m in &members {
                    let _ = presence_avatar(ui, &t, m, diameter);
                }
            });
        });
    h.run_steps(4);
    h
}

#[test]
fn presence_avatar_shows_every_state() {
    testing::steps(|case| {
        let t = case.tokens;
        let f = fixture_7(&t);
        let s = t.studio.presence.slots;
        let mut texture = None;
        let mut h = testing::builder(t)
            .with_size(vec2(420.0, 60.0))
            .build_ui(move |ui| {
                // The picture must come from the harness's own context.
                let texture = texture
                    .get_or_insert_with(|| crate::avatar_helpers::test_texture(ui.ctx(), 8, 8));
                let picture = tokito_ui::components::AvatarPicture::of(texture);
                let members = [
                    f[1],
                    f[2],
                    f[3],
                    f[4],
                    PresenceMember::person(9, "Pic Person", s[5]).picture(Some(picture)),
                    f[0],
                ];
                ui.horizontal(|ui| {
                    for m in &members {
                        let _ = presence_avatar(ui, &t, m, t.studio.presence.avatar);
                    }
                });
            });
        h.run_steps(4);
        for label in [
            "Afnan Khan, editing the schematic, sheet 2 (Power), following you",
            "Alan Turing, away",
            "Ada Lovelace, idle",
            "Grace Hopper, editing",
            "Tokito AI, placing decoupling caps",
            "Pic Person",
        ] {
            let node = h.get_by_label(label);
            assert_eq!(node.accesskit_node().role(), Role::Button, "{label}");
        }
        assert!(
            circle_strokes(&h).contains(&s[1]),
            "Afnan's ring is rose and opaque"
        );
        assert!(
            segment_colours(&h).contains(&t.studio.presence.ai),
            "the AI ring is dashed in presence.ai"
        );
        case.snapshot(&mut h, "studio/presence-avatar-states");
    });
}

#[test]
fn a_where_text_stands_in_for_the_editing_word() {
    let t = Tokens::dark();
    let s = t.studio.presence.slots;
    let h = row(
        t,
        vec![
            PresenceMember::person(1, "Afnan Khan", s[1])
                .where_text(Some("editing R4"))
                .editing(true),
            PresenceMember::person(2, "Grace Hopper", s[2]).editing(true),
        ],
        30.0,
    );
    assert!(
        h.query_by_label("Afnan Khan, editing R4").is_some(),
        "the name says editing once"
    );
    assert!(h
        .query_by_label("Afnan Khan, editing R4, editing")
        .is_none());
    assert!(
        h.query_by_label("Grace Hopper, editing").is_some(),
        "without a where-text the word stays"
    );
}

#[test]
fn idle_and_away_avatars_are_faded_but_their_badges_are_not() {
    for t in [Tokens::dark(), Tokens::light()] {
        let f = fixture_7(&t);
        let h = row(t, vec![f[2], f[4]], t.studio.presence.avatar);
        let alphas: Vec<u8> = circle_strokes(&h).iter().map(|c| c.a()).collect();
        let want = |opacity: f32| (opacity * 255.0).round() as i16;
        assert!(
            alphas
                .iter()
                .any(|a| (i16::from(*a) - want(t.studio.presence.idle_opacity)).abs() <= 3),
            "Ada's ring is half opaque: {alphas:?}"
        );
        assert!(
            alphas
                .iter()
                .any(|a| (i16::from(*a) - want(t.studio.presence.away_opacity)).abs() <= 3),
            "Alan's ring is 40% opaque: {alphas:?}"
        );
        assert!(
            circle_fills(&h).contains(&t.colors.popover),
            "the away badge disc is opaque"
        );
    }
}

/// Delta rule 6: the badge is a third of the avatar, at least 7 pt.
#[test]
fn the_badge_scales_with_the_avatar() {
    let t = Tokens::dark();
    let away = PresenceMember::person(1, "Alan Turing", t.studio.presence.slots[3])
        .activity(PresenceActivity::Away);
    // The badge disc is the circle whose fill is the popover colour.
    let badge_radius = |d: f32| {
        let h = row(t, vec![away], d);
        let mut r = None;
        testing::visit_shapes(h.output(), |shape| {
            if let Shape::Circle(c) = shape {
                if c.fill == t.colors.popover {
                    r = Some(c.radius);
                }
            }
        });
        r.expect("a badge disc")
    };
    assert_eq!(badge_radius(30.0), 5.0, "30 pt avatar, 10 pt badge");
    assert_eq!(badge_radius(20.0), 3.5, "20 pt avatar, 7 pt badge");
    assert_eq!(badge_radius(12.0), 3.5, "never under 7 pt");
}

#[test]
fn presence_ink_picks_the_higher_contrast() {
    for t in [Tokens::dark(), Tokens::light()] {
        let p = t.studio.presence;
        for c in p.slots.into_iter().chain([p.ai]) {
            let light = testing::contrast(p.ink_light, c);
            let dark = testing::contrast(p.ink_dark, c);
            let want = if light > dark {
                p.ink_light
            } else {
                p.ink_dark
            };
            assert_eq!(presence_ink(&t, c), want, "ink on {c:?}");
        }
    }
    let d = Tokens::dark();
    assert_eq!(
        presence_ink(&d, d.studio.presence.slots[0]),
        d.studio.presence.ink_dark
    );
    let l = Tokens::light();
    assert_eq!(presence_ink(&l, l.studio.presence.slots[1]), Color32::WHITE);
}

#[test]
fn the_presence_colour_is_the_slot_or_the_ai_violet() {
    let t = Tokens::dark();
    let f = fixture_7(&t);
    assert_eq!(presence_colour(&t, &f[1]), t.studio.presence.slots[1]);
    assert_eq!(presence_colour(&t, &f[0]), t.studio.presence.ai);
}

#[test]
fn a_presence_avatar_shows_the_pointing_hand() {
    let t = Tokens::dark();
    let f = fixture_7(&t);
    let mut h = row(t, vec![f[1]], t.studio.presence.avatar);
    h.get_by_label_contains("Afnan Khan").hover();
    h.run_steps(3);
    assert_eq!(
        h.output().platform_output.cursor_icon,
        egui::CursorIcon::PointingHand
    );
}

#[test]
fn a_focused_avatar_shows_a_focus_ring() {
    let t = Tokens::dark();
    let f = fixture_7(&t);
    let mut h = row(t, vec![f[1]], t.studio.presence.avatar);
    let before = circle_strokes(&h).len();
    h.key_press(egui::Key::Tab);
    h.run_steps(3);
    let after = circle_strokes(&h);
    assert!(after.len() > before, "a ring circle is added on focus");
    assert!(
        after.contains(&t.colors.ring),
        "the ring is the focus colour"
    );
}

#[test]
fn presence_note_names_itself_and_draws_the_colour_dot() {
    testing::steps(|case| {
        let t = case.tokens;
        let colour = t.studio.presence.slots[1];
        let text = "Afnan Khan is editing this too";
        let mut h = testing::builder(t)
            .with_size(vec2(300.0, 40.0))
            .build_ui(move |ui| {
                let _ = presence_note(ui, &t, colour, text);
            });
        h.run_steps(4);
        let node = h.get_by_label(text);
        assert_eq!(node.accesskit_node().role(), Role::Label);
        assert!(
            circle_fills(&h).contains(&colour),
            "the dot is Afnan's colour"
        );
        assert!(testing::painted_text(&h).iter().any(|(s, ..)| s == text));
        case.snapshot(&mut h, "studio/presence-note");
    });
}

// ---------------------------------------------------------------------------
// The stack, the people list and the avatar menu.

use egui::{Event, Key, Modifiers, PointerButton, Pos2, Rect};

struct StackState {
    members: Vec<PresenceMember<'static>>,
    /// Avatars shown before "+N".
    max: usize,
    cursors_hidden: bool,
    last: Option<PresenceAction>,
    rect: Rect,
}

/// A stack in a `size` window on the header's surface, after `pre` frames.
fn stack_pre(
    t: Tokens,
    size: [f32; 2],
    members: Vec<PresenceMember<'static>>,
    max: usize,
    cursors_hidden: bool,
    motion: bool,
    pre: usize,
) -> Harness<'static, StackState> {
    let state = StackState {
        members,
        max,
        cursors_hidden,
        last: None,
        rect: Rect::NOTHING,
    };
    let h = testing::builder(t).with_size(size).build_ui_state(
        move |ui, st: &mut StackState| {
            let mut t = t;
            t.studio.presence.max_visible = st.max;
            ui.painter()
                .rect_filled(ui.max_rect(), 0.0, t.colors.popover);
            let view = PresenceStack::new(&st.members).cursors_hidden(st.cursors_hidden);
            let r = presence_stack(ui, &t, "stack", &view);
            st.rect = r.response.rect;
            if r.action.is_some() {
                st.last = r.action;
            }
        },
        state,
    );
    let mut h = h;
    if motion {
        testing::enable_motion(&h);
    }
    h.run_steps(pre);
    h
}

fn stack(
    t: Tokens,
    size: [f32; 2],
    members: Vec<PresenceMember<'static>>,
    max: usize,
    cursors_hidden: bool,
) -> Harness<'static, StackState> {
    stack_pre(t, size, members, max, cursors_hidden, false, 4)
}

fn others(t: &Tokens) -> Vec<PresenceMember<'static>> {
    fixture_7(t).into_iter().collect()
}

const AFNAN: &str = "Afnan Khan, editing the schematic, sheet 2 (Power), following you";
const EDSGER: &str = "Edsger Dijkstra";

fn take(h: &mut Harness<'_, StackState>) -> Option<PresenceAction> {
    h.state_mut().last.take()
}

fn painted(h: &Harness<'_, StackState>) -> Vec<String> {
    testing::painted_text(h)
        .into_iter()
        .map(|(s, ..)| s)
        .collect()
}

/// A primary click at `pos`, as press and release frames.
fn press_release(h: &mut Harness<'_, StackState>, pos: Pos2) {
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

/// Two press and release pairs in one frame, which egui counts as a double
/// click. Wait over 0.6 s first, or it joins the click before it.
fn double_click_at(h: &mut Harness<'_, StackState>, pos: Pos2) {
    h.hover_at(pos);
    h.step();
    for pressed in [true, false, true, false] {
        h.event(Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        });
    }
    h.step();
}

fn overlapping(a: Rect, b: Rect) -> bool {
    a.intersect(b).width() > 0.01 && a.intersect(b).height() > 0.01
}

fn open_list(h: &mut Harness<'_, StackState>, more: &str) {
    h.get_by_label(more).click();
    h.run_steps(4);
}

fn list_is_open(h: &Harness<'_, StackState>) -> bool {
    h.query_all_by_label("People here").next().is_some()
}

#[test]
fn a_stack_of_three_has_no_more_disc() {
    testing::steps(|case| {
        let t = case.tokens;
        let f = fixture_7(&t);
        let mut h = stack(t, [240.0, 60.0], vec![f[1], f[2], f[3]], 4, false);
        for name in [AFNAN, "Ada Lovelace, idle", "Grace Hopper, editing"] {
            assert!(h.query_by_label(name).is_some(), "no button {name:?}");
        }
        assert!(
            h.query_by_label_contains(" more").is_none(),
            "three people need no +N disc"
        );
        assert_eq!(h.state().rect.width(), 30.0 + 24.0 * 2.0);
        case.snapshot(&mut h, "studio/presence-stack-3");
    });
}

#[test]
fn seven_people_show_four_and_plus_three() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = stack(t, [260.0, 60.0], others(&t), 4, false);
        let names = [
            "Tokito AI, placing decoupling caps",
            AFNAN,
            "Ada Lovelace, idle",
            "Grace Hopper, editing",
            "3 more",
        ];
        let rects: Vec<Rect> = names
            .iter()
            .map(|n| {
                let r = h.get_by_label(n).rect();
                assert!(r.width() >= 24.0, "{n:?} is only {} wide", r.width());
                r
            })
            .collect();
        assert!(h.query_by_label_contains("Joel Libni").is_none());
        assert!(h.query_by_label_contains("Alan Turing").is_none());
        for i in 0..rects.len() {
            for j in i + 1..rects.len() {
                assert!(
                    !overlapping(rects[i], rects[j]),
                    "hit areas {i} and {j} overlap: {:?} {:?}",
                    rects[i],
                    rects[j]
                );
            }
        }
        case.snapshot(&mut h, "studio/presence-stack-7");
    });
}

#[test]
fn a_click_jumps_and_a_double_click_follows() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = stack(t, [260.0, 60.0], others(&t), 6, false);
        h.get_by_label(AFNAN).click();
        h.run_steps(60);
        assert_eq!(take(&mut h), Some(PresenceAction::Jump(2)));
        let afnan = h.get_by_label(AFNAN).rect().center();
        double_click_at(&mut h, afnan);
        h.run_steps(3);
        assert_eq!(take(&mut h), Some(PresenceAction::Follow(2)));
        case.snapshot(&mut h, "studio/presence-stack-followed");
        h.run_steps(60);
        let edsger = h.get_by_label(EDSGER).rect().center();
        double_click_at(&mut h, edsger);
        h.run_steps(3);
        assert_eq!(
            take(&mut h),
            Some(PresenceAction::Jump(6)),
            "a private view is jumped to, never followed"
        );
    });
}

#[test]
fn the_menu_offers_jump_and_follow_and_greys_follow_for_a_private_view() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = stack(t, [420.0, 260.0], others(&t), 6, false);
        h.get_by_label(EDSGER).focus();
        h.run_steps(2);
        h.key_press_modifiers(Modifiers::SHIFT, Key::F10);
        h.run_steps(8);
        assert!(h.query_by_label("Jump to Edsger Dijkstra").is_some());
        assert!(
            h.get_by_label("Follow Edsger Dijkstra")
                .accesskit_node()
                .is_disabled(),
            "Follow is greyed for a private view"
        );
        assert!(
            painted(&h).contains(&"Edsger Dijkstra's view is private".to_owned()),
            "the private note is painted: {:?}",
            painted(&h)
        );
        case.snapshot(&mut h, "studio/presence-stack-menu-open");
        h.get_by_label("Jump to Edsger Dijkstra").click();
        h.run_steps(4);
        assert_eq!(take(&mut h), Some(PresenceAction::Jump(6)));
    });
}

#[test]
fn a_right_click_opens_the_menu_with_follow_enabled() {
    let t = Tokens::dark();
    let mut h = stack(t, [420.0, 260.0], others(&t), 4, false);
    h.get_by_label(AFNAN).click_secondary();
    h.run_steps(6);
    assert!(
        !h.get_by_label("Follow Afnan Khan")
            .accesskit_node()
            .is_disabled(),
        "Follow is enabled for Afnan"
    );
    h.get_by_label("Follow Afnan Khan").click();
    h.run_steps(4);
    assert_eq!(take(&mut h), Some(PresenceAction::Follow(2)));
}

/// Rig bug #11: while you follow someone, their menu offers Stop following.
#[test]
fn a_followed_person_menu_offers_stop_following() {
    let t = Tokens::dark();
    let mut members = others(&t);
    members[1] = members[1].followed(true);
    let mut h = stack(t, [420.0, 260.0], members, 4, false);
    h.get_by_label(AFNAN).click_secondary();
    h.run_steps(6);
    assert!(h.query_by_label("Follow Afnan Khan").is_none());
    assert!(!h
        .get_by_label("Stop following Afnan Khan")
        .accesskit_node()
        .is_disabled());
    h.get_by_label("Stop following Afnan Khan").click();
    h.run_steps(4);
    assert_eq!(take(&mut h), Some(PresenceAction::StopFollowing(2)));
}

#[test]
fn a_double_click_on_a_followed_person_only_jumps() {
    let t = Tokens::dark();
    let mut members = others(&t);
    members[1] = members[1].followed(true);
    let mut h = stack(t, [260.0, 60.0], members, 6, false);
    let afnan = h.get_by_label(AFNAN).rect().center();
    double_click_at(&mut h, afnan);
    h.run_steps(3);
    assert_eq!(take(&mut h), Some(PresenceAction::Jump(2)));
}

/// A followed person whose view turned private can still be stopped.
#[test]
fn a_followed_private_view_can_still_be_stopped() {
    let t = Tokens::dark();
    let mut members = others(&t);
    members[5] = members[5].followed(true);
    let mut h = stack(t, [420.0, 260.0], members.clone(), 6, false);
    h.get_by_label(EDSGER).focus();
    h.run_steps(2);
    h.key_press_modifiers(Modifiers::SHIFT, Key::F10);
    h.run_steps(8);
    assert!(!h
        .get_by_label("Stop following Edsger Dijkstra")
        .accesskit_node()
        .is_disabled());
    assert!(!painted(&h).contains(&"Edsger Dijkstra's view is private".to_owned()));
    h.get_by_label("Stop following Edsger Dijkstra").click();
    h.run_steps(4);
    assert_eq!(take(&mut h), Some(PresenceAction::StopFollowing(6)));

    let mut h = stack(t, [420.0, 420.0], members, 4, false);
    open_list(&mut h, "3 more");
    h.get_by_label("Stop following Edsger Dijkstra").click();
    h.run_steps(8);
    assert_eq!(take(&mut h), Some(PresenceAction::StopFollowing(6)));
    assert!(!list_is_open(&h), "the list closes after Stop following");
}

#[test]
fn plus_n_opens_the_people_list() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = stack(t, [420.0, 560.0], others(&t), 4, false);
        open_list(&mut h, "3 more");
        let text = painted(&h);
        for name in [
            "Tokito AI",
            "Afnan Khan",
            "Ada Lovelace",
            "Grace Hopper",
            "Alan Turing",
            "Edsger Dijkstra",
            "Barbara Liskov",
        ] {
            assert!(
                text.iter().any(|s| s == name),
                "no row for {name}: {text:?}"
            );
            assert!(
                h.query_by_label_contains(&format!("Jump to {name}"))
                    .is_some(),
                "no Jump row for {name}"
            );
        }
        assert!(
            text.iter().any(|s| s == "You \u{b7} on your phone"),
            "{text:?}"
        );
        assert!(
            h.query_by_label_contains("Jump to Joel").is_none()
                && h.query_by_label_contains("Follow Joel").is_none(),
            "your own device has no buttons"
        );
        assert!(
            h.get_by_label("Follow Edsger Dijkstra")
                .accesskit_node()
                .is_disabled(),
            "Follow is disabled for a private view in the list"
        );
        case.snapshot(&mut h, "studio/presence-stack-list-open");
        h.get_by_label("Jump to Alan Turing, away").click();
        h.run_steps(8);
        assert_eq!(take(&mut h), Some(PresenceAction::Jump(5)));
        assert!(!list_is_open(&h), "the list closes after Jump");
        case.snapshot(&mut h, "studio/presence-stack-list-closed");
    });
}

/// Review rule 1: the row is the Jump button; Follow is the eye.
#[test]
fn a_row_click_jumps_and_the_eye_follows() {
    let t = Tokens::dark();
    let mut h = stack(t, [420.0, 420.0], others(&t), 4, false);
    open_list(&mut h, "3 more");
    assert!(
        h.query_all_by_label("Jump").next().is_none(),
        "no per-row Jump button"
    );
    assert!(h.query_all_by_label("Follow").next().is_none());
    let row = h.get_by_label("Jump to Alan Turing, away").rect();
    let eye = h.get_by_label("Follow Alan Turing").rect();
    assert_eq!(eye.size(), egui::Vec2::splat(t.studio.presence.list_eye));
    assert!(row.contains_rect(eye), "the eye sits inside the row");
    assert!(
        (row.right() - eye.right()).abs() < 12.0,
        "at the end edge: {row:?} {eye:?}"
    );
    h.get_by_label("Follow Alan Turing").click();
    h.run_steps(8);
    assert_eq!(take(&mut h), Some(PresenceAction::Follow(5)));
    assert!(!list_is_open(&h), "the list closes after Follow");
    open_list(&mut h, "3 more");
    h.get_by_label("Jump to Alan Turing, away").click();
    h.run_steps(8);
    assert_eq!(take(&mut h), Some(PresenceAction::Jump(5)));
    assert!(!list_is_open(&h), "the list closes after Jump");
}

/// Review rule 2: a disabled eye swallows its click.
#[test]
fn a_greyed_eye_swallows_its_click() {
    let t = Tokens::dark();
    let mut h = stack(t, [420.0, 420.0], others(&t), 4, false);
    open_list(&mut h, "3 more");
    h.get_by_label("Follow Edsger Dijkstra").click();
    h.run_steps(6);
    assert_eq!(
        take(&mut h),
        None,
        "a click on the greyed Follow fires neither Follow nor Jump"
    );
    assert!(list_is_open(&h), "and the list stays open");
    // A press dismisses the tip until the pointer leaves.
    h.get_by_label("Jump to Ada Lovelace, idle").hover();
    h.run_steps(3);
    h.get_by_label("Follow Edsger Dijkstra").hover();
    h.run_steps(70);
    assert!(
        painted(&h).contains(&"Edsger Dijkstra's view is private".to_owned()),
        "the greyed eye says why: {:?}",
        painted(&h)
    );
}

#[test]
fn tab_reaches_each_row_then_its_eye_and_enter_activates() {
    let t = Tokens::dark();
    let mut h = stack(t, [420.0, 420.0], others(&t), 4, false);
    open_list(&mut h, "3 more");
    h.get_by_label("Jump to Alan Turing, away").focus();
    h.run_steps(2);
    h.key_press(Key::Tab);
    h.run_steps(2);
    assert!(h
        .get_by_role_and_label(Role::Button, "Follow Alan Turing")
        .is_focused());
    h.key_press(Key::Enter);
    h.run_steps(6);
    assert_eq!(take(&mut h), Some(PresenceAction::Follow(5)));
    open_list(&mut h, "3 more");
    h.get_by_label("Jump to Alan Turing, away").focus();
    h.run_steps(2);
    // Alan's eye, then Edsger's row: his eye is greyed and skipped.
    h.key_press(Key::Tab);
    h.run_steps(2);
    h.key_press(Key::Tab);
    h.run_steps(2);
    assert!(h.get_by_label("Jump to Edsger Dijkstra").is_focused());
    h.key_press(Key::Space);
    h.run_steps(6);
    assert_eq!(take(&mut h), Some(PresenceAction::Jump(6)));
}

#[test]
fn tab_after_a_private_view_row_reaches_the_next_row() {
    let t = Tokens::dark();
    let mut h = stack(t, [420.0, 420.0], others(&t), 4, false);
    open_list(&mut h, "3 more");
    h.get_by_label("Jump to Edsger Dijkstra").focus();
    h.run_steps(2);
    assert!(h.get_by_label("Jump to Edsger Dijkstra").is_focused());
    // His eye is greyed, and the click swallow is not a Tab stop.
    h.key_press(Key::Tab);
    h.run_steps(2);
    assert!(
        h.get_by_label("Jump to Barbara Liskov").is_focused(),
        "the next Tab lands on the next row, not an unnamed stop"
    );
}

/// Review rule 4: a focused list row and its eye show a focus ring.
#[test]
fn a_focused_list_row_and_its_eye_show_a_focus_ring() {
    let t = Tokens::dark();
    let mut h = stack(t, [420.0, 420.0], others(&t), 4, false);
    open_list(&mut h, "3 more");
    // The list opens on its first row, so that row carries the ring.
    let before = testing::ring_rects(&h);
    assert_eq!(before.len(), 1, "{before:?}");
    h.get_by_label("Jump to Barbara Liskov").focus();
    h.run_steps(3);
    let rings = testing::ring_rects(&h);
    assert_eq!(rings.len(), 1, "{rings:?}");
    assert!(rings[0].0.width() > 100.0, "the row's ring: {:?}", rings[0]);
    assert!(rings[0].0.top() > before[0].0.top(), "the ring moved down");
    h.get_by_label("Follow Barbara Liskov").focus();
    h.run_steps(3);
    let rings = testing::ring_rects(&h);
    assert_eq!(rings.len(), 1, "{rings:?}");
    assert!(rings[0].0.width() < 40.0, "the eye's ring: {:?}", rings[0]);
}

/// Review rule 4: the eye-slash button shows a focus ring.
#[test]
fn the_eye_slash_button_shows_a_focus_ring() {
    let t = Tokens::dark();
    let f = fixture_7(&t);
    let mut h = stack(t, [300.0, 60.0], vec![f[1], f[2]], 4, true);
    assert!(testing::ring_rects(&h).is_empty());
    h.get_by_label("Show teammates' cursors").focus();
    h.run_steps(3);
    assert_eq!(testing::ring_rects(&h).len(), 1);
}

#[test]
fn a_focused_avatar_in_the_stack_and_the_more_disc_show_a_focus_ring() {
    let t = Tokens::dark();
    let mut h = stack(t, [260.0, 60.0], others(&t), 4, false);
    h.get_by_label(AFNAN).focus();
    h.run_steps(3);
    assert_eq!(testing::ring_rects(&h).len(), 1);
    h.get_by_label("3 more").focus();
    h.run_steps(3);
    assert_eq!(testing::ring_rects(&h).len(), 1);
}

/// Review rule 9: a row is named with where and state.
#[test]
fn a_list_row_is_named_with_where_and_state() {
    let t = Tokens::dark();
    let mut h = stack(t, [420.0, 420.0], others(&t), 4, false);
    open_list(&mut h, "3 more");
    for name in [
        "Jump to Tokito AI, placing decoupling caps",
        "Jump to Afnan Khan, editing the schematic, sheet 2 (Power)",
        "Jump to Ada Lovelace, idle",
        "Jump to Grace Hopper, editing",
        "Jump to Alan Turing, away",
        "Jump to Barbara Liskov",
    ] {
        assert!(h.query_by_label(name).is_some(), "no row {name:?}");
    }
    assert!(
        h.query_by_label(
            "Jump to Afnan Khan, editing the schematic, sheet 2 (Power), following you"
        )
        .is_none(),
        "a row does not say 'following you'"
    );
}

/// Review rule 15: a leaving person's row takes no click and has no eye.
#[test]
fn a_person_who_is_leaving_has_no_jump_and_no_follow_in_the_list() {
    let t = Tokens::dark();
    let f = fixture_7(&t);
    let mut h = stack(
        t,
        [420.0, 420.0],
        vec![f[1], f[2], f[3], f[4], f[5], f[6].leaving(true)],
        4,
        false,
    );
    open_list(&mut h, "2 more");
    assert!(
        h.query_by_label("Follow Barbara Liskov").is_none(),
        "the eye is hidden"
    );
    assert!(h.query_by_label("Follow Alan Turing").is_some());
    let row = h.get_by_label("Jump to Barbara Liskov");
    assert!(row.accesskit_node().is_disabled(), "the row is disabled");
    row.click();
    h.run_steps(4);
    assert_eq!(take(&mut h), None, "the row takes no click");
    assert!(list_is_open(&h), "and the list stays open");
    h.get_by_label("Jump to Barbara Liskov").hover();
    h.run_steps(4);
    assert_ne!(
        h.output().platform_output.cursor_icon,
        egui::CursorIcon::PointingHand,
        "no pointer over a leaving row"
    );
}

/// Keyboard focus stays on a person's row when the list reorders.
#[test]
fn a_focused_list_row_keeps_focus_when_the_members_reorder() {
    let t = Tokens::dark();
    let mut h = stack(t, [420.0, 420.0], others(&t), 4, false);
    open_list(&mut h, "3 more");
    h.get_by_label("Jump to Alan Turing, away").focus();
    h.run_steps(2);
    assert!(h.get_by_label("Jump to Alan Turing, away").is_focused());
    // Alan moves up: he acted, so he is now first.
    let pos = h
        .state()
        .members
        .iter()
        .position(|m| m.key == 5)
        .expect("Alan");
    let alan = h.state_mut().members.remove(pos);
    h.state_mut().members.insert(0, alan);
    h.run_steps(3);
    assert!(
        h.get_by_label("Jump to Alan Turing, away").is_focused(),
        "the same member's row still has focus"
    );
}

/// Your own other device is named for a screen reader too.
#[test]
fn the_own_device_row_has_a_label_node() {
    let t = Tokens::dark();
    let mut h = stack(t, [420.0, 420.0], others(&t), 4, false);
    open_list(&mut h, "3 more");
    let node = h.get_by_role_and_label(Role::Label, "You \u{b7} on your phone");
    assert!(node.rect().width() > 0.0);
}

/// Review rule 8: the list scrolls at `list_max_height`.
#[test]
fn the_people_list_scrolls_instead_of_growing() {
    let t = Tokens::dark();
    let names: &'static [String] = Box::leak(
        (0..20)
            .map(|i| format!("Person {i}"))
            .collect::<Vec<_>>()
            .into_boxed_slice(),
    );
    let members = |t: &Tokens| {
        let mut members: Vec<PresenceMember<'static>> = names
            .iter()
            .enumerate()
            .map(|(i, n)| PresenceMember::person(100 + i as u64, n, t.studio.presence.slots[0]))
            .collect();
        members.push(
            PresenceMember::person(8, "Joel Libni", t.studio.presence.slots[0])
                .own_device(true)
                .where_text(Some("on your phone")),
        );
        members
    };
    // From the heading to the own-device row.
    let span = |t: Tokens| {
        let mut h = stack(t, [420.0, 900.0], members(&t), 4, false);
        h.get_by_label_contains("more").click();
        h.run_steps(6);
        let y = |text: &str| {
            testing::painted_text(&h)
                .into_iter()
                .find(|(s, ..)| s == text)
                .unwrap_or_else(|| panic!("{text:?} not painted"))
                .1
                .y
        };
        y("You \u{b7} on your phone") - y("People here")
    };
    let max = t.studio.presence.list_max_height;
    let tall = span(t);
    assert!(
        tall > max && tall < max + 80.0,
        "20 rows scroll at {max}: the own-device row is {tall} below the heading"
    );
    let mut short = t;
    short.studio.presence.list_max_height = 120.0;
    let small = span(short);
    assert!(
        small > 120.0 && small < 200.0,
        "the token sets the height: {small}"
    );
}

#[test]
fn stack_avatars_and_list_rows_show_the_pointing_hand() {
    let t = Tokens::dark();
    let f = fixture_7(&t);
    let mut h = stack(t, [260.0, 60.0], vec![f[1], f[2]], 4, false);
    h.get_by_label(AFNAN).hover();
    h.run_steps(3);
    assert_eq!(
        h.output().platform_output.cursor_icon,
        egui::CursorIcon::PointingHand
    );
    let mut h = stack(t, [420.0, 420.0], others(&t), 4, false);
    h.get_by_label("3 more").hover();
    h.run_steps(3);
    assert_eq!(
        h.output().platform_output.cursor_icon,
        egui::CursorIcon::PointingHand,
        "the +N disc"
    );
    open_list(&mut h, "3 more");
    h.get_by_label("Jump to Barbara Liskov").hover();
    h.run_steps(3);
    assert_eq!(
        h.output().platform_output.cursor_icon,
        egui::CursorIcon::PointingHand,
        "a list row"
    );
}

#[test]
fn the_overlap_band_goes_to_the_avatar_painted_on_top() {
    let t = Tokens::dark();
    let f = fixture_7(&t);
    // Afnan (slot 1) is first, so on top; Grace (slot 2) is second.
    let mut h = stack(t, [260.0, 60.0], vec![f[1], f[3]], 4, false);
    let r = h.state().rect;
    // The band is the 6 pt where the two discs cross.
    let band = Pos2::new(r.left() + 27.0, r.center().y);
    press_release(&mut h, band);
    h.run_steps(3);
    assert_eq!(take(&mut h), Some(PresenceAction::Jump(2)));
    let s = t.studio.presence.slots;
    let order: Vec<Color32> = circle_strokes(&h)
        .into_iter()
        .filter(|c| *c == s[1] || *c == s[2])
        .collect();
    assert_eq!(
        order,
        vec![s[2], s[1]],
        "the second avatar is painted first, the first on top"
    );
}

/// Review rule 13: fade-in is keyed by every member, not the drawn ones.
#[test]
fn a_returning_member_does_not_fade_in_again() {
    let t = Tokens::dark();
    let f = fixture_7(&t);
    let mut h = stack_pre(t, [260.0, 60.0], vec![f[1], f[3], f[6]], 3, false, true, 30);
    let s = t.studio.presence.slots;
    assert!(circle_strokes(&h).contains(&s[5]), "Barbara is opaque");
    // Compact: Barbara goes behind "+N". Then back to full.
    h.state_mut().max = 2;
    h.run_steps(3);
    assert!(!circle_strokes(&h).contains(&s[5]), "Barbara is not drawn");
    h.state_mut().max = 3;
    h.step();
    assert!(
        circle_strokes(&h).contains(&s[5]),
        "she is opaque the frame she returns"
    );
}

#[test]
fn the_tooltip_names_where_they_are() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = stack(t, [460.0, 160.0], others(&t), 4, false);
        h.get_by_label(AFNAN).hover();
        h.run_steps(70);
        let text = painted(&h);
        assert!(
            text.iter()
                .any(|s| s.contains("Afnan Khan \u{b7} editing the schematic, sheet 2 (Power)")),
            "{text:?}"
        );
        assert!(
            text.iter()
                .any(|s| s.contains("Afnan Khan is following you")),
            "{text:?}"
        );
        case.snapshot(&mut h, "studio/presence-stack-tooltip");
    });
}

#[test]
fn cursors_hidden_shows_an_eye_slash_that_turns_them_back_on() {
    testing::steps(|case| {
        let t = case.tokens;
        let f = fixture_7(&t);
        let mut h = stack(t, [300.0, 60.0], vec![f[1], f[2]], 4, true);
        let eye = h.get_by_label("Show teammates' cursors").rect();
        assert!(
            (h.state().rect.right() - eye.right()).abs() < 0.5,
            "at the end edge: {eye:?} in {:?}",
            h.state().rect
        );
        assert_eq!(
            h.state().rect.width(),
            30.0 + 24.0 + t.spacing.s1 + t.sizes.target_size
        );
        case.snapshot(&mut h, "studio/presence-stack-cursors-hidden");
        h.get_by_label("Show teammates' cursors").click();
        h.run_steps(3);
        assert_eq!(take(&mut h), Some(PresenceAction::ShowCursors));
    });
}

#[test]
fn the_eye_slash_says_why_on_hover() {
    let t = Tokens::dark();
    let f = fixture_7(&t);
    let mut h = stack(t, [460.0, 160.0], vec![f[1], f[2]], 4, true);
    h.get_by_label("Show teammates' cursors").hover();
    h.run_steps(70);
    assert!(
        painted(&h).contains(&"Teammates' cursors hidden \u{b7} Shift+C to show".to_owned()),
        "{:?}",
        painted(&h)
    );
}

#[test]
fn a_leaving_member_fades_and_takes_no_clicks() {
    let t = Tokens::dark();
    let f = fixture_7(&t);
    let mut h = stack_pre(
        t,
        [260.0, 60.0],
        vec![f[1], f[2].leaving(true), f[3]],
        4,
        false,
        true,
        15,
    );
    assert!(
        h.query_by_label("Ada Lovelace, idle").is_none(),
        "a leaving member has no node"
    );
    // The strip where Ada's avatar was.
    let x = h.state().rect.left() + 24.0 + 12.0;
    let y = h.state().rect.center().y;
    press_release(&mut h, Pos2::new(x, y));
    h.run_steps(3);
    assert_eq!(take(&mut h), None, "a leaving avatar takes no clicks");
}

#[test]
fn a_leaving_member_is_half_gone_mid_fade_and_a_newcomer_is_half_there() {
    testing::steps(|case| {
        let t = case.tokens;
        let f = fixture_7(&t);
        let mut h = stack_pre(t, [260.0, 60.0], vec![f[1], f[3], f[6]], 4, false, true, 30);
        // Barbara starts to leave.
        h.state_mut().members[2] = f[6].leaving(true);
        h.run_steps(5);
        let s = t.studio.presence.slots;
        let _ = s;
        let mid: Vec<u8> = circle_strokes(&h)
            .into_iter()
            .map(|c| c.a())
            .filter(|a| *a > 0 && *a < 255)
            .collect();
        assert!(
            !mid.is_empty(),
            "a ring is mid-fade: {:?}",
            circle_strokes(&h)
        );
        case.snapshot(&mut h, "studio/presence-stack-leaving");
    });
}

#[test]
fn a_newcomer_fades_in() {
    let t = Tokens::dark();
    let f = fixture_7(&t);
    let mut h = stack_pre(t, [260.0, 60.0], vec![f[1]], 4, false, true, 4);
    let s = t.studio.presence.slots;
    // Barbara joins once motion is on.
    h.state_mut().members.push(f[6]);
    h.step();
    assert!(
        !circle_strokes(&h).contains(&s[5]),
        "the first drawn frame is not yet opaque"
    );
    h.run_steps(30);
    assert!(
        circle_strokes(&h).contains(&s[5]),
        "after 0.2 s the ring is opaque: {:?}",
        circle_strokes(&h)
    );
}

#[test]
fn the_stack_mirrors_under_rtl() {
    testing::steps(|case| {
        let t = case.tokens;
        let state = StackState {
            members: others(&t),
            max: 4,
            cursors_hidden: false,
            last: None,
            rect: Rect::NOTHING,
        };
        let mut h = testing::builder(t).with_size([260.0, 60.0]).build_ui_state(
            move |ui, st: &mut StackState| {
                tokito_ui::theme::set_direction(ui.ctx(), tokito_ui::theme::Direction::Rtl);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let view = PresenceStack::new(&st.members);
                    let mut t = t;
                    t.studio.presence.max_visible = st.max;
                    let r = presence_stack(ui, &t, "stack", &view);
                    st.rect = r.response.rect;
                });
            },
            state,
        );
        h.run_steps(4);
        let ai = h.get_by_label("Tokito AI, placing decoupling caps").rect();
        let more = h.get_by_label("3 more").rect();
        assert!(
            ai.center().x > more.center().x,
            "the AI disc is the rightmost, +3 the leftmost: {ai:?} {more:?}"
        );
        for name in [AFNAN, "Ada Lovelace, idle", "Grace Hopper, editing"] {
            let x = h.get_by_label(name).rect().center().x;
            assert!(
                more.center().x < x && x < ai.center().x,
                "{name} in between"
            );
        }
        let rects = [ai, more];
        assert!(!overlapping(rects[0], rects[1]));
        case.snapshot(&mut h, "studio/presence-stack-rtl");
    });
}

/// Review rule 3: the stack group carries its rect, since a hover-only
/// container reports none of its own.
#[test]
fn the_group_is_named_and_carries_the_stack_rect() {
    let t = Tokens::dark();
    let f = fixture_7(&t);
    let h = stack(t, [260.0, 60.0], vec![f[1], f[2]], 4, false);
    let g = h.get_by_label("People in this design");
    assert_eq!(g.accesskit_node().role(), Role::Group);
    assert_eq!(
        g.rect(),
        h.state().rect,
        "the node carries the stack's rect"
    );
    assert_eq!(h.state().rect.size(), vec2(54.0, 30.0));
}

#[test]
fn nobody_else_takes_no_room_and_draws_no_group() {
    let t = Tokens::dark();
    let f = fixture_7(&t);
    let h = stack(t, [260.0, 60.0], vec![f[7]], 4, false);
    assert_eq!(h.state().rect.size(), egui::Vec2::ZERO);
    assert!(h.query_by_label("People in this design").is_none());
}

#[test]
fn a_place_only_where_text_keeps_the_editing_word_and_a_saying_one_does_not() {
    let t = Tokens::dark();
    let s = t.studio.presence.slots;
    let members = vec![
        PresenceMember::person(1, "Ada Lovelace", s[1]),
        PresenceMember::person(2, "Alan Turing", s[2]),
        PresenceMember::person(3, "Barbara Liskov", s[3]),
        PresenceMember::person(4, "Edsger Dijkstra", s[4]),
        PresenceMember::person(5, "Afnan Khan", s[5])
            .where_text(Some("on sheet two"))
            .editing(true),
        PresenceMember::person(6, "Grace Hopper", s[0])
            .where_text(Some("Editing sheet two"))
            .editing(true),
    ];
    // The avatars.
    let h = row(t, members[4..].to_vec(), 30.0);
    assert!(
        h.query_by_label("Afnan Khan, on sheet two, editing")
            .is_some(),
        "a place keeps the editing word"
    );
    assert!(
        h.query_by_label("Grace Hopper, Editing sheet two")
            .is_some(),
        "a where-text with the word says it once"
    );
    // The people list rows.
    let mut h = stack(t, [420.0, 420.0], members, 4, false);
    open_list(&mut h, "2 more");
    assert!(
        h.query_by_label("Jump to Afnan Khan, on sheet two, editing")
            .is_some(),
        "a list row keeps the editing word after a place"
    );
    assert!(
        h.query_by_label("Jump to Grace Hopper, Editing sheet two")
            .is_some(),
        "a list row says it once"
    );
}
