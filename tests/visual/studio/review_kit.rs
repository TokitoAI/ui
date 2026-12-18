//! Review round 1 for the studio kit: behaviours that need a test that can fail.
#![allow(unused_must_use)]
use egui::accesskit::Role;
use egui::Key;
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;
use tokito_ui::{icons::ph, studio::*, testing, Tokens};

/// The labels of every node that has focus, found by walking the whole tree.
fn focused_labels<S>(h: &Harness<'_, S>) -> Vec<String> {
    fn walk(node: egui_kittest::kittest::AccessKitNode<'_>, out: &mut Vec<String>) {
        if node.is_focused() {
            out.push(node.label().unwrap_or_default().to_string());
            if std::env::var("DBG").is_ok() {
                eprintln!("focused {:?} {:?}", node.role(), node.label());
            }
        }
        for child in node.children() {
            walk(child, out);
        }
    }
    let mut out = Vec::new();
    walk(h.root().accesskit_node(), &mut out);
    out
}

fn label_of<S>(h: &Harness<'_, S>, id: &str) -> String {
    h.get_by_label(id)
        .accesskit_node()
        .label()
        .unwrap_or_default()
        .to_string()
}

// ---------------------------------------------------------------------------
// Marker
// ---------------------------------------------------------------------------

#[test]
fn a_separator_marker_can_be_a_link_or_a_button() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t).with_size([360.0, 90.0]).build_ui_state(
            move |ui, (presses, urls): &mut (u32, Vec<String>)| {
                // What the host would be asked to open this frame.
                ui.ctx().output(|o| {
                    for c in &o.commands {
                        if let egui::OutputCommand::OpenUrl(open) = c {
                            urls.push(open.url.clone());
                        }
                    }
                });
                let _ = marker(
                    ui,
                    &t,
                    "link",
                    MarkerOptions::new("Release notes")
                        .variant(MarkerVariant::Separator)
                        .link("https://example.com/notes"),
                );
                let b = marker(
                    ui,
                    &t,
                    "button",
                    MarkerOptions::new("Checkpoint reached")
                        .variant(MarkerVariant::Separator)
                        .button(),
                );
                if b.response.clicked() {
                    *presses += 1;
                }
                // The command is queued while the marker runs, so read it again.
                ui.ctx().output(|o| {
                    for c in &o.commands {
                        if let egui::OutputCommand::OpenUrl(open) = c {
                            if !urls.contains(&open.url) {
                                urls.push(open.url.clone());
                            }
                        }
                    }
                });
            },
            (0, Vec::new()),
        );
        h.run_steps(3);
        assert_eq!(
            h.get_by_label("Release notes (opens in a new tab)")
                .accesskit_node()
                .role(),
            Role::Link
        );
        assert_eq!(
            h.get_by_label("Checkpoint reached").accesskit_node().role(),
            Role::Button
        );
        let rings_before = testing::stroke_colours(&h).len();
        case.snapshot(&mut h, "studio/marker-separator-link-rest");
        h.get_by_label("Release notes (opens in a new tab)").focus();
        h.run_steps(2);
        assert!(
            testing::stroke_colours(&h).len() > rings_before,
            "a focused separator link paints a focus ring"
        );
        case.snapshot(&mut h, "studio/marker-separator-link-focused");
        h.key_press(Key::Enter);
        h.run_steps(3);
        assert_eq!(h.state().1, ["https://example.com/notes"]);
        // The pointer shows it is clickable.
        h.get_by_label("Checkpoint reached").hover();
        h.run_steps(2);
        assert_eq!(
            h.output().platform_output.cursor_icon,
            egui::CursorIcon::PointingHand
        );
        h.get_by_label("Checkpoint reached").click();
        h.run_steps(2);
        assert_eq!(h.state().0, 1);
    });
}

// ---------------------------------------------------------------------------
// Attachment
// ---------------------------------------------------------------------------

