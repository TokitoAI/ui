//! Screenshot cases for the parts the studio kit touched beyond the chat kit:
//! events, the credits meter, notices, the app header, the save status, the
//! account parts and the settings rows. Each case is a grid or a state, in
//! dark and light.
#![allow(unused_must_use)]
use egui::accesskit::Role;
use egui::{vec2, Key};
use egui_kittest::kittest::{NodeT, Queryable};
use tokito_ui::studio::notices::Notice;
use tokito_ui::{icons::ph, studio::*, testing, theme, Tokens};

fn rtl(ui: &egui::Ui) {
    theme::set_direction(ui.ctx(), theme::Direction::Rtl);
}

// ---------------------------------------------------------------------------
// Events and activity
// ---------------------------------------------------------------------------

fn events(ui: &mut egui::Ui, t: &Tokens) {
    chat_event(ui, t, ph::CHECK, "Updated parts · 3 steps");
    chat_event(
        ui,
        t,
        ph::WARNING,
        "A longer system note that has to wrap onto a second line in a narrow column",
    );
    chat_live_event(ui, t, "Checking availability", Some("47s"));
    chat_live_event(ui, t, "Searching the catalog", None);
    ui.add_space(t.spacing.s2);
    chat_activity(
        ui,
        t,
        "a",
        "Working on it",
        "Looking through the catalog for a matching part",
    );
    ui.add_space(t.spacing.s2);
    chat_activity(ui, t, "b", "Thinking", "");
}

#[test]
fn events_and_activity() {
    testing::steps(|case| {
        case.render("studio/events-grid", [420.0, 420.0], events);
        case.render("studio/events-rtl", [420.0, 420.0], |ui, t| {
            rtl(ui);
            events(ui, t);
        });
        case.render("studio/events-narrow", [260.0, 500.0], |ui, t| {
            events(ui, t)
        });
    });
}

// ---------------------------------------------------------------------------
// The credits meter
// ---------------------------------------------------------------------------

fn meters(ui: &mut egui::Ui, t: &Tokens, rows: &[(u8, &str, bool, bool, bool)]) {
    ui.spacing_mut().item_spacing.y = 0.0;
    settings_card(ui, t, |ui| {
        for (used, left, exhausted, topup, stale) in rows.iter().copied() {
            let right = format!("{used}% used");
            let mut m = UsageMeter::new("This week", left, "635", used);
            m.level = UsageLevel::from(used, exhausted, topup);
            m.reset_text = "Resets Mon 5:30 AM";
            m.right_text = if stale { "Updating…" } else { &right };
            m.right_spinner = stale;
            m.stale = stale;
            usage_meter(ui, t, m);
        }
    });
}

#[test]
fn credits_meter_levels_and_states() {
    testing::steps(|case| {
        case.render("studio/meter-levels", [560.0, 380.0], |ui, t| {
            meters(
                ui,
                t,
                &[
                    (20, "508", false, false, false),
                    (60, "254", false, false, false),
                    (82, "114", false, false, false),
                    (100, "0", true, false, false),
                ],
            );
        });
        case.render("studio/meter-topup-and-stale", [560.0, 200.0], |ui, t| {
            meters(
                ui,
                t,
                &[
                    (100, "372", false, true, false),
                    (35, "412", false, false, true),
                ],
            );
        });
        case.render("studio/meter-rtl", [560.0, 200.0], |ui, t| {
            rtl(ui);
            meters(
                ui,
                t,
                &[
                    (35, "412", false, false, false),
                    (82, "114", false, false, false),
                ],
            );
        });
    });
}

// ---------------------------------------------------------------------------
// Notices
// ---------------------------------------------------------------------------

