use egui::{pos2, vec2, Key, Rect, Ui};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;
use tokito_ui::components::overlays::engine::Align;
use tokito_ui::components::overlays::{
    overlay_tokens, set_tooltip_provider, tooltip_provider, Side,
};
use tokito_ui::components::*;
use tokito_ui::{testing, theme, Tokens};

use egui::accesskit::Role;

struct Bench {
    trigger: Vec<Rect>,
}

fn bench(
    t: Tokens,
    build: impl Fn(&mut Ui, &Tokens, &mut Vec<Rect>) + 'static,
) -> Harness<'static, Bench> {
    let mut h = testing::builder(t)
        .with_size(vec2(420.0, 200.0))
        .build_ui_state(
            move |ui, b: &mut Bench| {
                b.trigger.clear();
                build(ui, &t, &mut b.trigger);
            },
            Bench { trigger: vec![] },
        );
    h.run_steps(3);
    h
}

fn button_at(ui: &mut Ui, x: f32, label: &str) -> egui::Response {
    ui.put(
        Rect::from_center_size(pos2(x, 100.0), vec2(90.0, 28.0)),
        egui::Button::new(label),
    )
}

fn single(t: Tokens, side: Side, arrow: bool) -> Harness<'static, Bench> {
    bench(t, move |ui, t, rects| {
        let trigger = button_at(ui, 210.0, "Trigger");
        rects.push(trigger.rect);
        Tooltip::new("Add to library")
            .side(side)
            .arrow(arrow)
            .show(&trigger, t);
    })
}

fn tooltip_rect(h: &Harness<'_, Bench>) -> Rect {
    h.get_by_role_and_label(Role::Label, "Add to library")
        .rect()
}

/// Four sides with the arrow, and the arrow turned off: the tooltip sits on
/// the side asked for.
#[test]
fn tooltip_opens_on_each_side_with_and_without_an_arrow() {
    testing::steps(|case| {
        for (side, arrow, name) in [
            (Side::Top, true, "top"),
            (Side::Right, true, "right"),
            (Side::Bottom, true, "bottom"),
            (Side::Left, true, "left"),
            (Side::Top, false, "top-plain"),
        ] {
            let mut h = single(case.tokens, side, arrow);
            h.get_by_label("Trigger").focus();
            h.run_steps(4);
            let tip = tooltip_rect(&h);
            let trigger = h.state().trigger[0];
            match side {
                Side::Top => assert!(tip.bottom() <= trigger.top()),
                Side::Bottom => assert!(tip.top() >= trigger.bottom()),
                Side::Left => assert!(tip.right() <= trigger.left()),
                _ => assert!(tip.left() >= trigger.right()),
            }
            case.snapshot(&mut h, &format!("overlays/tooltip-{name}"));
        }
    });
}

/// The delay holds it back; after the delay it shows. The provider's delay is
/// the default and a tooltip's own delay overrides it.
#[test]
fn tooltip_waits_for_the_hover_delay() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = single(t, Side::Top, true);
        let delay = overlay_tokens(&h.ctx).tooltip_delay;
        assert_eq!(tooltip_provider(&h.ctx).delay, delay);
        h.get_by_label("Trigger").hover();
        h.run_steps(10);
        assert!(
            h.query_by_role(Role::Tooltip).is_none(),
            "0.17 s < {delay} s"
        );
        case.snapshot(&mut h, "overlays/tooltip-delayed");
        let on_time = (delay / testing::STEP_SECONDS).ceil() as usize + 2;
        h.run_steps(on_time - 10);
        h.get_by_role(Role::Tooltip);
        h.run_steps(30);
        case.snapshot(&mut h, "overlays/tooltip-after-delay");
    });
}

/// A provider with a short delay changes every tooltip on the context.
#[test]
fn a_provider_changes_the_delay() {
    testing::steps(|case| {
        let mut h = single(case.tokens, Side::Top, true);
        let mut provider = tooltip_provider(&h.ctx);
        provider.delay = 0.1;
        set_tooltip_provider(&h.ctx, provider);
        h.get_by_label("Trigger").hover();
        h.run_steps(12);
        h.get_by_role(Role::Tooltip);
        case.snapshot(&mut h, "overlays/tooltip-provider-delay");
    });
}

