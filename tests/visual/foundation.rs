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
                ui.painter().rect_stroke(
                    r,
                    t.radius.rounding_xs(),
                    egui::Stroke::new(t.sizes.stroke, t.colors.border),
                    egui::StrokeKind::Inside,
                );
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
        h.run_steps(2);
        case.snapshot(&mut h, "foundation/trap-before");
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
            assert_eq!(prefix.push(&h.ctx, "a", 0.0), "a");
            let current = prefix.match_next(&fruit, 0).unwrap();
            assert_eq!(current, 1);
            assert_eq!(prefix.push(&h.ctx, "p", 0.1), "ap");
            assert_eq!(prefix.match_next(&fruit, current), Some(current));
            let mut prefix = keyboard::Typeahead::default();
            assert_eq!(prefix.push(&h.ctx, "B", 0.0), "b");
            assert_eq!(prefix.match_next(&labels, 0), Some(1));
            assert_eq!(prefix.push(&h.ctx, "b", 0.1), "b");
            assert_eq!(prefix.match_next(&labels, 1), Some(2));
            assert_eq!(prefix.push(&h.ctx, "l", 0.2), "bl");
            assert_eq!(prefix.push(&h.ctx, "a", 0.72), "a");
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

/// The ink centre of a glyph painted `CENTER_CENTER` at `at`, measured from the painted shapes.
fn icon_offset(t: Tokens, glyph: &str, size: f32) -> f32 {
    let at = egui::pos2(40.0, 40.0);
    let mut h = testing::builder(t)
        .with_size([80.0, 80.0])
        .build_ui(move |ui| {
            ui.painter().text(
                at,
                egui::Align2::CENTER_CENTER,
                glyph,
                tokito_ui::icons::font(size),
                egui::Color32::WHITE,
            );
        });
    h.run();
    testing::ink_rect(&h, glyph).center().y - at.y
}

#[test]
fn icon_glyphs_are_centred_on_the_point_they_are_painted_at() {
    for t in [Tokens::dark(), Tokens::light()] {
        for glyph in [ph::X, ph::PLUS, ph::MINUS, ph::CHECK, ph::GEAR_SIX] {
            for size in [t.sizes.icon_sm, t.sizes.icon_md, t.sizes.icon_lg] {
                let offset = icon_offset(t, glyph, size);
                assert!(
                    offset.abs() <= 0.5,
                    "{glyph:?} at {size} pt sits {offset:+.2} pt from the point it was centred on"
                );
            }
        }
    }
}

/// The outer edge of a painted rectangle's stroke.
fn stroke_outer(shape: &egui::epaint::RectShape) -> egui::Rect {
    match shape.stroke_kind {
        egui::StrokeKind::Inside => shape.rect,
        egui::StrokeKind::Middle => shape.rect.expand(shape.stroke.width / 2.0),
        egui::StrokeKind::Outside => shape.rect.expand(shape.stroke.width),
    }
}

/// The rectangles with a visible stroke in `colour` that the harness painted.
fn stroked(h: &egui_kittest::Harness<'_>, colour: Color32) -> Vec<egui::epaint::RectShape> {
    let mut out = Vec::new();
    testing::visit_shapes(h.output(), |shape| {
        if let egui::Shape::Rect(r) = shape {
            if r.stroke.color == colour && r.stroke.width > 0.0 {
                out.push(r.clone());
            }
        }
    });
    out
}

/// V11: a control's stroke ends on the control's bounds, not half a point outside them.
#[test]
fn a_control_stroke_ends_on_its_bounds() {
    use tokito_ui::components::*;
    for t in [Tokens::dark(), Tokens::light()] {
        let quantity = std::cell::Cell::new(egui::Rect::NOTHING);
        let mut h = testing::builder(t)
            .with_size([360.0, 200.0])
            .build_ui(|ui| {
                ui.horizontal(|ui| {
                    text_button_sized(ui, &t, ButtonKind::Secondary, ButtonSize::Md, "Cancel");
                    // The editor can shift for text centring. Measure the allocated frame.
                    let frame = ui
                        .scope(|ui| {
                            let _ = number_input(
                                ui,
                                &t,
                                "quantity",
                                "Quantity",
                                3,
                                0,
                                10,
                                120.0,
                                NumberInputStyle::Field,
                            );
                        })
                        .response
                        .rect;
                    quantity.set(frame);
                    let _ = select(ui, &t, "size", "Medium", 120.0, |_| {});
                });
            });
        h.run_steps(3);
        assert_eq!(quantity.get().size(), egui::vec2(120.0, t.sizes.control_md));
        assert!(quantity
            .get()
            .contains_rect(h.get_by_label("Quantity").rect()));
        for (label, bounds) in [
            ("Cancel", h.get_by_label("Cancel").rect()),
            ("Quantity", quantity.get()),
            ("Medium", h.get_by_role(egui::Role::ComboBox).rect()),
        ] {
            let outer = stroked(&h, t.colors.border)
                .into_iter()
                .chain(stroked(&h, t.colors.border_strong))
                .map(|shape| stroke_outer(&shape))
                .find(|outer| outer.center().distance(bounds.center()) < 1.0)
                .unwrap_or_else(|| panic!("{label} paints no stroke around {bounds:?}"));
            for (a, b) in [
                (outer.left(), bounds.left()),
                (outer.right(), bounds.right()),
                (outer.top(), bounds.top()),
                (outer.bottom(), bounds.bottom()),
            ] {
                assert!(
                    (a - b).abs() <= 0.01,
                    "{label}: the stroke ends at {outer:?}, the control is {bounds:?}"
                );
            }
        }
    }
}

