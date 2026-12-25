//! The suggestion card: every status, partial selection, busy, and the
//! keyboard paths. Applying stays a button press.
#![allow(unused_must_use)]
use egui::accesskit::Role;
use egui::Key;
use egui_kittest::kittest::{NodeT, Queryable};
use tokito_ui::{studio::*, testing, Tokens};

type St = (SuggestionCardState, Vec<String>);

fn card(
    t: Tokens,
    status: SuggestionCardStatus,
    busy: bool,
    mixed: bool,
) -> impl FnMut(&mut egui::Ui, &mut St) {
    move |ui, (state, log): &mut St| {
        let ops = if mixed {
            vec![
                SuggestionOpRow::new("Add U3 (LM2596) at (120, 140)", "BOM"),
                SuggestionOpRow::new("Connect U3.VIN to +12V", "ERC fix"),
                SuggestionOpRow::new("Add C7 100 nF", "BOM"),
            ]
        } else {
            vec![
                SuggestionOpRow::new("Add U3 (LM2596) at (120, 140)", "BOM"),
                SuggestionOpRow::new("Add C7 100 nF", "BOM"),
            ]
        };
        let action = suggestion_card_with(
            ui,
            &t,
            "Add a buck regulator",
            status.clone(),
            &ops,
            state,
            SuggestionCardOptions::new().busy(busy),
        );
        match action {
            Some(SuggestionCardAction::ApplySelected) => log.push("apply".into()),
            Some(SuggestionCardAction::DiscardAll) => log.push("discard".into()),
            Some(SuggestionCardAction::HoverOp(i)) => log.push(format!("hover {i:?}")),
            _ => {}
        }
    }
}

fn open(
    t: Tokens,
    status: SuggestionCardStatus,
    busy: bool,
    mixed: bool,
    n: usize,
) -> egui_kittest::Harness<'static, St> {
    testing::builder(t)
        .with_size([480.0, 300.0])
        .build_ui_state(
            card(t, status, busy, mixed),
            (SuggestionCardState::all_selected(n), Vec::new()),
        )
}

#[test]
fn every_status_renders_and_only_pending_offers_buttons() {
    testing::steps(|case| {
        for (name, status) in [
            ("pending", SuggestionCardStatus::Pending),
            ("applied", SuggestionCardStatus::AppliedAll),
            (
                "partial",
                SuggestionCardStatus::AppliedPartial {
                    applied: 1,
                    total: 2,
                },
            ),
            ("discarded", SuggestionCardStatus::Discarded),
            ("stale", SuggestionCardStatus::StaleRejected),
            ("blocked", SuggestionCardStatus::ApplyBlocked),
        ] {
            let pending = matches!(status, SuggestionCardStatus::Pending);
            let partial = matches!(status, SuggestionCardStatus::AppliedPartial { .. });
            let mut h = open(case.tokens, status, false, false, 2);
            if partial {
                // One of two applied: the first row gets the check, the second is dimmed.
                h.state_mut().0 = SuggestionCardState::from_selected(vec![true, false]);
            }
            h.run_steps(3);
            h.get_by_role_and_label(Role::Group, "Add a buck regulator");
            h.get_by_role_and_label(Role::List, "Proposed changes");
            assert_eq!(
                h.query_by_label("Apply selected").is_some(),
                pending,
                "{name}"
            );
            case.snapshot(&mut h, &format!("studio/suggestion-{name}"));
        }
    });
}

#[test]
fn partial_selection_mixed_badges_and_busy() {
    testing::steps(|case| {
        let mut h = open(case.tokens, SuggestionCardStatus::Pending, false, true, 3);
        h.run_steps(3);
        h.get_by_role_and_label(Role::CheckBox, "Select Connect U3.VIN to +12V")
            .click();
        h.run_steps(2);
        assert_eq!(h.state().0.op_selected, [true, false, true]);
        h.get_by_label("Apply selected (2 of 3)");
        case.snapshot(&mut h, "studio/suggestion-partial-selection");
        let mut b = open(case.tokens, SuggestionCardStatus::Pending, true, false, 2);
        b.run_steps(3);
        let group = b.get_by_role_and_label(Role::Group, "Add a buck regulator");
        assert!(group.accesskit_node().is_busy());
        case.snapshot(&mut b, "studio/suggestion-busy");
        let mut none = open(case.tokens, SuggestionCardStatus::Pending, false, false, 2);
        none.run_steps(3);
        none.get_by_role_and_label(Role::CheckBox, "Select Add U3 (LM2596) at (120, 140)")
            .click();
        none.get_by_role_and_label(Role::CheckBox, "Select Add C7 100 nF")
            .click();
        none.run_steps(3);
        assert!(none
            .get_by_label("Apply selected")
            .accesskit_node()
            .is_disabled());
        case.snapshot(&mut none, "studio/suggestion-none-selected");
    });
}

