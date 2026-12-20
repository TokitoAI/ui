//! The message scroller: opening position, anchoring, following the live
//! edge, jumping, history, culling and keys.
#![allow(unused_must_use)]
use egui::accesskit::Role;
use egui::Key;
use egui_kittest::kittest::{NodeT, Queryable};
use tokito_ui::{studio::*, testing, Tokens};

struct Chat {
    rows: Vec<(u32, bool)>,
    extra_lines: u32,
    auto: bool,
    position: ScrollPosition,
    last: Option<MessageScrollerSummary>,
}

#[derive(Clone, Debug, Default)]
struct MessageScrollerSummary {
    can_start: bool,
    can_end: bool,
    following: bool,
    laid_out: usize,
    anchor: Option<egui::Id>,
    visible: usize,
}

fn chat(rows: u32, auto: bool, position: ScrollPosition) -> Chat {
    Chat {
        rows: (0..rows).map(|n| (n, n % 2 == 0)).collect(),
        extra_lines: 0,
        auto,
        position,
        last: None,
    }
}

fn show(t: Tokens) -> impl FnMut(&mut egui::Ui, &mut Chat) {
    move |ui, s: &mut Chat| {
        let out = MessageScroller::new("chat")
            .auto_scroll(s.auto)
            .default_scroll_position(s.position)
            .busy(s.extra_lines > 0)
            .show(ui, &t, |rows| {
                let n = s.rows.len();
                for (i, (id, anchor)) in s.rows.clone().into_iter().enumerate() {
                    rows.item(("m", id), anchor, |ui| {
                        ui.label(format!("Message {id}: a line of the transcript."));
                        if i + 1 == n {
                            for l in 0..s.extra_lines {
                                ui.label(format!("streamed line {l}"));
                            }
                        }
                    });
                }
            });
        s.last = Some(MessageScrollerSummary {
            can_start: out.can_scroll_start,
            can_end: out.can_scroll_end,
            following: out.following,
            laid_out: out.laid_out,
            anchor: out.current_anchor,
            visible: out.visible.len(),
        });
    }
}

fn harness(t: Tokens, s: Chat) -> egui_kittest::Harness<'static, Chat> {
    testing::builder(t)
        .with_size([420.0, 260.0])
        .build_ui_state(show(t), s)
}

#[test]
fn opens_at_the_end_with_a_jump_button_after_scrolling_up() {
    testing::steps(|case| {
        let mut h = harness(case.tokens, chat(40, false, ScrollPosition::End));
        h.run_steps(6);
        let s = h.state().last.clone().unwrap();
        assert!(
            s.can_start && !s.can_end,
            "opens at the newest message: {s:?}"
        );
        assert!(
            h.query_by_label("Jump to latest").is_none(),
            "no jump button at the live edge"
        );
        assert_eq!(
            h.get_by_role(Role::Log).accesskit_node().data().live(),
            Some(egui::accesskit::Live::Polite)
        );
        h.get_by_role_and_label(Role::Region, "Messages");
        case.snapshot(&mut h, "studio/scroller-open-end");
        h.key_press(Key::Home);
        h.get_by_role_and_label(Role::Region, "Messages").focus();
        h.run_steps(2);
        h.key_press(Key::Home);
        h.run_steps(6);
        let s = h.state().last.clone().unwrap();
        assert!(!s.can_start && s.can_end, "Home goes to the start: {s:?}");
        h.get_by_label("Jump to latest");
        case.snapshot(&mut h, "studio/scroller-at-start-with-jump");
        h.get_by_label("Jump to latest").click();
        h.run_steps(6);
        assert!(
            !h.state().last.clone().unwrap().can_end,
            "the button returns to the newest message"
        );
        case.snapshot(&mut h, "studio/scroller-jumped-to-latest");
    });
}

#[test]
fn opens_at_start_and_last_anchor() {
    testing::steps(|case| {
        let mut h = harness(case.tokens, chat(40, false, ScrollPosition::Start));
        h.run_steps(6);
        assert!(!h.state().last.clone().unwrap().can_start);
        case.snapshot(&mut h, "studio/scroller-open-start");
        let mut h = harness(case.tokens, chat(40, false, ScrollPosition::LastAnchor));
        h.run_steps(6);
        let s = h.state().last.clone().unwrap();
        assert!(s.can_start);
        assert!(
            s.anchor.is_some(),
            "the last anchored turn is the current one"
        );
        case.snapshot(&mut h, "studio/scroller-open-last-anchor");
    });
}

