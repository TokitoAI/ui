use egui::accesskit::Role;
use egui::{pos2, vec2, Key, Rect, Ui};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;
use tokito_ui::components::overlays::overlay_tokens;
use tokito_ui::components::*;
use tokito_ui::{testing, Tokens};

struct Page {
    trigger: Rect,
    open: bool,
    follows: usize,
}

fn page(t: Tokens, interactive: bool, arrow: bool) -> Harness<'static, Page> {
    let mut h = testing::builder(t)
        .with_size(vec2(420.0, 240.0))
        .build_ui_state(
            move |ui: &mut Ui, s: &mut Page| {
                let link = ui.put(
                    Rect::from_min_size(pos2(40.0, 20.0), vec2(80.0, 24.0)),
                    egui::Link::new("@tokito"),
                );
                s.trigger = link.rect;
                let out = HoverCard::new("card").arrow(arrow).show(&link, &t, |ui| {
                    ui.strong("Tokito");
                    ui.label("Tools for people who build software.");
                    if interactive && ui.button("Follow").clicked() {
                        s.follows += 1;
                    }
                });
                s.open = out.open;
            },
            Page {
                trigger: Rect::NOTHING,
                open: false,
                follows: 0,
            },
        );
    h.run_steps(3);
    h
}

/// The card waits for the open delay, and shows a card node while it has no
/// focusable content.
#[test]
fn hover_card_opens_after_the_hover_delay() {
    testing::steps(|case| {
        let mut h = page(case.tokens, false, false);
        let delay = overlay_tokens(&h.ctx).hover_card_open_delay;
        h.get_by_label("@tokito").hover();
        h.run_steps(20);
        assert!(!h.state().open, "0.33 s < {delay} s");
        h.run_steps(35);
        assert!(h.state().open);
        let card = h.get_by_role(Role::Tooltip);
        let trigger = h.state().trigger;
        let body = h.get_by_label("Tools for people who build software.");
        assert!(body.rect().top() >= trigger.bottom());
        let tip = card.accesskit_node().locate().0;
        assert!(h
            .get_by_label("@tokito")
            .accesskit_node()
            .data()
            .described_by()
            .contains(&tip));
        case.snapshot(&mut h, "overlays/hover-card-open");
    });
}

/// Content you can use: the pointer may cross to the card, the card then
/// becomes a dialog, and its button works.
#[test]
fn hover_card_stays_open_while_the_pointer_moves_onto_an_interactive_card() {
    testing::steps(|case| {
        let mut h = page(case.tokens, true, true);
        h.get_by_label("@tokito").hover();
        h.run_steps(55);
        assert!(h.state().open);
        h.run_steps(3);
        h.get_by_role(Role::Dialog);
        let follow = h.get_by_label("Follow").rect();
        h.hover_at(h.state().trigger.center_bottom());
        h.run_steps(2);
        h.hover_at(follow.center());
        h.run_steps(25);
        assert!(h.state().open, "still open with the pointer on the card");
        case.snapshot(&mut h, "overlays/hover-card-interactive");
        h.get_by_label("Follow").click();
        h.run_steps(3);
        assert_eq!(h.state().follows, 1);
    });
}

/// Pointer and focus both gone: it closes after the close delay, not before.
#[test]
fn hover_card_closes_after_the_close_delay() {
    testing::steps(|case| {
        let mut h = page(case.tokens, false, false);
        h.get_by_label("@tokito").hover();
        h.run_steps(55);
        assert!(h.state().open);
        h.hover_at(pos2(400.0, 230.0));
        h.run_steps(6);
        assert!(h.state().open, "0.1 s into the 0.3 s close delay");
        h.run_steps(30);
        assert!(!h.state().open);
        case.snapshot(&mut h, "overlays/hover-card-closed");
    });
}

/// Keyboard focus opens it after the delay; focus stays on the trigger;
/// Escape closes it and it stays closed while the focus rests.
#[test]
fn hover_card_opens_on_keyboard_focus_without_taking_focus() {
    testing::steps(|case| {
        let mut h = page(case.tokens, true, false);
        h.get_by_label("@tokito").focus();
        h.run_steps(20);
        assert!(!h.state().open, "waits for the open delay");
        h.run_steps(35);
        assert!(h.state().open);
        assert!(h.get_by_label("@tokito").is_focused());
        assert!(!h.get_by_label("Follow").is_focused());
        case.snapshot(&mut h, "overlays/hover-card-keyboard");
        h.key_press(Key::Escape);
        h.run_steps(4);
        assert!(!h.state().open);
        assert!(h.get_by_label("@tokito").is_focused());
        h.run_steps(60);
        assert!(!h.state().open);
        case.snapshot(&mut h, "overlays/hover-card-keyboard-escaped");
    });
}
