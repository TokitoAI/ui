use egui::{pos2, vec2, Ui};
use tokito_ui::testing::inspect::*;
use tokito_ui::{components::*, testing, Tokens};

use egui_kittest::{
    kittest::{NodeT, Queryable},
    Harness,
};

fn stops(values: &[u64]) -> Vec<TierStop> {
    values
        .iter()
        .map(|&v| TierStop {
            value: v,
            label: v.to_string(),
            detail: format!("at {v}"),
        })
        .collect()
}

#[test]
fn log_position_maps_stops_to_the_ends_and_spaces_decades_evenly() {
    testing::steps(|case| {
        let palette = case.tokens;
        assert_eq!(tier_fraction(1, 1000, 1), 0.0);
        assert_eq!(tier_fraction(1, 1000, 1000), 1.0);
        assert!((tier_fraction(1, 1000, 10) - 1.0 / 3.0).abs() < 1e-6);
        assert!((tier_fraction(1, 1000, 100) - 2.0 / 3.0).abs() < 1e-6);
        // A value between two stops sits strictly between them.
        let (a, b, c) = (
            tier_fraction(1, 1000, 25),
            tier_fraction(1, 1000, 37),
            tier_fraction(1, 1000, 100),
        );
        assert!(a < b && b < c, "{a} {b} {c}");
        // Outside the span clamps; one stop sits mid-track; 0 reads as 1.
        assert_eq!(tier_fraction(10, 1000, 2), 0.0);
        assert_eq!(tier_fraction(10, 1000, 5000), 1.0);
        assert_eq!(tier_fraction(25, 25, 400), 0.5);
        assert_eq!(tier_fraction(0, 100, 0), 0.0);
        let mut h = harness(palette, &[1, 10, 25, 100, 250, 500, 1000], 25);
        h.run_steps(3);
        case.snapshot(
            &mut h,
            "forms/log_position_maps_stops_to_the_ends_and_spaces_decades_evenly",
        );
    });
}

#[test]
fn a_position_snaps_to_the_nearest_stop() {
    testing::steps(|case| {
        let palette = case.tokens;
        let xs = [0.0, 100.0, 140.0, 300.0];
        assert_eq!(nearest_tier(&xs, -20.0), Some(0));
        assert_eq!(nearest_tier(&xs, 49.0), Some(0));
        assert_eq!(nearest_tier(&xs, 51.0), Some(1));
        assert_eq!(nearest_tier(&xs, 121.0), Some(2));
        assert_eq!(nearest_tier(&xs, 1000.0), Some(3));
        // Exact tie: the lower stop.
        assert_eq!(nearest_tier(&xs, 50.0), Some(0));
        assert_eq!(nearest_tier(&[], 50.0), None);
        let mut h = harness(palette, &[1, 10, 25, 100, 250, 500, 1000], 25);
        h.run_steps(3);
        case.snapshot(&mut h, "forms/a_position_snaps_to_the_nearest_stop");
    });
}

#[test]
fn keyboard_steps_move_between_stops_from_on_and_off_stop_values() {
    testing::steps(|case| {
        let palette = case.tokens;
        let v = [1, 10, 25, 100, 1000];
        assert_eq!(tier_step(&v, 25, 1), Some(3));
        assert_eq!(tier_step(&v, 25, -1), Some(1));
        assert_eq!(tier_step(&v, 25, 2), Some(4));
        // Off a stop (Boards typed as 37): up is 100, down is 25.
        assert_eq!(tier_step(&v, 37, 1), Some(3));
        assert_eq!(tier_step(&v, 37, -1), Some(2));
        // Past the ends: stays put, or stops at the end.
        assert_eq!(tier_step(&v, 1000, 1), None);
        assert_eq!(tier_step(&v, 1, -1), None);
        assert_eq!(tier_step(&v, 100, 5), Some(4));
        // Below / above every stop.
        assert_eq!(tier_step(&[10, 100], 3, 1), Some(0));
        assert_eq!(tier_step(&[10, 100], 3000, -1), Some(1));
        let mut h = harness(palette, &[1, 10, 25, 100, 250, 500, 1000], 25);
        h.run_steps(3);
        case.snapshot(
            &mut h,
            "forms/keyboard_steps_move_between_stops_from_on_and_off_stop_values",
        );
    });
}

