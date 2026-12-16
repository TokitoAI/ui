use egui::vec2;
use std::time::Duration;
use tokito_ui::{components::*, testing};

use egui_kittest::kittest::NodeT;
use egui_kittest::kittest::Queryable;

const COOLDOWN: Duration = Duration::from_secs(30);

/// A re-push of a showing key updates it in place; it never stacks.
#[test]
fn a_showing_key_updates_in_place() {
    testing::steps(|case| {
        let mut stack = ToastStack::default();
        assert!(stack.set_keyed_with_cooldown("sync:a", "one", ToastKind::Warning, COOLDOWN));
        assert!(stack.set_keyed_with_cooldown("sync:a", "two", ToastKind::Error, COOLDOWN));
        assert_eq!(stack.count(), 1);
        assert_eq!(stack.entries()[0].message, "two");
        assert_eq!(stack.entries()[0].kind, ToastKind::Error);
        case.render(
            "feedback/a_showing_key_updates_in_place",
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

/// Dismissing a keyed toast silences its key for the cooldown; other
/// keys are unaffected.
#[test]
fn a_dismissed_key_cannot_reshow_within_its_cooldown() {
    testing::steps(|case| {
        let mut stack = ToastStack::default();
        stack.set_keyed_with_cooldown("k", "m", ToastKind::Warning, COOLDOWN);
        stack.clear_keyed("k");
        assert_eq!(stack.count(), 0);
        assert!(!stack.set_keyed_with_cooldown("k", "again", ToastKind::Warning, COOLDOWN));
        assert_eq!(stack.count(), 0, "the cooldown let a re-push through");
        assert!(stack.set_keyed_with_cooldown("other", "m", ToastKind::Warning, COOLDOWN));
        assert_eq!(stack.count(), 1);
        case.render(
            "feedback/a_dismissed_key_cannot_reshow_within_its_cooldown",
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

/// Once the cooldown has elapsed the key shows again.
#[test]
fn a_key_shows_again_after_its_cooldown() {
    testing::steps(|case| {
        let mut stack = ToastStack::default();
        stack.set_keyed_with_cooldown("k", "m", ToastKind::Warning, COOLDOWN);
        stack.clear_keyed("k");
        *stack.cooldowns().get_mut("k").expect("cooldown recorded") =
            std::time::Instant::now() - Duration::from_millis(1);
        assert!(stack.set_keyed_with_cooldown("k", "again", ToastKind::Warning, COOLDOWN));
        assert_eq!(stack.count(), 1);
        assert!(stack.cooldowns().is_empty(), "an elapsed cooldown lingered");
        case.render(
            "feedback/a_key_shows_again_after_its_cooldown",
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

/// The overlay's ✕ retires by id, the same path `clear_keyed` takes.
#[test]
fn retiring_a_toast_by_id_starts_the_cooldown() {
    testing::steps(|case| {
        let mut stack = ToastStack::default();
        stack.set_keyed_with_cooldown("k", "m", ToastKind::Warning, COOLDOWN);
        let id = stack.entries()[0].id();
        stack.dismiss(id);
        assert!(!stack.set_keyed_with_cooldown("k", "m", ToastKind::Warning, COOLDOWN));
        case.render(
            "feedback/retiring_a_toast_by_id_starts_the_cooldown",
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

/// A plain `set_keyed` has no cooldown, as before.
#[test]
fn set_keyed_has_no_cooldown() {
    testing::steps(|case| {
        let mut stack = ToastStack::default();
        stack.set_keyed("k", "m", ToastKind::Info);
        stack.clear_keyed("k");
        stack.set_keyed("k", "m", ToastKind::Info);
        assert_eq!(stack.count(), 1);
        case.render(
            "feedback/set_keyed_has_no_cooldown",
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

/// The cooldown table is bounded even when every key is distinct.
#[test]
fn the_cooldown_table_is_bounded() {
    testing::steps(|case| {
        let mut stack = ToastStack::default();
        for i in 0..1_000 {
            let key = format!("k{i}");
            stack.set_keyed_with_cooldown(key.clone(), "m", ToastKind::Warning, COOLDOWN);
            stack.clear_keyed(&key);
        }
        assert!(stack.cooldowns().len() <= ToastStack::MAX_RETAINED);
        case.render(
            "feedback/the_cooldown_table_is_bounded",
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

#[test]
fn count_helpers_see_keys_by_prefix() {
    testing::steps(|case| {
        let mut stack = ToastStack::default();
        stack.set_keyed("sync:a", "m", ToastKind::Warning);
        stack.set_keyed("sync:b", "m", ToastKind::Warning);
        stack.set_keyed("history:restore", "m", ToastKind::Info);
        stack.push_info("plain");
        assert_eq!(stack.count(), 4);
        assert_eq!(stack.count_for_prefix("sync:"), 2);
        assert_eq!(stack.count_for_prefix("nope:"), 0);
        case.render(
            "feedback/count_helpers_see_keys_by_prefix",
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

/// The card has no "Error"/"Warning" header: the message is the title.
#[test]
fn a_card_toast_shows_the_message_without_a_header_word() {
    testing::steps(|case| {
        let palette = case.tokens;
        let mut stack = ToastStack::default();
        stack.push_error("Couldn't save the part");
        stack.push_warning("Heads up");

        let mut h = testing::builder(palette)
            .with_size(vec2(800.0, 600.0))
            .build_ui_state(
                |ui, stack: &mut ToastStack| {
                    let t = palette;

                    toast_overlay(&ui.ctx().clone(), &t, stack);
                },
                stack,
            );
        h.run_steps(3);
        case.snapshot(
            &mut h,
            "feedback/a_card_toast_shows_the_message_without_a_header_word-1-rest",
        );
        h.get_all_by_label("Couldn't save the part")
            .find(|n| n.accesskit_node().role() == egui::Role::Label)
            .expect("visible toast text");
        h.get_all_by_label("Heads up")
            .find(|n| n.accesskit_node().role() == egui::Role::Label)
            .expect("visible toast text");
        // The ✕ stays flush right even for a one-word message: a click on
        // the card's top-right corner dismisses the top (newest) toast.
        let area = h
            .ctx
            .memory(|m| m.area_rect(egui::Id::unique("tokito_ui_toasts")))
            .expect("toast area");
        let pos = egui::pos2(area.right() - 12.0 - 10.0, area.top() + 10.0 + 10.0);
        h.hover_at(pos);
        h.run_steps(1);
        case.snapshot(
            &mut h,
            "feedback/a_card_toast_shows_the_message_without_a_header_word-2-hover",
        );
        for pressed in [true, false] {
            h.event(egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            });
            h.run_steps(1);
        }
        h.run_steps(2);
        assert!(
            h.query_all_by_label("Heads up")
                .find(|n| n.accesskit_node().role() == egui::Role::Label)
                .is_none(),
            "the ✕ was not at the card's right edge"
        );
        assert!(h
            .query_all_by_label("Couldn't save the part")
            .find(|n| n.accesskit_node().role() == egui::Role::Label)
            .is_some());
        for word in ["Error", "Warning", "Info", "Success"] {
            assert!(h.query_by_label(word).is_none(), "header word {word:?}");
        }
        case.snapshot(
            &mut h,
            "feedback/a_card_toast_shows_the_message_without_a_header_word",
        );
    });
}
