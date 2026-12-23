use egui::Ui;
use egui_kittest::{kittest::Queryable, Harness};
use tokito_ui::studio::*;
use tokito_ui::testing::{painted_text, painted_text_colour, stroke_colours};
use tokito_ui::{components::*, testing, Tokens};
/// Rows of a settings card are at least 56 pt, a clickable row reports a
/// click, and a plain row does not.
#[test]
fn settings_rows_are_56_tall_and_only_clickable_rows_click() {
    testing::steps(|case| {
        let palette = case.tokens;
        struct S {
            plain: bool,
            link: bool,
        }
        let t = palette;

        let mut h = testing::builder(palette)
            .with_size(egui::vec2(600.0, 400.0))
            .build_ui_state(
                move |ui: &mut Ui, s: &mut S| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    settings_card(ui, &t, |ui| {
                        s.plain |= settings_row(
                            ui,
                            &t,
                            {
                                let options = SettingsRow::new("Plain row");
                                options
                            },
                            |_| {},
                        )
                        .clicked();
                        s.link |= settings_row(
                            ui,
                            &t,
                            {
                                let mut options = SettingsRow::new("Link row");
                                options.description = Some("Opens something");
                                options.clickable = true;
                                options.leading =
                                    Some(Leading::Glyph(tokito_ui::icons::ph::GEAR_SIX));
                                options
                            },
                            |_| {},
                        )
                        .clicked();
                    });
                },
                S {
                    plain: false,
                    link: false,
                },
            );
        for _ in 0..3 {
            h.step();
        }
        let plain = h.get_by_label("Plain row").rect();
        let link = h.get_by_label("Link row").rect();
        assert!(plain.height() >= 56.0, "{plain:?}");
        assert!((link.top() - plain.top() - plain.height()).abs() < 0.6);
        h.get_by_label("Plain row").click();
        h.run();
        case.snapshot(
            &mut h,
            "studio/settings_rows_are_56_tall_and_only_clickable_rows_click-1-click",
        );
        assert!(!h.state().plain);
        h.get_by_label("Link row").click();
        h.run();
        assert!(h.state().link);
        case.snapshot(
            &mut h,
            "studio/settings_rows_are_56_tall_and_only_clickable_rows_click",
        );
    });
}

const LONG_LABEL: &str = "A label far too long to fit on a single line of this narrow settings row, so it wraps onto several lines instead of being cut short, however narrow the window gets.";

/// A label never truncates: a badge that doesn't fit beside it drops under it,
/// and a label too long for the row wraps.
#[test]
fn a_narrow_row_keeps_its_label_whole() {
    testing::steps(|case| {
        let palette = case.tokens;
        let t = palette;
        let mut h = testing::builder(palette)
            .with_size(egui::vec2(420.0, 300.0))
            .build_ui(move |ui: &mut Ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                settings_card(ui, &t, |ui| {
                    settings_row(
                        ui,
                        &t,
                        {
                            let mut options = SettingsRow::new("Team · 1 seat");
                            options.badge =
                                Some(RowBadge::new(BannerKind::Warning, "Waiting for payment"));
                            options
                        },
                        |ui| {
                            text_button_sized(
                                ui,
                                &t,
                                ButtonKind::Secondary,
                                ButtonSize::Sm,
                                "Refresh",
                            );
                            text_button_sized(
                                ui,
                                &t,
                                ButtonKind::Secondary,
                                ButtonSize::Sm,
                                "Reopen checkout",
                            );
                        },
                    );
                    settings_row(ui, &t, SettingsRow::new(LONG_LABEL), |_| {});
                });
            });
        for _ in 0..3 {
            h.step();
        }
        let row1 = h.get_by_label("Team · 1 seat").rect();
        let badge = h.get_by_label("Waiting for payment").rect();
        assert!(row1.contains_rect(badge), "{row1:?} {badge:?}");
        assert!(badge.top() >= row1.top() + 20.0, "{row1:?} {badge:?}");
        assert!(
            (badge.height() - case.tokens.studio.row_badge_height).abs() < 1.0,
            "{badge:?}"
        );
        let row2 = h.get_by_label(LONG_LABEL).rect();
        assert!(row2.height() >= 64.0, "{row2:?}");
        case.snapshot(&mut h, "studio/a_narrow_row_keeps_its_label_whole");
    });
}

struct FieldState {
    open: bool,
    text: String,
    status: u8,
}