/// Keyboard focus opens it with no delay; the trigger reports it as its
/// description; focus stays on the trigger; Escape closes it.
#[test]
fn tooltip_opens_on_keyboard_focus_and_escape_closes_it() {
    testing::steps(|case| {
        let mut h = single(case.tokens, Side::Top, true);
        h.get_by_label("Trigger").focus();
        h.run_steps(4);
        let tip = h.get_by_role(Role::Tooltip);
        let tip_id = tip.accesskit_node().locate().0;
        let trigger = h.get_by_label("Trigger");
        assert!(trigger
            .accesskit_node()
            .data()
            .described_by()
            .contains(&tip_id));
        assert!(trigger.is_focused(), "focus never moves into the tooltip");
        case.snapshot(&mut h, "overlays/tooltip-focus");
        h.key_press(Key::Escape);
        h.run_steps(4);
        assert!(h.query_by_role(Role::Tooltip).is_none());
        assert!(h.get_by_label("Trigger").is_focused());
        h.run_steps(30);
        assert!(
            h.query_by_role(Role::Tooltip).is_none(),
            "stays closed while focused"
        );
        case.snapshot(&mut h, "overlays/tooltip-escaped");
    });
}

/// A press on the trigger closes it, and a click that gave the trigger focus
/// does not bring it back.
#[test]
fn a_press_on_the_trigger_closes_the_tooltip() {
    testing::steps(|case| {
        let mut h = single(case.tokens, Side::Top, true);
        h.get_by_label("Trigger").hover();
        h.run_steps(50);
        h.get_by_role(Role::Tooltip);
        h.get_by_label("Trigger").click();
        h.run_steps(6);
        assert!(h.query_by_role(Role::Tooltip).is_none());
        h.run_steps(60);
        assert!(h.query_by_role(Role::Tooltip).is_none());
        case.snapshot(&mut h, "overlays/tooltip-pressed");
    });
}

/// Moving to another trigger while one is open opens the next at once, and
/// leaving then returning inside the skip window does too.
#[test]
fn the_skip_delay_opens_the_next_tooltip_at_once() {
    testing::steps(|case| {
        let mut h = bench(case.tokens, |ui, t, rects| {
            for (x, label, text) in [
                (110.0, "First", "First tip"),
                (310.0, "Second", "Second tip"),
            ] {
                let trigger = button_at(ui, x, label);
                rects.push(trigger.rect);
                Tooltip::new(text).show(&trigger, t);
            }
        });
        h.get_by_label("First").hover();
        h.run_steps(50);
        h.get_by_role_and_label(Role::Label, "First tip");
        h.get_by_label("Second").hover();
        h.run_steps(5);
        h.get_by_role_and_label(Role::Label, "Second tip");
        assert!(h
            .query_by_role_and_label(Role::Label, "First tip")
            .is_none());
        case.snapshot(&mut h, "overlays/tooltip-skip-next");
        h.hover_at(pos2(10.0, 190.0));
        h.run_steps(10);
        assert!(h.query_by_role(Role::Tooltip).is_none());
        h.get_by_label("First").hover();
        h.run_steps(5);
        h.get_by_role_and_label(Role::Label, "First tip");
        h.hover_at(pos2(10.0, 190.0));
        h.run_steps(40);
        h.get_by_label("First").hover();
        h.run_steps(5);
        assert!(
            h.query_by_role(Role::Tooltip).is_none(),
            "past the skip window the delay applies again"
        );
    });
}

/// A shortcut chip after the text, and a disabled trigger that still explains itself.
#[test]
fn tooltip_shows_a_shortcut_and_works_on_a_disabled_trigger() {
    testing::steps(|case| {
        let mut h = bench(case.tokens, |ui, t, rects| {
            let save = button_at(ui, 110.0, "Save");
            rects.push(save.rect);
            Tooltip::new("Save the document")
                .shortcut("Ctrl S")
                .show(&save, t);
        });
        h.get_by_label("Save").focus();
        h.run_steps(4);
        let tip = h.get_by_role(Role::Tooltip);
        assert_eq!(
            tip.accesskit_node().data().label(),
            Some("Save the document (Ctrl S)")
        );
        case.snapshot(&mut h, "overlays/tooltip-shortcut");

        let mut h = bench(case.tokens, |ui, t, rects| {
            let locked = ui.add_enabled_ui(false, |ui| {
                ui.put(
                    Rect::from_center_size(pos2(210.0, 100.0), vec2(90.0, 28.0)),
                    egui::Button::new("Locked"),
                )
            });
            rects.push(locked.inner.rect);
            Tooltip::new("Needs an owner role").show(&locked.inner, t);
        });
        h.get_by_label("Locked").hover();
        h.run_steps(50);
        h.get_by_role_and_label(Role::Label, "Needs an owner role");
        case.snapshot(&mut h, "overlays/tooltip-disabled");
    });
}

