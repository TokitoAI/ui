use tokito_ui::studio::*;
use tokito_ui::testing;
use tokito_ui::testing::painted_text;

use egui_kittest::kittest::Queryable;

#[test]
fn blocked_application_is_read_only_without_claiming_document_drift() {
    testing::steps(|case| {
        let palette = case.tokens;
        let mut harness = testing::builder(palette).build_ui_state(
            |ui, state: &mut SuggestionCardState| {
                let action = suggestion_card(
                    ui,
                    &palette,
                    "Proposed schematic edit",
                    SuggestionCardStatus::ApplyBlocked,
                    &[SuggestionOpRow {
                        summary: "Connect verified pins",
                        provenance_label: "",
                    }],
                    state,
                );
                assert!(!matches!(
                    action,
                    Some(SuggestionCardAction::ApplySelected)
                        | Some(SuggestionCardAction::DiscardAll)
                ));
            },
            SuggestionCardState::all_selected(1),
        );
        harness.run();
        harness.get_by_label("Connect verified pins");
        assert!(harness.query_by_label("Apply selected").is_none());
        assert!(harness.query_by_label("Discard all").is_none());
        assert!(harness
            .query_by_label("Stale — schematic changed")
            .is_none());
        assert!(painted_text(&harness)
            .iter()
            .any(|(label, ..)| label == "Apply blocked"));
        case.snapshot(
            &mut harness,
            "studio/blocked_application_is_read_only_without_claiming_document_drift",
        );
    });
}
