//! Screenshot cases for the chat kit's interaction states: hover, keyboard
//! focus, right-to-left, a frame with motion on, and the scroller's keys.
#![allow(unused_must_use)]
use egui::accesskit::Role;
use egui::{Key, Ui};
use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;
use tokito_ui::{icons::ph, studio::*, testing, theme, Tokens};

fn rtl(ui: &Ui) {
    theme::set_direction(ui.ctx(), theme::Direction::Rtl);
}

/// One scene drawn with each palette, put into a state, then compared.
struct Scene<S: 'static> {
    name: &'static str,
    size: [f32; 2],
    init: fn() -> S,
    ui: fn(&mut Ui, &Tokens, &mut S),
}

fn shoot<S: 'static>(scene: &Scene<S>, act: impl Fn(&mut Harness<'static, S>)) {
    let (name, size, init, draw) = (scene.name, scene.size, scene.init, scene.ui);
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size(size)
            .build_ui_state(move |ui, s: &mut S| draw(ui, &t, s), init());
        h.run_steps(4);
        act(&mut h);
        h.run_steps(4);
        if name.contains("questionnaire") {
            testing::assert_all_visible(&h, &["Submit"]);
        }
        case.snapshot(&mut h, name);
    });
}

fn hover<S: 'static>(scene: &Scene<S>, role: Role, label: &'static str) {
    shoot(scene, move |h| {
        h.get_by_role_and_label(role, label).hover();
    });
}

fn focus<S: 'static>(scene: &Scene<S>, role: Role, label: &'static str) {
    shoot(scene, move |h| {
        h.get_by_role_and_label(role, label).focus();
        h.run_steps(4);
        // The focused control and its ring are both in the picture.
        let viewport = h.ctx.content_rect();
        let node = h.get_by_role_and_label(role, label).rect();
        assert!(
            viewport.expand(0.01).contains_rect(node),
            "`{label}` at {node:?} is outside the viewport {viewport:?}"
        );
        for (ring, _) in testing::ring_rects(h) {
            assert!(
                viewport.expand(0.01).contains_rect(ring),
                "the focus ring {ring:?} of `{label}` leaves the picture {viewport:?}"
            );
        }
    });
}

// ---------------------------------------------------------------------------
// Scenes
// ---------------------------------------------------------------------------

fn questionnaire(ui: &mut Ui, t: &Tokens, state: &mut QuestionnaireState) {
    let _ = Questionnaire::new("q")
        .item(
            QuestionnaireItem::new("scope", "Which files are in scope?")
                .required(true)
                .choice_described("one", "Component only", "Just the file you named")
                .choice("crate", "The whole crate"),
        )
        .show(ui, t, state);
}

fn checkboxes(ui: &mut Ui, t: &Tokens, state: &mut QuestionnaireState) {
    let _ = Questionnaire::new("q")
        .item(
            QuestionnaireItem::new("signals", "What should every update include?")
                .multiple(true)
                .choice("progress", "Progress")
                .choice("risks", "Risks"),
        )
        .show(ui, t, state);
}

fn attachment_with_action(ui: &mut Ui, t: &Tokens, _: &mut ()) {
    let _ = attachment(
        ui,
        t,
        "a",
        AttachmentOptions::new("report.pdf")
            .description("PDF · 2.4 MB")
            .trigger("Preview report.pdf")
            .action(ph::X, "Remove report.pdf"),
    );
}

fn link_bubble(ui: &mut Ui, t: &Tokens, _: &mut ()) {
    let _ = bubble(
        ui,
        t,
        "l",
        BubbleOptions::new()
            .variant(BubbleVariant::Tinted)
            .link("https://example.com", "Open the guide"),
        |ui| ui.label("Open the guide"),
    );
}

fn reaction_bubble(ui: &mut Ui, t: &Tokens, _: &mut ()) {
    ui.add_space(t.spacing.s3);
    let _ = bubble(
        ui,
        t,
        "r",
        BubbleOptions::new().reactions(
            BubbleReactions::new()
                .button(ph::THUMBS_UP, "Thumbs up")
                .button(ph::HEART, "Heart"),
        ),
        |ui| ui.label("A reply to react to"),
    );
    ui.add_space(t.spacing.s4);
}

