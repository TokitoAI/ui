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
            let mut h = open(case.tokens, status, false, false, 2);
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
