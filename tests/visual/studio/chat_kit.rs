//! Message, bubble, marker, trace and attachment: every variant, size and
//! state, in both themes, with the accessibility assertions inside.
#![allow(unused_must_use)]
use egui::accesskit::Role;
use egui_kittest::kittest::{NodeT, Queryable};
use tokito_ui::{icons::ph, studio::*, testing};

fn variants() -> [BubbleVariant; 7] {
    [
        BubbleVariant::Default,
        BubbleVariant::Secondary,
        BubbleVariant::Muted,
        BubbleVariant::Tinted,
        BubbleVariant::Outline,
        BubbleVariant::Ghost,
        BubbleVariant::Destructive,
    ]
}

#[test]
fn bubble_variants_and_alignment() {
    testing::steps(|case| {
        case.render("studio/bubble-variants", [560.0, 760.0], |ui, t| {
            for (i, v) in variants().into_iter().enumerate() {
                for (j, align) in [MessageAlign::Start, MessageAlign::End]
                    .into_iter()
                    .enumerate()
                {
                    bubble(
                        ui,
                        t,
                        ("v", i, j),
                        BubbleOptions::new().variant(v).align(align),
                        |ui| ui.label(format!("{v:?} bubble, {align:?}")),
                    );
                    ui.add_space(t.spacing.s1);
                }
            }
        });
    });
}

#[test]
fn bubble_reactions_group_and_rtl() {
    testing::steps(|case| {
        case.render("studio/bubble-reactions", [560.0, 420.0], |ui, t| {
            for (i, (side, align)) in [
                (ReactionSide::Bottom, MessageAlign::End),
                (ReactionSide::Bottom, MessageAlign::Start),
                (ReactionSide::Top, MessageAlign::End),
                (ReactionSide::Top, MessageAlign::Start),
            ]
            .into_iter()
            .enumerate()
            {
                bubble(
                    ui,
                    t,
                    ("r", i),
                    BubbleOptions::new()
                        .variant(BubbleVariant::Secondary)
                        .reactions(
                            BubbleReactions::new()
                                .side(side)
                                .align(align)
                                .label("thumbs up, fire, and 8 more")
                                .passive(ph::THUMBS_UP)
                                .passive(ph::FIRE)
                                .passive("+8"),
                        ),
                    |ui| ui.label(format!("Reactions on the {side:?}, {align:?}")),
                );
                ui.add_space(t.spacing.s3);
            }
        });
        case.render("studio/bubble-group", [420.0, 220.0], |ui, t| {
            bubble_group(ui, t, "g", 3, |g| {
                for n in 0..3 {
                    g.bubble(
                        BubbleOptions::new().variant(BubbleVariant::Secondary),
                        |ui| ui.label(format!("Grouped bubble {}", n + 1)),
                    );
                }
            });
        });
        let mut t = case.tokens;
        t.motion.reduced = true;
        let mut h = testing::builder(t)
            .with_size([420.0, 260.0])
            .build_ui(move |ui| {
                tokito_ui::theme::set_direction(ui.ctx(), tokito_ui::theme::Direction::Rtl);
                bubble(
                    ui,
                    &t,
                    "rtl-start",
                    BubbleOptions::new().variant(BubbleVariant::Secondary),
                    |ui| ui.label("Start edge, mirrored"),
                );
                ui.add_space(t.spacing.s2);
                bubble(
                    ui,
                    &t,
                    "rtl-end",
                    BubbleOptions::new()
                        .variant(BubbleVariant::Tinted)
                        .align(MessageAlign::End),
                    |ui| ui.label("End edge, mirrored"),
                );
            });
        h.run_steps(3);
        testing::assert_all_visible(&h, &["Start edge, mirrored", "End edge, mirrored"]);
        let start = testing::text_span(&h, "Start edge, mirrored");
        let end = testing::text_span(&h, "End edge, mirrored");
        assert!(end.1 < start.0, "RTL bubbles must hug opposite edges");
        case.snapshot(&mut h, "studio/bubble-rtl");
        // The reactions row is one named image, not three glyphs.
        let mut h = testing::builder(case.tokens)
            .with_size([400.0, 160.0])
            .build_ui(move |ui| {
                bubble(
                    ui,
                    &case.tokens,
                    "named",
                    BubbleOptions::new().reactions(
                        BubbleReactions::new()
                            .label("thumbs up and fire")
                            .passive(ph::THUMBS_UP)
                            .passive(ph::FIRE),
                    ),
                    |ui| ui.label("Named reactions"),
                );
            });
        h.run_steps(3);
        assert_eq!(
            h.get_by_label("Reactions: thumbs up and fire")
                .accesskit_node()
                .role(),
            Role::List
        );
    });
}

