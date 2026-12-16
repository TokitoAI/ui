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

#[test]
fn composing_enter_confirms_text_before_submit() {
    use egui::{Event, ImeEvent, Key};
    for t in [tokito_ui::Tokens::dark(), tokito_ui::Tokens::light()] {
        let mut h = testing::builder(t)
            .with_size([430.0, 130.0])
            .build_ui_state(
                move |ui, (draft, sent): &mut (ChatComposerState, Vec<String>)| {
                    if let Some(ComposerAction::Submit(text)) =
                        chat_composer(ui, &t, draft, "Message")
                    {
                        sent.push(text);
                    }
                },
                (ChatComposerState::default(), Vec::<String>::new()),
            );
        h.run_steps(3);
        h.get_by_label("Message").focus();
        h.run_steps(2);
        testing::assert_snapshot(&mut h, "studio/ime-focused", &t);
        h.event(Event::Ime(ImeEvent::Preedit {
            text: "cafe".into(),
            active_range_chars: None,
        }));
        h.run_steps(2);
        assert!(tokito_ui::keyboard::composing(&h.ctx));
        assert_eq!(h.state().0.text, "cafe");
        assert!(h.get_by_label("Message").rect().top() >= 0.0);
        testing::assert_snapshot(&mut h, "studio/ime-preedit", &t);
        h.key_press(Key::Enter);
        h.run_steps(3);
        assert!(h.state().1.is_empty());
        assert!(!h.state().0.text.contains('\n'));
        testing::assert_snapshot(&mut h, "studio/ime-confirm", &t);
        h.event(Event::Ime(ImeEvent::Commit("café".into())));
        h.run_steps(3);
        assert_eq!(h.state().0.text, "café");
        assert!(!tokito_ui::keyboard::composing(&h.ctx));
        testing::assert_snapshot(&mut h, "studio/ime-committed", &t);
        h.key_press(Key::Enter);
        h.run_steps(3);
        assert_eq!(h.state().1, ["café"]);
        testing::assert_snapshot(&mut h, "studio/ime-submitted", &t);
    }
}