fn thread_rows(ui: &mut Ui, t: &Tokens, _: &mut ()) {
    thread_list(ui, t, "list", "Conversations", |list| {
        for name in ["Power budget", "Connector choice"] {
            let _ = list.row(
                ThreadRowOptions::new(name)
                    .preview("12 V rail")
                    .time("2m")
                    .selected(name == "Power budget"),
            );
        }
    });
}

fn tools(ui: &mut Ui, t: &Tokens, _: &mut ()) {
    cad_tool_rail(
        ui,
        t,
        "tools",
        "Schematic tools",
        tokito_ui::keyboard::Axis::Horizontal,
        |rail| {
            let _ = rail.button(
                CadToolButtonOptions::new("Select").selected(true),
                tokito_ui::components::paint_phosphor_glyph(ph::CURSOR),
            );
            let _ = rail.button(
                CadToolButtonOptions::new("Wire").shortcut("W"),
                tokito_ui::components::paint_phosphor_glyph(ph::PEN_NIB),
            );
        },
    );
}

fn trace_lines(ui: &mut Ui, t: &Tokens, _: &mut ()) {
    trace(ui, t, "steps", |tr| {
        let _ = tr.collapsible(
            "c",
            TraceLine::new("Checked 4 parts").icon(ph::CHECK),
            TraceOpen::Default(false),
            |ui| {
                ui.label("All four are in stock.");
            },
        );
        let _ = tr.link(
            TraceLine::new("Read the datasheet").icon(ph::FILE_TEXT),
            "https://example.com/ds",
        );
    });
}

fn markers(ui: &mut Ui, t: &Tokens, _: &mut ()) {
    let _ = marker(
        ui,
        t,
        "b",
        MarkerOptions::new("View the pull request")
            .button()
            .icon(MarkerIcon::Glyph(ph::GIT_PULL_REQUEST)),
    );
}

fn composer(ui: &mut Ui, t: &Tokens, state: &mut ChatComposerState) {
    let _ = chat_composer(ui, t, state, "Ask a question");
}

fn composer_state() -> ChatComposerState {
    let mut s = ChatComposerState::default();
    s.attach_enabled = true;
    s
}

struct Transcript(u32);

fn transcript(ui: &mut Ui, t: &Tokens, rows: &mut Transcript) {
    let _ = MessageScroller::new("chat").show(ui, t, |tr| {
        for n in 0..rows.0 {
            tr.item(("m", n), false, |ui| {
                // Rows start at the start edge: the left in LTR, the right in RTL.
                ui.with_layout(theme::vertical(ui.ctx()), |ui| {
                    ui.label(format!("Row {n} of the transcript."));
                });
            });
        }
    });
}

// ---------------------------------------------------------------------------
// Hover
// ---------------------------------------------------------------------------

#[test]
fn hover_states() {
    hover(
        &Scene {
            name: "studio/hover-questionnaire-choice",
            size: [460.0, 360.0],
            init: QuestionnaireState::new,
            ui: questionnaire,
        },
        Role::RadioButton,
        "The whole crate",
    );
    hover(
        &Scene {
            name: "studio/hover-attachment-action",
            size: [360.0, 100.0],
            init: || (),
            ui: attachment_with_action,
        },
        Role::Button,
        "Remove report.pdf",
    );
    hover(
        &Scene {
            name: "studio/hover-attachment-trigger",
            size: [360.0, 100.0],
            init: || (),
            ui: attachment_with_action,
        },
        Role::Button,
        "Preview report.pdf",
    );
    hover(
        &Scene {
            name: "studio/hover-link-bubble",
            size: [320.0, 90.0],
            init: || (),
            ui: link_bubble,
        },
        Role::Link,
        "Open the guide (opens in a new tab)",
    );
    hover(
        &Scene {
            name: "studio/hover-reaction",
            size: [320.0, 130.0],
            init: || (),
            ui: reaction_bubble,
        },
        Role::Button,
        "Heart",
    );
    hover(
        &Scene {
            name: "studio/hover-thread-row",
            size: [320.0, 150.0],
            init: || (),
            ui: thread_rows,
        },
        Role::Button,
        "Connector choice",
    );
    hover(
        &Scene {
            name: "studio/hover-cad-tool",
            size: [200.0, 90.0],
            init: || (),
            ui: tools,
        },
        Role::Button,
        "Wire",
    );
    hover(
        &Scene {
            name: "studio/hover-trace-line",
            size: [360.0, 100.0],
            init: || (),
            ui: trace_lines,
        },
        Role::Button,
        "Checked 4 parts",
    );
    hover(
        &Scene {
            name: "studio/hover-marker-button",
            size: [360.0, 70.0],
            init: || (),
            ui: markers,
        },
        Role::Button,
        "View the pull request",
    );
    hover(
        &Scene {
            name: "studio/hover-composer-attach",
            size: [460.0, 180.0],
            init: composer_state,
            ui: composer,
        },
        Role::Button,
        "Attach file",
    );
}

