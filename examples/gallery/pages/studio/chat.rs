//! The chat kit, and the chat pieces the kit leaves out.
use super::super::super::c;
use eframe::egui;
use tokito_ui::{icons, Tokens};

/// The chat kit: message, bubble, attachment, marker, trace, questionnaire,
/// the scroller, conversation rows and the tool rail, each with its variants.
/// Demo state lives in egui's memory so the page needs no fields.
pub(super) fn kit(ui: &mut egui::Ui, t: &Tokens) {
    use tokito_ui::studio::*;
    c::section_header(ui, t, "Chat kit", None);
    ui.add_space(t.spacing.s2_5);

    ui.label("Bubble: seven variants, either edge");
    for (i, v) in [
        BubbleVariant::Default,
        BubbleVariant::Secondary,
        BubbleVariant::Muted,
        BubbleVariant::Tinted,
        BubbleVariant::Outline,
        BubbleVariant::Ghost,
        BubbleVariant::Destructive,
    ]
    .into_iter()
    .enumerate()
    {
        let align = if i % 2 == 0 {
            MessageAlign::Start
        } else {
            MessageAlign::End
        };
        let _ = bubble(
            ui,
            t,
            ("kit-bubble", i),
            BubbleOptions::new().variant(v).align(align),
            |ui| ui.label(format!("{v:?}")),
        );
        ui.add_space(t.spacing.s1);
    }
    ui.add_space(t.spacing.s3);

    ui.label("Message: avatar, header, footer, group");
    let _ = message(
        ui,
        t,
        "kit-message",
        MessageOptions::new()
            .avatar(MessageAvatar::Role(BubbleKind::Assistant))
            .sender("Tokito")
            .header(|ui| {
                ui.label("Tokito");
            })
            .footer(|ui| {
                ui.label("Just now");
            }),
        |ui| {
            let _ = bubble(
                ui,
                t,
                "kit-message-bubble",
                BubbleOptions::new()
                    .variant(BubbleVariant::Secondary)
                    .reactions(
                        BubbleReactions::new()
                            .passive(icons::ph::THUMBS_UP)
                            .passive("+2"),
                    ),
                |ui| ui.label("A bubble with reactions anchored to its edge."),
            );
        },
    );
    ui.add_space(t.spacing.s4);

    ui.label("Attachment: states, sizes");
    ui.horizontal_wrapped(|ui| {
        for (i, state) in [
            AttachmentState::Uploading,
            AttachmentState::Processing,
            AttachmentState::Error,
            AttachmentState::Done,
        ]
        .into_iter()
        .enumerate()
        {
            let _ = attachment(
                ui,
                t,
                ("kit-attachment", i),
                AttachmentOptions::new("report.pdf")
                    .state(state)
                    .progress(Some(0.4))
                    .action(icons::ph::X, "Remove report.pdf"),
            );
        }
    });
    ui.add_space(t.spacing.s4);

    ui.label("Message group and bubble group: one sender, a tight gap");
    message_group(ui, t, "kit-message-group", |ui| {
        let _ = message(
            ui,
            t,
            "kit-group-1",
            MessageOptions::new().avatar(MessageAvatar::Spacer),
            |ui| {
                ui.label("First of two from the same sender");
            },
        );
        let _ = message(
            ui,
            t,
            "kit-group-2",
            MessageOptions::new().avatar(MessageAvatar::Role(BubbleKind::Assistant)),
            |ui| {
                ui.label("Second, with the avatar");
            },
        );
    });
    ui.add_space(t.spacing.s2);
    bubble_group(ui, t, "kit-bubble-group", 3, |group| {
        for n in 1..=3 {
            let _ = group.bubble(
                BubbleOptions::new().variant(BubbleVariant::Secondary),
                |ui| ui.label(format!("Bubble {n} of 3")),
            );
        }
    });
    ui.add_space(t.spacing.s4);

    ui.label("Attachment group: scrolls, fades at the edges, Left and Right to move");
    let _ = attachment_group(
        ui,
        t,
        "kit-attachment-group",
        "Attachments",
        AttachmentGroupMode::Passive,
        |ui| {
            for n in 0..8 {
                let _ = attachment(
                    ui,
                    t,
                    ("kit-group-file", n),
                    AttachmentOptions::new(&format!("file-{n}.pdf")).description("PDF"),
                );
            }
        },
    );
    ui.add_space(t.spacing.s4);

    ui.label("Marker and trace");
    let _ = marker(
        ui,
        t,
        "kit-marker",
        MarkerOptions::new("Checking the logs")
            .icon(MarkerIcon::Spinner)
            .status(true)
            .shimmer(true),
    );
    let _ = marker(
        ui,
        t,
        "kit-checkpoint",
        MarkerOptions::new("Checkpoint")
            .variant(MarkerVariant::Separator)
            .action("Restore", "Restore to this checkpoint"),
    );
    let _ = trace(ui, t, "kit-trace", |tr| {
        let _ = tr.line(TraceLine::new("Searched the catalog").icon(icons::ph::MAGNIFYING_GLASS));
        let _ = tr.line(
            TraceLine::new("Running the checks")
                .icon(icons::ph::GEAR)
                .status(TraceStatus::Running),
        );
        let _ = tr.collapsible(
            "kit-open",
            TraceLine::new("Checked 4 parts"),
            TraceOpen::Default(true),
            |ui| {
                ui.label("All four are in stock.");
            },
        );
    });
    ui.add_space(t.spacing.s4);

    ui.label("Questionnaire");
    let id = ui.make_persistent_id("kit-questionnaire");
    let mut state: QuestionnaireState = ui.data(|d| d.get_temp(id)).unwrap_or_default();
    let out = Questionnaire::new("kit-q")
        .shortcuts(QuestionnaireShortcuts::Letters)
        .item(
            QuestionnaireItem::new("scope", "Which files are in scope?")
                .required(true)
                .choice("one", "Component only")
                .choice("all", "The whole crate"),
        )
        .item(
            QuestionnaireItem::new("extra", "Anything else?")
                .input("Other instructions", "Type another answer…"),
        )
        .show(ui, t, &mut state);
    if out.submitted.is_some() {
        state.reset();
    }
    ui.data_mut(|d| d.insert_temp(id, state));
    ui.add_space(t.spacing.s4);

    ui.label("Message scroller");
    let _ = ui.allocate_ui(egui::vec2(ui.available_width().min(520.0), 180.0), |ui| {
        let _ = MessageScroller::new("kit-scroller")
            .auto_scroll(true)
            .show(ui, t, |rows| {
                for n in 0..30u32 {
                    let _ = rows.item(("row", n), n % 2 == 0, |ui| {
                        ui.label(format!("Message {n}"))
                    });
                }
            });
    });
    ui.add_space(t.spacing.s4);

    ui.label("Composer with attachments, and the AI rail");
    {
        let id = ui.make_persistent_id("kit-composer");
        let mut composer: ChatComposerState = ui.data(|d| d.get_temp(id)).unwrap_or_else(|| {
            let mut state = ChatComposerState::default();
            state.attach_enabled = true;
            state.attachments = vec![
                ComposerAttachment::new(1, "report.pdf").description("PDF · 2.4 MB"),
                ComposerAttachment::new(2, "data.csv")
                    .description("CSV")
                    .state(AttachmentState::Uploading),
            ];
            state
        });
        if let Some(ComposerAction::RemoveAttachment(n)) =
            chat_composer(ui, t, &mut composer, "Ask a question")
        {
            composer.attachments.retain(|a| a.id != n);
        }
        ui.data_mut(|d| d.insert_temp(id, composer));
    }
    ui.add_space(t.spacing.s4);

    ui.label("Suggestion card: busy while the host applies it");
    {
        let ops = [SuggestionOpRow::new(
            "Add a 100 nF decoupling capacitor",
            "",
        )];
        let mut card = SuggestionCardState::from_selected(vec![true]);
        let _ = suggestion_card_with(
            ui,
            t,
            "Suggested changes",
            SuggestionCardStatus::Pending,
            &ops,
            &mut card,
            SuggestionCardOptions::new().busy(true),
        );
    }
    ui.add_space(t.spacing.s4);

    ui.label("Dragging with the keyboard: Space picks up, Tab chooses a target, Space drops");
    {
        let _ = drag_source_named(ui, t, "kit-drag", "Bench supply", 1_u32, |ui| {
            ui.label("Bench supply (drag me, or focus and press Space)");
        });
        ui.add_space(t.spacing.s2);
        let (zone, _) = ui.allocate_exact_size(
            egui::vec2(ui.available_width().min(360.0), 56.0),
            egui::Sense::hover(),
        );
        ui.painter().text(
            zone.center(),
            egui::Align2::CENTER_CENTER,
            "Archive",
            egui::FontId::proportional(t.typography.label),
            t.colors.muted_foreground,
        );
        let dropped = drop_zone::<u32>(ui, t, "kit-zone", "Archive", zone, |_| true);
        if dropped.dropped.is_some() {
            ui.ctx().request_repaint();
        }
    }
    ui.add_space(t.spacing.s4);

    ui.label("Conversation sidebar, collapsed to its rail");
    let _ = conversation_sidebar_rail(ui, t, "kit-rail", ConversationSidebarOptions::new());
    ui.add_space(t.spacing.s4);

    ui.label("Conversations and tools");
    thread_list(ui, t, "kit-threads", "Conversations", |list| {
        let _ = list.row(
            ThreadRowOptions::new("Power budget")
                .preview("12 V rail")
                .selected(true),
        );
        let _ = list.row(
            ThreadRowOptions::new("Connectors")
                .preview("USB-C")
                .unread(true),
        );
        let _ = list.row(
            ThreadRowOptions::new("Running")
                .preview("Checking")
                .busy(true),
        );
    });
    cad_tool_rail(
        ui,
        t,
        "kit-tools",
        "Schematic tools",
        tokito_ui::keyboard::Axis::Horizontal,
        |rail| {
            for (name, key, glyph, selected) in [
                ("Select", "Q", icons::ph::CURSOR, true),
                ("Wire", "W", icons::ph::PEN_NIB, false),
            ] {
                let _ = rail.button(
                    CadToolButtonOptions::new(name)
                        .shortcut(key)
                        .selected(selected)
                        .variant(CadToolVariant::Outline),
                    c::paint_phosphor_glyph(glyph),
                );
            }
        },
    );
    ui.add_space(t.spacing.s5);
}