fn field_modal(
    palette: Tokens,
    status_of: fn(u8) -> FieldStatus<'static>,
) -> Harness<'static, FieldState> {
    let t = palette;

    let mut h = testing::builder(palette)
        .with_size(egui::vec2(700.0, 500.0))
        .build_ui_state(
            move |ui: &mut Ui, s: &mut FieldState| {
                // The page the modal opens over: once it closes, the picture
                // shows the page, not an empty canvas.
                ui.painter()
                    .rect_filled(ui.max_rect(), 0.0, t.colors.background);
                ui.label("Project page");
                let status = status_of(s.status);
                let mut open = s.open;
                modal_with(
                    ui.ctx(),
                    &t,
                    &mut open,
                    "Settings",
                    500.0,
                    true,
                    ModalChrome::Bar,
                    |ui| {
                        ui.add_space(8.0);
                        inline_text_field(
                            ui,
                            &t,
                            "name",
                            &mut s.text,
                            "Add your name",
                            240.0,
                            status,
                        );
                    },
                );
                s.open = open;
            },
            FieldState {
                open: true,
                text: "Ada".into(),
                status: 0,
            },
        );
    for _ in 0..4 {
        h.step();
    }
    h
}

/// An inline field owns Escape while it has focus (it reverts its text), so
/// an enclosing modal stays open; with no focused field Escape closes it.
#[test]
fn escape_in_a_focused_field_does_not_close_the_modal() {
    testing::steps(|case| {
        let palette = case.tokens;
        let mut h = field_modal(palette, |_| FieldStatus::Idle);
        case.snapshot(&mut h, "studio/field-before-escape");
        h.key_press(egui::Key::Escape);
        for _ in 0..3 {
            h.step();
        }
        assert!(
            !h.state().open,
            "no field has focus: Escape closes the modal"
        );

        case.snapshot(
            &mut h,
            "studio/escape_in_a_focused_field_does_not_close_the_modal-1",
        );
        let mut h = field_modal(palette, |_| FieldStatus::Idle);
        h.get_by_role(egui::accesskit::Role::TextInput).click();
        for _ in 0..3 {
            h.step();
        }
        case.snapshot(&mut h, "studio/field-focused-before-escape");
        h.key_press(egui::Key::Escape);
        for _ in 0..3 {
            h.step();
        }
        assert!(h.state().open, "the focused field kept Escape");
        case.snapshot(
            &mut h,
            "studio/escape_in_a_focused_field_does_not_close_the_modal-2",
        );
    });
}

/// The close button of a bar modal closes it.
#[test]
fn the_bar_modal_closes_from_its_x() {
    testing::steps(|case| {
        let palette = case.tokens;
        let mut h = field_modal(palette, |_| FieldStatus::Idle);
        case.snapshot(&mut h, "studio/title-bar-before-close");
        h.get_by_label("Close").click();
        for _ in 0..3 {
            h.step();
        }
        assert!(!h.state().open);
        assert!(h.query_by_label("Close").is_none(), "the dialog is gone");
        testing::assert_all_visible(&h, &["Project page"]);
        case.snapshot(&mut h, "studio/the_bar_modal_closes_from_its_x");
    });
}

/// Invalid and failed statuses carry a message for the row; idle ones do not.
#[test]
fn an_invalid_field_carries_its_message_for_the_row() {
    testing::steps(|case| {
        assert_eq!(FieldStatus::Idle.message(), None);
        assert_eq!(
            FieldStatus::Invalid("Too long.").message(),
            Some("Too long.")
        );
        assert_eq!(FieldStatus::Failed("Nope.").message(), Some("Nope."));
        case.render(
            "studio/an_invalid_field_carries_its_message_for_the_row",
            [360.0, 100.0],
            |ui, t| {
                inline_text_field(
                    ui,
                    t,
                    "invalid",
                    &mut "Duplicate".to_owned(),
                    "Name",
                    240.0,
                    FieldStatus::Invalid("Already used"),
                );
            },
        );
    });
}

