//! The header with people in it: where the stack sits, how it gives way, and
//! that a header with nobody else in it is the header it always was.
#![allow(unused_must_use)]
use crate::presence::fixture_7;
use egui::{vec2, Color32, Pos2, Rect, Shape, Ui};
use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;
use tokito_ui::studio::*;
use tokito_ui::{icons, testing, theme, Tokens};

const NAME: &str = "A very long project name for a schematic that keeps going";
const CHIP: &str = "Bartholomew Featherstonehaugh-Worthington";
const STATUS: &str = "Offline, your work is safe";
const GROUP: &str = "People in this design";

/// What the header scene draws.
struct Scene {
    members: Vec<PresenceMember<'static>>,
    signed_in: bool,
    /// Draw with `studio_header_with` instead, to compare against.
    plain: bool,
    rtl: bool,
    name: String,
    editing: bool,
    status_rect: Option<Rect>,
    action: Option<PresenceAction>,
}

impl eframe::App for Scene {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let t = theme::tokens(ui.ctx());
        if self.rtl {
            theme::set_direction(ui.ctx(), theme::Direction::Rtl);
        }
        let orgs = [AccountOrg::new("o1", "Personal", true)];
        let slot = if self.signed_in {
            AccountSlot::SignedIn(AccountInfo::new(CHIP, "b@x.dev", &orgs))
        } else {
            AccountSlot::SignedOut
        };
        let view = SaveStatusView::new(
            icons::ph::CLOUD_SLASH,
            Some(STATUS),
            SaveTone::Attention,
            false,
        );
        let extras = AccountExtras::default();
        let (a, presence) = if self.plain {
            (
                studio_header_with(
                    ui,
                    &t,
                    &mut self.name,
                    &mut self.editing,
                    Some(&view),
                    "hdr",
                    &slot,
                    &extras,
                ),
                None,
            )
        } else {
            studio_header_with_presence(
                ui,
                &t,
                &mut self.name,
                &mut self.editing,
                Some(&view),
                "hdr",
                &slot,
                &extras,
                &PresenceStack::new(&self.members),
            )
        };
        self.status_rect = a.status_response.map(|r| r.rect);
        if presence.is_some() {
            self.action = presence;
        }
    }
}

fn scene(
    t: Tokens,
    size: [f32; 2],
    members: Vec<PresenceMember<'static>>,
    signed_in: bool,
) -> Harness<'static, Scene> {
    scene_with(t, size, members, signed_in, false, false)
}

fn scene_with(
    t: Tokens,
    size: [f32; 2],
    members: Vec<PresenceMember<'static>>,
    signed_in: bool,
    plain: bool,
    rtl: bool,
) -> Harness<'static, Scene> {
    let mut h = testing::builder(t)
        .with_size(vec2(size[0], size[1]))
        .build_eframe(move |_| Scene {
            members,
            signed_in,
            plain,
            rtl,
            name: NAME.into(),
            editing: false,
            status_rect: None,
            action: None,
        });
    testing::enable_motion(&h);
    h.run_steps(8);
    h
}

fn others(t: &Tokens) -> Vec<PresenceMember<'static>> {
    fixture_7(t).into_iter().filter(|m| !m.own_device).collect()
}

fn group_rect(h: &Harness<'_, Scene>) -> Rect {
    h.get_by_label(GROUP).rect()
}

/// Everything on screen, by part.
fn parts(h: &Harness<'_, Scene>, signed_in: bool) -> Vec<(&'static str, Rect)> {
    let mut out = vec![];
    if let Some(n) = h.query_by_label(NAME) {
        out.push(("name", n.rect()));
    }
    if let Some(r) = h.state().status_rect {
        out.push(("status", r));
    }
    if signed_in {
        out.push(("chip", h.get_by_label(CHIP).rect()));
    } else {
        out.push(("sign in", h.get_by_label("Sign in").rect()));
        out.push(("gear", h.get_by_label("Settings").rect()));
    }
    out.push(("people", group_rect(h)));
    out
}

