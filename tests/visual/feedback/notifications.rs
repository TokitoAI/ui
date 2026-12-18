use egui::{Key, Modifiers, Role};
use egui_kittest::kittest::{NodeT, Queryable};
use std::time::{Duration, Instant};
use tokito_ui::{components::*, testing};
#[test]
fn promise_completions_are_generation_scoped() {
    testing::steps(|case| {
        let now = Instant::now();
        let t = case.tokens;
        let cooldown = Duration::from_secs(3);
        let mut stack = ToastStack::default();
        stack.set_clock(now);
        let old = stack
            .promise_with_cooldown("save", "Sending", cooldown)
            .unwrap();
        let mut h = testing::builder(t).with_size([450., 200.]).build_ui_state(
            move |ui, stack: &mut ToastStack| {
                let _ = toaster(
                    ui.ctx(),
                    &t,
                    "notifications",
                    stack,
                    Toaster::new("Notifications"),
                );
            },
            stack,
        );
        h.run_steps(4);
        assert!(h
            .get_by_role(Role::Status)
            .accesskit_node()
            .data()
            .is_live_atomic());
        case.snapshot(&mut h, "feedback/promise-loading");
        assert!(h.state_mut().dismiss(old));
        assert!(h
            .state_mut()
            .promise_with_cooldown("save", "Suppressed", cooldown)
            .is_none());
        h.state_mut()
            .set_clock(now + cooldown + Duration::from_secs(1));
        assert!(!h.state_mut().resolve(old, Ok("Late".into())));
        h.run_steps(3);
        assert!(h.state().is_empty());
        assert!(h.query_by_role(Role::Status).is_none());
        case.snapshot(&mut h, "feedback/late-after-cooldown");
        let new = h
            .state_mut()
            .promise_with_cooldown("save", "Saving again", cooldown)
            .unwrap();
        assert_ne!(old, new);
        assert!(!h.state_mut().resolve(old, Err("Old failure".into())));
        h.run_steps(3);
        assert!(h.query_by_role(Role::Alert).is_none());
        assert_eq!(h.state().entries()[0].message, "Saving again");
        case.snapshot(&mut h, "feedback/promise-reused");
        assert!(h.state_mut().resolve(new, Ok("Saved".into())));
        assert!(!h.state_mut().resolve(new, Err("Duplicate".into())));
        h.run_steps(3);
        case.snapshot(&mut h, "feedback/promise-resolved");
        let failed = h.state_mut().promise("save", "Trying");
        assert!(h.state_mut().resolve(failed, Err("Upload failed".into())));
        h.run_steps(3);
        assert_eq!(
            h.get_by_role(Role::Alert)
                .accesskit_node()
                .label()
                .as_deref(),
            Some("Upload failed")
        );
        case.snapshot(&mut h, "feedback/promise-rejected");
    });
}
#[test]
fn all_positions_and_tones() {
    use ToastPosition::*;
    for position in [
        TopLeft,
        TopCenter,
        TopRight,
        BottomLeft,
        BottomCenter,
        BottomRight,
    ] {
        for compact in [false, true] {
            testing::steps(|case| {
                let t = case.tokens;
                let mut stack = ToastStack::default();
                let tones = [
                    ToastTone::Default,
                    ToastTone::Info,
                    ToastTone::Success,
                    ToastTone::Warning,
                    ToastTone::Error,
                ];
                for tone in tones {
                    stack.enqueue(
                        ToastOptions::new(format!("{tone:?}"))
                            .tone(tone)
                            .compact(compact)
                            .lifetime(ToastLifetime::Persistent),
                    );
                }
                let mut h = testing::builder(t).with_size([620., 450.]).build_ui_state(
                    move |ui, stack: &mut ToastStack| {
                        let _ = toaster(
                            ui.ctx(),
                            &t,
                            "preview",
                            stack,
                            Toaster::new("Updates")
                                .position(position)
                                .rich_colors(!compact),
                        );
                    },
                    stack,
                );
                h.run_steps(4);
                assert_eq!(h.get_all_by_label("Dismiss notification").count(), 5);
                case.snapshot(
                    &mut h,
                    &format!(
                        "feedback/toasts-{position:?}-{}",
                        if compact { "compact" } else { "rich" }
                    ),
                );
            });
        }
    }
}
#[test]
fn expiration_pauses_until_all_reasons_clear() {
    testing::steps(|case| {
        let t = case.tokens;
        let now = Instant::now();
        let mut stack = ToastStack::default();
        stack.set_clock(now);
        stack.enqueue(
            ToastOptions::new("Queued")
                .description("Uploads resume automatically.")
                .lifetime(ToastLifetime::Timed(Duration::from_secs(4))),
        );
        let mut h = testing::builder(t).with_size([540., 280.]).build_ui_state(
            move |ui, stack: &mut ToastStack| {
                let _ = toaster(ui.ctx(), &t, "queue", stack, Toaster::new("Queue"));
            },
            stack,
        );
        h.run_steps(4);
        h.state_mut().set_clock(now + Duration::from_secs(2));
        h.get_by_label("Dismiss notification").hover();
        h.run_steps(2);
        case.snapshot(&mut h, "feedback/paused-hover");
        h.state_mut().set_clock(now + Duration::from_secs(12));
        h.key_press_modifiers(Modifiers::ALT, Key::T);
        h.run_steps(2);
        h.hover_at(egui::pos2(5., 5.));
        h.run_steps(2);
        assert_eq!(h.state().count(), 1);
        case.snapshot(&mut h, "feedback/paused-focus");
        h.state_mut().set_clock(now + Duration::from_secs(22));
        h.ctx.memory_mut(|m| {
            if let Some(id) = m.focused() {
                m.surrender_focus(id);
            }
        });
        h.run_steps(3);
        assert_eq!(h.state().count(), 1);
        case.snapshot(&mut h, "feedback/timer-resumed");
        h.state_mut().set_clock(now + Duration::from_secs(25));
        h.run_steps(3);
        assert!(h.state().is_empty());
        case.snapshot(&mut h, "feedback/timer-expired");
    });
}
#[test]
fn cancel_action_escape_and_collapse() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut stack = ToastStack::default();
        stack.enqueue(
            ToastOptions::new("Queued")
                .compact(true)
                .tone(ToastTone::Loading),
        );
        stack.enqueue(
            ToastOptions::new("Publish version?")
                .description("All project members will see it.")
                .action("Publish", "ok")
                .cancel("Later", "defer"),
        );
        let mut h = testing::builder(t).with_size([520., 360.]).build_ui_state(
            move |ui, state: &mut (ToastStack, Vec<String>)| {
                let r = toaster(
                    ui.ctx(),
                    &t,
                    "pending",
                    &mut state.0,
                    Toaster::new("Tasks").expand(false),
                );
                state
                    .1
                    .extend(r.cancelled.into_iter().map(|c| c.action_tag));
            },
            (stack, Vec::new()),
        );
        h.run_steps(4);
        case.snapshot(&mut h, "feedback/toast-collapsed");
        h.get_by_label("Later").hover();
        h.run_steps(4);
        case.snapshot(&mut h, "feedback/toast-expanded");
        h.get_by_label("Later").click();
        h.run_steps(4);
        assert_eq!(h.state().1, ["defer"]);
        case.snapshot(&mut h, "feedback/toast-cancelled");
        h.key_press_modifiers(Modifiers::ALT, Key::T);
        h.run_steps(2);
        case.snapshot(&mut h, "feedback/toast-hotkey");
        h.key_press(Key::Escape);
        h.run_steps(3);
        assert!(h.state().0.is_empty());
        case.snapshot(&mut h, "feedback/toast-escape");
    });
}

