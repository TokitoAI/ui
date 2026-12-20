use egui::{pos2, vec2, Key, Rect, Ui};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;
use tokito_ui::components::overlays::engine::{Align, Placed};
use tokito_ui::components::overlays::{
    overlay_tokens, DismissReason, InitialFocus, Placement, Side,
};
use tokito_ui::components::*;
use tokito_ui::{testing, theme, Tokens};

#[derive(Default)]
struct Shown {
    placed: Vec<Option<Placed>>,
    trigger: Vec<Rect>,
    open: bool,
    background_clicks: usize,
}

fn at(ui: &mut Ui, centre: egui::Pos2, label: &str) -> egui::Response {
    ui.put(
        Rect::from_center_size(centre, vec2(84.0, 28.0)),
        egui::Button::new(label),
    )
}

/// Every side of the trigger, with and without the arrow: the surface sits on
/// the side asked for and the arrow draws.
#[test]
fn popover_opens_on_every_side_with_and_without_an_arrow() {
    testing::steps(|case| {
        for arrow in [true, false] {
            let t = case.tokens;
            let mut h = testing::builder(t)
                .with_size(vec2(640.0, 290.0))
                .build_ui_state(
                    move |ui, s: &mut Shown| {
                        s.placed.clear();
                        for (side, label, c) in [
                            (Side::Top, "Top", pos2(320.0, 240.0)),
                            (Side::Right, "Right", pos2(60.0, 140.0)),
                            (Side::Bottom, "Bottom", pos2(320.0, 40.0)),
                            (Side::Left, "Left", pos2(580.0, 140.0)),
                        ] {
                            let trigger = at(ui, c, label);
                            let out = Popover::new(("sides", label))
                                .side(side)
                                .arrow(arrow)
                                .width(PopoverWidth::Px(96.0))
                                .default_open(true)
                                .initial_focus(InitialFocus::None)
                                .dismiss(tokito_ui::components::overlays::Dismiss::none())
                                .show(&trigger, &t, |ui| {
                                    ui.label(format!("{label} side"));
                                });
                            s.placed.push(out.placed);
                        }
                    },
                    Shown::default(),
                );
            h.run_steps(4);
            let sides: Vec<_> = h
                .state()
                .placed
                .iter()
                .map(|p| p.expect("placed").side)
                .collect();
            assert_eq!(sides, [Side::Top, Side::Right, Side::Bottom, Side::Left]);
            for label in ["Top side", "Right side", "Bottom side", "Left side"] {
                h.get_by_label(label);
            }
            let name = if arrow {
                "overlays/popover-sides-arrow"
            } else {
                "overlays/popover-sides-plain"
            };
            case.snapshot(&mut h, name);
        }
    });
}

/// Start, Center and End alignment along the trigger's edge.
#[test]
fn popover_aligns_to_the_start_centre_and_end_of_the_trigger() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size(vec2(360.0, 420.0))
            .build_ui_state(
                move |ui, s: &mut Shown| {
                    s.placed.clear();
                    s.trigger.clear();
                    // One row each, so the three open popovers never overlap.
                    for (align, label, y) in [
                        (Align::Start, "Start", 30.0),
                        (Align::Center, "Centre", 150.0),
                        (Align::End, "End", 270.0),
                    ] {
                        let trigger = at(ui, pos2(180.0, y), label);
                        s.trigger.push(trigger.rect);
                        let out = Popover::new(("aligns", label))
                            .align(align)
                            .width(PopoverWidth::Px(160.0))
                            .default_open(true)
                            .initial_focus(InitialFocus::None)
                            .dismiss(tokito_ui::components::overlays::Dismiss::none())
                            .show(&trigger, &t, |ui| {
                                ui.label(label);
                            });
                        s.placed.push(out.placed);
                    }
                },
                Shown::default(),
            );
        h.run_steps(4);
        let s = h.state();
        let rects: Vec<_> = s.placed.iter().map(|p| p.unwrap().rect).collect();
        assert!((rects[0].left() - s.trigger[0].left()).abs() < 0.6);
        assert!((rects[1].center().x - s.trigger[1].center().x).abs() < 0.6);
        assert!((rects[2].right() - s.trigger[2].right()).abs() < 0.6);
        for (i, a) in rects.iter().enumerate() {
            for b in &rects[i + 1..] {
                assert!(!a.intersects(*b), "popovers {a:?} and {b:?} overlap");
            }
        }
        case.snapshot(&mut h, "overlays/popover-aligns");
    });
}

