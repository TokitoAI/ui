use tokito_ui::{components::*, testing};

/// A keyed line toast pushed again while showing is replaced in place
/// — same id, new text and tag, timer back to the full action TTL —
/// rather than stacked; other keys still stack.
#[test]
fn a_keyed_action_line_replaces_in_place_and_resets_its_timer() {
    testing::steps(|case| {
        let mut stack = ToastStack::default();
        let id = stack.push_action_line("k", "first", ToastKind::Info, "Undo", "t1");
        assert_eq!(stack.live_action_tag("k"), Some("t1"));
        // Age it to a second before expiry.
        let now = std::time::Instant::now();
        stack.set_expiry(0, Some(now + std::time::Duration::from_secs(1)));
        let again = stack.push_action_line("k", "second", ToastKind::Info, "Undo", "t2");
        assert_eq!(again, id, "a replace keeps the toast's identity");
        assert_eq!(stack.entries().len(), 1, "a keyed push stacked");
        assert_eq!(stack.entries()[0].message, "second");
        assert_eq!(stack.live_action_tag("k"), Some("t2"));
        let until = stack.entries()[0]
            .until()
            .expect("an info line toast is timed");
        assert!(
            until >= now + ToastStack::ACTION_TTL - std::time::Duration::from_millis(500),
            "the timer wasn't reset to the full TTL"
        );
        // A different key is a different toast.
        stack.push_action_line("other", "x", ToastKind::Info, "Undo", "t3");
        assert_eq!(stack.entries().len(), 2);
        case.render(
            "feedback/a_keyed_action_line_replaces_in_place_and_resets_its_timer",
            [480.0, 400.0],
            |ui, t| {
                toast_overlay(ui.ctx(), t, &mut stack);
                if stack.is_empty() {
                    ui.label("No notifications");
                }
            },
        );
    });
}

/// An expired line toast's payload is gone even before the overlay
/// prunes it, so the next change starts a fresh run.
#[test]
fn an_expired_action_line_has_no_live_tag() {
    testing::steps(|case| {
        let mut stack = ToastStack::default();
        stack.push_action_line("k", "m", ToastKind::Info, "Undo", "t1");
        stack.set_expiry(
            0,
            Some(std::time::Instant::now() - std::time::Duration::from_millis(1)),
        );
        assert_eq!(stack.live_action_tag("k"), None);
        assert_eq!(stack.live_action_tag("missing"), None);
        case.render(
            "feedback/an_expired_action_line_has_no_live_tag",
            [480.0, 400.0],
            |ui, t| {
                toast_overlay(ui.ctx(), t, &mut stack);
                if stack.is_empty() {
                    ui.label("No notifications");
                }
            },
        );
    });
}

/// A recurring failure condition (e.g. repeated catalog-transport
/// errors) hammering `push_error` for a long-running session must not
/// grow `items` without bound — that was the whole bug (#26).
#[test]
fn push_error_is_bounded_under_hammering() {
    testing::steps(|case| {
        let mut stack = ToastStack::default();
        for i in 0..10_000 {
            stack.push_error(format!("error {i}"));
        }
        assert!(
            stack.entries().len() <= ToastStack::MAX_RETAINED,
            "items grew unbounded: {} entries after 10k pushes",
            stack.entries().len()
        );
        case.render(
            "feedback/push_error_is_bounded_under_hammering",
            [480.0, 400.0],
            |ui, t| {
                toast_overlay(ui.ctx(), t, &mut stack);
                if stack.is_empty() {
                    ui.label("No notifications");
                }
            },
        );
    });
}

/// Same hammering, mixing in warnings (also sticky) and infos (timed) —
/// the mix shouldn't change the bound.
#[test]
fn mixed_kinds_stay_bounded_under_hammering() {
    testing::steps(|case| {
        let mut stack = ToastStack::default();
        for i in 0..10_000 {
            match i % 3 {
                0 => stack.push_error(format!("error {i}")),
                1 => stack.push_warning(format!("warning {i}")),
                _ => stack.push_info(format!("info {i}")),
            }
        }
        assert!(stack.entries().len() <= ToastStack::MAX_RETAINED);
        case.render(
            "feedback/mixed_kinds_stay_bounded_under_hammering",
            [480.0, 400.0],
            |ui, t| {
                toast_overlay(ui.ctx(), t, &mut stack);
                if stack.is_empty() {
                    ui.label("No notifications");
                }
            },
        );
    });
}