#[test]
fn swipe_and_window_blur() {
    testing::steps(|case| {
        let t = case.tokens;
        let now = Instant::now();
        let mut stack = ToastStack::default();
        stack.set_clock(now);
        stack.enqueue(
            ToastOptions::new("Changes saved")
                .lifetime(ToastLifetime::Timed(Duration::from_secs(5))),
        );
        let mut h = testing::builder(t).with_size([520., 240.]).build_ui_state(
            move |ui, stack: &mut ToastStack| {
                let _ = toaster(
                    ui.ctx(),
                    &t,
                    "swipe",
                    stack,
                    Toaster::new("Notifications").position(ToastPosition::TopLeft),
                );
            },
            stack,
        );
        h.run_steps(3);
        h.input_mut().focused = false;
        h.event(egui::Event::WindowFocused(false));
        h.run_steps(2);
        h.state_mut().set_clock(now + Duration::from_secs(10));
        h.run_steps(2);
        assert_eq!(h.state().count(), 1);
        case.snapshot(&mut h, "feedback/paused-blur");
        h.input_mut().focused = true;
        h.event(egui::Event::WindowFocused(true));
        h.run_steps(2);
        case.snapshot_same(
            &mut h,
            "feedback/resumed-window",
            "a paused toast timer is invisible, so the window coming back looks like the blurred frame",
        );
        let start = h.get_by_label("Dismiss notification").rect().center() - egui::vec2(210., 0.);
        let end = start + egui::vec2(145., 0.);
        h.hover_at(start);
        h.run_steps(1);
        h.event(egui::Event::PointerButton {
            pos: start,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: Modifiers::NONE,
        });
        h.run_steps(1);
        h.hover_at(end);
        h.run_steps(3);
        case.snapshot_same(
            &mut h,
            "feedback/toast-swiping",
            "a swipe has no mid-gesture look: the toast is dismissed on release, by how far the pointer travelled",
        );
        h.event(egui::Event::PointerButton {
            pos: end,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::NONE,
        });
        h.run_steps(3);
        assert!(h.state().is_empty());
        case.snapshot(&mut h, "feedback/toast-swiped");
    });
}