fn both() -> [Tokens; 2] {
    [Tokens::dark(), Tokens::light()]
}

/// The visuals egui paints with once the theme is applied.
fn visuals(t: Tokens) -> egui::Visuals {
    let h = testing::builder(t).build_ui(|_| {});
    h.ctx.global_style().visuals.clone()
}

/// V1: egui's own widgets fill with tokens, and a pressed or focused control does not turn teal.
#[test]
fn egui_widgets_use_the_token_fills_and_focus_shows_only_the_ring() {
    for t in both() {
        let v = visuals(t);
        for (name, fill) in [
            ("hovered", v.widgets.hovered.weak_bg_fill),
            ("active", v.widgets.active.weak_bg_fill),
            ("open", v.widgets.open.weak_bg_fill),
        ] {
            assert!(
                fill == t.colors.card_hover || fill == t.colors.muted,
                "{name}.weak_bg_fill is {fill:?}, not card_hover or muted"
            );
        }
        assert_eq!(v.widgets.active.bg_stroke.color, t.colors.border_strong);
    }
    let t = Tokens::light();
    let mut h = testing::builder(t).build_ui(|ui| {
        let _ = ui.button("Plain");
    });
    h.run_steps(2);
    let pos = h.get_by_label("Plain").rect().center();
    h.hover_at(pos);
    h.run_steps(3);
    let mut fills = Vec::new();
    testing::visit_shapes(h.output(), |shape| {
        if let egui::Shape::Rect(r) = shape {
            fills.push(r.fill);
        }
    });
    assert!(
        fills.contains(&t.colors.card_hover),
        "a hovered egui button paints {fills:?}, not card_hover"
    );
}

/// V1: a keyboard-focused select shows focus through the ring alone.
#[test]
fn a_focused_select_does_not_stroke_in_the_primary_colour() {
    use tokito_ui::components::*;
    for t in both() {
        let choices = [Choice::new(1u8, "Alpha"), Choice::new(2u8, "Bravo")];
        let mut h = testing::builder(t)
            .with_size([260.0, 120.0])
            .build_ui_state(
                move |ui, selected: &mut Option<u8>| {
                    native_select(
                        ui,
                        &t,
                        NativeSelectOptions::new(Control::new(Id::unique("format"), "Format"))
                            .placeholder("Choose"),
                        &choices,
                        selected,
                    );
                },
                None,
            );
        h.run_steps(2);
        h.key_press(Key::Tab);
        h.run_steps(3);
        assert!(h.get_by_role(egui::Role::ComboBox).is_focused());
        assert!(
            !testing::stroke_colours(&h).contains(&t.colors.primary),
            "a focused select strokes in the primary colour"
        );
    }
}

/// V2: the text caret is the foreground colour.
#[test]
fn the_text_caret_is_the_foreground_colour() {
    for t in both() {
        assert_eq!(visuals(t).text_cursor.stroke.color, t.colors.foreground);
        let mut h = testing::builder(t).with_size([240.0, 80.0]).build_ui_state(
            move |ui, value: &mut String| {
                let r = tokito_ui::components::text_input(ui, &t, "name", value, "Name", 160.0);
                ui.memory_mut(|m| m.request_focus(r.id));
            },
            String::new(),
        );
        h.ctx
            .global_style_mut(|s| s.visuals.text_cursor.blink = false);
        h.run_steps(4);
        let mut caret = false;
        testing::visit_shapes(h.output(), |shape| {
            if let egui::Shape::LineSegment { points, stroke } = shape {
                caret |= stroke.color == t.colors.foreground && points[0].x == points[1].x;
            }
        });
        assert!(
            caret,
            "a focused input paints no caret in the foreground colour"
        );
    }
}

