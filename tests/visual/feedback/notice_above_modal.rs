//! Toasts and floating status sit above a modal dialog, as in shadcn/sonner:
//! feedback from an action taken inside the dialog stays visible and its
//! controls stay clickable. Tab stays inside the dialog, and the notices are
//! not dismissable overlays, so `any_open` and `close_all` ignore them.
use egui::{vec2, Key, Modifiers, Pos2, Rect, Role, Vec2};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;
use std::time::Instant;
use tokito_ui::components::overlays::{any_open, close_all};
use tokito_ui::components::*;
use tokito_ui::icons::ph;
use tokito_ui::tokens::Layers;
use tokito_ui::{testing, Tokens};

#[derive(Clone, Copy, PartialEq)]
enum Notice {
    Toast,
    Status,
}

/// What the notices are drawn over.
#[derive(Clone, Copy, PartialEq)]
enum Scene {
    Dialog,
    Popover,
}

struct State {
    notice: Notice,
    scene: Scene,
    open: bool,
    stack: ToastStack,
    status: bool,
    /// A second page button after the popover's trigger, a Tab stop that no
    /// notice region shares a position with.
    sort_button: bool,
    actions: Vec<String>,
    status_actions: usize,
    dialog: Option<Rect>,
}

/// Small enough that the dialog reaches the toast and status corners, so
/// the snapshots show a notice drawn over the dialog box.
const TIGHT: Vec2 = vec2(420.0, 260.0);
/// Roomy enough that the toasts sit clear of the dialog.
const ROOMY: Vec2 = vec2(640.0, 420.0);

fn harness<'a>(t: Tokens, notice: Notice, scene: Scene, size: Vec2) -> Harness<'a, State> {
    let mut stack = ToastStack::default();
    stack.set_clock(Instant::now());
    let mut h = testing::builder(t).with_size(size).build_ui_state(
        move |ui, s: &mut State| {
            ui.label("Page behind");
            let ctx = ui.ctx().clone();
            if s.scene == Scene::Popover {
                let trigger = ui.button("Filters");
                tokito_ui::focus::ring(ui, &trigger);
                popover(&trigger, "filters", 200.0, |ui| {
                    ui.label("Narrow the list");
                });
                if s.sort_button {
                    let sort = ui.button("Sort");
                    tokito_ui::focus::ring(ui, &sort);
                }
            }
            let out = Dialog::new("rename", "Rename project")
                .open(&mut s.open)
                .show(&ctx, &t, |ui| {
                    ui.horizontal(|ui| {
                        if text_button(ui, &t, ButtonKind::Primary, "Save", t.sizes.control_sm)
                            .clicked()
                        {
                            match s.notice {
                                Notice::Toast => {
                                    s.stack.push_with_action(
                                        "Project renamed",
                                        ToastKind::Success,
                                        "Undo",
                                        "undo",
                                    );
                                }
                                Notice::Status => s.status = true,
                            }
                        }
                        let _ = text_button(
                            ui,
                            &t,
                            ButtonKind::Secondary,
                            "Cancel",
                            t.sizes.control_sm,
                        );
                    });
                });
            s.dialog = out.rect;
            let out = toaster(
                &ctx,
                &t,
                "notices",
                &mut s.stack,
                Toaster::new("Notifications"),
            );
            s.actions
                .extend(out.actions.into_iter().map(|a| a.action_tag));
            if s.status {
                let r = status_overlay(
                    &ctx,
                    &t,
                    "sync",
                    vec2(-t.spacing.s4, t.spacing.s4),
                    t.sizes.panel_width,
                    BannerKind::Warning,
                    ph::WARNING,
                    "Sync paused",
                    Some("Retry"),
                    |ui| ui.label("Changes are saved locally."),
                );
                if r.action_clicked {
                    s.status_actions += 1;
                }
                if r.dismissed {
                    s.status = false;
                }
            }
        },
        State {
            notice,
            scene,
            open: scene == Scene::Dialog,
            stack,
            status: false,
            sort_button: false,
            actions: Vec::new(),
            status_actions: 0,
            dialog: None,
        },
    );
    h.run_steps(4);
    h
}