#[test]
fn notices_view_filter_and_direction() {
    testing::steps(|case| {
        let t = case.tokens;
        let notices: &'static [Notice<'static>] = tokito_ui::studio::THIRD_PARTY_NOTICES;
        let mut rh = testing::builder(t)
            .with_size([560.0, 320.0])
            .build_ui(move |ui| {
                rtl(ui);
                notices_view(ui, &t, notices);
            });
        rh.run_steps(4);
        let title = testing::text_span(&rh, "Phosphor Icons");
        let summary = testing::text_span(&rh, "MIT · Copyright (c) 2020 Phosphor Icons");
        let caret = testing::text_span(&rh, tokito_ui::icons::ph::CARET_LEFT);
        assert!(
            (title.1 - summary.1).abs() < 1.0 && title.1 > 280.0,
            "RTL notice text shares its right edge: {title:?} {summary:?}"
        );
        assert!(
            title.1 < caret.0 && caret.1 > 500.0,
            "the caret sits at the right end, before the text: {caret:?} {title:?}"
        );
        case.snapshot(&mut rh, "studio/notices-rtl");
        rh.get_by_label("Phosphor Icons").click();
        rh.run_steps(4);
        case.snapshot(&mut rh, "studio/notices-rtl-expanded");
        let mut h = testing::builder(t)
            .with_size([560.0, 320.0])
            .build_ui(move |ui| notices_view(ui, &t, notices));
        h.run_steps(4);
        h.get_by_role_and_label(Role::SearchInput, "Filter by crate or licence")
            .focus();
        h.run_steps(2);
        case.snapshot(&mut h, "studio/notices-filter-focused");
        h.get_by_role_and_label(Role::SearchInput, "Filter by crate or licence")
            .type_text("zzzz");
        h.run_steps(4);
        assert!(
            testing::painted_text(&h)
                .iter()
                .any(|(text, ..)| text == "No notices match."),
            "the empty state is shown"
        );
        case.snapshot(&mut h, "studio/notices-nothing-matches");
    });
}

// ---------------------------------------------------------------------------
// App header
// ---------------------------------------------------------------------------

fn header(
    ui: &mut egui::Ui,
    t: &Tokens,
    status: Option<SaveStatusView<'_>>,
    editing: bool,
    attention: bool,
    ring: bool,
) {
    let orgs = [AccountOrg::new("o", "Personal", true)];
    let info = AccountInfo::new("Ada Lovelace", "ada@example.com", &orgs);
    let mut name = String::from("Power supply board");
    let mut is_editing = editing;
    let mut extras = AccountExtras::default();
    extras.attention = attention;
    if ring {
        extras.usage = Some(UsageRing::for_window(82, false, false));
        extras.plan_line = Some(AccountPlanLine::new(
            tokito_ui::studio::PlanIcon::Bundled(tokito_ui::studio::Plan::Pro),
            "Pro plan",
            "114 credits left",
        ));
    }
    let _ = studio_header_with(
        ui,
        t,
        &mut name,
        &mut is_editing,
        status.as_ref(),
        "acct",
        &AccountSlot::SignedIn(info),
        &extras,
    );
}

fn status<'a>(label: Option<&'a str>, tone: SaveTone, busy: bool) -> SaveStatusView<'a> {
    SaveStatusView::new(
        if tone == SaveTone::Attention {
            ph::CLOUD_WARNING
        } else if busy {
            ph::ARROWS_CLOCKWISE
        } else {
            ph::CLOUD_CHECK
        },
        label,
        tone,
        busy,
    )
}

#[test]
fn app_header_at_every_width_and_state() {
    testing::steps(|case| {
        let saved = |label| Some(status(label, SaveTone::Neutral, false));
        case.render("studio/header-wide", [820.0, 80.0], |ui, t| {
            header(
                ui,
                t,
                saved(Some("Saved on this computer")),
                false,
                false,
                false,
            )
        });
        case.render("studio/header-medium", [520.0, 80.0], |ui, t| {
            header(
                ui,
                t,
                saved(Some("Offline, your work is safe")),
                false,
                false,
                false,
            )
        });
        case.render("studio/header-narrow", [380.0, 80.0], |ui, t| {
            header(
                ui,
                t,
                saved(Some("Saved on this computer")),
                false,
                false,
                false,
            )
        });
        case.render("studio/header-very-narrow", [280.0, 80.0], |ui, t| {
            header(ui, t, saved(Some("Saved")), false, false, false)
        });
        case.render("studio/header-renaming", [820.0, 80.0], |ui, t| {
            header(ui, t, saved(Some("Saved")), true, false, false)
        });
        case.render(
            "studio/header-usage-ring-and-plan",
            [820.0, 80.0],
            |ui, t| header(ui, t, saved(Some("Saved")), false, false, true),
        );
        case.render("studio/header-attention", [820.0, 80.0], |ui, t| {
            header(
                ui,
                t,
                Some(status(Some("Sync needs you"), SaveTone::Attention, false)),
                false,
                true,
                false,
            )
        });
        case.render("studio/header-rtl", [820.0, 80.0], |ui, t| {
            rtl(ui);
            header(ui, t, saved(Some("Saved")), false, false, true)
        });
    });
}