/// `toast_overlay` renders `items.iter().rev().take(MAX_VISIBLE)` — the
/// newest `MAX_VISIBLE` toasts. Those must survive eviction even under
/// heavy hammering, so a sticky error currently on screen never
/// disappears out from under the user.
#[test]
fn newest_visible_stickies_survive_hammering() {
    testing::steps(|case| {
        let mut stack = ToastStack::default();
        for i in 0..10_000u32 {
            stack.push_error(format!("error {i}"));
        }
        let visible: Vec<&str> = stack
            .entries()
            .iter()
            .rev()
            .take(ToastStack::MAX_VISIBLE)
            .map(|t| t.message.as_str())
            .collect();
        let expected: Vec<String> = (10_000 - ToastStack::MAX_VISIBLE as u32..10_000)
            .rev()
            .map(|i| format!("error {i}"))
            .collect();
        assert_eq!(visible, expected);
        case.render(
            "feedback/newest_visible_stickies_survive_hammering",
            [480.0, 400.0],
            |ui, t| {
                toast_overlay(ui.ctx(), t, &mut stack);
                if stack.is_empty() {
                    ui.label("No notifications");
                }
            },
        );
    });
}

/// Dismissing a toast (the ✕ button in `toast_overlay`, reproduced here
/// via the same `retain(|t| t.id() != id)` it uses) drops it immediately —
/// it must not linger invisibly waiting for capacity eviction.
#[test]
fn dismissed_toast_is_removed_immediately() {
    testing::steps(|case| {
        let mut stack = ToastStack::default();
        stack.push_error("first");
        stack.push_error("second");
        stack.push_error("third");
        assert_eq!(stack.entries().len(), 3);

        let dismiss_id = stack.entries()[1].id();
        stack.dismiss(dismiss_id);

        assert_eq!(stack.entries().len(), 2);
        assert!(stack.entries().iter().all(|t| t.id() != dismiss_id));
        assert_eq!(stack.entries()[0].message, "first");
        assert_eq!(stack.entries()[1].message, "third");
        case.render(
            "feedback/dismissed_toast_is_removed_immediately",
            [480.0, 400.0],
            |ui, t| {
                toast_overlay(ui.ctx(), t, &mut stack);
                if stack.is_empty() {
                    ui.label("No notifications");
                }
            },
        );
    });
}

/// When eviction is forced, an already-expired (but not yet pruned)
/// entry goes before any live one, even an older live one.
#[test]
fn capacity_eviction_prefers_expired_over_oldest_live() {
    testing::steps(|case| {
        let mut stack = ToastStack::default();
        stack.push_info("stale");
        stack.set_expiry(
            0,
            Some(std::time::Instant::now() - std::time::Duration::from_secs(1)),
        );

        for i in 0..ToastStack::MAX_RETAINED {
            stack.push_error(format!("error {i}"));
        }

        assert!(stack.entries().len() <= ToastStack::MAX_RETAINED);
        assert!(
            stack.entries().iter().all(|t| t.kind == ToastKind::Error),
            "expired info toast should have been evicted before any live error"
        );
        case.render(
            "feedback/capacity_eviction_prefers_expired_over_oldest_live",
            [480.0, 400.0],
            |ui, t| {
                toast_overlay(ui.ctx(), t, &mut stack);
                if stack.is_empty() {
                    ui.label("No notifications");
                }
            },
        );
    });
}

/// `set_keyed` goes through the same capacity enforcement as `push`.
#[test]
fn set_keyed_is_bounded_under_hammering() {
    testing::steps(|case| {
        let mut stack = ToastStack::default();
        for i in 0..10_000 {
            stack.set_keyed(format!("key-{i}"), format!("status {i}"), ToastKind::Error);
        }
        assert!(stack.entries().len() <= ToastStack::MAX_RETAINED);
        case.render(
            "feedback/set_keyed_is_bounded_under_hammering",
            [480.0, 400.0],
            |ui, t| {
                toast_overlay(ui.ctx(), t, &mut stack);
                if stack.is_empty() {
                    ui.label("No notifications");
                }
            },
        );
    });
}

/// On native the toast stack's clock type is std's `Instant`, so a caller that
/// holds a `std::time::Instant` keeps compiling against the public signatures.
#[test]
fn the_expiry_api_takes_and_returns_the_std_instant_on_native() {
    let mut stack = ToastStack::default();
    stack.push_action_line("k", "line", ToastKind::Info, "Undo", "t");
    let now: std::time::Instant = std::time::Instant::now();
    stack.set_expiry(0, Some(now));
    let until: Option<std::time::Instant> = stack.entries()[0].until();
    assert_eq!(until, Some(now));
    let cooldowns: &mut std::collections::HashMap<String, std::time::Instant> = stack.cooldowns();
    cooldowns.insert("k".into(), now);
    assert_eq!(stack.cooldowns().get("k"), Some(&now));
    stack.set_clock(now);
}
