use egui::{Color32, Id, Key, Modifiers};
use tokito_ui::{a11y, focus, icons::ph, keyboard, motion, testing, theme, Tokens};

fn luminance(c: Color32) -> f64 {
    let linear = |channel: u8| {
        let x = f64::from(channel) / 255.0;
        if x <= 0.04045 {
            x / 12.92
        } else {
            ((x + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * linear(c.r()) + 0.7152 * linear(c.g()) + 0.0722 * linear(c.b())
}

fn contrast(name: &str, fg: Color32, bg: Color32, minimum: f64) {
    let (a, b) = (luminance(fg), luminance(bg));
    let ratio = (a.max(b) + 0.05) / (a.min(b) + 0.05);
    assert!(
        ratio >= minimum,
        "{name} has {ratio:.3} to 1 for {fg:?} on {bg:?}, needs {minimum}"
    );
}

fn palette(ui: &mut egui::Ui, t: &Tokens) {
    let pairs = [
        ("Background", t.background(), t.foreground()),
        ("Card", t.card, t.card_foreground),
        ("Popover", t.popover, t.popover_foreground),
        ("Primary", t.primary, t.primary_foreground),
        ("Secondary", t.secondary, t.secondary_foreground),
        ("Muted", t.muted, t.muted_foreground),
        ("Accent", t.accent, t.accent_foreground),
        ("Brand", t.accent, t.accent_ink),
        ("Highlight", t.accent_surface, t.accent_surface_foreground),
        ("Destructive", t.destructive(), t.destructive_foreground),
        ("Success", t.success, t.success_foreground),
        ("Warning", t.warning, t.warning_foreground),
        ("Info", t.info, t.info_foreground),
        ("Sidebar", t.sidebar, t.sidebar_foreground),
        (
            "Sidebar primary",
            t.sidebar_primary,
            t.sidebar_primary_foreground,
        ),
        (
            "Sidebar accent",
            t.sidebar_accent,
            t.sidebar_accent_foreground,
        ),
    ];
    ui.heading("Surface and text");
    egui::Grid::new("pairs")
        .num_columns(4)
        .spacing([t.space_2, t.space_2])
        .show(ui, |ui| {
            for (i, (name, bg, fg)) in pairs.iter().copied().enumerate() {
                contrast(name, fg, bg, 4.5);
                let (r, _) = ui.allocate_exact_size(egui::vec2(150.0, 48.0), egui::Sense::hover());
                ui.painter().rect_filled(r, t.rounding_sm(), bg);
                ui.painter().text(
                    r.center(),
                    egui::Align2::CENTER_CENTER,
                    name,
                    egui::TextStyle::Body.resolve(ui.style()),
                    fg,
                );
                if i % 4 == 3 {
                    ui.end_row();
                }
            }
        });
    let chart = [
        t.chart_1, t.chart_2, t.chart_3, t.chart_4, t.chart_5, t.chart_6, t.chart_7, t.chart_8,
    ];
    contrast("danger", t.danger_ink(), t.danger, 4.5);
    contrast("danger wash", t.danger, t.danger_soft(), 4.5);
    contrast("success wash", t.success, t.success_soft, 4.5);
    contrast("info wash", t.info, t.info_soft, 4.5);
    for fill in t.avatar_palette {
        contrast("avatar", t.avatar_foreground, fill, 4.5);
    }
    for surface in [
        t.bg,
        t.bg_chrome,
        t.card,
        t.card_hover,
        t.popover,
        t.sidebar,
    ] {
        for text in [t.text, t.text_2, t.text_3] {
            contrast("body", text, surface, 4.5);
        }
        for ink in [
            t.border,
            t.border_soft,
            t.border_strong,
            t.input,
            t.ring,
            t.sidebar_border,
            t.sidebar_ring,
        ] {
            contrast("control", ink, surface, 3.0);
        }
        for ink in chart {
            contrast("chart", ink, surface, 3.0);
        }
    }
    for (label, inks) in [
        ("Charts", chart.as_slice()),
        (
            "Borders and focus",
            &[
                t.border_soft,
                t.border,
                t.border_strong,
                t.input,
                t.ring,
                t.sidebar_ring,
            ][..],
        ),
    ] {
        ui.label(label);
        ui.horizontal(|ui| {
            for ink in inks {
                let (r, _) = ui.allocate_exact_size(egui::vec2(66.0, 32.0), egui::Sense::hover());
                ui.painter().rect_filled(r, t.rounding_xs(), *ink);
            }
        });
    }
}

#[test]
fn semantic_contrast_and_persistence() {
    for (name, presets) in [
        ("default", [Tokens::dark(), Tokens::light()]),
        (
            "high-contrast",
            [Tokens::high_contrast_dark(), Tokens::high_contrast_light()],
        ),
    ] {
        for t in presets {
            #[cfg(feature = "serde")]
            assert_eq!(
                serde_json::from_str::<Tokens>(&serde_json::to_string(&t).unwrap()).unwrap(),
                t
            );
            let mut h = testing::builder(t)
                .with_size([680.0, 470.0])
                .build_ui(|ui| palette(ui, &t));
            h.run_steps(3);
            assert_eq!(theme::tokens(&h.ctx), t);
            testing::assert_snapshot(&mut h, &format!("foundation/{name}"), &t);
        }
    }
}

#[test]
fn runtime_preferences_and_input_clock() {
    testing::steps(
        "foundation/preferences",
        egui::vec2(280.0, 100.0),
        |ui, _| {
            let t = theme::tokens(ui.ctx());
            ui.colored_label(t.text, if t.dark { "Dark" } else { "Light" });
            ui.label(if motion::reduced(ui.ctx()) {
                "Reduced motion"
            } else {
                "Full motion"
            });
        },
        |h, t, capture| {
            let start = h.ctx.input(|i| i.time);
            h.run_steps(6);
            assert!(
                (h.ctx.input(|i| i.time) - start - 6.0 * f64::from(testing::STEP_SECONDS)).abs()
                    < 1e-5
            );
            let mut custom = *t;
            custom.motion.reduced = true;
            theme::apply(&h.ctx, &custom);
            theme::set_direction(&h.ctx, theme::Direction::Rtl);
            h.run_steps(2);
            assert_eq!(
                theme::directional_icon(&h.ctx, ph::CARET_LEFT),
                ph::CARET_RIGHT
            );
            assert_eq!(motion::factor(&h.ctx), 0.0);
            assert_eq!(motion::animate(&h.ctx, Id::unique("move"), true, 2.0), 1.0);
            assert_eq!(
                a11y::name(&format!("{}  Save  {}", ph::CHECK, ph::PLUS)),
                "Save"
            );
            capture(h, "custom");
            theme::follow_system(&h.ctx);
            let os = if t.dark {
                egui::Theme::Light
            } else {
                egui::Theme::Dark
            };
            h.input_mut().system_theme = Some(os);
            h.run_steps(2);
            assert_eq!(h.ctx.theme(), os);
            assert_ne!(theme::tokens(&h.ctx).dark, t.dark);
            capture(h, "system");
            assert!(!motion::reduced(&h.ctx));
            h.ctx.global_style_mut(|style| style.animation_time = 0.0);
            assert!(motion::reduced(&h.ctx));
            assert_eq!(motion::factor(&h.ctx), 0.0);
        },
    );
}

#[test]
fn focus_trap_walks_in_both_directions_and_restores_trigger() {
    let ids = ["trigger", "first", "last"].map(Id::unique);
    for t in [Tokens::dark(), Tokens::light()] {
        let mut h = testing::builder(t)
            .with_size([340.0, 160.0])
            .build_ui_state(
                move |ui, trap: &mut Option<focus::FocusTrap>| {
                    if let Some(trap) = trap {
                        trap.contain(ui.ctx(), &ids[1..]);
                    }
                    for (id, label) in ids.into_iter().zip(["Open", "First", "Last"]) {
                        let r = ui.allocate_space(egui::vec2(180.0, t.control_sm)).1;
                        let response = ui.interact(r, id, egui::Sense::click());
                        a11y::describe(&response, egui::Role::Button, label);
                        ui.painter().text(
                            r.center(),
                            egui::Align2::CENTER_CENTER,
                            label,
                            egui::TextStyle::Button.resolve(ui.style()),
                            t.text,
                        );
                        focus::ring(ui, &t, &response);
                    }
                },
                None,
            );
        h.ctx.memory_mut(|m| m.request_focus(ids[0]));
        *h.state_mut() = Some(focus::FocusTrap::open(&h.ctx, ids[1]));
        h.run_steps(2);
        assert!(h.ctx.memory(|m| m.has_focus(ids[1])));
        testing::assert_snapshot(&mut h, "foundation/trap-open", &t);
        for (modifiers, id) in [(Modifiers::SHIFT, ids[2]), (Modifiers::NONE, ids[1])] {
            h.key_press_modifiers(modifiers, Key::Tab);
            h.run_steps(3);
            assert!(h.ctx.memory(|m| m.has_focus(id)));
            if modifiers.shift {
                testing::assert_snapshot(&mut h, "foundation/trap-backward", &t);
            }
        }
        testing::assert_snapshot(&mut h, "foundation/trap", &t);
        let trap = h.state_mut().take().unwrap();
        trap.close(&h.ctx);
        h.run_steps(2);
        assert!(h.ctx.memory(|m| m.has_focus(ids[0])));
        testing::assert_snapshot(&mut h, "foundation/return", &t);
    }
}

#[test]
fn keyboard_scope_and_typeahead_timeout() {
    let labels = ["Apple", "Berry", "Blueberry", "Bread"];
    let row_ids = labels.map(Id::unique);
    let group = Id::unique("fruit");
    testing::snapshot(
        "foundation/roving",
        egui::vec2(220.0, 200.0),
        |ui, t| {
            let items = std::array::from_fn::<_, 4, _>(|i| (row_ids[i], labels[i], i != 1));
            for (id, label, enabled) in items {
                let rect = ui.allocate_space(egui::vec2(178.0, t.control_sm)).1;
                let response = ui.interact(rect, id, egui::Sense::click());
                a11y::describe(&response, egui::Role::MenuItem, label);
                if !enabled {
                    a11y::disabled(&response);
                }
                ui.painter().text(
                    rect.center(),
                    egui::Align2::CENTER_CENTER,
                    label,
                    egui::TextStyle::Body.resolve(ui.style()),
                    if enabled { t.text } else { t.text_disabled },
                );
                focus::ring(ui, t, &response);
            }
            keyboard::RovingFocus::new(group, keyboard::Axis::Vertical).update(ui.ctx(), &items, 0);
        },
        |h, _| {
            let mut prefix = keyboard::Typeahead::default();
            assert_eq!(prefix.push("B", 0.0), "b");
            assert_eq!(prefix.match_next(&labels, 0), Some(1));
            assert_eq!(prefix.push("b", 0.1), "b");
            assert_eq!(prefix.match_next(&labels, 1), Some(2));
            assert_eq!(prefix.push("l", 0.2), "bl");
            assert_eq!(prefix.push("a", 0.72), "a");
            h.ctx.memory_mut(|m| m.request_focus(row_ids[0]));
            h.key_press(Key::ArrowDown);
            h.run_steps(3);
            assert!(h.ctx.memory(|m| m.has_focus(row_ids[2])));
            keyboard::claim_escape(&h.ctx, group);
            keyboard::claim_escape(&h.ctx, row_ids[2]);
            assert_eq!(keyboard::escape_owner(&h.ctx), Some(row_ids[2]));
        },
    );
}