#[test]
fn the_header_and_its_status_are_named_for_assistive_technology() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t).with_size([820.0, 80.0]).build_ui_state(
            move |ui, open: &mut bool| {
                let v = status(Some("Sync needs you"), SaveTone::Attention, false).open(*open);
                header(ui, &t, Some(v), false, false, false);
            },
            false,
        );
        h.run_steps(4);
        h.get_by_role_and_label(Role::Banner, "Project controls");
        h.get_by_role_and_label(Role::Button, "Back");
        let button = h.get_by_role_and_label(Role::Button, "Sync needs you");
        let data = button.accesskit_node().data().clone();
        assert_eq!(data.description(), Some("needs attention"));
        assert_eq!(data.has_popup(), Some(egui::accesskit::HasPopup::Dialog));
        assert_eq!(data.is_expanded(), Some(false));
        // The status is also read out politely when it changes.
        assert_eq!(
            h.query_all_by_role(Role::Status)
                .filter(|n| n.accesskit_node().label().as_deref() == Some("Sync needs you"))
                .count(),
            1
        );
        *h.state_mut() = true;
        h.run_steps(3);
        assert_eq!(
            h.get_by_role_and_label(Role::Button, "Sync needs you")
                .accesskit_node()
                .data()
                .is_expanded(),
            Some(true),
            "the button says its popover is open"
        );
        case.snapshot(&mut h, "studio/header-status-popover-open");
    });
}

// ---------------------------------------------------------------------------
// Save status
// ---------------------------------------------------------------------------

#[test]
fn save_status_every_state() {
    testing::steps(|case| {
        case.render("studio/save-status-states", [520.0, 240.0], |ui, t| {
            for v in [
                status(Some("Saved on this computer"), SaveTone::Neutral, false),
                status(Some("Saving…"), SaveTone::Neutral, true),
                status(Some("Offline, your work is safe"), SaveTone::Neutral, false),
                status(Some("Sync needs you"), SaveTone::Attention, false),
                status(None, SaveTone::Neutral, false),
                status(Some("Saved on this computer"), SaveTone::Neutral, false).open(true),
            ] {
                ui.horizontal(|ui| {
                    let _ = save_status(ui, t, ("s", v.label, v.open), &v);
                });
            }
        });
        case.render("studio/save-status-rtl", [520.0, 140.0], |ui, t| {
            rtl(ui);
            // A column that starts at the start edge: the rows share the right
            // edge in RTL, as they share the left edge in LTR.
            ui.with_layout(theme::vertical(ui.ctx()), |ui| {
                for v in [
                    status(Some("Saved on this computer"), SaveTone::Neutral, false),
                    status(Some("Sync needs you"), SaveTone::Attention, false),
                ] {
                    let _ = save_status(ui, t, ("s", v.label), &v);
                }
            });
        });
    });
}

// ---------------------------------------------------------------------------
// Account
// ---------------------------------------------------------------------------

