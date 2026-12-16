use egui_kittest::kittest::{NodeT, Queryable};
use tokito_ui::{icons::ph, studio::*, testing};
#[test]
fn transcript_activity_and_long_draft() {
    testing::snapshot(
        "studio/activity",
        egui::vec2(590.0, 410.0),
        |ui, t| {
            chat_event(ui, t, ph::CHECK, "Updated parts · 3 steps");
            chat_live_event(ui, t, "Checking availability", Some("47s"));
            let mut draft = ChatComposerState {
                text: "Power supply and voltage regulators\n".repeat(50),
                ..Default::default()
            };
            let before = ui.cursor().top();
            chat_composer(ui, t, &mut draft, "Ask a question");
            assert_eq!(draft.text.lines().count(), 50);
            assert!(
                ui.cursor().top() - before
                    <= chat_composer_card_height(CHAT_COMPOSER_EDITOR_MAX_H) + t.space_5
            );
        },
        |h, _| {
            h.get_by_label("Updated parts · 3 steps");
            assert!(h
                .get_by_label("Checking availability · 47s")
                .accesskit_node()
                .is_busy());
        },
    );
}