/// Two cards on one page keep their own rows: each row has its own height and
/// nothing keeps asking for a repaint once the heights have settled. (They once
/// shared one state, so the rows traded heights every frame.)
#[test]
fn two_cards_do_not_share_row_state_and_the_page_settles() {
    testing::steps(|case| {
        let palette = case.tokens;
        use tokito_ui::studio::settings::{
            settings_page, settings_section, settings_section_first,
        };
        let t = palette;

        let mut h = testing::builder(palette)
        .with_size(egui::vec2(600.0, 500.0))
        .build_ui(move |ui| {

            settings_page(ui, &t, "Page", |ui| {
                settings_section_first(ui, &t, "First");
                settings_card(ui, &t, |ui| {
                    settings_row(
                        ui,
                        &t,
                        {let mut options=SettingsRow::new("A0"); options.prominent=true; options},
                        |_| {},
                    );
                    settings_row(
                        ui,
                        &t,
                        {let mut options=SettingsRow::new("A1"); options.description=Some(
                                "A description long enough to wrap onto a second and a third line \
                                 inside the card, so this row needs more than 56 points. A description \
                                 long enough to wrap onto a second and a third line inside the card.",
                            ); options},
                        |_| {},
                    );
                });
                settings_section(ui, &t, "Second");
                settings_card(ui, &t, |ui| {
                    settings_row(
                        ui,
                        &t,
                        {let options=SettingsRow::new("B0"); options},
                        |_| {},
                    );
                    settings_row(
                        ui,
                        &t,
                        {let options=SettingsRow::new("B1"); options},
                        |_| {},
                    );
                });
            });
        });
        for _ in 0..10 {
            h.step();
        }
        assert!((h.get_by_label("A0").rect().height() - 68.0).abs() < 0.6);
        assert!(h.get_by_label("A1").rect().height() > 60.0);
        assert!((h.get_by_label("B1").rect().height() - 56.0).abs() < 0.6);
        assert!((h.get_by_label("B0").rect().height() - 56.0).abs() < 0.6);
        assert!(
            !h.ctx.has_requested_repaint(),
            "rows keep resizing: the page never settles"
        );
        case.snapshot(
            &mut h,
            "studio/two_cards_do_not_share_row_state_and_the_page_settles",
        );
    });
}

/// The control of a row is centred on the row, a tall description or not.
#[test]
fn a_field_in_a_row_is_centred_on_the_row() {
    testing::steps(|case| {
        let palette = case.tokens;
        let t = palette;

        let mut s = String::from("Ada");
        let mut h = testing::builder(palette)
            .with_size(egui::vec2(600.0, 300.0))
            .build_ui(move |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                settings_card(ui, &t, |ui| {
                    settings_row(
                        ui,
                        &t,
                        {
                            let mut options = SettingsRow::new("Display name");
                            options.description =
                                Some("Shown in Tokito and to people you share projects with.");
                            options.error = Some("Use up to 64 characters with no line breaks.");
                            options
                        },
                        |ui| {
                            inline_text_field(
                                ui,
                                &t,
                                "f",
                                &mut s,
                                "hint",
                                240.0,
                                FieldStatus::Invalid(
                                    "Use up to 64 characters with no line breaks.",
                                ),
                            );
                        },
                    );
                });
            });
        for _ in 0..8 {
            h.step();
        }
        let row = h.get_by_label("Display name").rect();
        let field = h.get_by_role(egui::accesskit::Role::TextInput).rect();
        assert!(
            (row.center().y - field.center().y).abs() < 0.6,
            "row centre {} field centre {}",
            row.center().y,
            field.center().y
        );
        // The error sits left-aligned under the description, at the label's x.
        let text = painted_text(&h);
        let label = text.iter().find(|(s, ..)| s == "Display name").unwrap();
        let error = text
            .iter()
            .find(|(s, ..)| s.starts_with("Use up to 64"))
            .expect("the error is painted");
        assert!((label.1.x - error.1.x).abs() < 0.6);
        case.snapshot(&mut h, "studio/a_field_in_a_row_is_centred_on_the_row");
    });
}

fn field_with(
    palette: Tokens,
    status: FieldStatus<'static>,
    warning: Option<&'static str>,
) -> Harness<'static> {
    let t = palette;

    let mut s = String::from("Ada");
    let mut h = testing::builder(palette)
        .with_size(egui::vec2(600.0, 200.0))
        .build_ui(move |ui| {
            settings_card(ui, &t, |ui| {
                settings_row(
                    ui,
                    &t,
                    {
                        let mut options = SettingsRow::new("Display name");
                        options.error = status
                            .message()
                            .filter(|_| matches!(status, FieldStatus::Invalid(_)));
                        options.warning = warning;
                        options
                    },
                    |ui| {
                        inline_text_field(ui, &t, "f", &mut s, "hint", 240.0, status);
                    },
                );
            });
        });
    for _ in 0..6 {
        h.step();
    }
    h
}