#[test]
fn account_parts_in_their_states() {
    testing::steps(|case| {
        let long_orgs = [
            AccountOrg::new("o1", "Personal", false),
            AccountOrg::new("o2", "Northwind Robotics and Partners", true),
        ];
        case.render("studio/account-chips", [560.0, 220.0], |ui, t| {
            let orgs = [AccountOrg::new("o", "Personal", true)];
            let named = AccountInfo::new("Ada Lovelace", "ada@example.com", &orgs);
            let unnamed = AccountInfo::new("", "grace.hopper@example.com", &orgs);
            let long = AccountInfo::new(
                "Maximilian Alexander von Humboldt",
                "max@example.com",
                &long_orgs,
            );
            ui.horizontal(|ui| {
                let _ = account_chip(ui, t, &named);
                let _ = account_chip(ui, t, &unnamed);
            });
            ui.add_space(t.spacing.s3);
            ui.horizontal(|ui| {
                let _ = account_chip_limited(ui, t, &long, 220.0);
                let _ = account_chip_attention(ui, t, &named, f32::INFINITY, false, true);
                let _ = account_chip_open(ui, t, &named, f32::INFINITY, true);
            });
        });
        case.render("studio/account-nav-items", [360.0, 220.0], |ui, t| {
            let orgs = [AccountOrg::new("o", "Personal", true)];
            let info = AccountInfo::new("Ada Lovelace", "ada@example.com", &orgs);
            let _ = nav_account_item(ui, t, Some(&info), false);
            let _ = nav_account_item(ui, t, Some(&info), true);
            let _ = nav_account_item(ui, t, None, false);
        });
        case.render("studio/account-nav-items-rtl", [360.0, 220.0], |ui, t| {
            rtl(ui);
            let orgs = [AccountOrg::new("o", "Personal", true)];
            let info = AccountInfo::new("Ada Lovelace", "ada@example.com", &orgs);
            let _ = nav_account_item(ui, t, Some(&info), true);
            let _ = nav_account_item(ui, t, None, false);
        });
        case.render(
            "studio/account-provider-buttons",
            [420.0, 200.0],
            |ui, t| {
                let _ = provider_button(
                    ui,
                    t,
                    ProviderMark::Google,
                    "Continue with Google",
                    280.0,
                    36.0,
                    true,
                );
                ui.add_space(t.spacing.s2);
                let _ = provider_button(
                    ui,
                    t,
                    ProviderMark::Github,
                    "Continue with GitHub",
                    280.0,
                    36.0,
                    true,
                );
                ui.add_space(t.spacing.s2);
                let _ = provider_button(
                    ui,
                    t,
                    ProviderMark::Github,
                    "Continue with GitHub",
                    280.0,
                    36.0,
                    false,
                );
            },
        );
        case.render("studio/account-slots", [560.0, 200.0], |ui, t| {
            let orgs = [AccountOrg::new("o", "Personal", true)];
            let info = AccountInfo::new("Ada Lovelace", "ada@example.com", &orgs);
            for slot in [
                AccountSlot::Gear,
                AccountSlot::SignedOut,
                AccountSlot::SignedIn(info),
            ] {
                let _ = account_slot(ui, t, "slot", &slot);
                ui.add_space(t.spacing.s2);
            }
        });
    });
}

#[test]
fn the_code_input_in_its_states() {
    testing::steps(|case| {
        let t = case.tokens;
        case.render("studio/code-input-states", [420.0, 220.0], |ui, t| {
            let mut empty = String::new();
            let mut partial = String::from("4821");
            let mut complete = String::from("48210733");
            let _ = code_input(ui, t, "a", &mut empty, 240.0);
            ui.add_space(t.spacing.s2);
            let _ = code_input(ui, t, "b", &mut partial, 240.0);
            ui.add_space(t.spacing.s2);
            let _ = code_input(ui, t, "c", &mut complete, 240.0);
        });
        let mut h = testing::builder(t)
            .with_size([420.0, 140.0])
            .build_ui_state(
                move |ui, (value, wrong): &mut (String, bool)| {
                    let out = code_input(ui, &t, "code", value, 240.0);
                    // The flag is true only for the frame that typed the digits.
                    *wrong |= out.non_ascii_digits;
                    if *wrong {
                        ui.add_space(t.spacing.s1);
                        ui.colored_label(t.colors.destructive, "Use the digits 0–9.");
                    }
                },
                (String::new(), false),
            );
        h.run_steps(3);
        h.get_by_role_and_label(Role::TextInput, "Verification code")
            .focus();
        h.run_steps(2);
        h.get_by_role_and_label(Role::TextInput, "Verification code")
            .type_text("²³");
        h.run_steps(3);
        assert!(h.state().1, "digits from another script are reported");
        assert_eq!(h.state().0, "", "and dropped from the value");
        case.snapshot(&mut h, "studio/code-input-invalid-digits");
    });
}

