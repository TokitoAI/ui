use tokito_ui::{components::*, testing};

#[test]
fn multiline_notes_keep_all_content_without_expanding_the_form_49() {
    testing::steps(|case| {
        let palette = case.tokens;
        let ctx = egui::Context::default();
        let mut value = (0..200)
            .map(|n| format!("Note {n}"))
            .collect::<Vec<_>>()
            .join("\n");
        let original = value.clone();
        let mut height = 0.0;
        let _ = testing::measure(&ctx, Default::default(), |ui| {
            let before = ui.cursor().min.y;
            text_input_with_rows(ui, &palette, "notes", &mut value, "Notes", 300.0, 4);
            height = ui.cursor().min.y - before;
        });
        assert_eq!(value, original);
        assert!(
            height > 34.0 && height < 160.0,
            "bounded four-row field: {height}"
        );
        case.render(
            "forms/multiline_notes_keep_all_content_without_expanding_the_form_49",
            [360.0, 160.0],
            |ui, t| {
                text_input_with_rows(ui, t, "notes", &mut value, "Notes", 300.0, 4);
            },
        );
    });
}
