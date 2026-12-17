//! Toasts and floating status sit above a modal dialog, as in shadcn/sonner:
//! feedback from an action taken inside the dialog stays visible and its
//! controls stay clickable. Tab stays inside the dialog, and the notices are
//! not dismissable overlays, so `any_open` and `close_all` ignore them.
use egui::{vec2, Key, Modifiers, Pos2};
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

struct State {
    notice: Notice,
    open: bool,
    stack: ToastStack,
    status: bool,
    actions: Vec<String>,
    status_actions: usize,
}

fn harness<'a>(t: Tokens, notice: Notice) -> Harness<'a, State> {
    let mut stack = ToastStack::default();
    stack.set_clock(Instant::now());
    let mut h = testing::builder(t)
        .with_size(vec2(640.0, 420.0))
        .build_ui_state(
            move |ui, s: &mut State| {
                ui.label("Page behind");
                let ctx = ui.ctx().clone();
                let _ = Dialog::new("rename", "Rename project")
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
                open: true,
                stack,
                status: false,
                actions: Vec::new(),
                status_actions: 0,
            },
        );
    h.run_steps(4);
    h
}

fn centre<S>(h: &Harness<'_, S>, label: &str) -> Pos2 {
    h.get_by_label(label).rect().center()
}

fn focused<S>(h: &Harness<'_, S>, label: &str) -> bool {
    h.query_by_label(label)
        .is_some_and(|n| n.accesskit_node().is_focused())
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

#[test]
fn a_toast_fired_from_a_dialog_draws_above_it_and_its_action_works() {
    testing::steps(|case| {
        let mut h = harness(case.tokens, Notice::Toast);
        h.get_by_label("Save").click();
        h.run_steps(4);
        assert!(h.query_by_label("Undo").is_some(), "the toast shows");
        assert_above_modal(&h, "Undo");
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
        let mut h = harness(case.tokens, Notice::Status);
        h.get_by_label("Save").click();
        h.run_steps(4);
        assert!(h.query_by_label("Retry").is_some(), "the status card shows");
        assert_above_modal(&h, "Retry");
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
