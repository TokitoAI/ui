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
