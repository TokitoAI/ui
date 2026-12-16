use super::super::*;
impl Gallery {
    pub(crate) fn studio(&mut self, ui: &mut egui::Ui, t: &Tokens) {
        chat_kit(ui, t);
        // ---- chat shell preview ----
        c::section_header(ui, t, "Chat shell", None);
        ui.add_space(t.spacing.s2_5);

        // App header.
        // Header save status: the app owns the state; the widget only draws it.
        // Click it for the popover; its buttons step through the states.
        let states = [
            tokito_ui::studio::SaveStatusView::new(
                icons::ph::CLOUD_CHECK,
                Some("Saved"),
                tokito_ui::studio::SaveTone::Neutral,
                false,
            ),
            tokito_ui::studio::SaveStatusView::new(
                icons::ph::CLOUD_ARROW_UP,
                Some("Saving"),
                tokito_ui::studio::SaveTone::Neutral,
                true,
            ),
            tokito_ui::studio::SaveStatusView::new(
                icons::ph::CLOUD_SLASH,
                Some("Offline, your work is safe"),
                tokito_ui::studio::SaveTone::Neutral,
                false,
            ),
            tokito_ui::studio::SaveStatusView::new(
                icons::ph::CLOUD_WARNING,
                Some("A change wasn't added"),
                tokito_ui::studio::SaveTone::Attention,
                false,
            ),
            tokito_ui::studio::SaveStatusView::new(
                icons::ph::CLOUD_CHECK,
                None,
                tokito_ui::studio::SaveTone::Neutral,
                false,
            ),
        ];
        let view = states[self.save_state % states.len()];
        let header = tokito_ui::studio::studio_header(
            ui,
            t,
            &mut self.header_project_name,
            &mut self.header_editing,
            Some(&view),
            "gallery_account",
            &tokito_ui::studio::AccountSlot::SignedIn(tokito_ui::studio::AccountInfo::new(
                "Joel Libni",
                "joel@example.com",
                &[
                    tokito_ui::studio::AccountOrg::new("personal", "Personal", true)
                        .caption("Owner · Free"),
                    tokito_ui::studio::AccountOrg::new("acme", "Acme Robotics", false)
                        .caption("Admin · Pro"),
                    tokito_ui::studio::AccountOrg::new("lab", "Lab bench", false)
                        .caption("Member · Team"),
                ],
            )),
        );
        if let Some(trigger) = &header.status_response {
            c::popover(trigger, "gallery_save_status", 220.0, |ui| {
                if c::text_button(
                    ui,
                    t,
                    c::ButtonKind::Secondary,
                    "Next state",
                    t.sizes.control_sm,
                )
                .clicked()
                {
                    self.save_state += 1;
                }
            });
        }
        ui.add_space(t.spacing.half);

        // Top tab bar.
        let tabs = [
            c::TabItem::Tab {
                icon: icons::ph::CHAT_CIRCLE,
                label: "Chat",
            },
            c::TabItem::Tab {
                icon: icons::ph::FILE_TEXT,
                label: "Plan",
            },
            c::TabItem::Tab {
                icon: icons::ph::FOLDER,
                label: "Artifacts",
            },
            c::TabItem::Divider,
            c::TabItem::Tab {
                icon: icons::ph::TREE_STRUCTURE,
                label: "Schematic",
            },
            c::TabItem::Tab {
                icon: icons::ph::CPU,
                label: "PCB",
            },
            c::TabItem::Tab {
                icon: icons::ph::SHOPPING_CART,
                label: "BOM",
            },
            c::TabItem::Tab {
                icon: icons::ph::DATABASE,
                label: "Research",
            },
            c::TabItem::Tab {
                icon: icons::ph::DOWNLOAD_SIMPLE,
                label: "Export",
            },
        ];
        if let Some(i) = c::tab_bar(ui, t, "Workspace", &tabs, self.top_tab_selected) {
            self.top_tab_selected = i;
        }
        ui.add_space(t.spacing.s3_5);

        // Three-column chat surface mock — sidebar | history | rail.
        ui.horizontal_top(|ui| {
            // Sidebar.
            ui.allocate_ui_with_layout(
                egui::vec2(220.0, 260.0),
                egui::Layout::top_down(egui::Align::Min).with_cross_justify(true),
                |ui| {
                    tokito_ui::studio::conversation_sidebar(ui, t, |ui| {
                        tokito_ui::studio::thread_row(
                            ui,
                            t,
                            "Power supply",
                            "Let's switch the LDO to AMS1117…",
                            "2m",
                            true,
                            false,
                        );
                        tokito_ui::studio::thread_row(
                            ui,
                            t,
                            "USB-C subsystem",
                            "Add CC pull-downs and the…",
                            "3h",
                            false,
                            false,
                        );
                        tokito_ui::studio::thread_row(
                            ui,
                            t,
                            "Bootstrap caps",
                            "What size for the buck stage?",
                            "yesterday",
                            false,
                            false,
                        );
                        c::sidebar_divider(ui, t);
                        tokito_ui::studio::thread_row(
                            ui,
                            t,
                            "Workshop",
                            "Cross-design notes & one-offs",
                            "",
                            false,
                            true,
                        );
                    });
                },
            );
            ui.add_space(t.spacing.s3);

            // History column.
            ui.allocate_ui_with_layout(
                egui::vec2(380.0, 260.0),
                egui::Layout::top_down(egui::Align::Min).with_cross_justify(true),
                |ui| {
                    egui::Frame::new()
                        .fill(t.colors.background)
                        .inner_margin(egui::Margin::same((t.spacing.s2) as i8))
                        .show(ui, |ui| {
                            egui::ScrollArea::vertical()
                                .id_salt("gallery_chat_history")
                                .auto_shrink([false, false])
                                .max_height(180.0)
                                .show(ui, |ui| {
                                    tokito_ui::studio::chat_bubble(ui, t, tokito_ui::studio::BubbleKind::Assistant, |ui| {
                                        ui.label(
                                            egui::RichText::new(
                                                "Your Arduino shield design is ready! I've created a motor driver \
                                                 board with sensors and USB-C power. What would you like to adjust?",
                                            )
                                            .color(t.colors.foreground),
                                        );
                                    });
                                    ui.add_space(t.spacing.s2_5);
                                    tokito_ui::studio::chat_bubble(ui, t, tokito_ui::studio::BubbleKind::User, |ui| {
                                        ui.label(
                                            egui::RichText::new("Replace the buzzer with a louder one.")
                                                .color(t.colors.foreground),
                                        );
                                    });
                                    ui.add_space(t.spacing.s2_5);
                                    tokito_ui::studio::chat_bubble(ui, t, tokito_ui::studio::BubbleKind::Assistant, |ui| {
                                        ui.label(
                                            egui::RichText::new("Searching catalog… one moment.")
                                                .color(t.colors.foreground),
                                        );
                                    });
                                });
                            ui.add_space(t.spacing.s2);
                            tokito_ui::studio::chat_composer(
                                ui,
                                t,
                                &mut self.composer,
                                "Ask Tokito to modify your design…",
                            );
                        });
                },
            );
            ui.add_space(t.spacing.s3);

            // Rail.
            let rail_w = match self.rail_state {
                tokito_ui::studio::AiHelperRailState::Hidden => 0.0,
                tokito_ui::studio::AiHelperRailState::CollapsedGlyph => 44.0,
                tokito_ui::studio::AiHelperRailState::Expanded => 240.0,
                _ => 0.0,
            };
            if rail_w > 0.0 {
                ui.allocate_ui_with_layout(
                    egui::vec2(rail_w, 260.0),
                    egui::Layout::top_down(egui::Align::Min).with_cross_justify(true),
                    |ui| {
                        let suggestions = [
                            "Make the buzzer louder",
                            "Add a power LED indicator",
                            "Replace with lower cost parts",
                        ];
                        if let Some(action) = tokito_ui::studio::ai_helper_rail(
                            ui,
                            t,
                            self.rail_state,
                            &suggestions,
                            &mut self.rail_composer,
                        ) {
                            match action {
                                tokito_ui::studio::AiHelperRailAction::Collapse => {
                                    self.rail_state = tokito_ui::studio::AiHelperRailState::CollapsedGlyph;
                                }
                                tokito_ui::studio::AiHelperRailAction::Expand => {
                                    self.rail_state = tokito_ui::studio::AiHelperRailState::Expanded;
                                }
                                tokito_ui::studio::AiHelperRailAction::Close => {
                                    self.rail_state = tokito_ui::studio::AiHelperRailState::Hidden;
                                }
                                _ => {}
                            }
                        }
                    },
                );
            }
        });

        // Help button (floating bottom-right of the example window).
        let area_pos =
            ui.ctx().content_rect().right_bottom() - egui::vec2(t.spacing.s5, t.spacing.s5);
        egui::Area::new(egui::Id::unique("gallery_help"))
            .order(egui::Order::Foreground)
            .fixed_pos(area_pos - egui::vec2(t.spacing.s6, t.spacing.s6))
            .show(ui.ctx(), |ui| {
                tokito_ui::studio::floating_help_button(ui, t);
            });
    }
}

/// The chat kit: message, bubble, attachment, marker, trace, questionnaire,
/// the scroller, conversation rows and the tool rail, each with its variants.
/// Demo state lives in egui's memory so the page needs no fields.
fn chat_kit(ui: &mut egui::Ui, t: &Tokens) {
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
            AttachmentState::Idle,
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