#[test]
fn following_keeps_the_end_in_view_until_the_reader_scrolls_away() {
    testing::steps(|case| {
        let mut h = harness(case.tokens, chat(30, true, ScrollPosition::End));
        h.run_steps(6);
        assert!(h.state().last.clone().unwrap().following);
        h.state_mut().extra_lines = 6;
        h.run_steps(8);
        let s = h.state().last.clone().unwrap();
        assert!(
            !s.can_end && s.following,
            "streamed lines stay in view: {s:?}"
        );
        h.get_by_label("streamed line 5");
        case.snapshot(&mut h, "studio/scroller-following-stream");
        h.hover_at(egui::pos2(100.0, 100.0));
        h.run_steps(1);
        h.event(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, 120.0),
            modifiers: Default::default(),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Wheel,
        });
        h.run_steps(4);
        let s = h.state().last.clone().unwrap();
        assert!(
            !s.following && s.can_end,
            "a wheel scroll releases following: {s:?}"
        );
        h.state_mut().extra_lines = 12;
        h.run_steps(8);
        assert!(
            h.state().last.clone().unwrap().can_end,
            "new lines do not pull the reader back"
        );
        case.snapshot(&mut h, "studio/scroller-released");
    });
}

#[test]
fn a_new_turn_anchors_near_the_top_and_a_far_row_is_culled() {
    testing::steps(|case| {
        let mut h = harness(case.tokens, chat(60, true, ScrollPosition::End));
        h.run_steps(8);
        let total = 60;
        let laid_out = h.state().last.clone().unwrap().laid_out;
        assert!(
            laid_out < total,
            "rows far from the viewport are culled ({laid_out} of {total})"
        );
        h.state_mut().rows.push((1000, true));
        h.run_steps(8);
        h.get_by_label("Message 1000: a line of the transcript.");
        let s = h.state().last.clone().unwrap();
        // The new turn sits near the top of the viewport with a peek of the
        // row before it, not at the bottom where it was appended.
        let view = h.get_by_role_and_label(Role::Region, "Messages").rect();
        let top = h
            .get_by_label("Message 1000: a line of the transcript.")
            .rect()
            .top();
        assert!(
            top - view.top() < view.height() * 0.4,
            "the anchored turn is near the top: row at {top}, viewport {view:?}"
        );
        assert!(s.visible > 0, "rows are on screen");
        assert_eq!(
            s.anchor,
            Some(egui::Id::NULL.with(("m", 1000u32))),
            "the new turn is the current anchor"
        );
        case.snapshot(&mut h, "studio/scroller-anchored-turn");
    });
}

#[test]
fn scroll_to_message_and_prepended_history_keep_the_place() {
    testing::steps(|case| {
        let mut h = harness(case.tokens, chat(40, false, ScrollPosition::End));
        h.run_steps(6);
        assert!(MessageScroller::new("chat")
            .jump_button(false)
            .show_handle(&h.ctx)
            .scroll_to_message(("m", 12u32), ScrollToOptions::new()));
        h.run_steps(6);
        h.get_by_label("Message 12: a line of the transcript.");
        case.snapshot(&mut h, "studio/scroller-scrolled-to-message");
        assert!(!MessageScroller::new("chat")
            .show_handle(&h.ctx)
            .scroll_to_message(("m", 9999u32), ScrollToOptions::new()));
        let before = h
            .get_by_label("Message 12: a line of the transcript.")
            .rect()
            .top();
        for n in (100..110).rev() {
            h.state_mut().rows.insert(0, (n, false));
        }
        h.run_steps(8);
        let after = h
            .get_by_label("Message 12: a line of the transcript.")
            .rect()
            .top();
        assert!(
            (after - before).abs() < 2.0,
            "prepending keeps the reader's row: {before} -> {after}"
        );
        case.snapshot_same(
            &mut h,
            "studio/scroller-prepended",
            "prepended history keeps the reader on the same row, so the frame does not move",
        );
    });
}

trait ShowHandle {
    fn show_handle(self, ctx: &egui::Context) -> MessageScrollerHandle;
}
impl ShowHandle for MessageScroller<'_> {
    fn show_handle(self, ctx: &egui::Context) -> MessageScrollerHandle {
        MessageScroller::handle(ctx, "chat")
    }
}

#[test]
fn quiet_surfaces_keep_the_jump_button_edge() {
    for t in [Tokens::dark(), Tokens::light()] {
        let render = |p: Tokens| {
            let mut h = harness(p, chat(40, false, ScrollPosition::Start));
            h.run_steps(6);
            let rect = h.get_by_label("Jump to latest").rect() * h.ctx.pixels_per_point();
            let image = h.render().unwrap();
            image::imageops::crop_imm(
                &image,
                rect.left() as u32,
                rect.top() as u32,
                rect.width() as u32,
                rect.height() as u32,
            )
            .to_image()
        };
        assert!(render(t) == render(t.with_quiet_surfaces()));
    }
}