#[test]
fn tick_labels_never_overlap_and_priority_labels_always_show() {
    testing::steps(|case| {
        let palette = case.tokens;
        // Seven stops crammed into 120 px: 1, 10, 25, 100, 250, 500, 1k.
        let xs = [0.0, 40.0, 56.0, 80.0, 96.0, 108.0, 120.0];
        let widths = [6.0, 12.0, 12.0, 18.0, 18.0, 18.0, 14.0];
        let marked = 2;
        let out = place_tier_labels(&xs, &widths, &[marked, 0, 6], 0.0, 120.0, 6.0);
        assert!(out[marked].is_some() && out[0].is_some() && out[6].is_some());
        assert!(
            out.iter().any(Option::is_none),
            "nothing was skipped: {out:?}"
        );
        let spans: Vec<(f32, f32)> = out
            .iter()
            .zip(widths)
            .filter_map(|(c, w)| c.map(|c| (c - w / 2.0, c + w / 2.0)))
            .collect();
        for (i, a) in spans.iter().enumerate() {
            assert!(a.0 >= 0.0 && a.1 <= 120.0, "{a:?} leaves the track");
            for b in &spans[i + 1..] {
                assert!(a.1 + 6.0 <= b.0 || b.1 + 6.0 <= a.0, "{a:?} overlaps {b:?}");
            }
        }
        // Wide enough: every label shows, centred on its stop.
        let xs = [0.0, 100.0, 200.0];
        let out = place_tier_labels(&xs, &[10.0; 3], &[], 0.0, 200.0, 6.0);
        assert_eq!(out, vec![Some(5.0), Some(100.0), Some(195.0)]);
        let mut h = harness(palette, &[1, 10, 25, 100, 250, 500, 1000], 25);
        h.run_steps(3);
        case.snapshot(
            &mut h,
            "forms/tick_labels_never_overlap_and_priority_labels_always_show",
        );
    });
}

struct St {
    stops: Vec<TierStop>,
    current: u64,
    commits: Vec<usize>,
    previews: Vec<Option<usize>>,
    /// Escapes the host took — it closes on an unmodified Escape when
    /// nothing is focused, as the BOM's side sheet does.
    host_escapes: usize,
}

fn harness(palette: Tokens, values: &[u64], current: u64) -> Harness<'static, St> {
    testing::builder(palette)
        .with_size(vec2(520.0, 160.0))
        .build_ui_state(
            move |ui: &mut Ui, st: &mut St| {
                let t = palette;
                if ui.memory(|m| m.focused().is_none())
                    && ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape))
                {
                    st.host_escapes += 1;
                }
                let detail = format!("now {}", st.current);
                let r = tier_slider(
                    ui,
                    &t,
                    "test_tiers",
                    "Boards",
                    &st.stops,
                    st.current,
                    &detail,
                    st.stops.iter().rposition(|s| s.value <= st.current),
                );
                st.previews.push(r.preview);
                if let Some(i) = r.committed {
                    st.commits.push(i);
                    // As a caller would: the commit becomes `current`.
                    st.current = st.stops[i].value;
                }
            },
            St {
                stops: stops(values),
                current,
                commits: Vec::new(),
                previews: Vec::new(),
                host_escapes: 0,
            },
        )
}

/// Screen x of stop `i`, mirroring the slider's own layout: the track
/// is the widget's width inset by the thumb radius + 2 px each side.
fn stop_x(palette: Tokens, h: &Harness<'_, St>, i: usize) -> f32 {
    let rect = h.get_by_label("Boards").rect();
    let st = h.state();
    let (lo, hi) = (st.stops[0].value, st.stops.last().unwrap().value);
    let inset = palette.sizes.slider_thumb_radius + 2.0;
    egui::lerp(
        (rect.left() + inset)..=(rect.right() - inset),
        tier_fraction(lo, hi, st.stops[i].value),
    )
}