fn assert_clear(parts: &[(&'static str, Rect)], width: f32, ctx: &str) {
    let window = Rect::from_min_size(Pos2::ZERO, vec2(width, 64.0));
    for (label, r) in parts {
        assert!(
            window.contains_rect(*r),
            "{label} {r:?} leaves the window: {ctx}"
        );
    }
    for (i, (la, a)) in parts.iter().enumerate() {
        for (lb, b) in parts.iter().skip(i + 1) {
            assert!(!a.intersects(*b), "{la} {a:?} overlaps {lb} {b:?}: {ctx}");
        }
    }
}

/// Compact is one avatar and "6 more"; full is four and "3 more".
fn is_compact(h: &Harness<'_, Scene>) -> bool {
    h.query_by_label("6 more").is_some()
}

fn is_full(h: &Harness<'_, Scene>) -> bool {
    h.query_by_label("3 more").is_some()
}

/// At every width, signed in or out, the stack, the name, the status and the
/// account parts stay inside the window and never touch.
#[test]
fn the_header_with_people_never_overlaps_at_any_width() {
    testing::steps(|case| {
        let t = case.tokens;
        for width in [
            300.0_f32, 360.0, 380.0, 480.0, 520.0, 640.0, 700.0, 820.0, 1400.0,
        ] {
            for signed_in in [true, false] {
                let mut h = scene(t, [width, 64.0], others(&t), signed_in);
                let parts = parts(&h, signed_in);
                assert_clear(&parts, width, &format!("{width}px signed_in={signed_in}"));
                // The group reports its own bounds: one avatar tall, and at
                // least one avatar and a "+N" disc wide.
                let g = group_rect(&h);
                assert!(
                    (g.height() - t.studio.presence.avatar).abs() < 0.5
                        && g.width() > t.studio.presence.avatar,
                    "stack group bounds {g:?} at {width}px"
                );
                if signed_in && (width == 640.0 || width == 1400.0) {
                    case.snapshot(&mut h, &format!("studio/header-presence-{width}"));
                }
            }
        }
    });
}

/// Shrink order: at the first width where the stack is one avatar and "+6" the
/// chip still has its full width. At 300 the stack is still there.
#[test]
fn people_go_compact_before_the_chip_shrinks() {
    testing::steps(|case| {
        let t = case.tokens;
        let wide = scene(t, [1400.0, 64.0], others(&t), true);
        assert!(is_full(&wide), "four avatars and +3 at 1400");
        let chip_wide = wide.get_by_label(CHIP).rect().width();
        let mut first = None;
        let mut width = 1400.0_f32;
        while width >= 300.0 {
            let h = scene(t, [width, 64.0], others(&t), true);
            if is_compact(&h) {
                first = Some(width);
                break;
            }
            width -= 10.0;
        }
        let first = first.expect("the stack goes compact somewhere above 300");
        let mut h = scene(t, [first, 64.0], others(&t), true);
        let chip = h.get_by_label(CHIP).rect().width();
        assert!(
            (chip - chip_wide).abs() <= 0.5,
            "at {first}px the chip is {chip} wide, at 1400px {chip_wide}"
        );
        case.snapshot(&mut h, "studio/header-presence-compact");
        let narrow = scene(t, [300.0, 64.0], others(&t), true);
        assert!(is_compact(&narrow), "one avatar and +6 at 300");
    });
}

/// Acceptance A3: with nobody else in the design the header is the header it
/// was. The shapes equal `studio_header_with`'s, and the picture equals the
/// baselines that exist for the plain header (no new name is added for it).
#[test]
fn with_no_people_the_header_is_todays() {
    testing::steps(|case| {
        let t = case.tokens;
        for width in [640.0_f32, 300.0] {
            for members in [vec![], vec![fixture_7(&t)[7]]] {
                let a = scene_with(t, [width, 64.0], members.clone(), true, false, false);
                let b = scene_with(t, [width, 64.0], vec![], true, true, false);
                assert_eq!(
                    format!("{:?}", a.output().shapes),
                    format!("{:?}", b.output().shapes),
                    "{width}px with {} members (your own device only counts as none)",
                    members.len()
                );
            }
        }
        // The same frames as `account.rs` draws for the plain header, against
        // its committed baselines.
        for width in [640.0_f32, 300.0] {
            let mut h = scene(t, [width, 64.0], vec![], true);
            case.snapshot(
                &mut h,
                &format!("studio/header-{width}-signed-in-true-status-true"),
            );
        }
    });
}

#[test]
fn the_list_opens_from_the_header() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = scene(t, [1400.0, 480.0], others(&t), true);
        h.get_by_label("3 more").click();
        h.run_steps(4);
        let list = h
            .query_all_by_label("People here")
            .next()
            .expect("the list is open")
            .rect();
        let window = Rect::from_min_size(Pos2::ZERO, vec2(1400.0, 480.0));
        assert!(
            window.contains_rect(list),
            "the list {list:?} is in the window"
        );
        assert!(
            list.top() >= group_rect(&h).bottom() - 1.0,
            "the list opens below the stack"
        );
        case.snapshot(&mut h, "studio/header-presence-1400-list-open");
    });
}

/// A click on an avatar in the header comes back beside `AppHeaderActions`.
#[test]
fn a_click_on_a_header_avatar_is_reported() {
    let t = Tokens::dark();
    let mut h = scene(t, [1400.0, 64.0], others(&t), true);
    assert_eq!(h.state().action, None);
    h.get_by_label_contains("Ada Lovelace").click();
    h.run_steps(8);
    assert_eq!(h.state().action, Some(PresenceAction::Jump(3)));
}

#[test]
fn the_header_presence_mirrors_under_rtl() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = scene_with(t, [820.0, 64.0], others(&t), true, false, true);
        let stack = group_rect(&h);
        let chip = h.get_by_label(CHIP).rect();
        assert!(
            stack.left() >= chip.right(),
            "under RTL the stack {stack:?} is right of the chip {chip:?}"
        );
        case.snapshot(&mut h, "studio/header-presence-rtl");
    });
}

/// Review rule 13, through the header: going compact and back doesn't fade
/// the avatars in again.
#[test]
fn going_compact_and_back_does_not_replay_the_fade_in() {
    let t = Tokens::dark();
    let s = t.studio.presence.slots;
    let members: Vec<_> = ["Ada", "Bea", "Cy", "Di", "Ed", "Flo"]
        .into_iter()
        .enumerate()
        .map(|(i, n)| PresenceMember::person(10 + i as u64, n, s[i]))
        .collect();
    let rings = |h: &Harness<'_, Scene>| -> Vec<Color32> {
        let mut out = vec![];
        testing::visit_shapes(h.output(), |shape| {
            if let Shape::Circle(c) = shape {
                out.push(c.stroke.color);
            }
        });
        out
    };
    let mut h = scene(t, [1400.0, 64.0], members, true);
    assert!(
        rings(&h).contains(&s[3]),
        "the fourth avatar is drawn, opaque"
    );
    h.set_size(vec2(300.0, 64.0));
    h.run_steps(8);
    assert!(!rings(&h).contains(&s[3]), "compact: only one avatar");
    h.set_size(vec2(1400.0, 64.0));
    h.step();
    assert!(
        rings(&h).contains(&s[3]),
        "the fourth avatar is opaque the frame it returns"
    );
}