// ---------------------------------------------------------------------------
// Keyboard focus
// ---------------------------------------------------------------------------

#[test]
fn focus_visible_states() {
    focus(
        &Scene {
            name: "studio/focus-questionnaire-radio",
            size: [460.0, 360.0],
            init: QuestionnaireState::new,
            ui: questionnaire,
        },
        Role::RadioButton,
        "The whole crate",
    );
    focus(
        &Scene {
            name: "studio/focus-questionnaire-checkbox",
            size: [460.0, 360.0],
            init: QuestionnaireState::new,
            ui: checkboxes,
        },
        Role::CheckBox,
        "Risks",
    );
    focus(
        &Scene {
            name: "studio/focus-attachment-action",
            size: [360.0, 100.0],
            init: || (),
            ui: attachment_with_action,
        },
        Role::Button,
        "Remove report.pdf",
    );
    focus(
        &Scene {
            name: "studio/focus-reaction",
            size: [320.0, 130.0],
            init: || (),
            ui: reaction_bubble,
        },
        Role::Button,
        "Thumbs up",
    );
    focus(
        &Scene {
            name: "studio/focus-link-bubble",
            size: [320.0, 90.0],
            init: || (),
            ui: link_bubble,
        },
        Role::Link,
        "Open the guide (opens in a new tab)",
    );
    focus(
        &Scene {
            name: "studio/focus-thread-row",
            size: [320.0, 150.0],
            init: || (),
            ui: thread_rows,
        },
        Role::Button,
        "Power budget",
    );
    focus(
        &Scene {
            name: "studio/focus-cad-tool",
            size: [200.0, 90.0],
            init: || (),
            ui: tools,
        },
        Role::Button,
        "Select",
    );
    focus(
        &Scene {
            name: "studio/focus-trace-line",
            size: [360.0, 100.0],
            init: || (),
            ui: trace_lines,
        },
        Role::Link,
        "Read the datasheet (opens in a new tab)",
    );
    focus(
        &Scene {
            name: "studio/focus-composer-attach",
            size: [460.0, 180.0],
            init: composer_state,
            ui: composer,
        },
        Role::Button,
        "Attach file",
    );
    // The scroller's own ring, and its jump button once the reader scrolls up.
    focus(
        &Scene {
            name: "studio/focus-scroller-viewport",
            size: [360.0, 200.0],
            init: || Transcript(40),
            ui: transcript,
        },
        Role::Region,
        "Messages",
    );
    shoot(
        &Scene {
            name: "studio/focus-scroller-jump-button",
            size: [360.0, 200.0],
            init: || Transcript(40),
            ui: transcript,
        },
        |h| {
            h.get_by_role_and_label(Role::Region, "Messages").focus();
            h.run_steps(2);
            h.key_press(Key::PageUp);
            h.run_steps(6);
            h.get_by_role_and_label(Role::Button, "Jump to latest")
                .focus();
        },
    );
    shoot(
        &Scene {
            name: "studio/hover-scroller-jump-button",
            size: [360.0, 200.0],
            init: || Transcript(40),
            ui: transcript,
        },
        |h| {
            h.get_by_role_and_label(Role::Region, "Messages").focus();
            h.run_steps(2);
            h.key_press(Key::PageUp);
            h.run_steps(6);
            h.get_by_role_and_label(Role::Button, "Jump to latest")
                .hover();
        },
    );
}