/// The slider's accessible numeric value — the value on show.
fn slider_value(h: &Harness<'_, St>) -> Option<f64> {
    h.get_by_label("Boards").accesskit_node().numeric_value()
}

fn track_y(palette: Tokens, h: &Harness<'_, St>) -> f32 {
    let rect = h.get_by_label("Boards").rect();
    rect.top() + palette.sizes.slider_thumb_radius + 2.0
}

#[test]
fn a_drag_previews_each_stop_but_commits_once_on_release() {
    testing::steps(|case| {
        let palette = case.tokens;
        let mut h = harness(palette, &[1, 10, 25, 100, 250, 500, 1000], 10);
        h.run_steps(2);
        case.snapshot(
            &mut h,
            "forms/a_drag_previews_each_stop_but_commits_once_on_release-1-rest",
        );
        let y = track_y(palette, &h);
        let start = pos2(stop_x(palette, &h, 1), y);
        h.hover_at(start);
        h.run_steps(1);
        case.snapshot(
            &mut h,
            "forms/a_drag_previews_each_stop_but_commits_once_on_release-2-hover",
        );
        h.drag_at(start);
        h.hover_at(pos2(stop_x(palette, &h, 2) + 3.0, y));
        h.run_steps(2);
        case.snapshot(
            &mut h,
            "forms/a_drag_previews_each_stop_but_commits_once_on_release-3-drag",
        );
        // Sweep right across several stops, a few frames each.
        for i in 2..=5 {
            let p = pos2(stop_x(palette, &h, i) + 3.0, y);
            h.hover_at(p);
            h.run_steps(3);
            assert_eq!(h.state().commits, Vec::<usize>::new(), "committed mid-drag");
            assert_eq!(
                *h.state().previews.last().unwrap(),
                Some(i),
                "preview at {i}"
            );
        }
        h.drop_at(pos2(stop_x(palette, &h, 5) + 3.0, y));
        h.run_steps(3);
        assert_eq!(h.state().commits, vec![5], "exactly one commit, on release");
        assert_eq!(h.state().current, 500);
        assert_eq!(*h.state().previews.last().unwrap(), None);
        case.snapshot(
            &mut h,
            "forms/a_drag_previews_each_stop_but_commits_once_on_release",
        );
    });
}

#[test]
fn a_click_on_a_stop_commits_it_and_the_current_stop_commits_nothing() {
    testing::steps(|case| {
        let palette = case.tokens;
        let mut h = harness(palette, &[1, 10, 25, 100], 10);
        h.run_steps(2);
        case.snapshot(
            &mut h,
            "forms/a_click_on_a_stop_commits_it_and_the_current_stop_commits_nothing-1-rest",
        );
        let y = track_y(palette, &h);
        let click = |h: &mut Harness<'_, St>, x: f32| {
            h.hover_at(pos2(x, y));
            h.event(egui::Event::PointerButton {
                pos: pos2(x, y),
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            });
            h.event(egui::Event::PointerButton {
                pos: pos2(x, y),
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            });
            h.run_steps(3);
        };
        let x = stop_x(palette, &h, 3) - 4.0;
        click(&mut h, x);
        assert_eq!(h.state().commits, vec![3]);
        let x = stop_x(palette, &h, 3);
        click(&mut h, x);
        assert_eq!(
            h.state().commits,
            vec![3],
            "re-clicking the current stop committed"
        );
        case.snapshot(
            &mut h,
            "forms/a_click_on_a_stop_commits_it_and_the_current_stop_commits_nothing",
        );
    });
}