#[test]
fn processing_is_written_out_so_it_holds_under_reduced_motion() {
    testing::steps(|case| {
        // `steps` runs with reduced motion: nothing shimmers.
        assert!(case.tokens.motion.reduced);
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size([420.0, 200.0])
            .build_ui(move |ui| {
                for (n, state) in [AttachmentState::Done, AttachmentState::Processing]
                    .into_iter()
                    .enumerate()
                {
                    let _ = attachment(
                        ui,
                        &t,
                        ("a", n),
                        AttachmentOptions::new(&format!("report-{n}.pdf"))
                            .description("PDF · 2.4 MB")
                            .state(state),
                    );
                    ui.add_space(t.spacing.s1);
                }
            });
        h.run_steps(3);
        let texts: Vec<String> = testing::painted_text(&h)
            .into_iter()
            .map(|(text, ..)| text)
            .collect();
        assert!(
            texts.iter().any(|s| s == "Processing · PDF · 2.4 MB"),
            "{texts:?}"
        );
        assert_eq!(
            texts.iter().filter(|s| *s == "PDF · 2.4 MB").count(),
            1,
            "done keeps the plain description: {texts:?}"
        );
        assert_eq!(
            label_of(&h, "report-1.pdf, Processing · PDF · 2.4 MB"),
            "report-1.pdf, Processing · PDF · 2.4 MB"
        );
        assert!(h
            .get_by_label("report-1.pdf, Processing · PDF · 2.4 MB")
            .accesskit_node()
            .is_busy());
        let done = h.get_by_label("report-0.pdf, PDF · 2.4 MB");
        assert!(!done.accesskit_node().is_busy());
        assert!(
            done.accesskit_node().data().invalid().is_none(),
            "a finished file is neither busy nor invalid"
        );
        case.snapshot(&mut h, "studio/attachment-processing-with-description");
    });
}

#[test]
fn upload_progress_is_a_number_for_assistive_technology() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size([320.0, 90.0])
            .build_ui(move |ui| {
                let _ = attachment(
                    ui,
                    &t,
                    "u",
                    AttachmentOptions::new("data.csv")
                        .description("CSV")
                        .state(AttachmentState::Uploading)
                        .progress(Some(0.4)),
                );
            });
        h.run_steps(3);
        let bar = h.get_by_role_and_label(Role::ProgressIndicator, "Upload progress");
        let data = bar.accesskit_node().data().clone();
        assert_eq!(data.numeric_value(), Some(0.4_f32 as f64));
        assert_eq!(data.min_numeric_value(), Some(0.0));
        assert_eq!(data.max_numeric_value(), Some(1.0));
        assert_eq!(data.value(), Some("40%"));
        assert_eq!(
            label_of(&h, "data.csv, Uploading · CSV"),
            "data.csv, Uploading · CSV"
        );
        let tile = h.get_by_label("data.csv, Uploading · CSV").rect();
        assert!(
            (tile.bottom() - bar.rect().bottom() - t.sizes.stroke - t.spacing.half).abs() < 0.5
        );
        case.snapshot(&mut h, "studio/attachment-upload-progress-named");
    });
}

#[test]
fn an_rtl_attachment_group_starts_at_the_right_and_keys_follow_the_arrow() {
    testing::steps(|case| {
        let t = case.tokens;
        let build = |rtl: bool| {
            testing::builder(t)
                .with_size([420.0, 100.0])
                .build_ui(move |ui| {
                    if rtl {
                        tokito_ui::theme::set_direction(ui.ctx(), tokito_ui::theme::Direction::Rtl);
                    }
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
                                    AttachmentOptions::new(&format!("file-{n}.pdf"))
                                        .description("PDF"),
                                );
                            }
                        },
                    );
                })
        };
        let x =
            |h: &Harness<'_>, n: u32| h.get_by_label(&format!("file-{n}.pdf, PDF")).rect().left();
        // Left to right: the first file is at the left, and Right moves on.
        let mut ltr = build(false);
        ltr.run_steps(5);
        assert!(x(&ltr, 0) < x(&ltr, 1), "LTR order");
        ltr.get_by_role_and_label(Role::Group, "Attachments")
            .focus();
        ltr.run_steps(2);
        let before = x(&ltr, 1);
        ltr.key_press(Key::ArrowRight);
        ltr.run_steps(8);
        assert!(
            x(&ltr, 1) < before,
            "Right moves the row left: {before} -> {}",
            x(&ltr, 1)
        );
        // Right to left: the first file is at the right and later ones follow
        // to its left. The keys still move the row the way the arrow points.
        let mut rtl = build(true);
        rtl.run_steps(6);
        assert!(
            x(&rtl, 0) > x(&rtl, 1),
            "RTL order: {} {}",
            x(&rtl, 0),
            x(&rtl, 1)
        );
        let mut fades = Vec::new();
        testing::visit_shapes(rtl.output(), |shape| {
            if let egui::Shape::Mesh(mesh) = shape {
                if let [left, right, _, _] = mesh.vertices.as_slice() {
                    if (right.pos.x - left.pos.x - t.studio.kit.fade_width).abs() < 0.5 {
                        fades.push((left.color.a(), right.color.a()));
                    }
                }
            }
        });
        assert_eq!(fades.len(), 1, "only the left edge hides files");
        assert!(fades[0].0 > fades[0].1, "the fade clears inward");
        case.snapshot(&mut rtl, "studio/attachment-group-rtl-start");
        rtl.get_by_role_and_label(Role::Group, "Attachments")
            .focus();
        rtl.run_steps(2);
        let before = x(&rtl, 0);
        rtl.key_press(Key::ArrowLeft);
        rtl.run_steps(8);
        assert!(
            x(&rtl, 0) > before,
            "Left reveals what lies at the left, so the row moves right: {before} -> {}",
            x(&rtl, 0)
        );
        // End goes to the last file, which is at the left under RTL.
        rtl.key_press(Key::End);
        rtl.run_steps(8);
        assert!(
            x(&rtl, 5) >= 0.0 && x(&rtl, 5) < 60.0,
            "End shows the last file at the left edge: {}",
            x(&rtl, 5)
        );
        case.snapshot(&mut rtl, "studio/attachment-group-rtl-end");
        rtl.key_press(Key::Home);
        rtl.run_steps(8);
        let right = rtl.get_by_label("file-0.pdf, PDF").rect().right();
        assert!(
            (right - 412.0).abs() < 24.0,
            "Home returns to the first file at the right edge: {right}"
        );
    });
}