/// Invalid is the person's doing (danger border and ring); Failed is the
/// network's (no danger styling, a warning note).
#[test]
fn a_failed_field_is_a_warning_not_an_error() {
    testing::steps(|case| {
        let palette = case.tokens;
        let t = palette;
        let mut invalid = field_with(palette, FieldStatus::Invalid("Too long."), None);
        assert!(stroke_colours(&invalid).contains(&t.colors.destructive));
        let mut failed = field_with(
            palette,
            FieldStatus::Failed("Couldn't save."),
            Some("Couldn't save."),
        );
        assert!(
            !stroke_colours(&failed).contains(&t.colors.destructive),
            "a failed save draws no danger border"
        );
        let note = painted_text_colour(&failed, "Couldn't save.");
        assert_eq!(note, Some(t.colors.warning));
        let bad = painted_text_colour(&invalid, "Too long.");
        assert_eq!(bad, Some(t.colors.destructive));
        case.snapshot(
            &mut failed,
            "studio/a_failed_field_is_a_warning_not_an_error-2",
        );
        case.snapshot(
            &mut invalid,
            "studio/a_failed_field_is_a_warning_not_an_error-1",
        );
    });
}

/// Facts are compact: 34 pt a line, no hairline between them, and the label
/// and value are both findable.
#[test]
fn settings_facts_are_compact() {
    testing::steps(|case| {
        let palette = case.tokens;
        let t = palette;

        let mut h = testing::builder(palette)
        .with_size(egui::vec2(500.0, 500.0))
        .build_ui(move |ui| {

            ui.spacing_mut().item_spacing.y = 0.0;
            settings_card(ui, &t, |ui| {
                settings_facts(
                    ui,
                    &t,
                    &[
                        Fact::new("Release", "10.0.8"),
                        Fact::mono("Revision", "8975715167d1"),
                        Fact::new("Note", "A value long enough that it has to wrap onto a second line inside the card"),
                    ],
                );
            });
        });
        for _ in 0..3 {
            h.step();
        }
        let a = h.get_by_label("Release").rect();
        let b = h.get_by_label("Revision").rect();
        let c = h.get_by_label("Note").rect();
        assert!(
            (34.0 - 0.6..40.0).contains(&(b.top() - a.top())),
            "{a:?} {b:?}"
        );
        assert!(c.top() - b.top() >= 34.0 - 0.6, "{b:?} {c:?}");
        case.snapshot(&mut h, "studio/settings_facts_are_compact");
    });
}

fn facts_label_top(palette: Tokens, with_row_above: bool) -> f32 {
    let t = palette;

    let mut h = testing::builder(palette)
        .with_size(egui::vec2(500.0, 500.0))
        .build_ui(move |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            settings_card(ui, &t, |ui| {
                if with_row_above {
                    settings_row(
                        ui,
                        &t,
                        {
                            let options = SettingsRow::new("Above");
                            options
                        },
                        |_| {},
                    );
                }
                settings_facts(ui, &t, &[Fact::new("Release", "10.0.8")]);
                settings_row(
                    ui,
                    &t,
                    {
                        let options = SettingsRow::new("Below");
                        options
                    },
                    |_| {},
                );
            });
        });
    for _ in 0..4 {
        h.step();
    }
    h.get_by_label("Release").rect().top()
}

/// A hairline separates facts from a row above them (1 pt), and a row after
/// facts counts the block as a row.
#[test]
fn a_row_above_facts_adds_a_row_and_a_one_point_hairline() {
    testing::steps(|case| {
        let palette = case.tokens;
        let without = facts_label_top(palette, false);
        let with = facts_label_top(palette, true);
        assert!(
            (with - without - 57.0).abs() < 0.6,
            "row 56 + hairline 1, got {}",
            with - without
        );
        case.render(
            "studio/a_row_above_facts_adds_a_row_and_a_one_point_hairline",
            [360.0, 100.0],
            |ui, t| {
                settings_card(ui, t, |ui| {
                    settings_facts(ui, t, &[Fact::new("Release", "10.0.8")]);
                });
            },
        );
    });
}