/// Escape mid-drag cancels it: no commit on release. The slider holds
/// focus from the press, so a host that closes on Escape when nothing
/// is focused (the BOM inspector) leaves that Escape alone — egui ends
/// the drag itself on Escape, and a slider that never saw the key used
/// to commit on the resulting `drag_stopped`.
#[test]
fn escape_during_a_drag_cancels_it_and_stays_with_the_slider() {
    testing::steps(|case| {
        let palette = case.tokens;
        let mut h = harness(palette, &[1, 10, 25, 100], 1);
        h.run_steps(2);
        case.snapshot(
            &mut h,
            "forms/escape_during_a_drag_cancels_it_and_stays_with_the_slider-1-rest",
        );
        let y = track_y(palette, &h);
        let start = pos2(stop_x(palette, &h, 0), y);
        h.hover_at(start);
        h.drag_at(start);
        h.run_steps(2);
        case.snapshot(
            &mut h,
            "forms/escape_during_a_drag_cancels_it_and_stays_with_the_slider-2-drag",
        );
        h.hover_at(pos2(stop_x(palette, &h, 3), y));
        h.run_steps(2);
        case.snapshot(
            &mut h,
            "forms/escape_during_a_drag_cancels_it_and_stays_with_the_slider-3-hover",
        );
        assert_eq!(*h.state().previews.last().unwrap(), Some(3));
        h.key_press(egui::Key::Escape);
        h.run_steps(2);
        case.snapshot(
            &mut h,
            "forms/escape_during_a_drag_cancels_it_and_stays_with_the_slider-4-escape",
        );
        assert_eq!(h.state().host_escapes, 0, "the host took the drag's Escape");
        h.drop_at(pos2(stop_x(palette, &h, 3), y));
        h.run_steps(2);
        case.snapshot_same(
            &mut h,
            "forms/escape_during_a_drag_cancels_it_and_stays_with_the_slider-5-drop",
            "the drag was cancelled by Escape, so the release has nothing left to commit or move",
        );
        assert_eq!(h.state().commits, Vec::<usize>::new());
        assert_eq!(h.state().current, 1);
        // At rest, Escape is the host's again (one press blurs the slider
        // and reaches the host).
        h.key_press(egui::Key::Escape);
        h.run_steps(2);
        assert_eq!(h.state().host_escapes, 1);
        case.snapshot(
            &mut h,
            "forms/escape_during_a_drag_cancels_it_and_stays_with_the_slider",
        );
    });
}

#[test]
fn arrow_keys_step_between_stops_and_commit_when_focused() {
    testing::steps(|case| {
        let palette = case.tokens;
        // Boards typed as 37, between the 25 and 100 stops.
        let mut h = harness(palette, &[1, 10, 25, 100, 1000], 37);
        h.run_steps(2);
        case.snapshot(
            &mut h,
            "forms/arrow_keys_step_between_stops_and_commit_when_focused-1-rest",
        );
        // Not focused: arrows do nothing.
        h.key_press(egui::Key::ArrowRight);
        h.run_steps(2);
        case.snapshot_same(
            &mut h,
            "forms/arrow_keys_step_between_stops_and_commit_when_focused-2-arrowright",
            "the slider is not focused, so the arrow key changes nothing",
        );
        assert_eq!(h.state().commits, Vec::<usize>::new());

        h.get_by_label("Boards").focus();
        h.run_steps(2);
        case.snapshot(
            &mut h,
            "forms/arrow_keys_step_between_stops_and_commit_when_focused-3-focus",
        );
        assert!(
            h.get_by_label("Boards").is_focused(),
            "slider isn't focusable"
        );
        h.key_press(egui::Key::ArrowRight);
        h.run_steps(2);
        case.snapshot(
            &mut h,
            "forms/arrow_keys_step_between_stops_and_commit_when_focused-4-arrowright",
        );
        assert_eq!(h.state().commits, vec![3], "37 → up lands on 100");
        h.key_press(egui::Key::ArrowLeft);
        h.run_steps(2);
        case.snapshot(
            &mut h,
            "forms/arrow_keys_step_between_stops_and_commit_when_focused-5-arrowleft",
        );
        h.key_press(egui::Key::ArrowLeft);
        h.run_steps(2);
        case.snapshot(
            &mut h,
            "forms/arrow_keys_step_between_stops_and_commit_when_focused-6-arrowleft",
        );
        assert_eq!(h.state().commits, vec![3, 2, 1]);
        h.key_press(egui::Key::End);
        h.run_steps(2);
        case.snapshot(
            &mut h,
            "forms/arrow_keys_step_between_stops_and_commit_when_focused-7-end",
        );
        h.key_press(egui::Key::ArrowRight);
        h.run_steps(2);
        assert_eq!(
            h.state().commits,
            vec![3, 2, 1, 4],
            "stepping past the end moved"
        );
        assert!(
            h.get_by_label("Boards").is_focused(),
            "arrows moved focus away"
        );
        // The accessible value tracks the committed stop.
        assert_eq!(slider_value(&h), Some(1000.0));
        case.snapshot_same(
            &mut h,
            "forms/arrow_keys_step_between_stops_and_commit_when_focused",
            "the slider is already on the last stop, so another step right changes nothing",
        );
    });
}