/// Run a test without snapshots in both themes, as [`testing::steps`] does.
fn both_themes(mut run: impl FnMut(Tokens)) {
    for mut t in [Tokens::dark(), Tokens::light()] {
        t.motion.reduced = true;
        run(t);
    }
}

fn centre<S>(h: &Harness<'_, S>, label: &str) -> Pos2 {
    h.get_by_label(label).rect().center()
}

/// Whether the control named `label` has focus. A focused control's
/// tooltip carries the same name, so look at every node with it.
fn focused<S>(h: &Harness<'_, S>, label: &str) -> bool {
    h.query_all_by_label(label)
        .any(|n| n.accesskit_node().is_focused())
}

fn press_at<S>(h: &mut Harness<'_, S>, pos: Pos2) {
    h.event(egui::Event::PointerMoved(pos));
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        });
    }
    h.run_steps(4);
}

/// The notice's control is the topmost layer at its own position, above the
/// modal's layer, so a press there reaches it and not the dialog's backdrop.
fn assert_above_modal<S>(h: &Harness<'_, S>, label: &str) {
    let layer = h
        .ctx
        .layer_id_at(centre(h, label))
        .expect("a layer under the control");
    assert!(
        layer.order > Layers::MODAL,
        "{label} draws above the dialog: {layer:?}"
    );
}

/// Tab cycles through the dialog's own controls and never reaches `labels`.
fn assert_tab_stays_in_dialog<S>(h: &mut Harness<'_, S>, labels: &[&str]) {
    for press in 0..8 {
        h.key_press(Key::Tab);
        h.run_steps(2);
        for label in labels {
            assert!(!focused(h, label), "Tab {press} reached {label}");
        }
    }
}

fn focus_in_dialog<S>(h: &Harness<'_, S>) -> bool {
    ["Save", "Cancel", "Close"]
        .iter()
        .any(|label| focused(h, label))
}

fn toast_card(h: &Harness<'_, State>, message: &str) -> Rect {
    h.get_by_role_and_label(Role::Group, message).rect()
}

#[test]
fn a_toast_fired_from_a_dialog_draws_above_it_and_its_action_works() {
    testing::steps(|case| {
        let mut h = harness(case.tokens, Notice::Toast, Scene::Dialog, TIGHT);
        h.get_by_label("Save").click();
        h.run_steps(4);
        assert!(h.query_by_label("Undo").is_some(), "the toast shows");
        assert_above_modal(&h, "Undo");
        let dialog = h.state().dialog.expect("dialog drawn");
        assert!(
            toast_card(&h, "Project renamed").intersects(dialog),
            "the toast overlaps the dialog box, so the snapshot shows the order"
        );
        case.snapshot(&mut h, "feedback/toast-above-dialog");

        assert_tab_stays_in_dialog(&mut h, &["Undo", "Dismiss notification"]);
        assert!(any_open(&h.ctx), "the dialog is open");

        // The toaster's hotkey still reaches the toast while the dialog is up.
        h.key_press_modifiers(Modifiers::ALT, Key::T);
        h.run_steps(3);
        assert!(
            focused(&h, "Undo") || focused(&h, "Dismiss notification"),
            "Alt+T focuses a toast control"
        );

        h.get_by_label("Undo").click();
        h.run_steps(3);
        assert_eq!(h.state().actions, ["undo"], "the toast's action works");
        assert!(
            h.state().open,
            "the press did not reach the dialog's backdrop"
        );
        assert!(h.state().stack.is_empty(), "the action dismissed the toast");

        h.state_mut()
            .stack
            .push_with_action("Project renamed", ToastKind::Success, "Undo", "undo");
        h.run_steps(3);
        h.state_mut().open = false;
        h.run_steps(4);
        assert!(!any_open(&h.ctx), "the toast is not an overlay");
        close_all(&h.ctx);
        h.run_steps(3);
        assert!(
            h.query_by_label("Undo").is_some(),
            "close_all left the toast"
        );
    });
}