// ---------------------------------------------------------------------------
// Bubble
// ---------------------------------------------------------------------------

#[test]
fn passive_reaction_chips_have_names() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size([360.0, 120.0])
            .build_ui(move |ui| {
                let _ = bubble(
                    ui,
                    &t,
                    "b",
                    BubbleOptions::new().reactions(
                        BubbleReactions::new()
                            .passive_named(ph::THUMBS_UP, "thumbs up")
                            .passive_named(ph::FIRE, "fire")
                            .passive("8"),
                    ),
                    |ui| ui.label("A reply with reactions"),
                );
            });
        h.run_steps(3);
        let list = h.get_by_role_and_label(Role::List, "Reactions: thumbs up fire 8");
        assert_eq!(list.accesskit_node().role(), Role::List);
        for name in ["thumbs up", "fire", "8"] {
            assert_eq!(
                h.get_by_role_and_label(Role::ListItem, name)
                    .accesskit_node()
                    .role(),
                Role::ListItem
            );
        }
        case.snapshot(&mut h, "studio/bubble-passive-reactions-named");
    });
}

#[test]
fn collapsed_content_leaves_the_focus_order_and_the_accessibility_tree() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size([420.0, 260.0])
            .build_ui(move |ui| {
                let _ = ui.button("Before");
                let _ = bubble(
                    ui,
                    &t,
                    "long",
                    BubbleOptions::new()
                        .variant(BubbleVariant::Secondary)
                        .expandable(2),
                    |ui| {
                        let _ = ui.button("Visible action");
                        for n in 1..=8 {
                            ui.label(format!("Line {n} of a long reply."));
                        }
                        let _ = ui.button("Hidden action");
                    },
                );
            });
        h.run_steps(4);
        let hidden = h.query_by_label("Hidden action");
        assert!(
            hidden.is_none_or(|n| n.accesskit_node().data().is_hidden()),
            "the hidden button is not in the accessibility tree"
        );
        let visible = h.get_by_label("Visible action");
        assert!(!visible.accesskit_node().data().is_hidden());
        // Tab through everything: the hidden button never takes focus.
        h.get_by_label("Before").focus();
        h.run_steps(2);
        let mut seen = Vec::new();
        for _ in 0..4 {
            h.key_press(Key::Tab);
            h.run_steps(2);
            seen.extend(focused_labels(&h));
        }
        assert!(seen.iter().any(|s| s == "Show more"), "{seen:?}");
        assert!(
            !seen
                .iter()
                .any(|s| s == "Hidden action" || s == "Visible action"),
            "Tab skips the controls of what is collapsed: {seen:?}"
        );
        case.snapshot(&mut h, "studio/bubble-collapsed-hides-its-controls");
        // Expanded, the same button is reachable again.
        h.get_by_label("Show more").click();
        h.run_steps(4);
        let hidden = h.get_by_label("Hidden action");
        assert!(!hidden.accesskit_node().data().is_hidden());
        h.get_by_label("Before").focus();
        h.run_steps(2);
        let mut seen = Vec::new();
        for _ in 0..4 {
            h.key_press(Key::Tab);
            h.run_steps(2);
            seen.extend(focused_labels(&h));
        }
        assert!(seen.iter().any(|s| s == "Visible action"), "{seen:?}");
        assert!(seen.iter().any(|s| s == "Hidden action"), "{seen:?}");
    });
}

