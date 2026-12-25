//! `StudioLabels`: every English word the library invents can be replaced. The
//! scenes below are drawn with the pseudo-localised labels, where each letter
//! of the English default is a Cyrillic one. If any English default is left
//! on screen or in the accessibility tree, a part ignores the labels.
#![allow(unused_must_use)]
use std::collections::BTreeSet;

use egui::accesskit::Role;
use egui::{Key, Ui};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;
use tokito_ui::{icons::ph, studio::*, testing, Tokens};

fn pseudo() -> StudioLabels {
    StudioLabels::pseudo_localized()
}

/// Every string the reader or a screen reader gets from `h`.
fn texts<S>(h: &Harness<'_, S>, into: &mut BTreeSet<String>) {
    fn walk(node: egui_kittest::kittest::AccessKitNode<'_>, into: &mut BTreeSet<String>) {
        for text in [node.label(), node.description(), node.value()]
            .into_iter()
            .flatten()
        {
            into.insert(text.to_string());
        }
        for child in node.children() {
            walk(child, into);
        }
    }
    walk(h.root().accesskit_node(), into);
    for (text, ..) in testing::painted_text(h) {
        into.insert(text);
    }
}

/// Draw `draw` with the pseudo labels, let `act` act, and collect the text.
fn scene<S: 'static>(
    t: Tokens,
    size: [f32; 2],
    init: S,
    draw: impl FnMut(&mut Ui, &Tokens, &mut S) + 'static,
    act: impl FnOnce(&mut Harness<'static, S>),
    into: &mut BTreeSet<String>,
) {
    let mut draw = draw;
    let mut h = testing::builder(t).with_size(size).build_ui_state(
        move |ui, s: &mut S| {
            StudioLabels::set(ui.ctx(), pseudo());
            draw(ui, &t, s)
        },
        init,
    );
    h.run_steps(5);
    texts(&h, into);
    act(&mut h);
    h.run_steps(5);
    texts(&h, into);
}

/// The fixed pieces of a label: what stays when the `{placeholders}` go.
fn pieces(label: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut piece = String::new();
    let mut in_braces = false;
    for c in label.chars() {
        match c {
            '{' => {
                out.push(std::mem::take(&mut piece));
                in_braces = true;
            }
            '}' => in_braces = false,
            c if !in_braces => piece.push(c),
            _ => {}
        }
    }
    out.push(piece);
    out.into_iter()
        .map(|p| p.trim().to_owned())
        .filter(|p| p.chars().filter(|c| c.is_alphabetic()).count() >= 3)
        .collect()
}

#[test]
fn the_pseudo_labels_replace_every_english_letter() {
    let english = StudioLabels::default();
    let pseudo = StudioLabels::pseudo_localized();
    let mut seen = 0;
    for ((name, en), (_, ps)) in english.entries().into_iter().zip(pseudo.entries()) {
        let letters = |text: &str| {
            let mut depth = 0;
            text.chars().any(|c| match c {
                '{' => {
                    depth += 1;
                    false
                }
                '}' => {
                    depth -= 1;
                    false
                }
                c => depth == 0 && c.is_ascii_alphabetic(),
            })
        };
        if !letters(en) {
            assert_eq!(en, ps, "{name} has no letters to replace");
            continue;
        }
        assert_ne!(en, ps, "{name} is not changed by pseudo-localisation");
        assert!(!letters(ps), "{name}: {ps}");
        // Placeholders survive, so a translation can still place the value.
        for placeholder in ["{n}", "{total}", "{name}", "{summary}", "{list}", "{value}"] {
            assert_eq!(en.contains(placeholder), ps.contains(placeholder), "{name}");
        }
        seen += 1;
    }
    assert!(seen > 80, "{seen} labels");
}