#[test]
fn bubble_button_link_and_expandable() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size([420.0, 420.0])
            .build_ui_state(
                move |ui, (clicks, expanded): &mut (u32, Option<bool>)| {
                    let r = bubble(
                        ui,
                        &t,
                        "btn",
                        BubbleOptions::new()
                            .variant(BubbleVariant::Muted)
                            .button("Reply to this"),
                        |ui| ui.label("I forgot my password"),
                    );
                    if r.response.clicked() {
                        *clicks += 1;
                    }
                    ui.add_space(t.spacing.s2);
                    bubble(
                        ui,
                        &t,
                        "link",
                        BubbleOptions::new()
                            .variant(BubbleVariant::Tinted)
                            .link("https://example.com", "Open the guide"),
                        |ui| ui.label("Open the guide"),
                    );
                    ui.add_space(t.spacing.s2);
                    let r = bubble(
                        ui,
                        &t,
                        "long",
                        BubbleOptions::new()
                            .variant(BubbleVariant::Secondary)
                            .expandable(2),
                        |ui| {
                            for n in 1..=6 {
                                ui.label(format!("Line {n} of a long reply that can collapse."));
                            }
                        },
                    );
                    *expanded = r.expanded;
                },
                (0, None),
            );
        h.run_steps(3);
        assert_eq!(
            h.get_by_label("Reply to this").accesskit_node().role(),
            Role::Button
        );
        assert_eq!(
            h.get_by_label("Open the guide (opens in a new tab)")
                .accesskit_node()
                .role(),
            Role::Link
        );
        assert_eq!(h.state().1, Some(false));
        assert!(!h
            .get_by_label("Show more")
            .accesskit_node()
            .data()
            .is_expanded()
            .unwrap_or(false));
        case.snapshot(&mut h, "studio/bubble-interactive-collapsed");
        h.get_by_label("Reply to this").focus();
        h.run_steps(2);
        h.key_press(egui::Key::Enter);
        h.run_steps(2);
        assert_eq!(h.state().0, 1);
        case.snapshot(&mut h, "studio/bubble-button-activated");
        h.get_by_label("Show more").click();
        h.run_steps(3);
        assert_eq!(h.state().1, Some(true));
        assert!(h
            .get_by_label("Show less")
            .accesskit_node()
            .data()
            .is_expanded()
            .unwrap_or(false));
        testing::assert_all_visible(
            &h,
            &["Show less", "Line 6 of a long reply that can collapse."],
        );
        case.snapshot(&mut h, "studio/bubble-expanded");
    });
}

#[test]
fn message_alignment_avatar_header_footer_and_group() {
    testing::steps(|case| {
        case.render("studio/message-rows", [560.0, 440.0], |ui, t| {
            message(
                ui,
                t,
                "a",
                MessageOptions::new()
                    .avatar(MessageAvatar::Role(BubbleKind::Assistant))
                    .sender("Tokito")
                    .header(|ui| {
                        ui.label("Tokito");
                    })
                    .footer(|ui| {
                        ui.label("Delivered");
                    }),
                |ui| {
                    bubble(
                        ui,
                        t,
                        "a-b",
                        BubbleOptions::new().variant(BubbleVariant::Ghost),
                        |ui| ui.label("How can I help you today?"),
                    );
                },
            );
            ui.add_space(t.spacing.s3);
            message(
                ui,
                t,
                "b",
                MessageOptions::new()
                    .align(MessageAlign::End)
                    .avatar(MessageAvatar::Role(BubbleKind::User))
                    .sender("You")
                    .footer(|ui| {
                        ui.label("Read");
                    }),
                |ui| {
                    bubble(
                        ui,
                        t,
                        "b-b",
                        BubbleOptions::new()
                            .variant(BubbleVariant::Secondary)
                            .align(MessageAlign::End),
                        |ui| ui.label("Show me the power tree."),
                    );
                },
            );
            ui.add_space(t.spacing.s3);
            message_group(ui, t, "grp", |ui| {
                message(
                    ui,
                    t,
                    "g1",
                    MessageOptions::new().avatar(MessageAvatar::Spacer),
                    |ui| {
                        bubble(
                            ui,
                            t,
                            "g1b",
                            BubbleOptions::new().variant(BubbleVariant::Secondary),
                            |ui| ui.label("First of two"),
                        );
                    },
                );
                message(
                    ui,
                    t,
                    "g2",
                    MessageOptions::new()
                        .avatar(MessageAvatar::Glyph(ph::SPARKLE))
                        .sender("Tokito"),
                    |ui| {
                        bubble(
                            ui,
                            t,
                            "g2b",
                            BubbleOptions::new().variant(BubbleVariant::Secondary),
                            |ui| ui.label("Second of two"),
                        );
                    },
                );
            });
        });
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size([320.0, 120.0])
            .build_ui(move |ui| {
                message(ui, &t, "n", MessageOptions::new().sender("Tokito"), |ui| {
                    ui.label("Body");
                });
            });
        h.run_steps(3);
        assert_eq!(
            h.get_by_label("Tokito").accesskit_node().role(),
            Role::Article
        );
    });
}