#[test]
fn focus_reports_the_row_and_no_key_applies_the_batch() {
    testing::steps(|case| {
        let mut h = open(case.tokens, SuggestionCardStatus::Pending, false, false, 2);
        h.run_steps(3);
        h.get_by_role_and_label(Role::CheckBox, "Select Add C7 100 nF")
            .focus();
        h.run_steps(3);
        assert!(
            h.state().1.contains(&"hover Some(1)".to_string()),
            "{:?}",
            h.state().1
        );
        case.snapshot(&mut h, "studio/suggestion-row-focused");
        h.key_press(Key::Enter);
        h.key_press(Key::Space);
        h.run_steps(3);
        assert!(
            !h.state().1.contains(&"apply".to_string()),
            "Enter and Space never apply the batch"
        );
        h.get_by_label("Apply selected").click();
        h.run_steps(3);
        assert!(h.state().1.contains(&"apply".to_string()));
    });
}

use testing::drawn_colour;

/// A read-only card has no checkboxes and its rows start under the title; a partial apply keeps
/// the checkbox's width.
#[test]
fn only_a_pending_card_draws_checkboxes() {
    for t in [Tokens::dark(), Tokens::light()] {
        let mut pending = open(t, SuggestionCardStatus::Pending, false, false, 2);
        pending.run_steps(3);
        assert_eq!(pending.query_all_by_role(Role::CheckBox).count(), 2);
        let mut busy = open(t, SuggestionCardStatus::Pending, true, false, 2);
        busy.run_steps(3);
        assert_eq!(
            busy.query_all_by_role(Role::CheckBox).count(),
            2,
            "a busy card still draws its disabled checkboxes"
        );
        let start = testing::text_span(&pending, "Add C7 100 nF").0;
        for status in [
            SuggestionCardStatus::AppliedAll,
            SuggestionCardStatus::AppliedPartial {
                applied: 1,
                total: 2,
            },
            SuggestionCardStatus::Discarded,
            SuggestionCardStatus::StaleRejected,
            SuggestionCardStatus::ApplyBlocked,
        ] {
            let mut h = open(t, status.clone(), false, false, 2);
            h.run_steps(3);
            assert_eq!(h.query_all_by_role(Role::CheckBox).count(), 0, "{status:?}");
            h.get_by_label("Add C7 100 nF");
            let at = testing::text_span(&h, "Add C7 100 nF").0;
            if matches!(status, SuggestionCardStatus::AppliedPartial { .. }) {
                assert!((at - start).abs() <= 1.0, "{status:?}: {at} vs {start}");
            } else {
                let title = testing::text_span(&h, "Add a buck regulator").0;
                assert!(
                    (at - title).abs() <= 1.0,
                    "{status:?}: row {at} vs title {title}"
                );
                assert!(at < start - 10.0, "{status:?}: row {at} vs pending {start}");
            }
        }
    }
}

/// In a right-to-left layout a read-only card's rows start under the title; a partial apply keeps
/// the checkbox's width.
#[test]
fn read_only_rows_line_up_in_rtl() {
    let text = "Add C7 100 nF";
    for t in [Tokens::dark(), Tokens::light()] {
        let right_edge = |status: SuggestionCardStatus| {
            let mut h = testing::builder(t)
                .with_size([480.0, 300.0])
                .build_ui_state(
                    move |ui, st: &mut St| {
                        tokito_ui::theme::set_direction(ui.ctx(), tokito_ui::theme::Direction::Rtl);
                        card(t, status.clone(), false, false)(ui, st)
                    },
                    (SuggestionCardState::all_selected(2), Vec::new()),
                );
            h.run_steps(3);
            (
                testing::text_span(&h, text),
                testing::text_span(&h, "Add a buck regulator"),
            )
        };
        let (pending, _) = right_edge(SuggestionCardStatus::Pending);
        assert!(
            pending.0 > 240.0,
            "RTL text starts on the right: {pending:?}"
        );
        for status in [
            SuggestionCardStatus::AppliedAll,
            SuggestionCardStatus::AppliedPartial {
                applied: 1,
                total: 2,
            },
            SuggestionCardStatus::Discarded,
            SuggestionCardStatus::StaleRejected,
            SuggestionCardStatus::ApplyBlocked,
        ] {
            let (read_only, title) = right_edge(status.clone());
            let want = if matches!(status, SuggestionCardStatus::AppliedPartial { .. }) {
                pending.1
            } else {
                title.1
            };
            assert!(
                (read_only.1 - want).abs() <= 1.0,
                "{status:?}: {read_only:?} vs {want}"
            );
        }
    }
}

/// After a partial apply, a row that did not apply is drawn quieter than one that did.
#[test]
fn partial_apply_dims_the_rows_that_did_not_apply() {
    for t in [Tokens::dark(), Tokens::light()] {
        let status = SuggestionCardStatus::AppliedPartial {
            applied: 1,
            total: 2,
        };
        let mut h = open(t, status, false, false, 2);
        h.state_mut().0.op_selected[1] = false;
        h.run_steps(3);
        let applied = drawn_colour(&h, "Add U3 (LM2596) at (120, 140)");
        let skipped = drawn_colour(&h, "Add C7 100 nF");
        assert_eq!(applied, t.colors.foreground);
        assert_eq!(skipped, t.colors.muted_foreground);
        assert_ne!(applied, skipped);
    }
}