#[test]
fn collapsed_notifications_keep_their_live_nodes() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut stack = ToastStack::default();
        stack.enqueue(ToastOptions::new("First").lifetime(ToastLifetime::Persistent));
        stack.enqueue(ToastOptions::new("Second").lifetime(ToastLifetime::Persistent));
        let mut h = testing::builder(t).with_size([500., 330.]).build_ui_state(
            move |ui, stack: &mut ToastStack| {
                let _ = toaster(
                    ui.ctx(),
                    &t,
                    "activity",
                    stack,
                    Toaster::new("Activity").expand(false),
                );
            },
            stack,
        );
        h.run_steps(4);
        let first = h
            .get_by_role_and_label(Role::Status, "First")
            .accesskit_node()
            .id();
        let second = h
            .get_by_role_and_label(Role::Status, "Second")
            .accesskit_node()
            .id();
        assert_eq!(h.query_all_by_label("Dismiss notification").count(), 1);
        case.snapshot(&mut h, "feedback/toast-live-collapsed");
        let hover = h.get_by_label("Dismiss notification").rect().center();
        for expanded in [true, false] {
            h.hover_at(if expanded { hover } else { egui::pos2(1., 1.) });
            for _ in 0..4 {
                h.run_steps(1);
                assert_eq!(h.query_all_by_role(Role::Status).count(), 2);
                for (label, id) in [("First", first), ("Second", second)] {
                    let node = h.get_by_role_and_label(Role::Status, label);
                    assert_eq!(node.accesskit_node().id(), id);
                    assert_eq!(node.accesskit_node().live(), egui::accesskit::Live::Polite);
                }
            }
            assert_eq!(
                h.query_all_by_label("Dismiss notification").count(),
                if expanded { 2 } else { 1 }
            );
            case.snapshot(
                &mut h,
                if expanded {
                    "feedback/toast-live-hover"
                } else {
                    "feedback/toast-live-recollapsed"
                },
            );
        }
    });
}

#[test]
fn legacy_overlay_leaves_alt_t_to_the_host() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut stack = ToastStack::default();
        stack.push_error("Upload failed");
        let mut h = testing::builder(t).with_size([500., 240.]).build_ui_state(
            move |ui, state: &mut (ToastStack, bool)| {
                let _ = toast_overlay(ui.ctx(), &t, &mut state.0);
                state.1 |= ui.input_mut(|input| input.consume_key(Modifiers::ALT, Key::T));
            },
            (stack, false),
        );
        h.run_steps(4);
        h.key_press_modifiers(Modifiers::ALT, Key::T);
        h.run_steps(2);
        assert!(h.state().1);
        case.snapshot(&mut h, "feedback/legacy-host-shortcut");
    });
}

#[test]
fn legacy_overlay_expires_while_unfocused() {
    testing::steps(|case| {
        let t = case.tokens;
        let now = Instant::now();
        let mut stack = ToastStack::default();
        stack.set_clock(now);
        stack.enqueue(
            ToastOptions::new("Saved").lifetime(ToastLifetime::Timed(Duration::from_secs(2))),
        );
        let mut h = testing::builder(t).with_size([500., 240.]).build_ui_state(
            move |ui, stack: &mut ToastStack| {
                let _ = toast_overlay(ui.ctx(), &t, stack);
            },
            stack,
        );
        h.run_steps(4);
        h.input_mut().focused = false;
        h.event(egui::Event::WindowFocused(false));
        h.run_steps(2);
        assert_eq!(h.state().count(), 1);
        case.snapshot(&mut h, "feedback/legacy-blur");
        h.state_mut().set_clock(now + Duration::from_secs(4));
        h.run_steps(3);
        assert!(h.state().is_empty());
        case.snapshot(&mut h, "feedback/legacy-expired");
    });
}