/// V3: the light hover fill is visible on a card.
#[test]
fn the_light_hover_fill_is_visible_on_a_card() {
    let light = Tokens::light();
    let ratio = testing::contrast(light.colors.card_hover, light.colors.card);
    assert!(
        ratio >= 1.10,
        "light card_hover is {ratio:.3} to 1 against card"
    );
}

/// V3: a pressed control differs from a hovered one.
#[test]
fn pressed_differs_from_hover() {
    use tokito_ui::components::*;
    for t in both() {
        let button_fill = |press: bool| {
            let mut h = testing::builder(t)
                .with_size([200.0, 80.0])
                .build_ui(move |ui| {
                    text_button_sized(ui, &t, ButtonKind::Secondary, ButtonSize::Md, "Cancel");
                });
            h.run_steps(2);
            let rect = h.get_by_label("Cancel").rect();
            h.hover_at(rect.center());
            h.run_steps(3);
            if press {
                h.event(egui::Event::PointerButton {
                    pos: rect.center(),
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: Modifiers::NONE,
                });
                h.run_steps(3);
            }
            let mut fill = Color32::TRANSPARENT;
            testing::visit_shapes(h.output(), |shape| {
                if let egui::Shape::Rect(r) = shape {
                    if r.rect.width() > 40.0 && r.fill.a() > 0 {
                        fill = r.fill;
                    }
                }
            });
            fill
        };
        let (hover, pressed) = (button_fill(false), button_fill(true));
        assert_ne!(
            hover, pressed,
            "a pressed Secondary button paints its hover fill"
        );
    }
}

/// V5: a snapshot is opaque to its last pixel, and a light one ends in the page background.
#[test]
fn a_snapshot_is_opaque_over_the_background() {
    for t in both() {
        let mut h = testing::builder(t).with_size([120.0, 60.0]).build_ui(|ui| {
            ui.label("Hello");
        });
        h.run_steps(3);
        let image = testing::snapshot_image(&mut h, &t);
        assert!(image.pixels().all(|p| p[3] == 255));
        let corner = image.get_pixel(image.width() - 1, image.height() - 1);
        let bg = t.colors.background;
        assert_eq!(corner.0, [bg.r(), bg.g(), bg.b(), 255]);
    }
}

/// V13: in a `theme::row` a label and an icon button share a centre line, and a row is never
/// shorter than the minimum target.
#[test]
fn a_row_centres_a_label_on_an_icon_button() {
    for t in both() {
        let mut h = testing::builder(t)
            .with_size([300.0, 80.0])
            .with_pixels_per_point(2.0)
            .build_ui(move |ui| {
                theme::row(ui, |ui| {
                    ui.label("Conversations");
                    tokito_ui::components::icon_button(
                        ui,
                        &t,
                        ph::GEAR_SIX,
                        t.sizes.target_size,
                        t.colors.foreground,
                    );
                });
            });
        h.run_steps(3);
        let alone = std::cell::Cell::new(0.0);
        let mut other = testing::builder(t).with_size([300.0, 80.0]).build_ui(|ui| {
            alone.set(
                theme::row(ui, |ui| ui.label("Conversations"))
                    .response
                    .rect
                    .height(),
            );
        });
        other.run_steps(3);
        assert!(
            alone.get() >= focus::target(&t, egui::Vec2::ZERO).y,
            "a row holding only a label is {} tall, under the minimum target",
            alone.get()
        );
        let label = testing::ink_rect(&h, "C").center().y;
        let button = h.get_by_label("Settings").rect().center().y;
        // Inter's capitals sit 0.06 em below the middle of egui's line box (1 pt at 16 pt), so a
        // label cannot share a centre with a button to better than that.
        assert!(
            (label - button).abs() <= 1.1,
            "the label's capitals are at {label}, the button at {button}"
        );
    }
}

/// V14: warning_soft is opaque and warm.
#[test]
fn warning_soft_is_opaque_and_warm() {
    for t in both() {
        let soft = t.colors.warning_soft;
        assert_eq!(soft.a(), 255);
        assert!(soft.r() > soft.b(), "{soft:?} is not warm");
    }
}