/// The status pill is inked in its tone: warning once stale, info while pending.
#[test]
fn the_status_pill_is_drawn_in_its_tone() {
    for t in [Tokens::dark(), Tokens::light()] {
        let mut stale = open(t, SuggestionCardStatus::StaleRejected, false, false, 2);
        stale.run_steps(3);
        assert_eq!(
            drawn_colour(&stale, "Stale: schematic changed"),
            t.colors.warning
        );
        let mut pending = open(t, SuggestionCardStatus::Pending, false, false, 2);
        pending.run_steps(3);
        assert_eq!(
            drawn_colour(&pending, "Pending review"),
            t.colors.subtle_foreground
        );
    }
}

/// After a partial apply the rows that applied carry a check mark and an "Applied" description,
/// in every preset, so the state does not rest on colour alone.
#[test]
fn partial_apply_marks_applied_rows_without_colour() {
    for t in [
        Tokens::dark(),
        Tokens::light(),
        Tokens::high_contrast_dark(),
        Tokens::high_contrast_light(),
    ] {
        let status = SuggestionCardStatus::AppliedPartial {
            applied: 1,
            total: 2,
        };
        let mut h = open(t, status, false, false, 2);
        h.state_mut().0.op_selected[1] = false;
        h.run_steps(3);
        let glyph = tokito_ui::icons::ph::CHECK;
        let marks: Vec<_> = testing::painted_text(&h)
            .into_iter()
            .filter(|(text, ..)| text == glyph)
            .collect();
        assert_eq!(marks.len(), 1, "one applied row carries the glyph");
        assert_eq!(
            testing::painted_text_colour(&h, glyph),
            Some(t.colors.success)
        );
        let applied = h.get_by_label("Add U3 (LM2596) at (120, 140)");
        assert_eq!(
            applied.accesskit_node().data().description(),
            Some("Applied")
        );
        let skipped = h.get_by_label("Add C7 100 nF");
        assert_eq!(
            skipped.accesskit_node().data().description(),
            Some("Not applied")
        );
        // The mark sits before the summary, in the checkbox's place.
        let (_, summary_right) = testing::text_span(&h, "Add U3 (LM2596) at (120, 140)");
        let (mark_left, mark_right) = testing::text_span(&h, glyph);
        let summary_left = testing::text_span(&h, "Add U3 (LM2596) at (120, 140)").0;
        assert!(mark_right <= summary_left, "{mark_left}..{mark_right}");
        assert!(summary_right > summary_left);
    }
}

/// Only a partial apply dims rows: a discarded card with a mixed selection draws one colour.
#[test]
fn only_a_partial_apply_dims_rows() {
    for t in [Tokens::dark(), Tokens::light()] {
        for status in [
            SuggestionCardStatus::AppliedAll,
            SuggestionCardStatus::Discarded,
            SuggestionCardStatus::StaleRejected,
            SuggestionCardStatus::ApplyBlocked,
        ] {
            let mut h = open(t, status.clone(), false, false, 2);
            h.state_mut().0.op_selected[1] = false;
            h.run_steps(3);
            let first = drawn_colour(&h, "Add U3 (LM2596) at (120, 140)");
            let second = drawn_colour(&h, "Add C7 100 nF");
            assert_eq!(first, t.colors.foreground, "{status:?}");
            assert_eq!(second, t.colors.foreground, "{status:?}");
        }
    }
}

/// On a narrow card the title is cut before the status badge, never under it.
#[test]
fn a_narrow_card_cuts_the_title_before_the_badge() {
    let t = Tokens::dark();
    let mut h = testing::builder(t)
        .with_size([240.0, 300.0])
        .build_ui_state(
            card(t, SuggestionCardStatus::StaleRejected, false, false),
            (SuggestionCardState::all_selected(2), Vec::new()),
        );
    h.run_steps(3);
    // `galley.text()` is the whole title even when it is cut, so measure it.
    let (_, cut_end) = testing::text_span(&h, "Add a buck regulator");
    let badge = h.get_by_label("Stale: schematic changed").rect();
    assert!(
        cut_end <= badge.left() + 0.5,
        "the title ends before the badge: {cut_end} > {}",
        badge.left()
    );

    // A wide card shows the whole title, wider than the cut one.
    let mut wide = open(t, SuggestionCardStatus::StaleRejected, false, false, 2);
    wide.run_steps(3);
    let (left, right) = testing::text_span(&wide, "Add a buck regulator");
    let (cut_left, _) = testing::text_span(&h, "Add a buck regulator");
    assert!(
        cut_end - cut_left < right - left - 1.0,
        "the narrow title is cut: {} vs {}",
        cut_end - cut_left,
        right - left
    );
}