#[test]
fn a_status_card_shown_over_a_dialog_draws_above_it_and_its_action_works() {
    testing::steps(|case| {
        let mut h = harness(case.tokens, Notice::Status, Scene::Dialog, TIGHT);
        h.get_by_label("Save").click();
        h.run_steps(4);
        assert!(h.query_by_label("Retry").is_some(), "the status card shows");
        assert_above_modal(&h, "Retry");
        let dialog = h.state().dialog.expect("dialog drawn");
        let card = h.get_by_role_and_label(Role::Status, "Sync paused").rect();
        assert!(
            card.intersects(dialog),
            "the card overlaps the dialog box, so the snapshot shows the order"
        );
        case.snapshot(&mut h, "feedback/status-above-dialog");

        assert_tab_stays_in_dialog(&mut h, &["Retry", "Dismiss status"]);

        h.get_by_label("Retry").click();
        h.run_steps(3);
        assert_eq!(h.state().status_actions, 1, "the status action works");
        assert!(
            h.state().open,
            "the press did not reach the dialog's backdrop"
        );

        h.get_by_label("Dismiss status").click();
        h.run_steps(3);
        assert!(!h.state().status, "the status card dismisses");
        assert!(h.state().open, "and the dialog stays open");
    });
}

/// A notice control's tooltip belongs to the notice: it draws in the
/// notice's order, right after the notice, so a card never covers it. The
/// lower toast's dismiss tooltip opens upward over the upper card.
#[test]
fn a_toast_controls_tooltip_draws_above_the_toasts() {
    testing::steps(|case| {
        let mut h = harness(case.tokens, Notice::Toast, Scene::Dialog, ROOMY);
        h.state_mut().stack.push("First saved", ToastKind::Success);
        h.state_mut().stack.push("Second saved", ToastKind::Success);
        h.run_steps(4);
        let (upper, _) = cards(&h);
        let toast = h
            .ctx
            .layer_id_at(upper.left_center() + vec2(4.0, 0.0))
            .expect("the toasts' layer");
        let dismiss = h
            .get_all_by_label("Dismiss notification")
            .map(|n| n.rect())
            .max_by(|a, b| a.top().total_cmp(&b.top()))
            .expect("the lower toast's dismiss button");
        h.event(egui::Event::PointerMoved(dismiss.center()));
        h.run_steps(60);
        let tip = h.get_by_role(Role::Tooltip).rect();
        let overlap = tip.intersect(upper);
        assert!(
            overlap.is_positive(),
            "the tooltip reaches over the upper card: {tip:?} vs {upper:?}"
        );
        let layer = h
            .ctx
            .layer_id_at(overlap.center())
            .expect("a layer over the card");
        assert_ne!(layer, toast, "the card does not cover the tooltip");
        assert!(
            layer.order >= Layers::NOTICE,
            "the tooltip draws in the notice order: {layer:?}"
        );
        case.snapshot(&mut h, "feedback/toast-tooltip-above-toasts");
    });
}

/// Two stacked toasts over an open dialog or popover, clear of it. A press
/// on a card leaves the dialog or popover open.
fn stacked_toasts<'a>(scene: Scene, case: &mut testing::Steps, name: &str) -> Harness<'a, State> {
    let mut h = harness(case.tokens, Notice::Toast, scene, ROOMY);
    if scene == Scene::Popover {
        h.get_by_label("Filters").click();
        h.run_steps(4);
    }
    h.state_mut().stack.push("First saved", ToastKind::Success);
    h.state_mut().stack.push("Second saved", ToastKind::Success);
    h.run_steps(4);
    let (upper, lower) = cards(&h);
    assert!(
        lower.top() > upper.bottom(),
        "the cards have a gap between them"
    );
    if let Some(dialog) = h.state().dialog {
        assert!(
            !dialog.intersects(upper.union(lower)),
            "the toasts sit clear of the dialog"
        );
    }
    case.snapshot(&mut h, name);
    press_at(&mut h, upper.left_center() + vec2(8.0, 0.0));
    h
}

