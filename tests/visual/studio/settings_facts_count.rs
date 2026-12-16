use tokito_ui::studio::*;
use tokito_ui::testing;
use tokito_ui::testing::inspect::*;

/// Facts count as a row of their card, so the row after them is not the
/// first row (it keeps its hairline).
#[test]
fn facts_count_as_a_row_of_their_card() {
    testing::steps(|case| {
        let palette = case.tokens;
        let t = palette;
        let mut card_id = None;

        let mut h = testing::builder(palette).build_ui(move |ui| {
            settings_card(ui, &t, |ui| {
                card_id = Some(ui.scope_id());
                settings_facts(ui, &t, &[Fact::new("A", "1")]);
                settings_row(
                    ui,
                    &t,
                    {
                        let mut options = SettingsRow::default();
                        options.label = "Row";
                        options
                    },
                    |_| {},
                );
            });
            let card = card_id.unwrap();
            let total = ui.data(|d| d.get_temp::<usize>(card_total_id(card)));
            assert_eq!(total, Some(2), "facts and the row");
        });
        for _ in 0..4 {
            h.step();
        }
        case.snapshot(&mut h, "studio/facts_count_as_a_row_of_their_card");
    });
}