/// V4: an icon beside a label sits on the middle of the label's capitals, in `icon_text` and in a
/// button with a leading icon.
#[test]
fn an_icon_beside_a_label_shares_the_centre_of_its_capitals() {
    use tokito_ui::components::*;
    for t in both() {
        let mut h = testing::builder(t)
            .with_size([300.0, 120.0])
            .with_pixels_per_point(2.0)
            .build_ui(move |ui| {
                ui.label(tokito_ui::icons::icon_text(
                    ph::FOLDER,
                    t.sizes.icon_md,
                    "Hello",
                    t.typography.body,
                    t.colors.foreground,
                ));
                let _ = Button::new("Zoom")
                    .leading_icon(ph::GEAR_SIX)
                    .variant(ActionVariant::Outline)
                    .show(ui, &t);
            });
        h.run_steps(3);
        let caps = testing::ink_rect(&h, "H").center().y;
        let folder = testing::ink_rect(&h, ph::FOLDER).center().y;
        assert!(
            (folder - caps).abs() <= 0.75,
            "icon_text: the folder is at {folder}, the capitals at {caps}"
        );
        let caps = testing::ink_rect(&h, "Z").center().y;
        let gear = testing::ink_rect(&h, ph::GEAR_SIX).center().y;
        assert!(
            (gear - caps).abs() <= 0.75,
            "button: the gear is at {gear}, the capitals at {caps}"
        );
    }
}

#[test]
fn relationships_keep_only_targets_in_the_current_pass() {
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    for visible in [false, true, false] {
        let mut ids = None;
        let mut out = ctx.run_ui(Default::default(), |ui| {
            let source = ui.button("Choose").id;
            let hint = ui.label("Help").id;
            let target = Id::unique("option");
            if visible {
                a11y::node_by_id(ui.ctx(), target, |n| n.set_role(egui::Role::ListBoxOption));
            }
            a11y::set_controls(ui.ctx(), source, &[hint, target]);
            a11y::set_labelled_by(ui.ctx(), source, target);
            a11y::set_described_by(ui.ctx(), source, target);
            a11y::set_active_descendant(ui.ctx(), source, target);
            a11y::set_error_message(ui.ctx(), source, target);
            ids = Some((
                source.accesskit_id(),
                hint.accesskit_id(),
                target.accesskit_id(),
            ));
        });
        out.textures_delta.clear();
        let (source, hint, target) = ids.unwrap();
        let tree = out.platform_output.accesskit_update.unwrap();
        let (_, node) = tree.nodes.iter().find(|(id, _)| *id == source).unwrap();
        let expected = visible.then_some(target);
        assert_eq!(
            node.controls(),
            if visible {
                vec![hint, target]
            } else {
                vec![hint]
            }
        );
        assert_eq!(node.labelled_by(), expected.as_slice());
        assert_eq!(node.described_by(), expected.as_slice());
        assert_eq!(node.active_descendant(), expected);
        assert_eq!(node.error_message(), expected);
        assert_eq!(node.invalid(), Some(egui::accesskit::Invalid::True));
    }
}

#[test]
fn quiet_surfaces_leave_controls_and_high_contrast_intact() {
    for mut original in both() {
        original.colors.border = Color32::RED;
        original.colors.border_strong = Color32::BLUE;
        assert_eq!(original.colors.surface_edge(), Color32::RED);
        assert_eq!(original.colors.raised_edge(), Color32::BLUE);
        let quiet = original.with_quiet_surfaces();
        assert_ne!(quiet.colors.surface_edge(), original.colors.border);
        assert_ne!(quiet.colors.raised_edge(), original.colors.border_strong);
        let mut custom = quiet;
        custom.colors.surface_edges.as_mut().unwrap().normal = Color32::GREEN;
        assert_eq!(custom.with_quiet_surfaces(), custom);
        let mut restored = quiet;
        restored.colors.surface_edges = None;
        assert_eq!(restored, original);
        let ctx = egui::Context::default();
        theme::apply(&ctx, &quiet);
        let visuals = &ctx.global_style().visuals;
        assert_eq!(visuals.window_stroke.color, quiet.colors.raised_edge());
        assert_eq!(visuals.widgets.inactive.bg_stroke.color, Color32::RED);
        assert_eq!(
            visuals.widgets.noninteractive.bg_stroke.color,
            quiet.colors.surface_edge()
        );
    }
    for t in [Tokens::high_contrast_dark(), Tokens::high_contrast_light()] {
        assert_eq!(t.with_quiet_surfaces(), t);
    }
}

#[cfg(feature = "serde")]
#[test]
fn default_theme_documents_keep_their_shape() {
    for t in both() {
        let saved = serde_json::to_value(t).unwrap();
        assert!(saved["colors"].get("surface_edges").is_none());
        assert_eq!(serde_json::from_value::<Tokens>(saved).unwrap(), t);
        let quiet = t.with_quiet_surfaces();
        let saved = serde_json::to_value(quiet).unwrap();
        assert_eq!(serde_json::from_value::<Tokens>(saved).unwrap(), quiet);
    }
}
