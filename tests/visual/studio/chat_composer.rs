use egui::{vec2, Sense};
use tokito_ui::studio::*;
use tokito_ui::testing;

#[test]
fn empty_composer_rests_at_min_editor_height() {
    testing::steps(|case| {
        let ctx = egui::Context::default();
        let mut h = 0.0;
        let _ = testing::measure(&ctx, Default::default(), |ui| {
            h = chat_composer_editor_height(ui, "", 480.0);
        });
        assert_eq!(h, CHAT_COMPOSER_EDITOR_MIN_H);
        case.render(
            "studio/empty_composer_rests_at_min_editor_height",
            [540.0, 290.0],
            |ui, t| {
                let mut state = {
                    let mut options = ChatComposerState::default();
                    options.text = String::new();
                    options
                };
                chat_composer(ui, t, &mut state, "Ask a question");
            },
        );
    });
}

#[test]
fn long_paste_grows_then_caps_instead_of_unbounded() {
    testing::steps(|case| {
        let ctx = egui::Context::default();
        let paste = (0..40)
            .map(|n| format!("Requirement line {n}: 3.3 V LDO SOT-23-5 AP2112-class with 0603 LED"))
            .collect::<Vec<_>>()
            .join("\n");
        let mut editor_h = 0.0;
        let mut card_h = 0.0;
        let _ = testing::measure(&ctx, Default::default(), |ui| {
            editor_h = chat_composer_editor_height(ui, &paste, 480.0);
            card_h = chat_composer_card_height(editor_h);
        });
        assert!(editor_h <= CHAT_COMPOSER_EDITOR_MAX_H + 0.5);
        assert!(editor_h >= CHAT_COMPOSER_EDITOR_MIN_H);
        assert!(card_h <= chat_composer_card_height(CHAT_COMPOSER_EDITOR_MAX_H) + 0.5);
        case.render(
            "studio/long_paste_grows_then_caps_instead_of_unbounded",
            [540.0, 290.0],
            |ui, t| {
                let mut state = {
                    let mut options = ChatComposerState::default();
                    options.text = paste.clone();
                    options
                };
                chat_composer(ui, t, &mut state, "Ask a question");
            },
        );
    });
}

#[test]
fn host_panel_reserve_for_long_paste_stays_within_grow_band() {
    testing::steps(|case| {
        let ctx = egui::Context::default();
        let paste = (0..50)
            .map(|n| format!("USB demo board line {n} with Schottky SOD-123 and 0603 LED"))
            .collect::<Vec<_>>()
            .join("\n");
        let mut reserved = 0.0;
        let _ = testing::measure(&ctx, Default::default(), |ui| {
            let editor = chat_composer_editor_height(ui, &paste, 640.0);
            reserved = chat_composer_card_height(editor);
            let (rect, _) = ui.allocate_exact_size(vec2(640.0, reserved), Sense::hover());
            assert!(rect.height() <= chat_composer_card_height(CHAT_COMPOSER_EDITOR_MAX_H) + 0.5);
        });
        assert!(reserved <= chat_composer_card_height(CHAT_COMPOSER_EDITOR_MAX_H) + 0.5);
        case.render(
            "studio/host_panel_reserve_for_long_paste_stays_within_grow_band",
            [540.0, 290.0],
            |ui, t| {
                let mut state = {
                    let mut options = ChatComposerState::default();
                    options.text = paste.clone();
                    options
                };
                chat_composer(ui, t, &mut state, "Ask a question");
            },
        );
    });
}