#[test]
fn markers_every_variant_and_state() {
    testing::steps(|case| {
        case.render("studio/marker-variants", [520.0, 360.0], |ui, t| {
            marker(
                ui,
                t,
                "m1",
                MarkerOptions::new("Explored 4 files").icon(MarkerIcon::Glyph(ph::CHECK)),
            );
            marker(
                ui,
                t,
                "m2",
                MarkerOptions::new("Opened implementation notes")
                    .icon(MarkerIcon::Glyph(ph::FILE_TEXT))
                    .variant(MarkerVariant::Border),
            );
            marker(
                ui,
                t,
                "m3",
                MarkerOptions::new("Today").variant(MarkerVariant::Separator),
            );
            marker(
                ui,
                t,
                "m4",
                MarkerOptions::new("Checkpoint saved")
                    .variant(MarkerVariant::Separator)
                    .action("Restore", "Restore to this checkpoint"),
            );
            marker(
                ui,
                t,
                "m5",
                MarkerOptions::new("Checking the logs")
                    .icon(MarkerIcon::Spinner)
                    .status(true)
                    .shimmer(true)
                    .trailing("47s"),
            );
            marker(
                ui,
                t,
                "m6",
                MarkerOptions::new("Synced")
                    .icon(MarkerIcon::Glyph(ph::CHECK_CIRCLE))
                    .layout(MarkerLayout::Stacked),
            );
            marker(
                ui,
                t,
                "m7",
                MarkerOptions::new("Aligned with the message text").aligned_with_messages(true),
            );
        });
        let mut h = testing::builder(case.tokens)
            .with_size([420.0, 120.0])
            .build_ui_state(
                {
                    let t = case.tokens;
                    move |ui, (button, restore): &mut (u32, u32)| {
                        let r = marker(
                            ui,
                            &t,
                            "b",
                            MarkerOptions::new("View the pull request")
                                .button()
                                .icon(MarkerIcon::Glyph(ph::GIT_PULL_REQUEST)),
                        );
                        if r.response.clicked() {
                            *button += 1;
                        }
                        let r = marker(
                            ui,
                            &t,
                            "c",
                            MarkerOptions::new("Checkpoint")
                                .variant(MarkerVariant::Separator)
                                .action("Restore", "Restore checkpoint"),
                        );
                        if r.action.is_some_and(|a| a.clicked()) {
                            *restore += 1;
                        }
                    }
                },
                (0, 0),
            );
        h.run_steps(3);
        assert_eq!(
            h.get_by_label("View the pull request")
                .accesskit_node()
                .role(),
            Role::Button
        );
        h.get_by_label("View the pull request").focus();
        h.run_steps(2);
        case.snapshot(&mut h, "studio/marker-button-focused");
        h.key_press(egui::Key::Enter);
        h.run_steps(2);
        assert_eq!(h.state().0, 1);
        h.get_by_label("Restore checkpoint").click();
        h.run_steps(2);
        assert_eq!(h.state().1, 1);
        // A labelled separator is read as its text, not as a separator.
        assert_ne!(
            h.get_by_label("Checkpoint").accesskit_node().role(),
            Role::Splitter
        );
        let mut live = testing::builder(case.tokens)
            .with_size([300.0, 60.0])
            .build_ui({
                let t = case.tokens;
                move |ui| {
                    marker(
                        ui,
                        &t,
                        "s",
                        MarkerOptions::new("Compacting conversation")
                            .icon(MarkerIcon::Spinner)
                            .status(true),
                    );
                }
            });
        live.run_steps(3);
        let node = live
            .get_by_label("Compacting conversation")
            .accesskit_node();
        assert_eq!(node.role(), Role::Status);
        assert!(node.is_busy());
    });
}

