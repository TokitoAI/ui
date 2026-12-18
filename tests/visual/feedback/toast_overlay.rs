use egui::{vec2, Ui};
use tokito_ui::{components::*, testing, theme, Tokens};

use egui_kittest::kittest::NodeT;
use egui_kittest::{kittest::Queryable, Harness};

struct ToastApp {
    stack: ToastStack,
    clicks: Vec<ToastActionClick>,
    rects: Vec<egui::Rect>,
}

impl eframe::App for ToastApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let tokens = theme::tokens(ui.ctx());
        tokito_ui::theme::apply(&ctx, &tokens);
        // The page under the toasts: a snapshot taken once they are gone shows
        // this page, not a blank canvas.
        ui.painter()
            .rect_filled(ui.max_rect(), 0.0, tokens.colors.background);
        ui.label("Page content");
        self.clicks
            .extend(toast_overlay(&ctx, &tokens, &mut self.stack));
        if let Some(r) = ctx.memory(|m| m.area_rect(egui::Id::unique("tokito_ui_toasts"))) {
            self.rects.push(r);
        }
    }
}

/// A stack on a pinned clock. Toast expiry otherwise reads the wall clock, and a slow
/// software-rendered frame on a busy machine would let the toast time out mid-test.
fn pinned_stack() -> ToastStack {
    let mut stack = ToastStack::default();
    stack.set_clock(std::time::Instant::now());
    stack
}

fn harness_with_action_toast(palette: Tokens) -> Harness<'static, ToastApp> {
    let mut stack = pinned_stack();
    stack.push_with_action(
        "Boards set to 25 to reach this price break — every line was re-priced for \
         the whole design.",
        ToastKind::Info,
        "Undo · back to 10",
        "undo:10",
    );
    harness_with_stack(palette, stack)
}

fn harness_with_stack(palette: Tokens, stack: ToastStack) -> Harness<'static, ToastApp> {
    testing::builder(palette)
        .with_size(vec2(1400.0, 900.0))
        .build_eframe(move |_| ToastApp {
            stack,
            clicks: Vec::new(),
            rects: Vec::new(),
        })
}

/// The action row used a bare
/// `right_to_left(Align::Center)` layout in the toast's vertical body,
/// which claimed the whole available height and centred the button in
/// it — a window-tall panel, its message clipped off the top, and an
/// anchored Area whose size fed back into its own position each frame.
/// An action toast must stay a compact card, fully on screen, and hold
/// still.
#[test]
fn action_toast_is_compact_on_screen_and_stable() {
    testing::steps(|case| {
        let palette = case.tokens;
        let mut harness = harness_with_action_toast(palette);
        for _ in 0..6 {
            harness.step();
        }
        let rects = harness.state().rects.clone();
        let last = *rects.last().expect("toast area painted");
        assert!(
            last.height() < 200.0,
            "action toast is {} px tall — should be a compact card ({rects:?})",
            last.height()
        );
        assert!(
            last.width() < 400.0,
            "action toast is {} px wide",
            last.width()
        );
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(1400.0, 900.0));
        assert!(
            screen.contains_rect(last),
            "toast {last:?} leaves the screen"
        );
        for pair in rects[rects.len() - 3..].windows(2) {
            assert_eq!(pair[0], pair[1], "toast area moves between frames");
        }
        case.snapshot(
            &mut harness,
            "feedback/action_toast_is_compact_on_screen_and_stable",
        );
    });
}

/// Clicking the action button reports its tag exactly once and
/// dismisses the toast.
#[test]
fn action_button_click_reports_its_tag_and_dismisses() {
    testing::steps(|case| {
        let palette = case.tokens;
        let mut harness = harness_with_action_toast(palette);
        for _ in 0..4 {
            harness.step();
        }
        case.snapshot(&mut harness, "feedback/action-toast");
        harness.get_by_label("Undo · back to 10").click();
        for _ in 0..3 {
            harness.step();
        }
        let clicks = &harness.state().clicks;
        assert_eq!(clicks.len(), 1, "expected one action click, got {clicks:?}");
        assert_eq!(clicks[0].action_tag, "undo:10");
        assert!(harness.state().stack.is_empty(), "toast not dismissed");
        assert!(
            harness.query_by_label("Undo · back to 10").is_none(),
            "the toast is gone"
        );
        testing::assert_all_visible(&harness, &["Page content"]);
        case.snapshot(
            &mut harness,
            "feedback/action_button_click_reports_its_tag_and_dismisses",
        );
    });
}

/// An "Undo" toast was a 120 px card (title row,
/// two-line message, its own button row) and a second change stacked
/// another. A line toast is one short row — message and button side by
/// side — that holds still, and replacing it keeps it one toast.
#[test]
fn a_line_toast_is_one_short_row_and_a_keyed_push_never_stacks() {
    testing::steps(|case| {
        let palette = case.tokens;
        let mut stack = pinned_stack();
        stack.push_action_line(
            "boards",
            "Boards 10 → 25 · all lines repriced",
            ToastKind::Info,
            "Undo",
            "undo:10",
        );
        let mut harness = harness_with_stack(palette, stack);
        harness.run_steps(6);
        let rects = harness.state().rects.clone();
        let last = *rects.last().expect("toast area painted");
        assert!(
            last.height() < 44.0,
            "line toast is {} px tall ({rects:?})",
            last.height()
        );
        assert!(
            last.width() < 460.0,
            "line toast is {} px wide",
            last.width()
        );
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(1400.0, 900.0));
        assert!(
            screen.contains_rect(last),
            "toast {last:?} leaves the screen"
        );
        for pair in rects[rects.len() - 3..].windows(2) {
            assert_eq!(pair[0], pair[1], "toast area moves between frames");
        }
        // Message and button share one row.
        let undo = harness.get_by_label("Undo").rect();
        let text = harness
            .get_all_by_label("Boards 10 → 25 · all lines repriced")
            .find(|n| n.accesskit_node().role() == egui::Role::Label)
            .expect("visible toast text")
            .rect();
        assert!(
            (undo.center().y - text.center().y).abs() < 2.0 && undo.left() > text.right(),
            "button {undo:?} isn't inline right of the message {text:?}"
        );

        case.snapshot(&mut harness, "feedback/undo-line-initial");
        // A second change while it shows replaces it: still one toast.
        harness.state_mut().stack.push_action_line(
            "boards",
            "Boards 10 → 50 · all lines repriced",
            ToastKind::Info,
            "Undo",
            "undo:10",
        );
        harness.run_steps(3);
        assert_eq!(harness.get_all_by_label("Undo").count(), 1);
        harness
            .get_all_by_label("Boards 10 → 50 · all lines repriced")
            .find(|n| n.accesskit_node().role() == egui::Role::Label)
            .expect("visible toast text");
        case.snapshot(&mut harness, "feedback/undo-line");
        harness.get_by_label("Undo").click();
        harness.run_steps(3);
        let clicks = &harness.state().clicks;
        assert_eq!(clicks.len(), 1);
        assert_eq!(clicks[0].action_tag, "undo:10");
        assert!(harness.state().stack.is_empty(), "Undo left the toast up");
        assert!(
            harness.query_by_label("Undo").is_none(),
            "the toast is gone"
        );
        testing::assert_all_visible(&harness, &["Page content"]);
        case.snapshot(
            &mut harness,
            "feedback/a_line_toast_is_one_short_row_and_a_keyed_push_never_stacks",
        );
    });
}