/// The two toast cards, upper first.
fn cards(h: &Harness<'_, State>) -> (Rect, Rect) {
    let a = toast_card(h, "First saved");
    let b = toast_card(h, "Second saved");
    if a.top() < b.top() {
        (a, b)
    } else {
        (b, a)
    }
}

fn gap_between(h: &Harness<'_, State>) -> Pos2 {
    let (upper, lower) = cards(h);
    Pos2::new(upper.center().x, (upper.bottom() + lower.top()) / 2.0)
}

/// Only a notice card's own rect takes a press. The gap between two
/// stacked toasts is the page, so a press there reaches the dialog's
/// backdrop.
#[test]
fn a_press_between_toast_cards_is_an_outside_press_for_a_dialog() {
    testing::steps(|case| {
        let mut h = stacked_toasts(Scene::Dialog, case, "feedback/toasts-stacked-over-dialog");
        assert!(h.state().open, "a press on a card leaves the dialog open");
        let gap = gap_between(&h);
        press_at(&mut h, gap);
        assert!(
            !h.state().open,
            "a press between the cards reaches the dialog's backdrop"
        );
    });
}

#[test]
fn a_press_between_toast_cards_is_an_outside_press_for_a_popover() {
    testing::steps(|case| {
        let mut h = stacked_toasts(Scene::Popover, case, "feedback/toasts-stacked-over-popover");
        assert!(
            h.query_by_label("Narrow the list").is_some(),
            "a press on a card leaves the popover open"
        );
        let gap = gap_between(&h);
        press_at(&mut h, gap);
        assert!(
            h.query_by_label("Narrow the list").is_none(),
            "a press between the cards closes the popover"
        );
    });
}

/// Move focus to the dialog's Cancel button.
fn focus_cancel<S>(h: &mut Harness<'_, S>) {
    for _ in 0..6 {
        if focused(h, "Cancel") {
            return;
        }
        h.key_press(Key::Tab);
        h.run_steps(2);
    }
    assert!(focused(h, "Cancel"), "Tab reaches Cancel");
}

fn focus_toast_by_hotkey<S>(h: &mut Harness<'_, S>) {
    h.key_press_modifiers(Modifiers::ALT, Key::T);
    h.run_steps(3);
    assert!(
        focused(h, "Undo") || focused(h, "Dismiss notification"),
        "Alt+T focuses a toast control"
    );
}

#[test]
fn focus_returns_into_the_dialog_when_a_focused_toast_closes() {
    both_themes(|t| {
        let mut h = harness(t, Notice::Toast, Scene::Dialog, ROOMY);
        focus_cancel(&mut h);
        h.state_mut()
            .stack
            .push_with_action("Project renamed", ToastKind::Success, "Undo", "undo");
        h.run_steps(3);
        focus_toast_by_hotkey(&mut h);
        h.key_press(Key::Escape);
        h.run_steps(4);
        assert!(h.state().stack.is_empty(), "Escape dismissed the toast");
        assert!(h.state().open, "and left the dialog open");
        assert!(
            focused(&h, "Cancel"),
            "focus went back to the dialog control that had it before Alt+T"
        );
    });
}

/// A dialog with Cancel focused and a toast showing.
fn toast_over_dialog_with_cancel_focused<'a>(t: Tokens) -> Harness<'a, State> {
    let mut h = harness(t, Notice::Toast, Scene::Dialog, ROOMY);
    focus_cancel(&mut h);
    h.state_mut()
        .stack
        .push_with_action("Project renamed", ToastKind::Success, "Undo", "undo");
    h.run_steps(3);
    h
}

fn press<S>(h: &mut Harness<'_, S>, modifiers: Modifiers, key: Key) {
    h.key_press_modifiers(modifiers, key);
    h.run_steps(3);
}