/// The chat pieces beside the kit: avatars, activity and event lines, the
/// user message, the anchored help button and the sidebar with its rows.
pub(super) fn more(ui: &mut egui::Ui, t: &Tokens) {
    use tokito_ui::studio::*;
    c::section_header(ui, t, "Chat lines", None);
    ui.add_space(t.spacing.s2_5);

    ui.label("Avatars");
    ui.horizontal(|ui| {
        let _ = chat_avatar(ui, t, BubbleKind::Assistant);
        let _ = chat_avatar(ui, t, BubbleKind::User);
    });
    ui.add_space(t.spacing.s2);

    ui.label("Activity, events and a user message");
    ui.scope(|ui| {
        ui.set_max_width(t.spacing.s8 * 14.0);
        chat_user_message(ui, t, "Add a 3.3 V regulator to the power block.");
        chat_activity(
            ui,
            t,
            "gallery_activity",
            "Reading the schematic",
            "U3, U4 and the 12 V rail",
        );
        chat_event(
            ui,
            t,
            icons::ph::MAGNIFYING_GLASS,
            "Checked 14 nets · 3 steps",
        );
        let _ = chat_event_action(
            ui,
            t,
            icons::ph::WARNING_CIRCLE,
            "Connection lost.",
            "Retry",
        );
        chat_live_event(ui, t, "Placing the regulator", Some("47s"));
        chat_live_event(ui, t, "Routing the supply", None);
    });
    ui.add_space(t.spacing.s2);

    ui.label("Anchored help button (bottom right of the window)");
    super::with_state(ui, "anchored_help", |ui, on: &mut bool| {
        ui.checkbox(on, "Show");
        if *on {
            let _ = floating_help_button_anchored(ui.ctx(), t, "gallery_help_anchored");
        }
    });
    ui.add_space(t.spacing.s2);

    ui.label("Conversation sidebar with rows");
    let room = egui::vec2(t.spacing.s8 * 8.0, t.spacing.s8 * 7.0);
    ui.allocate_ui(room, |ui| {
        ui.set_min_size(room);
        let out = conversation_sidebar_with(
            ui,
            t,
            "gallery_sidebar",
            ConversationSidebarOptions::new().title("Designs"),
            |ui| {
                let _ = thread_row_with(
                    ui,
                    t,
                    "gallery_thread_open",
                    ThreadRowOptions::new("Power budget")
                        .preview("12 V rail, 3.3 V regulator")
                        .time("2m")
                        .selected(true),
                );
                let _ = thread_row_with(
                    ui,
                    t,
                    "gallery_thread_busy",
                    ThreadRowOptions::new("Sensor board")
                        .preview("Routing the supply")
                        .busy(true),
                );
                let _ = thread_row_with(
                    ui,
                    t,
                    "gallery_thread_unread",
                    ThreadRowOptions::new("Workshop")
                        .preview("New answer")
                        .time("1h")
                        .workshop(true)
                        .unread(true),
                );
            },
        );
        if let Some(action) = out.action {
            super::last_choice(ui, "sidebar", Some(format!("{action:?}")));
        }
        super::last_choice(ui, "sidebar", None);
    });
}
