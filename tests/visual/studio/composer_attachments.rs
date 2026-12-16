//! The composer with attachments and an attach button.
#![allow(unused_must_use)]
use egui::accesskit::Role;
use egui_kittest::kittest::{NodeT, Queryable};
use tokito_ui::{studio::*, testing, Tokens};

type St = (ChatComposerState, Vec<String>);

fn composer(t: Tokens) -> impl FnMut(&mut egui::Ui, &mut St) {
    move |ui, (state, log): &mut St| match chat_composer(ui, &t, state, "Ask a question") {
        Some(ComposerAction::RemoveAttachment(id)) => {
            state.attachments.retain(|a| a.id != id);
            log.push(format!("remove {id}"));
        }
        Some(ComposerAction::AttachClicked) => log.push("attach".into()),
        Some(ComposerAction::Submit(s)) => log.push(format!("submit {s}")),
        _ => {}
    }
}

fn state() -> ChatComposerState {
    let mut s = ChatComposerState::default();
    s.attach_enabled = true;
    s.attachments = vec![
        ComposerAttachment::new(1, "bom.csv").description("CSV · 12 KB"),
        ComposerAttachment::new(2, "board.png")
            .state(AttachmentState::Uploading)
            .progress(Some(0.4)),
        ComposerAttachment::new(3, "notes.pdf")
            .state(AttachmentState::Error)
            .description("Too large"),
    ];
    s
}

#[test]
fn attachments_show_above_the_editor_and_remove_by_button() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size([560.0, 260.0])
            .build_ui_state(composer(t), (state(), Vec::new()));
        h.run_steps(4);
        h.get_by_role_and_label(Role::Button, "Attach file");
        h.get_by_role_and_label(Role::Group, "Attachments");
        assert!(h
            .get_by_label("board.png, Uploading")
            .accesskit_node()
            .is_busy());
        case.snapshot(&mut h, "studio/composer-attachments");
        h.get_by_role_and_label(Role::Button, "Attach file").click();
        h.get_by_role_and_label(Role::Button, "Remove bom.csv")
            .click();
        h.run_steps(3);
        assert_eq!(h.state().1, ["attach", "remove 1"]);
        assert!(h.query_by_label("bom.csv, CSV · 12 KB").is_none());
        case.snapshot(&mut h, "studio/composer-attachment-removed");
    });
}