// ---------------------------------------------------------------------------
// The scroller's keys
// ---------------------------------------------------------------------------

#[test]
fn the_scroller_keys_move_the_view() {
    for (key, name) in [
        (Key::ArrowUp, "up"),
        (Key::ArrowDown, "down"),
        (Key::PageUp, "page-up"),
        (Key::PageDown, "page-down"),
        (Key::End, "end"),
        (Key::Home, "home"),
    ] {
        let top_of = |h: &Harness<'_, Transcript>| {
            // The first row that is on screen tells where the view is.
            (0..40u32)
                .find_map(|n| {
                    h.query_by_label(&format!("Row {n} of the transcript."))
                        .map(|node| (n, node.rect().top()))
                })
                .map(|(n, y)| f32::from(u16::try_from(n).unwrap()) * 1000.0 + y)
                .unwrap_or(-1.0)
        };
        testing::steps(|case| {
            let t = case.tokens;
            let mut h = testing::builder(t)
                .with_size([360.0, 200.0])
                .build_ui_state(
                    move |ui, s: &mut Transcript| transcript(ui, &t, s),
                    Transcript(40),
                );
            h.run_steps(6);
            h.get_by_role_and_label(Role::Region, "Messages").focus();
            h.run_steps(2);
            // Start from the middle so every key has somewhere to go.
            h.key_press(Key::PageUp);
            h.run_steps(8);
            let before = top_of(&h);
            h.key_press(key);
            h.run_steps(8);
            let after = top_of(&h);
            assert_ne!(before, after, "{name} moves the view");
            case.snapshot(&mut h, &format!("studio/scroller-key-{name}"));
        });
    }
}

// ---------------------------------------------------------------------------
// Right to left
// ---------------------------------------------------------------------------