// ---------------------------------------------------------------------------
// Settings
// ---------------------------------------------------------------------------

fn rows(ui: &mut egui::Ui, t: &Tokens) {
    ui.spacing_mut().item_spacing.y = 0.0;
    settings_page(ui, t, "Account", |ui| {
        settings_section_first(ui, t, "Profile");
        settings_card(ui, t, |ui| {
            let o = SettingsRow::new("Plain row");
            settings_row(ui, t, o, |_| {});
            let mut o = SettingsRow::new("Link row");
            o.description = Some("Opens something else");
            o.clickable = true;
            o.leading = Some(Leading::Glyph(ph::GEAR_SIX));
            settings_row(ui, t, o, |_| {});
            let mut o = SettingsRow::new("Prominent row");
            o.prominent = true;
            settings_row(ui, t, o, |_| {});
            let mut o = SettingsRow::new("A row with a problem");
            o.error = Some("This value was not accepted.");
            settings_row(ui, t, o, |_| {});
            let mut o = SettingsRow::new("A row that did not save");
            o.warning = Some("We could not reach the server.");
            settings_row(ui, t, o, |_| {});
        });
        settings_footnote(ui, t, "Changes apply to every project you open.");
    });
}

#[test]
fn settings_rows_and_page_in_both_directions() {
    testing::steps(|case| {
        case.render("studio/settings-rows", [520.0, 480.0], rows);
        case.render("studio/settings-rows-rtl", [520.0, 480.0], |ui, t| {
            rtl(ui);
            rows(ui, t);
        });
        case.render("studio/settings-field-states", [420.0, 320.0], |ui, t| {
            let mut v = String::from("Ada");
            for (n, status) in [
                FieldStatus::Idle,
                FieldStatus::Saving,
                FieldStatus::Saved(std::time::Instant::now()),
                FieldStatus::Invalid("Use at most 40 characters"),
                FieldStatus::Failed("Could not save"),
            ]
            .into_iter()
            .enumerate()
            {
                let _ = inline_text_field(ui, t, ("f", n), &mut v, "Name", 280.0, status);
                ui.add_space(t.spacing.s2);
            }
        });
        case.render(
            "studio/settings-field-states-rtl",
            [420.0, 220.0],
            |ui, t| {
                rtl(ui);
                let mut v = String::from("Ada");
                for (n, status) in [
                    FieldStatus::Idle,
                    FieldStatus::Saving,
                    FieldStatus::Failed("Could not save"),
                ]
                .into_iter()
                .enumerate()
                {
                    let _ = inline_text_field(ui, t, ("f", n), &mut v, "Name", 280.0, status);
                    ui.add_space(t.spacing.s2);
                }
            },
        );
    });
}

#[test]
fn the_settings_shell_names_its_regions_and_mirrors() {
    testing::steps(|case| {
        for rtl_on in [false, true] {
            let t = case.tokens;
            let mut h = testing::builder(t)
                .with_size([640.0, 260.0])
                .build_ui(move |ui| {
                    if rtl_on {
                        rtl(ui);
                    }
                    settings_shell(
                        ui,
                        &t,
                        180.0,
                        240.0,
                        "content",
                        |ui| {
                            let _ = nav_account_item(ui, &t, None, true);
                        },
                        |ui| rows(ui, &t),
                    );
                });
            h.run_steps(4);
            h.get_by_role_and_label(Role::Navigation, "Settings");
            h.get_by_role_and_label(Role::Main, "Settings");
            case.snapshot(
                &mut h,
                if rtl_on {
                    "studio/settings-shell-rtl"
                } else {
                    "studio/settings-shell"
                },
            );
        }
        let _ = (vec2(0.0, 0.0), Key::A);
    });
}