/// A mono fact value is selectable text; a plain one is named for the tree.
#[test]
fn fact_values_can_be_found_and_mono_ones_selected() {
    testing::steps(|case| {
        let palette = case.tokens;
        let t = palette;

        let mut h = testing::builder(palette).build_ui(move |ui| {
            settings_card(ui, &t, |ui| {
                settings_facts(
                    ui,
                    &t,
                    &[Fact::new("Plain", "value-a"), Fact::mono("Id", "0c1f-8c3a")],
                );
            });
        });
        for _ in 0..4 {
            h.step();
        }
        h.get_by_label("value-a");
        assert!(
            h.query_all_by_value("0c1f-8c3a").next().is_some()
                || h.query_all_by_label("0c1f-8c3a").next().is_some()
        );
        case.snapshot(
            &mut h,
            "studio/fact_values_can_be_found_and_mono_ones_selected",
        );
    });
}

/// A row's description is in the accessibility tree.
#[test]
fn a_rows_description_is_named() {
    testing::steps(|case| {
        let palette = case.tokens;
        let t = palette;

        let mut h = testing::builder(palette).build_ui(move |ui| {
            settings_card(ui, &t, |ui| {
                settings_row(
                    ui,
                    &t,
                    {
                        let mut options = SettingsRow::new("Label");
                        options.description = Some("A long description");
                        options
                    },
                    |_| {},
                );
            });
        });
        for _ in 0..4 {
            h.step();
        }
        h.get_by_label("A long description");
        case.snapshot(&mut h, "studio/a_rows_description_is_named");
    });
}

/// A mono fact value is selectable text (a label that cannot select would
/// not copy).
#[test]
fn a_mono_fact_value_is_selectable() {
    testing::steps(|case| {
        let palette = case.tokens;
        let t = palette;

        let mut h = testing::builder(palette).build_ui(move |ui| {
            settings_card(ui, &t, |ui| {
                settings_facts(ui, &t, &[Fact::mono("Id", "0c1f-8c3a")]);
            });
        });
        for _ in 0..4 {
            h.step();
        }
        // A selectable label is focusable text: egui exposes it as a text run
        // with a value; a non-selectable one is named by its label only.
        let node = h
            .query_all_by_value("0c1f-8c3a")
            .next()
            .expect("a selectable text run");
        let r = node.rect();
        let drag = |h: &mut Harness<'_>, pressed: bool, at: egui::Pos2| {
            h.event(egui::Event::PointerMoved(at));
            h.event(egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Default::default(),
            });
            h.step();
        };
        drag(&mut h, true, r.left_center() + egui::vec2(2.0, 0.0));
        h.event(egui::Event::PointerMoved(
            r.right_center() - egui::vec2(2.0, 0.0),
        ));
        h.step();
        drag(&mut h, false, r.right_center() - egui::vec2(2.0, 0.0));
        for _ in 0..3 {
            h.step();
        }
        assert!(
            h.ctx
                .plugin::<egui::text_selection::LabelSelectionState>()
                .lock()
                .has_selection(),
            "dragging across the value selects text"
        );
        case.snapshot(&mut h, "studio/a_mono_fact_value_is_selectable");
    });
}

/// A short mono value ends where a plain one does.
#[test]
fn a_short_mono_value_is_flush_with_a_plain_one() {
    testing::steps(|case| {
        let palette = case.tokens;
        let t = palette;

        let mut h = testing::builder(palette).build_ui(move |ui| {
            settings_card(ui, &t, |ui| {
                settings_facts(
                    ui,
                    &t,
                    &[
                        Fact::new("Plain", "plain-value"),
                        Fact::mono("Id", "8975715167d1"),
                    ],
                );
            });
        });
        for _ in 0..4 {
            h.step();
        }
        let plain = h.get_by_label("plain-value").rect();
        let mono = h
            .query_all_by_value("8975715167d1")
            .next()
            .expect("the mono value")
            .rect();
        assert!(
            (plain.right() - mono.right()).abs() < 0.6,
            "{plain:?} {mono:?}"
        );
        case.snapshot(
            &mut h,
            "studio/a_short_mono_value_is_flush_with_a_plain_one",
        );
    });
}

/// In a narrow card the value goes under its label and does not overlap it.
#[test]
fn facts_stack_in_a_narrow_card() {
    testing::steps(|case| {
        let palette = case.tokens;
        let t = palette;

        let mut h = testing::builder(palette)
            .with_size(egui::vec2(200.0, 300.0))
            .build_ui(move |ui| {
                ui.set_max_width(180.0);
                ui.spacing_mut().item_spacing.y = 0.0;
                settings_card(ui, &t, |ui| {
                    settings_facts(
                        ui,
                        &t,
                        &[Fact::new("Upstream revision", "a-longish-plain-value")],
                    );
                });
            });
        for _ in 0..4 {
            h.step();
        }
        let row = h.get_by_label("Upstream revision").rect();
        let value = h.get_by_label("a-longish-plain-value").rect();
        assert!(value.left() >= row.left() + 15.0, "{row:?} {value:?}");
        assert!(
            value.top() >= row.top() + 7.0 + 15.0,
            "value under the label: {row:?} {value:?}"
        );
        assert!(value.bottom() <= row.bottom(), "{row:?} {value:?}");
        case.snapshot(&mut h, "studio/facts_stack_in_a_narrow_card");
    });
}