fn width_harness(t: Tokens, width: PopoverWidth) -> Harness<'static, Shown> {
    let mut h = testing::builder(t)
        .with_size(vec2(420.0, 170.0))
        .build_ui_state(
            move |ui, s: &mut Shown| {
                s.placed.clear();
                s.trigger.clear();
                let trigger = ui.put(
                    Rect::from_min_size(pos2(40.0, 20.0), vec2(200.0, 28.0)),
                    egui::Button::new("Anchor"),
                );
                s.trigger.push(trigger.rect);
                let out = Popover::new("widths")
                    .width(width)
                    .default_open(true)
                    .initial_focus(InitialFocus::None)
                    .show(&trigger, &t, |ui| {
                        ui.label("Place content for the popover here.");
                    });
                s.placed.push(out.placed);
            },
            Shown::default(),
        );
    h.run_steps(4);
    h
}

/// Default (the token), Px, MatchAnchor and Fit.
#[test]
fn popover_widths_follow_the_token_the_pixels_the_trigger_and_the_content() {
    testing::steps(|case| {
        let t = case.tokens;
        let o = overlay_tokens(&egui::Context::default());
        let inset = t.spacing.s4 * 2.0 + t.sizes.stroke * 2.0;
        for (width, name, expect) in [
            (PopoverWidth::Default, "default", Some(o.popover_width)),
            (PopoverWidth::Px(150.0), "px", Some(150.0 + inset)),
            (PopoverWidth::MatchAnchor, "match", Some(200.0)),
            (PopoverWidth::Fit, "fit", None),
        ] {
            let mut h = width_harness(t, width);
            let rect = h.state().placed[0].unwrap().rect;
            match expect {
                Some(w) => assert!(
                    (rect.width() - w).abs() < 0.6,
                    "{name}: {} wide, wanted {w}",
                    rect.width()
                ),
                None => assert!(rect.width() > 40.0 && rect.width() < o.popover_width),
            }
            case.snapshot(&mut h, &format!("overlays/popover-width-{name}"));
        }
    });
}

struct Panel {
    open: bool,
    closed: Option<DismissReason>,
    outside: usize,
}

fn toggle_harness(t: Tokens) -> Harness<'static, Panel> {
    let mut h = testing::builder(t)
        .with_size(vec2(460.0, 220.0))
        .build_ui_state(
            move |ui, s: &mut Panel| {
                let trigger = ui.button("Dimensions");
                let text = ui.fonts_mut(|f| {
                    f.layout_no_wrap(
                        "Elsewhere".into(),
                        egui::TextStyle::Button.resolve(ui.style()),
                        egui::Color32::BLACK,
                    )
                    .size()
                });
                let size =
                    tokito_ui::focus::target(&t, text.ceil() + ui.spacing().button_padding * 2.0);
                let elsewhere = ui.put(
                    Rect::from_min_size(pos2(340.0, 8.0), size),
                    egui::Button::new("Elsewhere").wrap_mode(egui::TextWrapMode::Extend),
                );
                if elsewhere.clicked() {
                    s.outside += 1;
                }
                let out = Popover::new("toggle")
                    .accessible_name("Dimensions form")
                    .show(&trigger, &t, |ui| {
                        let _ = ui.button("Width");
                        let _ = ui.button("Height");
                    });
                s.open = out.open;
                if out.closed.is_some() {
                    s.closed = out.closed;
                }
            },
            Panel {
                open: false,
                closed: None,
                outside: 0,
            },
        );
    h.run_steps(3);
    h
}

/// A click opens it with focus on the first control; Escape closes it and
/// returns focus to the trigger.
#[test]
fn popover_opens_on_click_and_escape_returns_focus_to_the_trigger() {
    testing::steps(|case| {
        let mut h = toggle_harness(case.tokens);
        let trigger = h.get_by_label("Dimensions");
        assert_eq!(trigger.accesskit_node().data().is_expanded(), Some(false));
        trigger.click();
        h.run_steps(4);
        assert!(h.state().open);
        let trigger = h.get_by_label("Dimensions");
        assert_eq!(trigger.accesskit_node().data().is_expanded(), Some(true));
        let dialog = h.get_by_role(egui::accesskit::Role::Dialog);
        assert_eq!(
            dialog.accesskit_node().data().label(),
            Some("Dimensions form")
        );
        assert!(h.get_by_label("Width").is_focused());
        assert!(
            tokito_ui::components::any_open(&h.ctx),
            "a default popover owns the keyboard"
        );
        testing::assert_all_visible(&h, &["Elsewhere"]);
        let outside = h.get_by_label("Elsewhere").rect();
        assert!(!outside.intersects(dialog.rect()));
        assert!(testing::ink_rect(&h, "Elsewhere").height() <= case.tokens.sizes.control_xs);
        case.snapshot(&mut h, "overlays/popover-open");
        h.key_press(Key::Escape);
        h.run_steps(4);
        assert!(!h.state().open);
        assert_eq!(h.state().closed, Some(DismissReason::Escape));
        assert!(h.get_by_label("Dimensions").is_focused());
        assert!(h.query_by_label("Width").is_none());
        case.snapshot(&mut h, "overlays/popover-escaped");
        h.get_by_label("Dimensions").click();
        h.run_steps(4);
        assert!(h.state().open);
        h.get_by_label("Dimensions").click();
        h.run_steps(4);
        assert!(!h.state().open, "a second trigger click closes it");
        assert_eq!(h.state().closed, Some(DismissReason::Trigger));
    });
}