#[test]
fn hovering_previews_the_nearest_stop_without_committing() {
    testing::steps(|case| {
        let palette = case.tokens;
        let mut h = harness(palette, &[1, 10, 100], 1);
        h.run_steps(2);
        case.snapshot(
            &mut h,
            "forms/hovering_previews_the_nearest_stop_without_committing-1-rest",
        );
        let y = track_y(palette, &h);
        h.hover_at(pos2(stop_x(palette, &h, 2) - 2.0, y));
        h.run_steps(2);
        case.snapshot(
            &mut h,
            "forms/hovering_previews_the_nearest_stop_without_committing-2-hover",
        );
        assert_eq!(*h.state().previews.last().unwrap(), Some(2));
        assert_eq!(h.state().commits, Vec::<usize>::new());
        assert_eq!(slider_value(&h), Some(100.0));
        h.remove_cursor();
        h.run_steps(2);
        assert_eq!(*h.state().previews.last().unwrap(), None);
        assert_eq!(slider_value(&h), Some(1.0));
        case.snapshot(
            &mut h,
            "forms/hovering_previews_the_nearest_stop_without_committing",
        );
    });
}

#[test]
fn a_single_stop_or_none_renders_without_panicking() {
    testing::steps(|case| {
        let palette = case.tokens;
        let mut h = harness(palette, &[25], 4);
        h.run_steps(2);
        let y = track_y(palette, &h);
        let x = stop_x(palette, &h, 0);
        h.hover_at(pos2(x, y));
        h.drag_at(pos2(x, y));
        h.drop_at(pos2(x, y));
        h.run_steps(2);
        assert_eq!(h.state().commits, vec![0]);

        case.snapshot(
            &mut h,
            "forms/a_single_stop_or_none_renders_without_panicking-1",
        );
        let mut h = harness(palette, &[], 4);
        h.run_steps(2);
        h.key_press(egui::Key::ArrowRight);
        h.run_steps(2);
        assert_eq!(h.state().commits, Vec::<usize>::new());
        case.snapshot(
            &mut h,
            "forms/a_single_stop_or_none_renders_without_panicking-2",
        );
    });
}

/// V34: the hover ghost on a stop is outlined in `border_strong`, so it shows on a light card.
#[test]
fn the_hover_ghost_has_a_visible_outline() {
    let palette = Tokens::light();
    let mut h = harness(palette, &[1, 10, 100], 1);
    h.run_steps(2);
    let y = track_y(palette, &h);
    h.hover_at(pos2(stop_x(palette, &h, 2) - 2.0, y));
    h.run_steps(2);
    let ghost_outline = {
        let mut found = false;
        testing::visit_shapes(h.output(), |shape| {
            if let egui::Shape::Circle(c) = shape {
                found |= c.stroke.color == palette.colors.border_strong
                    && (c.radius - palette.sizes.slider_thumb_radius).abs() < 1e-3
                    && (c.stroke.width - palette.sizes.stroke).abs() < 1e-3;
            }
        });
        found
    };
    assert!(ghost_outline, "no border_strong outline on the ghost thumb");
}