// ---------------------------------------------------------------------------
// Trace
// ---------------------------------------------------------------------------

#[test]
fn a_pending_trace_line_is_told_apart_from_a_done_one_without_the_host_icon() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size([360.0, 120.0])
            .build_ui(move |ui| {
                trace(ui, &t, "steps", |tr| {
                    let _ = tr.line(TraceLine::new("Ran the check").status(TraceStatus::Done));
                    let _ = tr.line(TraceLine::new("Ship the board").status(TraceStatus::Pending));
                });
            });
        h.run_steps(3);
        let done = h.get_by_label("Ran the check");
        let pending = h.get_by_label("Ship the board");
        assert_eq!(done.accesskit_node().data().description(), None);
        assert_eq!(
            pending.accesskit_node().data().description(),
            Some("Pending")
        );
        let glyphs: Vec<String> = testing::painted_text(&h)
            .into_iter()
            .map(|(text, ..)| text)
            .collect();
        assert_eq!(
            glyphs.iter().filter(|g| g.as_str() == ph::CLOCK).count(),
            1,
            "only the pending line paints a clock: {glyphs:?}"
        );
        let inset = testing::text_span(&h, "Ran the check").0 - done.rect().left();
        assert!((inset - t.spacing.s2).abs() <= 0.5, "trace inset {inset}");
        case.snapshot(&mut h, "studio/trace-pending-vs-done-without-icons");
    });
}

// ---------------------------------------------------------------------------
// Message scroller
// ---------------------------------------------------------------------------

struct Rows(u32);

fn rows_ui(t: Tokens) -> impl FnMut(&mut egui::Ui, &mut Rows) {
    move |ui, rows: &mut Rows| {
        let _ = MessageScroller::new("chat").show(ui, &t, |tr| {
            for n in 0..rows.0 {
                tr.item(("m", n), false, |ui| {
                    ui.label(format!("Row {n} of the transcript."));
                });
            }
        });
    }
}

#[test]
fn every_row_reports_the_size_of_the_set() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size([360.0, 200.0])
            .build_ui_state(rows_ui(t), Rows(60));
        h.run_steps(6);
        let mut checked = 0;
        for node in h.query_all_by_role(Role::GenericContainer) {
            let data = node.accesskit_node().data().clone();
            if data.position_in_set().is_some() {
                assert_eq!(data.size_of_set(), Some(60), "{:?}", data.position_in_set());
                checked += 1;
            }
        }
        assert!(checked >= 3, "some rows are laid out: {checked}");
        case.snapshot(&mut h, "studio/scroller-rows-set-size");
    });
}

#[test]
fn scroll_commands_say_whether_the_view_moved() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size([360.0, 200.0])
            .build_ui_state(rows_ui(t), Rows(60));
        h.run_steps(6);
        let handle = MessageScroller::handle(&h.ctx, "chat");
        // The scroller opens at the end.
        assert!(!handle.scroll_to_end(), "already at the end");
        h.run_steps(3);
        assert!(handle.scroll_to_start(), "the start is far away");
        h.run_steps(6);
        assert!(!handle.scroll_to_start(), "already at the start");
        h.run_steps(3);
        assert!(handle.scroll_to_end(), "the end is far away");
        h.run_steps(6);
        assert!(!handle.scroll_to_end());
        case.snapshot(&mut h, "studio/scroller-commands-moved");
    });
}

// ---------------------------------------------------------------------------
// Conversation list
// ---------------------------------------------------------------------------