/// Moving the pointer onto the tooltip keeps it open; leaving it all closes it.
#[test]
fn the_pointer_may_move_onto_the_tooltip() {
    testing::steps(|case| {
        let mut h = single(case.tokens, Side::Bottom, true);
        h.get_by_label("Trigger").hover();
        h.run_steps(50);
        let tip = tooltip_rect(&h);
        h.hover_at(tip.center());
        h.run_steps(10);
        h.get_by_role(Role::Tooltip);
        h.hover_at(pos2(5.0, 195.0));
        h.run_steps(10);
        assert!(h.query_by_role(Role::Tooltip).is_none());
        case.snapshot(&mut h, "overlays/tooltip-pointer-left");
    });
}

/// Right-to-left: the logical Start side is the right.
#[test]
fn tooltip_start_side_follows_the_text_direction() {
    testing::steps(|case| {
        let mut h = bench(case.tokens, |ui, t, rects| {
            theme::set_direction(ui.ctx(), theme::Direction::Rtl);
            let trigger = button_at(ui, 210.0, "Trigger");
            rects.push(trigger.rect);
            Tooltip::new("Start side")
                .side(Side::Start)
                .align(Align::Center)
                .show(&trigger, t);
        });
        h.get_by_label("Trigger").focus();
        h.run_steps(4);
        let tip = h.get_by_role_and_label(Role::Label, "Start side").rect();
        assert!(tip.left() >= h.state().trigger[0].right());
        case.snapshot(&mut h, "overlays/tooltip-rtl");
    });
}

/// Right-to-left: the tooltip hugs its text instead of taking the whole room
/// it is offered, and stays on the screen.
#[test]
fn an_rtl_tooltip_is_as_wide_as_its_text() {
    for tokens in [Tokens::dark(), Tokens::light()] {
        for shortcut in [None, Some("Ctrl S")] {
            let mut h = bench(tokens, move |ui, t, rects| {
                theme::set_direction(ui.ctx(), theme::Direction::Rtl);
                let trigger = button_at(ui, 60.0, "Trigger");
                rects.push(trigger.rect);
                let mut tip = Tooltip::new("Save").side(Side::Bottom);
                if let Some(keys) = shortcut {
                    tip = tip.shortcut(keys);
                }
                tip.show(&trigger, t);
            });
            h.get_by_label("Trigger").focus();
            h.run_steps(6);
            let card = h.get_by_role(Role::Tooltip).rect();
            let screen = Rect::from_min_size(pos2(0.0, 0.0), vec2(420.0, 200.0));
            assert!(
                screen.contains_rect(card),
                "{shortcut:?}: tooltip {card:?} leaves the screen"
            );
            let t = tokens;
            let (mut left, mut right) = testing::text_span(&h, "Save");
            if let Some(keys) = shortcut {
                let (l, r) = testing::text_span(&h, keys);
                left = left.min(l);
                right = right.max(r);
            }
            let slack = t.spacing.s3 + t.spacing.s2 + t.spacing.s1;
            assert!(
                left - card.left() <= slack && card.right() - right <= slack,
                "{shortcut:?}: tooltip {card:?} is wider than its text ({left}..{right})"
            );
        }
    }
}

/// The extension method puts a default tooltip on any response.
#[test]
fn tooltip_ext_adds_a_default_tooltip() {
    testing::steps(|case| {
        let mut h = bench(case.tokens, |ui, t, rects| {
            let trigger = button_at(ui, 210.0, "Undo").tooltip(t, "Undo the last change");
            rects.push(trigger.rect);
        });
        h.get_by_label("Undo").hover();
        h.run_steps(60);
        h.get_by_role_and_label(Role::Label, "Undo the last change");
        case.snapshot(&mut h, "overlays/tooltip-ext");
    });
}

/// `theme::apply` hands the tooltip delay to egui, so its own
/// `on_hover_text` tooltips open as fast as ours.
#[test]
fn apply_sets_the_egui_tooltip_delay_from_the_token() {
    for t in [Tokens::dark(), Tokens::light()] {
        let ctx = egui::Context::default();
        tokito_ui::theme::apply(&ctx, &t);
        assert_eq!(
            ctx.global_style().interaction.tooltip_delay,
            tokito_ui::components::overlays::OverlayTokens::from_tokens(&t).tooltip_delay
        );
    }
}