#[test]
fn tab_moves_between_a_toasts_controls_under_a_dialog_and_enter_acts() {
    both_themes(|t| {
        let mut h = toast_over_dialog_with_cancel_focused(t);
        focus_toast_by_hotkey(&mut h);
        assert!(
            focused(&h, "Dismiss notification"),
            "Alt+T focuses the first control"
        );
        press(&mut h, Modifiers::NONE, Key::Tab);
        assert!(focused(&h, "Undo"), "Tab reaches the toast's action");
        press(&mut h, Modifiers::SHIFT, Key::Tab);
        assert!(focused(&h, "Dismiss notification"), "Shift+Tab goes back");
        press(&mut h, Modifiers::NONE, Key::Tab);
        assert!(focused(&h, "Undo"), "Tab reaches the action again");

        press(&mut h, Modifiers::NONE, Key::Enter);
        assert_eq!(h.state().actions, ["undo"], "Enter runs the toast's action");
        assert!(h.state().open, "the dialog stays open");
        assert!(h.state().stack.is_empty(), "the action dismissed the toast");
        assert!(
            focused(&h, "Cancel"),
            "focus went back to the dialog control that had it before Alt+T"
        );
    });
}

#[test]
fn tab_past_a_toasts_controls_returns_focus_to_the_dialog() {
    both_themes(|t| {
        let mut h = toast_over_dialog_with_cancel_focused(t);
        focus_toast_by_hotkey(&mut h);
        press(&mut h, Modifiers::NONE, Key::Tab);
        assert!(focused(&h, "Undo"), "Tab reaches the toast's action");
        press(&mut h, Modifiers::NONE, Key::Tab);
        assert!(
            focused(&h, "Cancel"),
            "Tab past the last control goes back to the dialog control that had focus"
        );
        assert!(h.query_by_label("Undo").is_some(), "the toast stays");
        assert_tab_stays_in_dialog(&mut h, &["Undo", "Dismiss notification"]);

        focus_cancel(&mut h);
        focus_toast_by_hotkey(&mut h);
        press(&mut h, Modifiers::SHIFT, Key::Tab);
        assert!(
            focused(&h, "Cancel"),
            "Shift+Tab before the first control goes back to the dialog too"
        );
        assert!(focus_in_dialog(&h), "the dialog's focus trap holds");
    });
}

#[test]
fn tab_moves_between_a_toasts_controls_without_a_modal_too() {
    both_themes(|t| {
        let mut h = harness(t, Notice::Toast, Scene::Popover, ROOMY);
        h.key_press(Key::Tab);
        h.run_steps(2);
        assert!(focused(&h, "Filters"), "Tab reaches the page's button");
        h.state_mut()
            .stack
            .push_with_action("Project renamed", ToastKind::Success, "Undo", "undo");
        h.run_steps(3);
        focus_toast_by_hotkey(&mut h);
        assert!(
            focused(&h, "Dismiss notification"),
            "Alt+T focuses the first control"
        );
        press(&mut h, Modifiers::NONE, Key::Tab);
        assert!(focused(&h, "Undo"), "Tab reaches the toast's action");
        press(&mut h, Modifiers::NONE, Key::Tab);
        assert!(
            focused(&h, "Filters"),
            "Tab past the last control goes back to where Alt+T came from"
        );
    });
}

#[test]
fn tab_moves_between_a_status_cards_controls_and_then_on() {
    both_themes(|t| {
        let mut h = harness(t, Notice::Status, Scene::Popover, ROOMY);
        h.state_mut().status = true;
        h.run_steps(3);
        for _ in 0..6 {
            if focused(&h, "Dismiss status") {
                break;
            }
            press(&mut h, Modifiers::NONE, Key::Tab);
        }
        assert!(focused(&h, "Dismiss status"), "Tab reaches the status card");
        press(&mut h, Modifiers::NONE, Key::Tab);
        assert!(focused(&h, "Retry"), "Tab reaches the card's action");
        press(&mut h, Modifiers::SHIFT, Key::Tab);
        assert!(focused(&h, "Dismiss status"), "Shift+Tab goes back");
        press(&mut h, Modifiers::NONE, Key::Tab);
        press(&mut h, Modifiers::NONE, Key::Enter);
        assert_eq!(h.state().status_actions, 1, "Enter runs the card's action");
        press(&mut h, Modifiers::NONE, Key::Tab);
        assert!(
            !focused(&h, "Retry") && !focused(&h, "Dismiss status"),
            "Tab past the last control leaves the card, so nothing traps focus"
        );
        press(&mut h, Modifiers::ALT, Key::T);
        assert!(
            focused(&h, "Dismiss status"),
            "with no modal, Alt+T reaches the status card too"
        );
    });
}