#[test]
fn the_chat_kit_mirrors_under_right_to_left() {
    testing::steps(|case| {
        case.render("studio/rtl-message-rows", [420.0, 260.0], |ui, t| {
            rtl(ui);
            for (n, align) in [MessageAlign::Start, MessageAlign::End]
                .into_iter()
                .enumerate()
            {
                let _ = message(
                    ui,
                    t,
                    ("m", n),
                    MessageOptions::new()
                        .align(align)
                        .avatar(MessageAvatar::Role(BubbleKind::Assistant))
                        .header(|ui| {
                            ui.label("Assistant · now");
                        })
                        .footer(|ui| {
                            ui.label("Seen");
                        }),
                    |ui| {
                        let _ = bubble(ui, t, ("b", n), BubbleOptions::new(), |ui| {
                            ui.label("A reply that reads right to left")
                        });
                    },
                );
                ui.add_space(t.spacing.s2);
            }
        });
        case.render("studio/rtl-attachment", [460.0, 300.0], |ui, t| {
            rtl(ui);
            for orientation in [
                AttachmentOrientation::Horizontal,
                AttachmentOrientation::Vertical,
            ] {
                let _ = attachment(
                    ui,
                    t,
                    ("a", orientation as u8),
                    AttachmentOptions::new("report.pdf")
                        .description("PDF · 2.4 MB")
                        .orientation(orientation)
                        .action(ph::X, "Remove report.pdf"),
                );
                ui.add_space(t.spacing.s2);
            }
        });
        case.render("studio/rtl-markers", [420.0, 200.0], |ui, t| {
            rtl(ui);
            let _ = marker(
                ui,
                t,
                "a",
                MarkerOptions::new("Explored 4 files").icon(MarkerIcon::Glyph(ph::CHECK)),
            );
            let _ = marker(
                ui,
                t,
                "b",
                MarkerOptions::new("Checkpoint")
                    .variant(MarkerVariant::Separator)
                    .action("Restore", "Restore checkpoint"),
            );
            let _ = marker(
                ui,
                t,
                "c",
                MarkerOptions::new("Today").variant(MarkerVariant::Separator),
            );
        });
        case.render("studio/rtl-trace", [420.0, 220.0], |ui, t| {
            rtl(ui);
            trace(ui, t, "steps", |tr| {
                let _ = tr.line(TraceLine::new("Ran the check").icon(ph::CHECK));
                let _ = tr.line(
                    TraceLine::new("Running the build")
                        .icon(ph::HAMMER)
                        .status(TraceStatus::Running),
                );
                let _ = tr.line(TraceLine::new("Ship the board").status(TraceStatus::Pending));
                let _ = tr.collapsible(
                    "c",
                    TraceLine::new("Checked 4 parts").icon(ph::CHECK),
                    TraceOpen::Default(true),
                    |ui| {
                        ui.label("All four are in stock.");
                    },
                );
            });
        });
        case.render("studio/rtl-thread-rows", [320.0, 200.0], |ui, t| {
            rtl(ui);
            thread_rows(ui, t, &mut ());
        });
        case.render("studio/rtl-sidebar", [320.0, 260.0], |ui, t| {
            rtl(ui);
            let _ = conversation_sidebar(ui, t, |ui| thread_rows(ui, t, &mut ()));
        });
        case.render("studio/rtl-cad-rail", [240.0, 120.0], |ui, t| {
            rtl(ui);
            tools(ui, t, &mut ());
        });
        case.render("studio/rtl-composer-attach", [460.0, 200.0], |ui, t| {
            rtl(ui);
            let mut state = composer_state();
            state.attachments = vec![ComposerAttachment::new(1, "notes.txt").description("TXT")];
            composer(ui, t, &mut state);
        });
        case.render(
            "studio/rtl-suggestion-card-busy",
            [460.0, 260.0],
            |ui, t| {
                rtl(ui);
                let ops = [SuggestionOpRow::new("Add a 100 nF capacitor", "")];
                let mut state = SuggestionCardState::from_selected(vec![true]);
                let _ = suggestion_card_with(
                    ui,
                    t,
                    "Suggested changes",
                    SuggestionCardStatus::Pending,
                    &ops,
                    &mut state,
                    SuggestionCardOptions::new().busy(true),
                );
            },
        );
    });
}

#[test]
fn the_scrollers_jump_button_mirrors_under_right_to_left() {
    shoot(
        &Scene {
            name: "studio/rtl-scroller-jump-button",
            size: [360.0, 200.0],
            init: || Transcript(40),
            ui: |ui, t, rows| {
                rtl(ui);
                transcript(ui, t, rows);
            },
        },
        |h| {
            h.get_by_role_and_label(Role::Region, "Messages").focus();
            h.run_steps(2);
            h.key_press(Key::PageUp);
            h.run_steps(6);
        },
    );
}

// ---------------------------------------------------------------------------
// Motion on
// ---------------------------------------------------------------------------

#[test]
fn a_frame_with_motion_on_shows_the_shimmer_and_the_spinner() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size([420.0, 260.0])
            .build_ui(move |ui| {
                let _ = marker(
                    ui,
                    &t,
                    "spin",
                    MarkerOptions::new("Compacting conversation")
                        .icon(MarkerIcon::Spinner)
                        .shimmer(true)
                        .status(true),
                );
                trace(ui, &t, "steps", |tr| {
                    let _ = tr.line(
                        TraceLine::new("Running the build")
                            .icon(ph::HAMMER)
                            .status(TraceStatus::Running),
                    );
                });
                let _ = attachment(
                    ui,
                    &t,
                    "up",
                    AttachmentOptions::new("data.csv")
                        .description("CSV")
                        .state(AttachmentState::Uploading)
                        .progress(Some(0.4)),
                );
                chat_live_event(ui, &t, "Checking availability", Some("47s"));
            });
        testing::enable_motion(&h);
        h.run_steps(24);
        case.snapshot(&mut h, "studio/motion-on-shimmer-and-spinner");
    });
}
