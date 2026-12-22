//! `chat_event_action`: a chat event row with one trailing action, asserted as geometry and
//! accessibility in both colour presets.
#![allow(unused_must_use)]
use egui::{vec2, Role};
use egui_kittest::kittest::{NodeT, Queryable};
use tokito_ui::{icons::ph, studio::*, testing, theme, Tokens};

const DIRECTIONS: [theme::Direction; 2] = [theme::Direction::Ltr, theme::Direction::Rtl];

/// Run `check` once with each colour preset, with motion reduced.
fn both(mut check: impl FnMut(Tokens)) {
    for mut t in [Tokens::dark(), Tokens::light()] {
        t.motion.reduced = true;
        check(t);
    }
}

fn close(a: f32, b: f32, tolerance: f32, what: &str) {
    assert!(
        (a - b).abs() <= tolerance,
        "{what}: {a} and {b} differ by more than {tolerance}"
    );
}

#[test]
fn the_action_row_names_its_line_and_its_button() {
    both(|t| {
        let mut h = testing::builder(t)
            .with_size(vec2(480.0, 60.0))
            .build_ui(move |ui| {
                chat_event_action(ui, &t, ph::WARNING_CIRCLE, "Connection lost.", "Retry");
            });
        h.run_steps(4);
        let line = h.get_by_role_and_label(Role::Label, "Connection lost.");
        let button = h.get_by_role_and_label(Role::Button, "Retry");
        let line_id = line.accesskit_node().locate().0;
        assert_eq!(button.accesskit_node().data().described_by(), &[line_id]);
    });
}

#[test]
fn the_action_follows_the_line_on_its_row() {
    both(|t| {
        for dir in DIRECTIONS {
            let mut h = testing::builder(t)
                .with_size(vec2(480.0, 60.0))
                .build_ui(move |ui| {
                    theme::set_direction(ui.ctx(), dir);
                    chat_event_action(ui, &t, ph::WARNING_CIRCLE, "Connection lost.", "Retry");
                });
            h.run_steps(4);
            let line = h
                .get_by_role_and_label(Role::Label, "Connection lost.")
                .rect();
            let button = h.get_by_role_and_label(Role::Button, "Retry").rect();
            let gap = if dir == theme::Direction::Rtl {
                line.left() - button.right()
            } else {
                button.left() - line.right()
            };
            close(gap, t.spacing.s3, 0.5, "the gap between line and action");
            assert!(
                (button.center().y - line.center().y).abs() <= t.spacing.s1,
                "the action is not on the line's row: {button:?} vs {line:?}"
            );
            assert!(button.width() < 120.0, "the action is too wide: {button:?}");
            assert!(
                button.height() <= t.sizes.control_xs + 0.5,
                "the action is too tall: {button:?}"
            );
        }
    });
}

#[test]
fn a_long_line_wraps_before_the_action() {
    both(|t| {
        let mut h = testing::builder(t)
            .with_size(vec2(240.0, 120.0))
            .build_ui(move |ui| {
                chat_event_action(
                    ui,
                    &t,
                    ph::WARNING_CIRCLE,
                    "Couldn't prepare a schematic change. Retry starts a new run.",
                    "Retry",
                );
            });
        h.run_steps(4);
        let line = h
            .get_by_role_and_label(
                Role::Label,
                "Couldn't prepare a schematic change. Retry starts a new run.",
            )
            .rect();
        let button = h.get_by_role_and_label(Role::Button, "Retry").rect();
        assert!(
            button.right() <= 240.5,
            "the action leaves the row: {button:?}"
        );
        assert!(
            line.height() > t.typography.label * 1.5,
            "the line did not wrap: {line:?}"
        );
    });
}

#[test]
fn clicking_the_action_returns_true() {
    both(|t| {
        let mut h = testing::builder(t)
            .with_size(vec2(480.0, 60.0))
            .build_ui_state(
                move |ui, count: &mut usize| {
                    if chat_event_action(ui, &t, ph::WARNING_CIRCLE, "Connection lost.", "Retry") {
                        *count += 1;
                    }
                },
                0usize,
            );
        h.run_steps(4);
        assert_eq!(*h.state(), 0);
        h.get_by_role_and_label(Role::Button, "Retry").click();
        h.run_steps(2);
        assert_eq!(*h.state(), 1);
    });
}

#[test]
fn the_action_row_keeps_the_event_text_column() {
    both(|t| {
        let mut h = testing::builder(t)
            .with_size(vec2(480.0, 100.0))
            .build_ui(move |ui| {
                chat_event(ui, &t, ph::CHECK, "Updated parts");
                chat_event_action(ui, &t, ph::WARNING_CIRCLE, "Connection lost.", "Retry");
            });
        h.run_steps(4);
        let plain = h.get_by_role_and_label(Role::Label, "Updated parts").rect();
        let action = h
            .get_by_role_and_label(Role::Label, "Connection lost.")
            .rect();
        close(plain.left(), action.left(), 0.5, "the text column");
    });
}