/// A dialog with Cancel focused and the status card showing.
fn status_over_dialog_with_cancel_focused<'a>(t: Tokens) -> Harness<'a, State> {
    let mut h = harness(t, Notice::Status, Scene::Dialog, ROOMY);
    focus_cancel(&mut h);
    h.state_mut().status = true;
    h.run_steps(3);
    h
}

#[test]
fn alt_t_reaches_the_status_card_under_a_dialog_and_tab_cycles_its_buttons() {
    both_themes(|t| {
        let mut h = status_over_dialog_with_cancel_focused(t);
        press(&mut h, Modifiers::ALT, Key::T);
        assert!(
            focused(&h, "Dismiss status"),
            "with no toasts, Alt+T lands on the status card's first button"
        );
        press(&mut h, Modifiers::NONE, Key::Tab);
        assert!(focused(&h, "Retry"), "Tab reaches the card's action");
        press(&mut h, Modifiers::SHIFT, Key::Tab);
        assert!(focused(&h, "Dismiss status"), "Shift+Tab goes back");
        press(&mut h, Modifiers::NONE, Key::Tab);
        press(&mut h, Modifiers::NONE, Key::Enter);
        assert_eq!(h.state().status_actions, 1, "Enter runs the card's action");
        assert!(h.state().open, "the dialog stays open");
        press(&mut h, Modifiers::NONE, Key::Tab);
        assert!(
            focused(&h, "Cancel"),
            "Tab past the last button goes back to the dialog control that had focus"
        );
        assert!(h.state().status, "the card stays");
        assert_tab_stays_in_dialog(&mut h, &["Retry", "Dismiss status"]);

        focus_cancel(&mut h);
        press(&mut h, Modifiers::ALT, Key::T);
        assert!(
            focused(&h, "Dismiss status"),
            "Alt+T reaches the card again"
        );
        press(&mut h, Modifiers::NONE, Key::Escape);
        h.run_steps(2);
        assert!(!h.state().status, "Escape dismissed the card");
        assert!(h.state().open, "and left the dialog open");
        assert!(
            focused(&h, "Cancel"),
            "focus went back to the dialog control that had it before Alt+T"
        );
    });
}

#[test]
fn alt_t_moves_from_the_toasts_to_the_status_card_and_wraps() {
    both_themes(|t| {
        let mut h = status_over_dialog_with_cancel_focused(t);
        h.state_mut()
            .stack
            .push_with_action("Project renamed", ToastKind::Success, "Undo", "undo");
        h.run_steps(3);
        press(&mut h, Modifiers::ALT, Key::T);
        assert!(
            focused(&h, "Dismiss notification"),
            "Alt+T goes to the toasts first"
        );
        press(&mut h, Modifiers::ALT, Key::T);
        assert!(
            focused(&h, "Dismiss status"),
            "Alt+T again moves on to the status card"
        );
        press(&mut h, Modifiers::ALT, Key::T);
        assert!(
            focused(&h, "Dismiss notification"),
            "after the last region Alt+T wraps to the toasts"
        );
        press(&mut h, Modifiers::ALT, Key::T);
        press(&mut h, Modifiers::NONE, Key::Tab);
        press(&mut h, Modifiers::NONE, Key::Tab);
        assert!(
            focused(&h, "Cancel"),
            "Tab past the card's end goes back to where focus was before the first Alt+T"
        );
        assert!(focus_in_dialog(&h), "the dialog's focus trap holds");
    });
}

