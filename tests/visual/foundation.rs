use egui::{Color32, Id, Key, Modifiers};
use egui_kittest::kittest::Queryable;
use tokito_ui::{a11y, focus, icons::ph, keyboard, motion, testing, theme, Tokens};

fn contrast(name: &str, fg: Color32, bg: Color32, minimum: f64) {
    let ratio = testing::contrast(fg, bg);
    assert!(
        ratio >= minimum,
        "{name} has {ratio:.3} to 1 for {fg:?} on {bg:?}, needs {minimum}"
    );
}

fn palette(ui: &mut egui::Ui, t: &Tokens) {
    let pairs = [
        ("Background", t.colors.background, t.colors.foreground),
        ("Card", t.colors.card, t.colors.foreground),
        ("Popover", t.colors.popover, t.colors.foreground),
        ("Primary", t.colors.primary, t.colors.primary_foreground),
        ("Muted", t.colors.muted, t.colors.muted_foreground),
        ("Highlight", t.colors.muted, t.colors.foreground),
        ("Violet", t.colors.violet, t.colors.background),
        (
            "Destructive",
            t.colors.destructive,
            t.colors.destructive_foreground,
        ),
        ("Success", t.colors.success, t.colors.success_foreground),
        ("Warning", t.colors.warning, t.colors.warning_foreground),
        ("Info", t.colors.info, t.colors.info_foreground),
    ];
    for track in [t.colors.border_strong, t.colors.primary] {
        contrast("switch thumb", t.colors.switch_thumb, track, 3.0);
    }
    ui.horizontal(|ui| {
        for (mut on, label) in [(false, "Notifications"), (true, "Updates")] {
            tokito_ui::components::switch(ui, t, &mut on, label);
        }
    });
    for track in [t.colors.slider_track, t.colors.slider_fill] {
        contrast("slider thumb on track", t.colors.slider_thumb, track, 3.0);
        contrast("slider track", track, t.colors.background, 3.0);
    }
    contrast(
        "slider thumb on background",
        t.colors.slider_thumb,
        t.colors.background,
        3.0,
    );
    let stops = [1, 10, 100].map(|value| tokito_ui::components::TierStop {
        value,
        label: value.to_string(),
        detail: format!("{value} units"),
    });
    let _ = tokito_ui::components::tier_slider(
        ui,
        t,
        "contrast-slider",
        "Quantity",
        &stops,
        10,
        "10 units",
        Some(1),
    );
    ui.heading("Surface and text");
    egui::Grid::new("pairs")
        .num_columns(4)
        .spacing([t.spacing.s2, t.spacing.s2])
        .show(ui, |ui| {
            for (i, (name, bg, fg)) in pairs.iter().copied().enumerate() {
                contrast(name, fg, bg, 4.5);
                let (r, _) = ui.allocate_exact_size(egui::vec2(150.0, 48.0), egui::Sense::hover());
                ui.painter().rect_filled(r, t.radius.rounding_sm(), bg);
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
        t.colors.chart_1,
        t.colors.chart_2,
        t.colors.chart_3,
        t.colors.chart_4,
        t.colors.chart_5,
        t.colors.chart_6,
        t.colors.chart_7,
        t.colors.chart_8,
    ];
    contrast(
        "danger",
        t.colors.destructive_foreground,
        t.colors.destructive,
        4.5,
    );
    contrast(
        "danger wash",
        t.colors.destructive,
        t.colors.destructive_soft,
        4.5,
    );
    contrast("success wash", t.colors.success, t.colors.success_soft, 4.5);
    contrast("info wash", t.colors.info, t.colors.info_soft, 4.5);
    for fill in t.colors.avatar_palette {
        contrast("avatar", t.colors.avatar_foreground, fill, 4.5);
    }
    for surface in [
        t.colors.background,
        t.colors.popover,
        t.colors.card,
        t.colors.card_hover,
    ] {
        for text in [
            t.colors.foreground,
            t.colors.subtle_foreground,
            t.colors.muted_foreground,
        ] {
            contrast("body", text, surface, 4.5);
        }
        for ink in [t.colors.border, t.colors.border_strong, t.colors.ring] {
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
            &[t.colors.border, t.colors.border_strong, t.colors.ring][..],
        ),
    ] {
        ui.label(label);
        ui.horizontal(|ui| {
            for ink in inks {
                let (r, _) = ui.allocate_exact_size(egui::vec2(66.0, 32.0), egui::Sense::hover());
                ui.painter().rect_filled(r, t.radius.rounding_xs(), *ink);
            }
        });
    }
}

#[cfg(feature = "serde")]
fn check_persistence(name: &str, t: Tokens) {
    use serde_json::{from_value, json, to_value};

    let base = match (name, t.colors.dark) {
        ("default", true) => "dark",
        ("default", false) => "light",
        (_, true) => "high-contrast-dark",
        (_, false) => "high-contrast-light",
    };
    assert_eq!(
        serde_json::from_str::<Tokens>(&serde_json::to_string(&t).unwrap()).unwrap(),
        t
    );
    assert_eq!(from_value::<Tokens>(json!({"base": base})).unwrap(), t);

    let mut partial = to_value(t).unwrap();
    assert_eq!(partial["base"], base);
    for (group, field) in [
        ("colors", "primary_hover"),
        ("colors", "foreground"),
        ("sizes", "control_md"),
        ("sizes", "ring_width"),
        ("motion", "fast"),
        ("opacity", "badge"),
        #[cfg(feature = "studio")]
        ("studio", "schematic"),
    ] {
        partial[group]
            .as_object_mut()
            .unwrap()
            .remove(field)
            .unwrap();
    }
    #[cfg(feature = "studio")]
    partial["studio"]["chat"]
        .as_object_mut()
        .unwrap()
        .remove("bubble_bg")
        .unwrap();
    for group in ["elevation", "keyboard"] {
        partial.as_object_mut().unwrap().remove(group).unwrap();
    }
    let recovered: Tokens = from_value(partial).unwrap();
    assert_eq!(recovered, t);
    contrast(
        "restored primary hover",
        recovered.colors.primary_hover,
        recovered.colors.background,
        3.0,
    );

    let mut custom = t;
    custom.sizes.menu_width += 16.0;
    custom.opacity.badge = 0.22;
    custom.colors.primary = t.colors.info;
    let mut overrides = to_value(custom).unwrap();
    overrides["colors"]
        .as_object_mut()
        .unwrap()
        .remove("primary_hover")
        .unwrap();
    assert_eq!(from_value::<Tokens>(overrides).unwrap(), custom);
}

#[test]
fn semantic_contrast_and_persistence() {
    #[cfg(feature = "serde")]
    {
        use serde_json::{from_value, json};
        assert_eq!(from_value::<Tokens>(json!({})).unwrap(), Tokens::dark());
        assert_eq!(
            from_value::<Tokens>(json!({"colors":{"dark":false}})).unwrap(),
            Tokens::light()
        );
        assert!(from_value::<Tokens>(json!({"base":"unknown"})).is_err());
        assert!(from_value::<Tokens>(json!({"colors":{"primary":null}})).is_err());
    }
    for (name, presets) in [
        ("default", [Tokens::dark(), Tokens::light()]),
        (
            "high-contrast",
            [Tokens::high_contrast_dark(), Tokens::high_contrast_light()],
        ),
    ] {
        for t in presets {
            #[cfg(feature = "serde")]
            check_persistence(name, t);
            let mut h = testing::builder(t)
                .with_size([680.0, 590.0])
                .build_ui(|ui| palette(ui, &t));
            h.run_steps(3);
            h.get_by_label("Notifications");
            h.get_by_label("Updates");
            assert_eq!(theme::tokens(&h.ctx), t);
            testing::assert_snapshot(&mut h, &format!("foundation/{name}"), &t);
        }
    }
}

#[test]
fn runtime_preferences_and_input_clock() {
    testing::steps(|case| {
        let palette = case.tokens;
        let t = &palette;
        let mut harness = testing::builder(*t)
            .with_size(egui::vec2(280.0, 100.0))
            .build_ui(|ui| {
                let t = theme::tokens(ui.ctx());
                ui.colored_label(
                    t.colors.foreground,
                    if t.colors.dark { "Dark" } else { "Light" },
                );
                ui.label(if motion::reduced(ui.ctx()) {
                    "Reduced motion"
                } else {
                    "Full motion"
                });
            });
        harness.run_steps(3);
        let h = &mut harness;

        let start = h.ctx.input(|i| i.time);
        h.run_steps(6);
        assert!(
            (h.ctx.input(|i| i.time) - start - 6.0 * f64::from(testing::STEP_SECONDS)).abs() < 1e-5
        );
        let mut custom = *t;
        custom.motion.reduced = true;
        let host_size = egui::vec2(19.0, 21.0);
        h.ctx.global_style_mut(|style| {
            style.animation_time = 0.35;
            style.spacing.interact_size = host_size;
        });
        theme::apply(&h.ctx, &custom);
        assert_eq!(h.ctx.global_style().animation_time, 0.35);
        assert_eq!(h.ctx.global_style().spacing.interact_size, host_size);
        theme::set_direction(&h.ctx, theme::Direction::Rtl);
        h.run_steps(2);
        assert_eq!(
            theme::directional_icon(&h.ctx, ph::CARET_LEFT),
            ph::CARET_RIGHT
        );
        assert!(motion::reduced(&h.ctx));
        assert_eq!(motion::animate(&h.ctx, Id::unique("move"), true, 2.0), 1.0);
        assert_eq!(
            a11y::name(&format!("{}  Save  {}", ph::CHECK, ph::PLUS)),
            "Save"
        );
        case.snapshot(h, "foundation/preferences-custom");
        let mut dark = Tokens::high_contrast_dark();
        let mut light = Tokens::high_contrast_light();
        dark.sizes.control_lg = 47.0;
        light.sizes.control_lg = 49.0;
        theme::follow_system(&h.ctx, &dark, &light);
        let os = if t.colors.dark {
            egui::Theme::Light
        } else {
            egui::Theme::Dark
        };
        h.input_mut().system_theme = Some(os);
        h.run_steps(2);
        assert_eq!(h.ctx.theme(), os);
        assert_eq!(
            theme::tokens(&h.ctx),
            if t.colors.dark { light } else { dark }
        );
        // Kittest zeros each host style separately, including the one just activated.
        h.ctx.global_style_mut(|style| style.animation_time = 0.35);
        h.run_steps(2);
        case.snapshot(h, "foundation/preferences-system");
        assert!(!motion::reduced(&h.ctx));
        h.ctx.global_style_mut(|style| style.animation_time = 0.0);
        assert!(motion::reduced(&h.ctx));
    });
}

#[test]
fn focus_trap_walks_in_both_directions_and_restores_trigger() {
    let ids = ["trigger", "first", "last"].map(Id::unique);
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size([340.0, 160.0])
            .build_ui_state(
                move |ui, trap: &mut Option<focus::FocusTrap>| {
                    if let Some(trap) = trap {
                        trap.contain(ui.ctx(), &ids[1..]);
                    }
                    for (id, label) in ids.into_iter().zip(["Open", "First", "Last"]) {
                        let r = ui.allocate_space(egui::vec2(180.0, t.sizes.control_sm)).1;
                        let response = ui.interact(r, id, egui::Sense::click());
                        a11y::describe(&response, egui::Role::Button, label);
                        ui.painter().text(
                            r.center(),
                            egui::Align2::CENTER_CENTER,
                            label,
                            egui::TextStyle::Button.resolve(ui.style()),
                            t.colors.foreground,
                        );
                        focus::ring(ui, &response);
                    }
                },
                None,
            );
        h.ctx.memory_mut(|m| m.request_focus(ids[0]));
        *h.state_mut() = Some(focus::FocusTrap::open(&h.ctx, ids[1]));
        h.run_steps(2);
        assert!(h.ctx.memory(|m| m.has_focus(ids[1])));
        case.snapshot(&mut h, "foundation/trap-open");
        for (modifiers, id) in [(Modifiers::SHIFT, ids[2]), (Modifiers::NONE, ids[1])] {
            h.key_press_modifiers(modifiers, Key::Tab);
            h.run_steps(3);
            assert!(h.ctx.memory(|m| m.has_focus(id)));
            if modifiers.shift {
                case.snapshot(&mut h, "foundation/trap-backward");
            }
        }
        case.snapshot(&mut h, "foundation/trap");
        let trap = h.state_mut().take().unwrap();
        trap.close(&h.ctx);
        h.run_steps(2);
        assert!(h.ctx.memory(|m| m.has_focus(ids[0])));
        case.snapshot(&mut h, "foundation/return");
    });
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
                let rect = ui.allocate_space(egui::vec2(178.0, t.sizes.control_sm)).1;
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
                    if enabled {
                        t.colors.foreground
                    } else {
                        t.colors.disabled_foreground
                    },
                );
                focus::ring(ui, &response);
            }
            keyboard::RovingFocus::new(group, keyboard::Axis::Vertical).update(ui.ctx(), &items, 0);
        },
        |h, _| {
            let fruit = ["Banana", "Apple", "Apricot"];
            let mut prefix = keyboard::Typeahead::default();
            assert_eq!(prefix.push("a", 0.0), "a");
            let current = prefix.match_next(&fruit, 0).unwrap();
            assert_eq!(current, 1);
            assert_eq!(prefix.push("p", 0.1), "ap");
            assert_eq!(prefix.match_next(&fruit, current), Some(current));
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