#[test]
fn no_english_label_is_left_when_the_labels_are_replaced() {
    let t = Tokens::light();
    let mut shown: BTreeSet<String> = BTreeSet::new();

    // Chat messages and bubbles.
    scene(
        t,
        [460.0, 520.0],
        (),
        |ui, t, _| {
            let _ = message(
                ui,
                t,
                "u",
                MessageOptions::new().avatar(MessageAvatar::Role(BubbleKind::User)),
                |ui| {
                    let _ = bubble(ui, t, "b", BubbleOptions::new(), |ui| ui.label("quartz"));
                },
            );
            let _ = message(
                ui,
                t,
                "a",
                MessageOptions::new().avatar(MessageAvatar::Role(BubbleKind::Assistant)),
                |ui| {
                    let _ = bubble(
                        ui,
                        t,
                        "link",
                        BubbleOptions::new().link("https://example.com", "granite"),
                        |ui| ui.label("granite"),
                    );
                },
            );
            let _ = message(
                ui,
                t,
                "n",
                MessageOptions::new().avatar(MessageAvatar::Spacer),
                |ui| {
                    ui.label("basalt");
                },
            );
            message_group(ui, t, "g", |ui| {
                let _ = bubble(
                    ui,
                    t,
                    "r",
                    BubbleOptions::new()
                        .reactions(BubbleReactions::new().passive(ph::THUMBS_UP).passive("8")),
                    |ui| ui.label("feldspar"),
                );
            });
            let _ = bubble(ui, t, "long", BubbleOptions::new().expandable(2), |ui| {
                for n in 0..8 {
                    ui.label(format!("slate {n}"));
                }
            });
            chat_avatar(ui, t, BubbleKind::User);
            chat_avatar(ui, t, BubbleKind::Assistant);
        },
        |h| {
            h.get_by_role_and_label(Role::Button, &pseudo().show_more)
                .click();
        },
        &mut shown,
    );

    // Trace, marker, attachments.
    scene(
        t,
        [460.0, 520.0],
        (),
        |ui, t, _| {
            trace(ui, t, "steps", |tr| {
                let _ = tr.link(TraceLine::new("marble"), "https://example.com");
                let _ = tr.line(TraceLine::new("jasper").status(TraceStatus::Pending));
                let _ = tr.collapsible(
                    "c",
                    TraceLine::new("onyx"),
                    TraceOpen::Default(true),
                    |ui| {
                        ui.label("opal");
                    },
                );
            });
            let _ = marker(
                ui,
                t,
                "m",
                MarkerOptions::new("agate").link("https://example.com"),
            );
            let _ = marker(
                ui,
                t,
                "ms",
                MarkerOptions::new("beryl")
                    .variant(MarkerVariant::Separator)
                    .link("https://example.com"),
            );
            let _ = attachment_group(
                ui,
                t,
                "ag",
                "unused",
                AttachmentGroupMode::Interactive,
                |ui| {
                    for (n, state) in [
                        AttachmentState::Uploading,
                        AttachmentState::Processing,
                        AttachmentState::Error,
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        let _ = attachment(
                            ui,
                            t,
                            ("a", n),
                            AttachmentOptions::new(&format!("garnet{n}"))
                                .state(state)
                                .progress(Some(0.5)),
                        );
                    }
                },
            );
        },
        |_| {},
        &mut shown,
    );

    // Composer: idle with an attachment, then streaming.
    scene(
        t,
        [520.0, 300.0],
        {
            let mut s = ChatComposerState::default();
            s.attach_enabled = true;
            s.attachments = vec![ComposerAttachment::new(1, "topaz")];
            s.text = "quartz".into();
            s
        },
        |ui, t, s: &mut ChatComposerState| {
            let _ = chat_composer(ui, t, s, "");
        },
        |_| {},
        &mut shown,
    );
    scene(
        t,
        [520.0, 200.0],
        {
            let mut s = ChatComposerState::default();
            s.streaming = true;
            s
        },
        |ui, t, s: &mut ChatComposerState| {
            let _ = chat_composer(ui, t, s, "hint");
        },
        |_| {},
        &mut shown,
    );

    // Questionnaire, with both failed validation messages.
    for (state, button) in [
        (QuestionnaireState::new(), pseudo().next),
        (QuestionnaireState::new().with_active("b"), pseudo().submit),
    ] {
        scene(
            t,
            [520.0, 440.0],
            state,
            |ui, t, s: &mut QuestionnaireState| {
                let _ = Questionnaire::new("q")
                    .item(
                        QuestionnaireItem::new("a", "amber?")
                            .required(true)
                            .choice("x", "x1"),
                    )
                    .item(QuestionnaireItem::new("b", "coral?").choice("y", "y1"))
                    .show(ui, t, s);
            },
            move |h| {
                h.get_by_role_and_label(Role::Button, &button).click();
            },
            &mut shown,
        );
    }

    // Scroller with its jump button.
    scene(
        t,
        [360.0, 200.0],
        (),
        |ui, t, _| {
            let _ = MessageScroller::new("chat").show(ui, t, |tr| {
                for n in 0..40u32 {
                    tr.item(("m", n), false, |ui| {
                        ui.label(format!("row {n}"));
                    });
                }
            });
        },
        |h| {
            h.get_by_role(Role::Region).focus();
            h.run_steps(2);
            h.key_press(Key::PageUp);
        },
        &mut shown,
    );

    // Conversations, the AI rail, help, tools.
    scene(
        t,
        [360.0, 420.0],
        (),
        |ui, t, _| {
            let _ = conversation_sidebar(ui, t, |ui| {
                thread_list(ui, t, "l", "unused", |list| {
                    let _ = list.row(ThreadRowOptions::new("lava").preview("p").unread(true));
                });
            });
            let _ = conversation_sidebar_rail(ui, t, "r", ConversationSidebarOptions::new());
            let _ = floating_help_button(ui, t);
            let _ = cad_tool_button(
                ui,
                t,
                28.0,
                false,
                "",
                tokito_ui::components::paint_phosphor_glyph(ph::CURSOR),
            );
        },
        |_| {},
        &mut shown,
    );
    scene(
        t,
        [320.0, 460.0],
        ChatComposerState::default(),
        |ui, t, s: &mut ChatComposerState| {
            let _ = ai_helper_rail(ui, t, AiHelperRailState::Expanded, &["pumice"], s);
        },
        |_| {},
        &mut shown,
    );
    scene(
        t,
        [200.0, 120.0],
        (),
        |ui, t, _| {
            let _ = ai_helper_rail(
                ui,
                t,
                AiHelperRailState::CollapsedGlyph,
                &[],
                &mut ChatComposerState::default(),
            );
        },
        |_| {},
        &mut shown,
    );

    // The suggestion card and its statuses.
    scene(
        t,
        [520.0, 360.0],
        SuggestionCardState::from_selected(vec![true, false]),
        |ui, t, s: &mut SuggestionCardState| {
            let ops = [
                SuggestionOpRow::new("jet", ""),
                SuggestionOpRow::new("tuff", ""),
            ];
            let _ = suggestion_card_with(
                ui,
                t,
                "head",
                SuggestionCardStatus::Pending,
                &ops,
                s,
                SuggestionCardOptions::new(),
            );
            let _ = suggestion_card_with(
                ui,
                t,
                "head",
                SuggestionCardStatus::AppliedPartial {
                    applied: 1,
                    total: 2,
                },
                &ops,
                &mut SuggestionCardState::from_selected(vec![true, false]),
                SuggestionCardOptions::new(),
            );
        },
        |_| {},
        &mut shown,
    );

    // The other card statuses.
    scene(
        t,
        [520.0, 520.0],
        (),
        |ui, t, _| {
            let ops = [SuggestionOpRow::new("jet", "")];
            for status in [
                SuggestionCardStatus::AppliedAll,
                SuggestionCardStatus::Discarded,
                SuggestionCardStatus::StaleRejected,
                SuggestionCardStatus::ApplyBlocked,
            ] {
                let _ = suggestion_card_with(
                    ui,
                    t,
                    "head",
                    status,
                    &ops,
                    &mut SuggestionCardState::from_selected(vec![true]),
                    SuggestionCardOptions::new(),
                );
            }
        },
        |_| {},
        &mut shown,
    );

    // Renaming the project.
    scene(
        t,
        [820.0, 100.0],
        (String::from("gneiss"), true),
        |ui, t, (name, editing): &mut (String, bool)| {
            let _ = studio_header(ui, t, name, editing, None, "acct", &AccountSlot::Gear);
        },
        |_| {},
        &mut shown,
    );

    // Account, settings, header, save status.
    scene(
        t,
        [820.0, 360.0],
        (String::from("gneiss"), false),
        |ui, t, (name, editing): &mut (String, bool)| {
            let v = SaveStatusView::new(ph::CLOUD_CHECK, None, SaveTone::Attention, false);
            let _ = studio_header(
                ui,
                t,
                name,
                editing,
                Some(&v),
                "acct",
                &AccountSlot::SignedOut,
            );
            let _ = studio_header(ui, t, name, editing, None, "acct2", &AccountSlot::Gear);
            let _ = nav_account_item(ui, t, None, false);
            let mut code = String::new();
            let _ = code_input(ui, t, "code", &mut code, 200.0);
            let mut field = String::new();
            let _ = inline_text_field(ui, t, "f", &mut field, "", 200.0, FieldStatus::Saving);
            let _ = inline_text_field(
                ui,
                t,
                "g",
                &mut field,
                "",
                200.0,
                FieldStatus::Saved(std::time::Instant::now()),
            );
            let _ = usage_ring(ui, t, UsageRing::for_window(40, false, false));
            let mut ring = UsageRing::for_window(40, false, false);
            ring.label = Some("quartz");
            let _ = usage_ring_button(ui, t, ring, false);
        },
        |_| {},
        &mut shown,
    );
    scene(
        t,
        [640.0, 300.0],
        (),
        |ui, t, _| {
            settings_shell(
                ui,
                t,
                160.0,
                260.0,
                "c",
                |_| {},
                |ui| {
                    notices_view(ui, t, THIRD_PARTY_NOTICES);
                },
            );
        },
        |h| {
            h.get_by_role(Role::SearchInput).focus();
            h.run_steps(2);
            h.get_by_role(Role::SearchInput).type_text("zzzz");
        },
        &mut shown,
    );

    // The account menu, opened from its chip.
    scene(
        t,
        [420.0, 420.0],
        (),
        |ui, t, _| {
            let orgs = [
                AccountOrg::new("a", "Alpha", true),
                AccountOrg::new("b", "Beta", false).switching(true),
            ];
            let info = AccountInfo::new("Ada", "ada@example.com", &orgs).can_create_org(true);
            let chip = account_chip(ui, t, &info);
            let _ = account_menu(&chip, t, "menu", &info);
        },
        |h| {
            h.get_by_role(Role::Button).click();
        },
        &mut shown,
    );

    // The account menu's presence rows: Hide my cursor, its caption and Ask to follow.
    scene(
        t,
        [420.0, 460.0],
        (),
        |ui, t, _| {
            let orgs = [AccountOrg::new("a", "Alpha", true)];
            let info = AccountInfo::new("Ada", "ada@example.com", &orgs);
            let mut extras = AccountExtras::default();
            extras.presence = Some(AccountPresence::new(false, true));
            let _ = account_slot_with(
                ui,
                t,
                "presence_menu",
                &AccountSlot::SignedIn(info),
                f32::INFINITY,
                &extras,
            );
        },
        |h| {
            h.get_by_role(Role::Button).click();
        },
        &mut shown,
    );

    // Dragging with the keyboard: grabbed, cancelled, dropped.
    for keys in [
        vec![Key::Space],
        vec![Key::Space, Key::Escape],
        vec![Key::Space, Key::Space],
    ] {
        scene(
            t,
            [360.0, 220.0],
            (),
            |ui, t, _| {
                let _ = drag_source_named(ui, t, "card", "carbon", 1_u32, |ui| ui.label("carbon"));
                let zone = ui.available_rect_before_wrap();
                let _ = drop_zone::<u32>(ui, t, "z", "graphite", zone, |_| true);
            },
            move |h| {
                h.get_by_role_and_label(Role::Button, "carbon").focus();
                h.run_steps(2);
                for key in &keys {
                    h.key_press(*key);
                    h.run_steps(3);
                }
            },
            &mut shown,
        );
    }

    // Presence avatars: the accessible name of each state.
    scene(
        Tokens::light(),
        [420.0, 60.0],
        (),
        |ui, t, _| {
            let s = t.studio.presence.slots;
            ui.horizontal(|ui| {
                for m in [
                    PresenceMember::person(1, "Afnan Khan", s[1])
                        .where_text(Some("on sheet two"))
                        .follows_you(true),
                    PresenceMember::person(2, "Ada Lovelace", s[0])
                        .activity(PresenceActivity::Idle),
                    PresenceMember::person(3, "Grace Hopper", s[2]).editing(true),
                    PresenceMember::person(4, "Alan Turing", s[3]).activity(PresenceActivity::Away),
                ] {
                    presence_avatar(ui, t, &m, t.studio.presence.avatar);
                }
            });
        },
        |_| {},
        &mut shown,
    );

    // The presence stack: the group, the tooltip, "+N", the people list, the
    // greyed eye's reason and the hidden-cursors button.
    scene(
        Tokens::light(),
        [460.0, 460.0],
        (),
        |ui, t, _| {
            let mut members: Vec<_> = crate::presence::fixture_7(t).into_iter().collect();
            members[1] = members[1].where_text(Some("on sheet two"));
            let _ = presence_stack(
                ui,
                t,
                "labels_stack",
                &PresenceStack::new(&members).cursors_hidden(true),
            );
        },
        |h| {
            h.get_by_label_contains("Afnan Khan").hover();
            h.run_steps(70);
        },
        &mut shown,
    );

    // The hidden-cursors button.
    scene(
        Tokens::light(),
        [460.0, 460.0],
        (),
        |ui, t, _| {
            let mut members: Vec<_> = crate::presence::fixture_7(t).into_iter().collect();
            members[1] = members[1].where_text(Some("on sheet two"));
            let _ = presence_stack(
                ui,
                t,
                "labels_stack",
                &PresenceStack::new(&members).cursors_hidden(true),
            );
        },
        |h| {
            h.get_by_label(pseudo().presence_show_cursors.as_str())
                .hover();
            h.run_steps(70);
        },
        &mut shown,
    );

    // The people list and the greyed eye's reason.
    scene(
        Tokens::light(),
        [460.0, 460.0],
        (),
        |ui, t, _| {
            let mut members: Vec<_> = crate::presence::fixture_7(t).into_iter().collect();
            members[1] = members[1].where_text(Some("on sheet two"));
            let _ = presence_stack(
                ui,
                t,
                "labels_stack",
                &PresenceStack::new(&members).cursors_hidden(true),
            );
        },
        |h| {
            h.get_by_label(pseudo().presence_more.replace("{n}", "3").as_str())
                .click();
            h.run_steps(6);
            h.get_by_label(
                pseudo()
                    .presence_follow_name
                    .replace("{name}", "Edsger Dijkstra")
                    .as_str(),
            )
            .hover();
            h.run_steps(70);
        },
        &mut shown,
    );

    // The avatar menu: Jump, Follow and the private-view note.
    scene(
        Tokens::light(),
        [460.0, 300.0],
        (),
        |ui, t, _| {
            let mut members: Vec<_> = crate::presence::fixture_7(t).into_iter().collect();
            members[1] = members[1].where_text(Some("on sheet two"));
            let mut t = *t;
            t.studio.presence.max_visible = 6;
            let _ = presence_stack(ui, &t, "labels_menu", &PresenceStack::new(&members));
        },
        |h| {
            h.get_by_label_contains("Edsger Dijkstra").focus();
            h.run_steps(2);
            h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::F10);
        },
        &mut shown,
    );
    // The avatar menu while you follow someone: Stop following.
    scene(
        Tokens::light(),
        [460.0, 300.0],
        (),
        |ui, t, _| {
            let mut members: Vec<_> = crate::presence::fixture_7(t).into_iter().collect();
            members[1] = members[1].where_text(Some("on sheet two")).followed(true);
            let mut t = *t;
            t.studio.presence.max_visible = 6;
            let _ = presence_stack(
                ui,
                &t,
                "labels_menu_followed",
                &PresenceStack::new(&members),
            );
        },
        |h| {
            h.get_by_label_contains("Afnan Khan").focus();
            h.run_steps(2);
            h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::F10);
        },
        &mut shown,
    );

    // The follow pill in each of its four variants.
    for variant in [
        FollowVariant::Following,
        FollowVariant::Stopped { back: true },
        FollowVariant::Left,
        FollowVariant::Invite,
    ] {
        scene(
            Tokens::light(),
            [460.0, 160.0],
            (),
            move |ui, t, _| {
                let colour = t.studio.presence.slots[1];
                let _ = follow_frame(
                    ui.ctx(),
                    t,
                    "labels_follow",
                    ui.max_rect(),
                    &FollowView::new("Afnan Khan", colour, variant),
                );
            },
            |_| {},
            &mut shown,
        );
    }

    // Version history: every mark's word and the Compare key.
    scene(
        Tokens::light(),
        [420.0, 460.0],
        (),
        |ui, t, _| {
            let colour = t.studio.presence.slots[0];
            history_day(ui, t, "Today");
            for (i, mark) in [
                HistoryMark::Current,
                HistoryMark::Person {
                    name: "Joel",
                    colour,
                },
                HistoryMark::Ai,
                HistoryMark::Safety,
                HistoryMark::Named,
                HistoryMark::Restore,
                HistoryMark::NotAdded,
            ]
            .into_iter()
            .enumerate()
            {
                let _ = history_row(
                    ui,
                    t,
                    ("labels_history", i),
                    &HistoryRowView::new(mark, "x"),
                );
            }
            let _ = compare_legend(ui, t);
        },
        |_| {},
        &mut shown,
    );

    // Nothing the library invented may be left in English.
    let english = StudioLabels::default();
    let mut leaked = Vec::new();
    for (name, label) in english.entries() {
        // The presence scenes give the AI the same name the host would ("Tokito
        // AI"), so that name is theirs, not a leak.
        if name == "history_ai" {
            continue;
        }
        for piece in pieces(label) {
            if let Some(text) = shown.iter().find(|s| s.contains(&piece)) {
                leaked.push(format!("{name}: {piece:?} in {text:?}"));
            }
        }
    }
    assert!(
        leaked.is_empty(),
        "English left with replaced labels:\n{}",
        leaked.join("\n")
    );

    // And every replaced label did reach the screen: a label that no scene
    // shows would be one nothing proves is used.
    let pseudo = StudioLabels::pseudo_localized();
    let mut missing = Vec::new();
    for (name, label) in pseudo.entries() {
        let first = pieces(label).into_iter().next();
        if let Some(piece) = first {
            if !shown.iter().any(|s| s.contains(&piece)) {
                missing.push(format!("{name}: {piece}"));
            }
        }
    }
    assert!(
        missing.is_empty(),
        "labels no scene reached:\n{}",
        missing.join("\n")
    );
}