/// A press outside closes it; so does Tab out of it (non-modal).
#[test]
fn popover_closes_on_an_outside_press_and_on_tab_out() {
    testing::steps(|case| {
        let mut h = toggle_harness(case.tokens);
        h.get_by_label("Dimensions").click();
        h.run_steps(4);
        assert!(h.state().open);
        h.get_by_label("Elsewhere").click();
        h.run_steps(4);
        assert!(!h.state().open);
        assert_eq!(h.state().closed, Some(DismissReason::PointerOutside));
        assert_eq!(h.state().outside, 1);
        h.state_mut().closed = None;
        h.get_by_label("Dimensions").click();
        h.run_steps(4);
        assert!(h.get_by_label("Width").is_focused());
        h.key_press(Key::Tab);
        h.run_steps(3);
        h.key_press(Key::Tab);
        h.run_steps(4);
        assert!(!h.state().open, "Tab out of the popover closes it");
        assert_eq!(h.state().closed, Some(DismissReason::FocusOutside));
        case.snapshot(&mut h, "overlays/popover-tabbed-out");
    });
}

/// A modal popover: the background is inert, Tab stays inside, Escape closes.
#[test]
fn modal_popover_blocks_the_background() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size(vec2(360.0, 220.0))
            .build_ui_state(
                move |ui, s: &mut Shown| {
                    let trigger = ui.button("Settings");
                    if ui.button("Behind").clicked() {
                        s.background_clicks += 1;
                    }
                    let out = Popover::new("modal")
                        .modal(true)
                        .accessible_name("Settings")
                        .show(&trigger, &t, |ui| {
                            let _ = ui.button("First");
                            let _ = ui.button("Second");
                        });
                    s.open = out.open;
                },
                Shown::default(),
            );
        h.run_steps(3);
        h.get_by_label("Settings").click();
        h.run_steps(4);
        assert!(h.state().open);
        let dialog = h.get_by_role(egui::accesskit::Role::Dialog);
        assert!(dialog.accesskit_node().data().is_modal());
        assert!(h.get_by_label("First").is_focused());
        h.key_press(Key::Tab);
        h.run_steps(2);
        h.key_press(Key::Tab);
        h.run_steps(2);
        assert!(
            h.get_by_label("First").is_focused() || h.get_by_label("Second").is_focused(),
            "Tab stays inside a modal popover"
        );
        case.snapshot(&mut h, "overlays/popover-modal");
        h.key_press(Key::Escape);
        h.run_steps(4);
        assert!(!h.state().open);
        assert_eq!(h.state().background_clicks, 0);
        assert!(h.get_by_label("Settings").is_focused());
        case.snapshot(&mut h, "overlays/popover-modal-closed");
    });
}

/// Flip and shift at a screen corner keep it inside the window.
#[test]
fn popover_flips_and_shifts_inside_the_window() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size(vec2(320.0, 200.0))
            .build_ui_state(
                move |ui, s: &mut Shown| {
                    s.placed.clear();
                    let trigger = at(ui, pos2(290.0, 180.0), "Corner");
                    let out = Popover::new("corner")
                        .width(PopoverWidth::Px(200.0))
                        .arrow(true)
                        .default_open(true)
                        .initial_focus(InitialFocus::None)
                        .show(&trigger, &t, |ui| {
                            ui.label("Flipped above and shifted left.");
                        });
                    s.placed.push(out.placed);
                },
                Shown::default(),
            );
        h.run_steps(4);
        let placed = h.state().placed[0].unwrap();
        assert_eq!(placed.side, Side::Top, "flipped to the side with room");
        let screen = Rect::from_min_size(pos2(0.0, 0.0), vec2(320.0, 200.0));
        assert!(screen.contains_rect(placed.rect), "{:?}", placed.rect);
        case.snapshot(&mut h, "overlays/popover-corner");
    });
}