const SECTION_INFO: &str = "Credits pay for Tokito AI runs.";

fn section_info_harness(palette: Tokens, dir: tokito_ui::theme::Direction) -> Harness<'static> {
    let t = palette;
    let mut h = testing::builder(palette)
        .with_size(egui::vec2(420.0, 80.0))
        .build_ui(move |ui| {
            tokito_ui::theme::set_direction(ui.ctx(), dir);
            let _ = settings_section_info(ui, &t, "Credits", SECTION_INFO);
        });
    h.run_steps(4);
    h
}

/// The first info heading starts at the top; the plain one sits `s5` lower.
#[test]
fn the_first_section_info_has_no_gap_above() {
    for t in [Tokens::dark(), Tokens::light()] {
        let top_of = |first: bool| {
            let content_top = std::cell::Cell::new(0.0_f32);
            let mut h = testing::builder(t)
                .with_size(egui::vec2(420.0, 80.0))
                .build_ui(|ui| {
                    content_top.set(ui.cursor().top());
                    if first {
                        let _ = settings_section_info_first(ui, &t, "Credits", SECTION_INFO);
                    } else {
                        let _ = settings_section_info(ui, &t, "Credits", SECTION_INFO);
                    }
                });
            h.run_steps(4);
            let heading = h.get_by_role_and_label(egui::accesskit::Role::Heading, "Credits");
            h.get_by_role_and_label(egui::accesskit::Role::Button, SECTION_INFO);
            heading.rect().top() - content_top.get()
        };
        let first = top_of(true);
        let plain = top_of(false);
        assert!(first <= 1.0, "first heading at the content top: {first}");
        assert!(
            (plain - first - t.spacing.s5).abs() < 0.01,
            "plain heading s5 lower: {first} {plain}"
        );
    }
}

/// The info icon sits right after the label, and the label is a heading.
#[test]
fn the_section_info_icon_sits_after_the_label() {
    for t in [Tokens::dark(), Tokens::light()] {
        let h = section_info_harness(t, tokito_ui::theme::Direction::Ltr);
        h.get_by_role_and_label(egui::accesskit::Role::Heading, "Credits");
        let button = h.get_by_role_and_label(egui::accesskit::Role::Button, SECTION_INFO);
        let (_, text_right) = testing::text_span(&h, "Credits");
        assert!(
            button.rect().left() >= text_right,
            "icon after the label: {:?} {text_right}",
            button.rect()
        );
        assert!(
            button.rect().left() < text_right + 13.0 * 8.0,
            "icon right next to the label: {:?} {text_right}",
            button.rect()
        );
    }
}

/// Keyboard focus on the icon shows the explanation.
#[test]
fn the_section_info_shows_on_keyboard_focus() {
    for t in [Tokens::dark(), Tokens::light()] {
        let mut h = section_info_harness(t, tokito_ui::theme::Direction::Ltr);
        assert!(h.query_by_role(egui::accesskit::Role::Tooltip).is_none());
        h.get_by_role_and_label(egui::accesskit::Role::Button, SECTION_INFO)
            .focus();
        h.run_steps(4);
        h.get_by_role(egui::accesskit::Role::Tooltip);
    }
}

/// Under RTL the icon is on the left of the label, which starts at the right.
#[test]
fn the_section_info_mirrors_under_rtl() {
    for t in [Tokens::dark(), Tokens::light()] {
        let h = section_info_harness(t, tokito_ui::theme::Direction::Rtl);
        let button = h.get_by_role_and_label(egui::accesskit::Role::Button, SECTION_INFO);
        let heading = h.get_by_role_and_label(egui::accesskit::Role::Heading, "Credits");
        // The label ("Credits") is about 40 wide and starts at the heading's right edge.
        assert!(
            button.rect().right() <= heading.rect().right() - 30.0
                && button.rect().left() >= heading.rect().left(),
            "icon before the label: {:?} {:?}",
            button.rect(),
            heading.rect()
        );
    }
}