#[test]
fn trace_lines_statuses_nesting_and_keyboard() {
    testing::steps(|case| {
        case.render("studio/trace-statuses", [520.0, 260.0], |ui, t| {
            trace(ui, t, "tr", |tr| {
                tr.line(TraceLine::new("Ran node --version").icon(ph::TERMINAL));
                tr.line(
                    TraceLine::new("Running pnpm build")
                        .icon(ph::GEAR)
                        .status(TraceStatus::Running),
                );
                tr.line(
                    TraceLine::new("Failed to run pnpm lint")
                        .icon(ph::WARNING)
                        .status(TraceStatus::Error),
                );
                tr.line(
                    TraceLine::new("Run pnpm test")
                        .icon(ph::CIRCLE_DASHED)
                        .status(TraceStatus::Pending),
                );
                tr.line(
                    TraceLine::new("Edited trace.tsx")
                        .icon(ph::PENCIL_SIMPLE)
                        .description("+12 -3"),
                );
                tr.link(
                    TraceLine::new("Install Astro").icon(ph::GLOBE),
                    "https://example.com",
                );
                tr.action(
                    TraceLine::new("Searched the web for cache keys")
                        .trailing(TraceTrailing::Chevron),
                );
            });
        });
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size([520.0, 300.0])
            .build_ui(move |ui| {
                trace(ui, &t, "n", |tr| {
                    tr.collapsible(
                        "outer",
                        TraceLine::new("Searched the catalog").icon(ph::MAGNIFYING_GLASS),
                        TraceOpen::Auto,
                        |ui| {
                            trace(ui, &t, "inner", |tr| {
                                tr.line(TraceLine::new("Found 4 results"));
                                tr.collapsible(
                                    "deep",
                                    TraceLine::new("Checked stock"),
                                    TraceOpen::Default(false),
                                    |ui| {
                                        ui.label("All four are in stock.");
                                    },
                                );
                            });
                        },
                    );
                });
            });
        h.run_steps(3);
        let node = h.get_by_label("Searched the catalog").accesskit_node();
        assert_eq!(node.role(), Role::Button);
        assert_eq!(node.data().is_expanded(), Some(false));
        case.snapshot(&mut h, "studio/trace-closed");
        h.get_by_label("Searched the catalog").focus();
        h.run_steps(2);
        case.snapshot(&mut h, "studio/trace-focused");
        h.key_press(egui::Key::Enter);
        h.run_steps(3);
        assert_eq!(
            h.get_by_label("Searched the catalog")
                .accesskit_node()
                .data()
                .is_expanded(),
            Some(true)
        );
        case.snapshot(&mut h, "studio/trace-open");
        h.get_by_label("Checked stock").click();
        h.run_steps(3);
        case.snapshot(&mut h, "studio/trace-nested-open");
        // `Auto` opens a running line, and the reader's choice then wins.
        let mut live = testing::builder(t)
            .with_size([400.0, 160.0])
            .build_ui(move |ui| {
                trace(ui, &t, "a", |tr| {
                    tr.collapsible(
                        "r",
                        TraceLine::new("Running tests").status(TraceStatus::Running),
                        TraceOpen::Auto,
                        |ui| {
                            ui.label("3 of 9 passed");
                        },
                    );
                });
            });
        live.run_steps(3);
        assert_eq!(
            live.get_by_label("Running tests")
                .accesskit_node()
                .data()
                .is_expanded(),
            Some(true)
        );
        assert!(live
            .get_by_label("Running tests")
            .accesskit_node()
            .is_busy());
        live.get_by_label("Running tests").click();
        live.run_steps(3);
        assert_eq!(
            live.get_by_label("Running tests")
                .accesskit_node()
                .data()
                .is_expanded(),
            Some(false)
        );
        case.snapshot(&mut live, "studio/trace-running-closed-by-reader");
    });
}