/// Focus left the notice by a click on the page, so the place the hotkey took
/// it from is forgotten. A later Tab past the toast's last control moves on in
/// the page's Tab order instead of jumping back to that stale place.
#[test]
fn tab_past_a_toast_entered_by_tab_moves_on_after_focus_left_by_a_click() {
    testing::steps(|case| {
        let mut h = harness(case.tokens, Notice::Toast, Scene::Popover, ROOMY);
        h.state_mut().sort_button = true;
        h.run_steps(2);
        press(&mut h, Modifiers::NONE, Key::Tab);
        press(&mut h, Modifiers::NONE, Key::Tab);
        assert!(focused(&h, "Sort"), "Tab reaches the second page button");
        h.state_mut()
            .stack
            .push_with_action("Project renamed", ToastKind::Success, "Undo", "undo");
        h.run_steps(3);
        focus_toast_by_hotkey(&mut h);

        press_at(&mut h, vec2(8.0, ROOMY.y / 2.0).to_pos2());
        assert!(
            !focused(&h, "Dismiss notification") && !focused(&h, "Undo"),
            "a click on the page took focus out of the toast"
        );

        for _ in 0..8 {
            if focused(&h, "Undo") {
                break;
            }
            press(&mut h, Modifiers::NONE, Key::Tab);
        }
        assert!(
            focused(&h, "Undo"),
            "Tab walks into the toast's last control"
        );
        press(&mut h, Modifiers::NONE, Key::Tab);
        assert!(
            focused(&h, "Filters"),
            "Tab past the end wraps to the page's first control"
        );
        assert!(
            !focused(&h, "Sort"),
            "it does not jump to where an earlier Alt+T came from"
        );
        assert!(!testing::ring_rects(&h).is_empty());
        case.snapshot(&mut h, "feedback/notice-tab-moves-on-after-click");
    });
}

/// Whether the last node named `label` has focus.
fn focused_last<S>(h: &Harness<'_, S>, label: &str) -> bool {
    h.query_all_by_label(label)
        .last()
        .is_some_and(|n| n.accesskit_node().is_focused())
}

/// Two docked status cards that share a title, told apart by their ids.
fn twin_cards<'a>(t: Tokens) -> Harness<'a, [bool; 2]> {
    let mut h = testing::builder(t)
        .with_size([360.0, 220.0])
        .build_ui_state(
            move |ui, shown: &mut [bool; 2]| {
                for (n, key) in ["north", "south"].into_iter().enumerate() {
                    if !shown[n] {
                        continue;
                    }
                    let card = status_card_with_id(
                        ui,
                        &t,
                        key,
                        BannerKind::Warning,
                        ph::WARNING,
                        "Sync paused",
                        None,
                        |ui| ui.label(format!("Project {key}")),
                    );
                    if card.dismissed {
                        shown[n] = false;
                    }
                }
            },
            [true, true],
        );
    h.run_steps(4);
    h
}

/// Escape dismisses the card that has focus, not the one drawn first with the
/// same title.
#[test]
fn escape_dismisses_only_the_status_card_with_focus_when_titles_match() {
    testing::steps(|case| {
        let mut h = twin_cards(case.tokens);
        assert_eq!(
            h.query_all_by_label("Dismiss status").count(),
            2,
            "both cards are shown"
        );
        case.snapshot(&mut h, "feedback/status-cards-same-title");
        h.get_all_by_label("Dismiss status")
            .last()
            .expect("two dismiss buttons")
            .focus();
        h.run_steps(3);
        assert!(
            focused_last(&h, "Dismiss status"),
            "the second card's dismiss button has focus"
        );
        press(&mut h, Modifiers::NONE, Key::Escape);
        assert_eq!(
            *h.state(),
            [true, false],
            "Escape closed only the second card"
        );
        case.snapshot(&mut h, "feedback/status-cards-one-dismissed");
    });
}