#[test]
fn a_thread_list_is_one_tab_stop_with_home_and_end() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size([320.0, 200.0])
            .build_ui(move |ui| {
                let _ = ui.button("Before");
                thread_list(ui, &t, "list", "Conversations", |list| {
                    for name in ["Alpha", "Beta", "Gamma", "Delta"] {
                        let _ = list.row(
                            ThreadRowOptions::new(name)
                                .preview("preview")
                                .selected(name == "Beta"),
                        );
                    }
                });
                let _ = ui.button("After");
            });
        h.run_steps(4);
        h.get_by_label("Before").focus();
        h.run_steps(2);
        h.key_press(Key::Tab);
        h.run_steps(2);
        assert_eq!(
            focused_labels(&h),
            ["Beta"],
            "Tab enters the list on the open conversation"
        );
        h.key_press(Key::Tab);
        h.run_steps(2);
        assert_eq!(
            focused_labels(&h),
            ["After"],
            "the next Tab leaves the list: it is one Tab stop"
        );
        h.get_by_label("Beta").focus();
        h.run_steps(2);
        h.key_press(Key::Home);
        h.run_steps(2);
        assert_eq!(focused_labels(&h), ["Alpha"], "Home goes to the first row");
        h.key_press(Key::End);
        h.run_steps(2);
        assert_eq!(focused_labels(&h), ["Delta"], "End goes to the last row");
        case.snapshot(&mut h, "studio/thread-list-end-focused");
    });
}

// ---------------------------------------------------------------------------
// Settings and the AI rail
// ---------------------------------------------------------------------------

#[test]
fn a_settings_footnote_is_text_not_a_heading() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size([360.0, 100.0])
            .build_ui(move |ui| {
                settings_footnote(ui, &t, "Changes apply to every project.");
            });
        h.run_steps(3);
        assert_eq!(h.query_all_by_role(Role::Heading).count(), 0);
        assert_eq!(
            h.get_by_label("Changes apply to every project.")
                .accesskit_node()
                .role(),
            Role::Label
        );
        case.snapshot(&mut h, "studio/settings-footnote-as-text");
    });
}

#[test]
fn the_rail_forwards_its_composer_attachments() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut state = ChatComposerState::default();
        state.attach_enabled = true;
        state.attachments = vec![ComposerAttachment::new(7, "notes.txt")];
        let mut h = testing::builder(t)
            .with_size([300.0, 420.0])
            .build_ui_state(
                move |ui, (state, got): &mut (ChatComposerState, Vec<String>)| {
                    if let Some(action) = ai_helper_rail(
                        ui,
                        &t,
                        AiHelperRailState::Expanded,
                        &["Add a decoupling cap"],
                        state,
                    ) {
                        got.push(format!("{action:?}"));
                    }
                },
                (state, Vec::new()),
            );
        h.run_steps(4);
        h.get_by_label("Attach file").click();
        h.run_steps(3);
        h.get_by_label("Remove notes.txt").click();
        h.run_steps(3);
        assert_eq!(h.state().1, ["AttachClicked", "RemoveAttachment(7)"]);
        case.snapshot(&mut h, "studio/ai-rail-with-attachments");
    });
}

#[test]
fn a_message_header_sits_on_the_edge_of_its_bubble() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size([420.0, 200.0])
            .build_ui(move |ui| {
                for (n, align) in [MessageAlign::Start, MessageAlign::End]
                    .into_iter()
                    .enumerate()
                {
                    let _ = message(
                        ui,
                        &t,
                        ("m", n),
                        MessageOptions::new()
                            .align(align)
                            .avatar(MessageAvatar::Role(BubbleKind::Assistant))
                            .header(move |ui| {
                                ui.label(format!("header {n}"));
                            }),
                        |ui| {
                            let _ = bubble(ui, &t, ("b", n), BubbleOptions::new(), |ui| {
                                ui.label(format!("body {n}"))
                            });
                        },
                    );
                }
            });
        h.run_steps(4);
        let header = |n: u32| h.get_by_label(&format!("header {n}")).rect();
        let body = |n: u32| h.get_by_label(&format!("body {n}")).rect();
        assert!(header(0).left() < 80.0, "a start header is at the start");
        assert!(
            (header(1).right() - 372.0).abs() < 8.0 && body(1).left() > body(0).left() + 20.0,
            "an end header is at the end, with its bubble (which starts further in): {:?} {:?}",
            header(1),
            body(1)
        );
        case.snapshot(&mut h, "studio/message-header-on-the-bubble-edge");
    });
}