#[test]
fn attachments_states_sizes_orientations_and_actions() {
    testing::steps(|case| {
        case.render("studio/attachment-states", [640.0, 460.0], |ui, t| {
            for (n, state) in [
                AttachmentState::Uploading,
                AttachmentState::Processing,
                AttachmentState::Error,
                AttachmentState::Done,
            ]
            .into_iter()
            .enumerate()
            {
                ui.horizontal(|ui| {
                    for (m, size) in [
                        AttachmentSize::Default,
                        AttachmentSize::Sm,
                        AttachmentSize::Xs,
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        let mut o = AttachmentOptions::new("report.pdf").state(state).size(size);
                        o = match state {
                            AttachmentState::Error => o.description("Too large"),
                            AttachmentState::Uploading => o.progress(Some(0.4)),
                            _ => o.description("PDF · 2.4 MB"),
                        };
                        attachment(ui, t, ("a", n, m), o.action(ph::X, "Remove report.pdf"));
                    }
                });
                ui.add_space(t.spacing.s2);
            }
        });
        case.render("studio/attachment-vertical", [520.0, 240.0], |ui, t| {
            ui.horizontal(|ui| {
                for (m, size) in [
                    AttachmentSize::Default,
                    AttachmentSize::Sm,
                    AttachmentSize::Xs,
                ]
                .into_iter()
                .enumerate()
                {
                    attachment(
                        ui,
                        t,
                        ("v", m),
                        AttachmentOptions::new("diagram.png")
                            .description("PNG")
                            .media(AttachmentMedia::Icon(ph::IMAGE))
                            .orientation(AttachmentOrientation::Vertical)
                            .size(size)
                            .action(ph::X, "Remove diagram.png"),
                    );
                }
            });
        });
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size([420.0, 140.0])
            .build_ui_state(
                move |ui, (open, remove): &mut (u32, u32)| {
                    let out = attachment(
                        ui,
                        &t,
                        "x",
                        AttachmentOptions::new("research-summary.pdf")
                            .description("PDF · 1.1 MB")
                            .trigger("Preview research-summary.pdf")
                            .action(ph::X, "Remove research-summary.pdf"),
                    );
                    if out.trigger.is_some_and(|r| r.clicked()) {
                        *open += 1;
                    }
                    if out.actions[0].clicked() {
                        *remove += 1;
                    }
                },
                (0, 0),
            );
        h.run_steps(3);
        assert_eq!(
            h.get_by_label("research-summary.pdf, PDF · 1.1 MB")
                .accesskit_node()
                .role(),
            Role::Group
        );
        h.get_by_label("Remove research-summary.pdf").click();
        h.run_steps(2);
        assert_eq!(*h.state(), (0, 1), "an action never trips the trigger");
        h.get_by_label("Preview research-summary.pdf").focus();
        h.run_steps(2);
        case.snapshot(&mut h, "studio/attachment-trigger-focused");
        h.key_press(egui::Key::Enter);
        h.run_steps(2);
        assert_eq!(h.state().0, 1);
        let mut up = testing::builder(t)
            .with_size([300.0, 100.0])
            .build_ui(move |ui| {
                attachment(
                    ui,
                    &t,
                    "u",
                    AttachmentOptions::new("a.csv")
                        .state(AttachmentState::Uploading)
                        .progress(Some(0.5)),
                );
                attachment(
                    ui,
                    &t,
                    "e",
                    AttachmentOptions::new("b.csv")
                        .state(AttachmentState::Error)
                        .description("Not a CSV"),
                );
            });
        up.run_steps(3);
        assert!(up
            .get_by_label("a.csv, Uploading")
            .accesskit_node()
            .is_busy());
        assert!(up
            .get_by_label("b.csv, Not a CSV")
            .accesskit_node()
            .data()
            .invalid()
            .is_some());
    });
}

#[test]
fn attachment_group_scrolls_with_fades_and_keys() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size([420.0, 100.0])
            .build_ui(move |ui| {
                let _ = attachment_group(
                    ui,
                    &t,
                    "g",
                    "Attachments",
                    AttachmentGroupMode::Passive,
                    |ui| {
                        for n in 0..6 {
                            let _ = attachment(
                                ui,
                                &t,
                                ("a", n),
                                AttachmentOptions::new(&format!("file-{n}.pdf")).description("PDF"),
                            );
                        }
                    },
                );
            });
        h.run_steps(4);
        h.get_by_role_and_label(Role::Group, "Attachments");
        case.snapshot(&mut h, "studio/attachment-group-start");
        h.get_by_role_and_label(Role::Group, "Attachments").focus();
        h.run_steps(2);
        h.key_press(egui::Key::End);
        h.run_steps(8);
        case.snapshot(&mut h, "studio/attachment-group-end");
        h.key_press(egui::Key::ArrowLeft);
        h.run_steps(8);
        case.snapshot(&mut h, "studio/attachment-group-middle");
    });
}