#[test]
fn quiet_settings_change_edges_without_moving_rows() {
    for original in [Tokens::dark(), Tokens::light()] {
        let render = |t: Tokens| {
            let mut h = testing::builder(t)
                .with_size([520.0, 480.0])
                .build_ui(|ui| {
                    rows(ui, &t);
                    tokito_ui::components::text_button(
                        ui,
                        &t,
                        tokito_ui::components::ButtonKind::Secondary,
                        "Manage",
                        34.0,
                    );
                });
            h.run_steps(3);
            testing::snapshot_image(&mut h, &t)
        };
        let quiet = original.with_quiet_surfaces();
        let before = render(original);
        let after = render(quiet);
        assert_eq!(before.dimensions(), after.dimensions());
        assert_ne!(before, after);
        let count = |image: &image::RgbaImage, color: egui::Color32| {
            image.pixels().filter(|p| p.0 == color.to_array()).count()
        };
        assert!(
            count(&after, quiet.colors.surface_edge())
                > count(&before, quiet.colors.surface_edge())
        );
        assert!(count(&after, original.colors.border) < count(&before, original.colors.border));
    }
}

#[test]
fn quiet_surfaces_keep_button_segment_and_scrollbar_contrast() {
    use tokito_ui::components::{menu_scroll, segmented, text_button, ButtonKind};
    for t in [Tokens::dark(), Tokens::light()] {
        let render = |p: Tokens| {
            let mut h = testing::builder(p).with_size([320., 450.]).build_ui(|ui| {
                text_button(ui, &p, ButtonKind::Secondary, "Manage", 34.);
                chat_composer(ui, &p, &mut ChatComposerState::default(), "Ask a question");
                tokito_ui::components::card(ui, &p, "Sign in", vec2(160., 40.), |_| {});
                tokito_ui::components::Card::new()
                    .accessible_name("Open")
                    .interactive(true)
                    .show(ui, &p, |ui, _| {
                        ui.label("Open");
                    });
                segmented(ui, &p, "Side", &["Front", "Back"], &mut 0, 200.);
                menu_scroll(ui, &p, "scroll", |ui| {
                    assert_eq!(
                        ui.visuals().widgets.inactive.bg_fill,
                        t.colors.border_strong
                    );
                    for _ in 0..20 {
                        ui.label("Row");
                    }
                });
            });
            h.run_steps(3);
            testing::snapshot_image(&mut h, &p)
        };
        assert!(testing::contrast(t.colors.border, t.colors.card) >= 3.0);
        assert!(testing::contrast(t.colors.border_strong, t.colors.popover) >= 3.0);
        assert!(render(t) == render(t.with_quiet_surfaces()));
    }
}

#[test]
fn quiet_surfaces_keep_chat_button_edges() {
    for t in [Tokens::dark(), Tokens::light()] {
        let render = |p: Tokens| {
            let mut h = testing::builder(p).with_size([440., 260.]).build_ui(|ui| {
                bubble(
                    ui,
                    &p,
                    "message",
                    BubbleOptions::new()
                        .variant(BubbleVariant::Outline)
                        .button("Inspect")
                        .reactions(BubbleReactions::new().button("+", "React")),
                    |ui| ui.label("Details"),
                );
                marker(
                    ui,
                    &p,
                    "checkpoint",
                    MarkerOptions::new("Checkpoint")
                        .variant(MarkerVariant::Separator)
                        .action("Restore", "Restore checkpoint"),
                );
            });
            h.run_steps(3);
            let image = h.render().unwrap();
            ["Inspect", "React", "Restore checkpoint"].map(|label| {
                let rect = h.get_by_label(label).rect() * h.ctx.pixels_per_point();
                assert!(rect.is_positive());
                image::imageops::crop_imm(
                    &image,
                    rect.left() as u32,
                    rect.top() as u32,
                    rect.width() as u32,
                    rect.height() as u32,
                )
                .to_image()
            })
        };
        assert!(render(t) == render(t.with_quiet_surfaces()));
    }
}