/// Right-to-left: the logical Start side is the right.
#[test]
fn popover_start_side_follows_the_text_direction() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size(vec2(420.0, 160.0))
            .build_ui_state(
                move |ui, s: &mut Shown| {
                    theme::set_direction(ui.ctx(), theme::Direction::Rtl);
                    s.placed.clear();
                    s.trigger.clear();
                    let trigger = at(ui, pos2(210.0, 80.0), "Trigger");
                    s.trigger.push(trigger.rect);
                    let out = Popover::new("rtl")
                        .placement(Placement::new(&t, Side::Start))
                        .width(PopoverWidth::Px(100.0))
                        .default_open(true)
                        .initial_focus(InitialFocus::None)
                        .show(&trigger, &t, |ui| {
                            ui.label("Start");
                        });
                    s.placed.push(out.placed);
                },
                Shown::default(),
            );
        h.run_steps(4);
        let placed = h.state().placed[0].unwrap();
        assert_eq!(placed.side, Side::Right);
        assert!(placed.rect.left() >= h.state().trigger[0].right());
        case.snapshot(&mut h, "overlays/popover-rtl-start");
    });
}

/// A select opened from inside a popover draws above it and leaves it open.
#[test]
fn a_select_opened_inside_a_popover_leaves_it_open() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size(vec2(360.0, 280.0))
            .build_ui_state(
                move |ui, open: &mut bool| {
                    let trigger = ui.button("Export");
                    let out = Popover::new("nested").width(PopoverWidth::Px(220.0)).show(
                        &trigger,
                        &t,
                        |ui| {
                            select(ui, &t, "nested_format", "Choose format", 200.0, |ui| {
                                for label in ["CSV", "PDF"] {
                                    select_option(ui, &t, label, false);
                                }
                            });
                        },
                    );
                    *open = out.open;
                },
                false,
            );
        h.run_steps(3);
        h.get_by_label("Export").click();
        h.run_steps(4);
        h.get_by_label("Choose format").click();
        h.run_steps(5);
        h.get_by_label("PDF");
        assert!(*h.state());
        case.snapshot(&mut h, "overlays/popover-with-select");
    });
}

/// The two legacy functions keep their look: a plain popover and a menu card.
#[test]
fn legacy_popover_and_popover_card_keep_their_look() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size(vec2(520.0, 200.0))
            .build_ui_state(
                move |ui, s: &mut Shown| {
                    s.trigger.clear();
                    let status = at(ui, pos2(90.0, 30.0), "Status");
                    s.trigger.push(status.rect);
                    tokito_ui::components::popover(&status, "legacy_status", 160.0, |ui| {
                        ui.label("All changes saved");
                    });
                    let credits = at(ui, pos2(440.0, 30.0), "Credits");
                    s.trigger.push(credits.rect);
                    popover_card(&credits, &t, "legacy_credits", 200.0, |ui| {
                        ui.label("412 credits left");
                    });
                },
                Shown::default(),
            );
        h.run_steps(3);
        h.get_by_label("Status").click();
        h.run_steps(4);
        let status = h.get_by_label("All changes saved").rect();
        let triggers = h.state().trigger.clone();
        assert!(status.top() > triggers[0].bottom());
        case.snapshot(&mut h, "overlays/popover-legacy-popover");
        h.get_by_label("Credits").click();
        h.run_steps(4);
        assert!(
            h.query_by_label("All changes saved").is_none(),
            "a press outside closed it"
        );
        let card = h.get_by_label("412 credits left").rect();
        // The card's text starts one stroke and the popover's padding in.
        let inset = t.spacing.s3 + t.sizes.stroke;
        assert!(
            (card.left() - (triggers[1].right() - 200.0 + inset)).abs() < 2.0,
            "the 200 pt card hangs from the right edge of a trigger in the right half"
        );
        case.snapshot(&mut h, "overlays/popover-legacy-card");
        h.key_press(Key::Escape);
        h.run_steps(4);
        assert!(h.query_by_label("412 credits left").is_none());
    });
}

/// The legacy `popover`: its trigger opens it, a click inside keeps it open,
/// and a second trigger click closes it.
#[test]
fn legacy_popover_toggles_from_its_trigger() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size(vec2(360.0, 200.0))
            .build_ui_state(
                move |ui, inner: &mut usize| {
                    let trigger = ui.button("Saved");
                    popover(&trigger, "legacy", 200.0, |ui| {
                        if ui.button("Retry now").clicked() {
                            *inner += 1;
                        }
                    });
                },
                0usize,
            );
        h.run_steps(3);
        h.get_by_label("Saved").click();
        h.run_steps(3);
        h.get_by_label("Retry now").click();
        h.run_steps(3);
        assert_eq!(*h.state(), 1);
        assert!(
            h.query_by_label("Retry now").is_some(),
            "an inner click keeps it open"
        );
        // The open dialog is labelled by its trigger, so a label query alone
        // finds the dialog; ask for the button.
        h.get_by_role_and_label(egui::accesskit::Role::Button, "Saved")
            .click();
        h.run_steps(3);
        assert!(
            h.query_by_label("Retry now").is_none(),
            "a second trigger click closes it"
        );
        case.snapshot(&mut h, "overlays/legacy-popover-toggled-closed");
    });
}
