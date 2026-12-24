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
            let mut draft = ChatComposerState::default();
            draft.text = "Power supply and voltage regulators\n".repeat(50);
            let before = ui.cursor().top();
            chat_composer(ui, t, &mut draft, "Ask a question");
            assert_eq!(draft.text.lines().count(), 50);
            assert!(
                ui.cursor().top() - before
                    <= chat_composer_card_height(t, t.studio.chat_composer_editor_max_height)
                        + t.spacing.s5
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
    testing::steps(|case| {
        let t = case.tokens;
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
        case.snapshot(&mut h, "studio/ime-focused");
        h.event(Event::Ime(ImeEvent::Preedit {
            text: "cafe".into(),
            active_range_chars: None,
        }));
        h.run_steps(2);
        assert!(tokito_ui::keyboard::composing(&h.ctx));
        assert_eq!(h.state().0.text, "cafe");
        assert!(h.get_by_label("Message").rect().top() >= 0.0);
        case.snapshot(&mut h, "studio/ime-preedit");
        h.key_press(Key::Enter);
        h.run_steps(3);
        assert!(h.state().1.is_empty());
        assert!(!h.state().0.text.contains('\n'));
        case.snapshot_same(
            &mut h,
            "studio/ime-confirm",
            "Enter while composing confirms the text only inside the input method, so the frame does not change",
        );
        h.event(Event::Ime(ImeEvent::Commit("café".into())));
        h.run_steps(3);
        assert_eq!(h.state().0.text, "café");
        assert!(!tokito_ui::keyboard::composing(&h.ctx));
        case.snapshot(&mut h, "studio/ime-committed");
        h.key_press(Key::Enter);
        h.run_steps(3);
        assert_eq!(h.state().1, ["café"]);
        case.snapshot(&mut h, "studio/ime-submitted");
    });
}

#[path = "studio/chat_composer.rs"]
mod chat_composer;

#[path = "studio/settings_facts_count.rs"]
mod settings_facts_count;

#[path = "studio/billing_visual.rs"]
mod billing_visual;

#[path = "studio/browser.rs"]
mod browser;

#[path = "studio/short_status_label.rs"]
mod short_status_label;

#[path = "studio/billing.rs"]
mod billing;

#[path = "studio/settings.rs"]
mod settings;

#[path = "studio/account_views.rs"]
mod account_views;

#[path = "studio/notices.rs"]
mod notices;

#[path = "studio/billing_interaction.rs"]
mod billing_interaction;

#[path = "studio/save_status.rs"]
mod save_status;

#[path = "studio/blocked_suggestion.rs"]
mod blocked_suggestion;

#[path = "studio/plan_icon.rs"]
mod plan_icon;

#[path = "studio/account.rs"]
mod account;

#[path = "studio/org_switcher.rs"]
mod org_switcher;

#[path = "studio/inline_gate.rs"]
mod inline_gate;

#[path = "studio/chat_kit.rs"]
mod chat_kit;

#[path = "studio/chat_event_action.rs"]
mod chat_event_action;

#[path = "studio/questionnaire.rs"]
mod questionnaire;

#[path = "studio/questionnaire_keys.rs"]
mod questionnaire_keys;

#[path = "studio/labels.rs"]
mod labels;

#[path = "studio/matrix_chat.rs"]
mod matrix_chat;

#[path = "studio/matrix_chrome.rs"]
mod matrix_chrome;

#[path = "studio/review_kit.rs"]
mod review_kit;

#[path = "studio/message_scroller.rs"]
mod message_scroller;

#[path = "studio/suggestion_card.rs"]
mod suggestion_card;

#[path = "studio/chat_chrome.rs"]
mod chat_chrome;

#[path = "studio/browser_keyboard.rs"]
mod browser_keyboard;

#[path = "studio/composer_attachments.rs"]
mod composer_attachments;

#[path = "studio/semantics.rs"]
mod semantics;

mod avatar_helpers;

#[path = "studio/tokens_wired.rs"]
mod tokens_wired;

#[path = "studio/direction.rs"]
mod direction;

#[path = "studio/polish.rs"]
mod polish;

#[path = "studio/history.rs"]
mod history;

#[path = "studio/presence_palette.rs"]
mod presence_palette;

#[path = "studio/presence.rs"]
mod presence;

#[path = "studio/presence_header.rs"]
mod presence_header;

#[path = "studio/canvas.rs"]
mod canvas;

#[path = "studio/account_presence.rs"]
mod account_presence;

#[cfg(feature = "splash")]
#[path = "studio/splash.rs"]
mod splash;
