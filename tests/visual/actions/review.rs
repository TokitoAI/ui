use egui::accesskit::Toggled;
use egui_kittest::kittest::{NodeT, Queryable};
use tokito_ui::{components::*, icons::ph, testing, theme, Tokens};

fn inside(outer: egui::Rect, inner: egui::Rect) -> bool {
    outer.min.x <= inner.min.x + 0.5
        && outer.min.y <= inner.min.y + 0.5
        && inner.max.x <= outer.max.x + 0.5
        && inner.max.y <= outer.max.y + 0.5
}

#[test]
fn aspect_ratio_reserves_height() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size(egui::vec2(420.0, 1400.0))
            .build_ui(|ui| {
                let (rect, _) =
                    ui.allocate_exact_size(egui::vec2(384.0, 1380.0), egui::Sense::hover());
                let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect));
                let width = child.available_width();
                assert!((width - 384.0).abs() < 0.5, "{width}");
                for ratio in [2.0, 1.0, 0.5] {
                    let mut reserved = 0.0;
                    let drawn = AspectRatio::new(ratio).show(&mut child, &t, |ui| {
                        reserved = ui.max_rect().height();
                        assert!(rect.contains_rect(ui.max_rect()));
                        ui.painter().rect_filled(
                            ui.max_rect(),
                            t.radius.rounding_sm(),
                            t.colors.muted,
                        );
                        ui.label(format!("{ratio}:1"));
                    });
                    assert!(drawn.is_some());
                    let expected = 384.0 / ratio;
                    assert!(
                        (reserved - expected).abs() < 0.5,
                        "ratio {ratio} reserved {reserved}, expected {expected}"
                    );
                }
                assert!(AspectRatio::new(0.0).show(&mut child, &t, |_| ()).is_none());
                assert!(AspectRatio::new(f32::NAN)
                    .show(&mut child, &t, |_| ())
                    .is_none());
            });
        h.run_steps(2);
        case.snapshot(&mut h, "actions/review-aspect-height");
    });
}

#[test]
fn aspect_frames() {
    testing::steps(|case| {
        let t = case.tokens;
        case.render("actions/review-aspect-wide", [420.0, 184.0], |ui, t| {
            ui.set_min_width(320.0);
            ui.set_max_width(320.0);
            let _ = AspectRatio::new(2.0).show(ui, t, |ui| {
                ui.painter()
                    .rect_filled(ui.max_rect(), t.radius.rounding_sm(), t.colors.muted);
                ui.label("Wide");
            });
        });
        case.render("actions/review-aspect-square", [200.0, 220.0], |ui, t| {
            ui.set_min_width(160.0);
            ui.set_max_width(160.0);
            let _ = AspectRatio::new(1.0).show(ui, t, |ui| {
                ui.painter()
                    .rect_filled(ui.max_rect(), t.radius.rounding_sm(), t.colors.muted);
                ui.label("Square");
            });
        });
        let _ = t;
    });
}

#[test]
fn vertical_toggle_group_contains_its_items() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut selected = 0usize;
        let mut h = testing::builder(t)
            .with_size(egui::vec2(280.0, 220.0))
            .build_ui(|ui| {
                let items = [
                    ToggleGroupItem::new("Alpha"),
                    ToggleGroupItem::new("Beta longer"),
                ];
                let _ = ToggleGroup::new("stack", "Stack", &items)
                    .orientation(Orientation::Vertical)
                    .show_single(ui, &t, &mut selected);
            });
        h.run_steps(2);
        let group = h.get_by_label("Stack").rect();
        let alpha = h.get_by_label("Alpha").rect();
        let beta = h.get_by_label("Beta longer").rect();
        assert!(inside(group, alpha), "alpha {alpha:?} outside {group:?}");
        assert!(inside(group, beta), "beta {beta:?} outside {group:?}");
        assert!(group.height() + 0.5 >= alpha.height() + beta.height());
        assert!((alpha.width() - group.width()).abs() < 0.5);
        assert!((beta.width() - group.width()).abs() < 0.5);
        case.snapshot(&mut h, "actions/review-tgroup-vertical");
    });
}

#[test]
fn narrow_toggle_group_uses_the_given_width() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut selected = 0usize;
        let mut h = testing::builder(t)
            .with_size(egui::vec2(200.0, 80.0))
            .build_ui(|ui| {
                let items = [
                    ToggleGroupItem::new("Na"),
                    ToggleGroupItem::new("Nb"),
                    ToggleGroupItem::new("Nc"),
                ];
                let _ = ToggleGroup::new("narrow", "Narrow", &items)
                    .width(30.0)
                    .show_single(ui, &t, &mut selected);
            });
        h.run_steps(2);
        let group = h.get_by_label("Narrow").rect();
        assert!((group.width() - 30.0).abs() < 0.5, "{}", group.width());
        let sum = ["Na", "Nb", "Nc"]
            .into_iter()
            .map(|name| h.get_by_label(name).rect().width())
            .sum::<f32>();
        assert!((sum - 30.0).abs() < 0.5, "{sum}");
        case.snapshot(&mut h, "actions/review-tgroup-narrow");
    });
}

#[test]
fn toggle_group_icons_keyboard_and_disabled() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut icons_at = 1usize;
        let mut skip_at = 1usize;
        let mut many = [true, false];
        let disabled_selected = std::cell::Cell::new(0usize);
        let mut h = testing::builder(t)
            .with_size(egui::vec2(520.0, 220.0))
            .build_ui(|ui| {
                let icons = [
                    ToggleGroupItem::new("Day").icon(ph::SUN),
                    ToggleGroupItem::icon_named(ph::PLUS, "Add"),
                    ToggleGroupItem::new("Night").icon(ph::MOON),
                ];
                let _ =
                    ToggleGroup::new("icons", "Icons", &icons).show_single(ui, &t, &mut icons_at);
                let skip = [
                    ToggleGroupItem::new("Skip").disabled(true),
                    ToggleGroupItem::new("First"),
                    ToggleGroupItem::new("Last"),
                ];
                let _ =
                    ToggleGroup::new("skip", "Skip group", &skip).show_single(ui, &t, &mut skip_at);
                let both = [ToggleGroupItem::new("Pins"), ToggleGroupItem::new("Nets")];
                let _ = ToggleGroup::new("multi", "Multi", &both).show_multiple(ui, &t, &mut many);
                let off = [ToggleGroupItem::new("Locked"), ToggleGroupItem::new("Open")];
                let mut stuck = disabled_selected.get();
                let _ = ToggleGroup::new("off", "Off group", &off)
                    .disabled(true)
                    .show_single(ui, &t, &mut stuck);
                disabled_selected.set(stuck);
            });
        h.run_steps(2);
        assert_eq!(
            h.get_by_label("Add").accesskit_node().role(),
            egui::Role::RadioButton
        );
        assert!(h.get_by_label("Locked").accesskit_node().is_disabled());
        case.snapshot(&mut h, "actions/review-tgroup-icons");
        h.get_by_label("First").focus();
        h.run_steps(1);
        h.key_press(egui::Key::ArrowLeft);
        h.run_steps(2);
        assert_ne!(
            h.get_by_label("Skip").accesskit_node().data().toggled(),
            Some(Toggled::True)
        );
        h.key_press(egui::Key::Home);
        h.run_steps(2);
        assert_eq!(
            h.get_by_label("First").accesskit_node().data().toggled(),
            Some(Toggled::True)
        );
        h.key_press(egui::Key::End);
        h.run_steps(2);
        assert_eq!(
            h.get_by_label("Last").accesskit_node().data().toggled(),
            Some(Toggled::True)
        );
        h.get_by_label("Open").click();
        h.run_steps(1);
        assert_eq!(disabled_selected.get(), 0);
        case.snapshot(&mut h, "actions/review-tgroup-keys");
    });
}

#[test]
fn toggle_group_rtl() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut selected = 1usize;
        let mut h = testing::builder(t)
            .with_size(egui::vec2(360.0, 80.0))
            .build_ui(|ui| {
                theme::set_direction(ui.ctx(), theme::Direction::Rtl);
                let items = [
                    ToggleGroupItem::new("One"),
                    ToggleGroupItem::new("Two"),
                    ToggleGroupItem::new("Three"),
                ];
                let _ =
                    ToggleGroup::new("rtl", "Rtl range", &items).show_single(ui, &t, &mut selected);
            });
        h.run_steps(2);
        case.snapshot(&mut h, "actions/review-tgroup-rtl");
        h.get_by_label("Two").focus();
        h.run_steps(1);
        h.key_press(egui::Key::ArrowRight);
        h.run_steps(2);
        assert_eq!(
            h.get_by_label("One").accesskit_node().data().toggled(),
            Some(Toggled::True)
        );
        assert_ne!(
            h.get_by_label("Three").accesskit_node().data().toggled(),
            Some(Toggled::True)
        );
    });
}

#[test]
fn standalone_kbd_is_named() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size(egui::vec2(180.0, 60.0))
            .build_ui(|ui| {
                ui.horizontal(|ui| {
                    let _ = Kbd::new("Esc").show(ui, &t);
                    let _ = kbd_row(ui, &t, &["Ctrl", "K"]);
                });
            });
        h.run_steps(2);
        assert!(h.query_all_by_label("Esc").next().is_some());
        assert!(!h.get_by_label("Esc").accesskit_node().is_hidden());
        assert_eq!(
            h.get_by_label("Ctrl+K").accesskit_node().role(),
            egui::Role::Label
        );
        case.snapshot(&mut h, "actions/review-kbd");
    });
}

#[test]
fn chips_are_toggles_with_a_24px_hit() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size(egui::vec2(360.0, 80.0))
            .build_ui(|ui| {
                ui.horizontal(|ui| {
                    let _ = chip(ui, &t, "Tagged", true);
                    let _ = chip(ui, &t, "Plain", false);
                    let _ = filter_chip(ui, &t, "All", Some(7), true, None, 16.0);
                    let _ =
                        filter_chip(ui, &t, "Open", None, false, Some(BannerKind::Warning), 16.0);
                });
            });
        h.run_steps(2);
        for (label, on) in [
            ("Tagged", true),
            ("Plain", false),
            ("All", true),
            ("Open", false),
        ] {
            let node = h.get_by_label(label);
            assert!(
                node.rect().height() >= 24.0,
                "{label} {}",
                node.rect().height()
            );
            let toggled = node.accesskit_node().data().toggled();
            assert_eq!(toggled == Some(Toggled::True), on, "{label} {toggled:?}");
        }
        h.get_by_label("Tagged").focus();
        h.run_steps(2);
        case.snapshot(&mut h, "actions/review-chips");
    });
}

#[test]
fn link_space_does_not_activate_and_enter_does() {
    testing::steps(|case| {
        let t = case.tokens;
        struct Probe {
            phase: u8,
            space: bool,
            enter: bool,
        }
        let mut h = testing::builder(t)
            .with_size(egui::vec2(160.0, 40.0))
            .build_ui_state(
                move |ui, probe: &mut Probe| {
                    let response = link(ui, &t, "History");
                    if probe.phase == 1 {
                        probe.space |= response.clicked();
                    }
                    if probe.phase == 2 {
                        probe.enter |= response.clicked();
                    }
                },
                Probe {
                    phase: 0,
                    space: false,
                    enter: false,
                },
            );
        h.run_steps(2);
        h.get_by_label("History").focus();
        h.run_steps(2);
        assert!(h.get_by_label("History").is_focused());
        h.state_mut().phase = 1;
        h.key_press(egui::Key::Space);
        h.run_steps(2);
        assert!(!h.state().space);
        h.state_mut().phase = 2;
        h.key_press(egui::Key::Enter);
        h.run_steps(2);
        assert!(h.state().enter);
        case.snapshot(&mut h, "actions/review-link-keys");
    });
}

#[test]
fn link_wraps_unless_nowrap() {
    testing::steps(|case| {
        let t = case.tokens;
        let wrapped = std::cell::Cell::new(0.0);
        let single = std::cell::Cell::new(0.0);
        let mut h = testing::builder(t)
            .with_size(egui::vec2(120.0, 160.0))
            .build_ui(|ui| {
                ui.scope(|ui| {
                    ui.set_max_width(64.0);
                    let response = link(ui, &t, "View on the manufacturer site");
                    wrapped.set(response.rect.height());
                });
                ui.scope(|ui| {
                    ui.set_max_width(64.0);
                    let response = Link::new("View on the manufacturer site")
                        .nowrap()
                        .show(ui, &t);
                    single.set(response.rect.height());
                });
            });
        h.run_steps(2);
        assert!(
            wrapped.get() > single.get() + 4.0,
            "wrap {} nowrap {}",
            wrapped.get(),
            single.get()
        );
        case.snapshot(&mut h, "actions/review-link-wrap");
    });
}

#[test]
fn button_builder_routes_free_functions() {
    testing::steps(|case| {
        let t = case.tokens;
        struct Probe {
            arm: bool,
            changed: bool,
            busy_clicks: i32,
        }
        let mut h = testing::builder(t)
            .with_size(egui::vec2(640.0, 180.0))
            .build_ui_state(
                move |ui, probe: &mut Probe| {
                    theme::row(ui, |ui| {
                        let routed = text_button(ui, &t, ButtonKind::Primary, "Save", 30.0);
                        let built = Button::new("Save")
                            .variant(ActionVariant::Default)
                            .height(30.0)
                            .show(ui, &t);
                        assert!((routed.rect.width() - built.rect.width()).abs() < 0.5);
                        assert!((routed.rect.height() - built.rect.height()).abs() < 0.5);
                        let named = Button::new("").name("Rename").show(ui, &t);
                        assert!((named.rect.height()).max(named.rect.width()) >= 24.0);
                        let short = Button::new("Short").height(18.0).show(ui, &t);
                        assert!(short.rect.height() >= 24.0);
                        let square =
                            icon_text_button(ui, &t, ButtonKind::Primary, ph::PLUS, "", 20.0);
                        assert!((square.rect.width() - square.rect.height()).abs() < 0.5);
                        assert!(square.rect.width() >= 24.0);
                        let icon = icon_button(ui, &t, ph::GEAR_SIX, 28.0, t.colors.foreground);
                        let built_icon = Button::icon(ph::GEAR_SIX)
                            .frame(ButtonFrame::OnHover)
                            .height(28.0)
                            .ink(t.colors.foreground)
                            .glyph_size(28.0 * 0.5)
                            .show(ui, &t);
                        assert!((icon.rect.width() - built_icon.rect.width()).abs() < 0.5);
                        let ghost = ghost_icon_button(ui, &t, ph::X, 28.0, t.colors.foreground);
                        let built_ghost = Button::icon(ph::X)
                            .frame(ButtonFrame::GhostHover)
                            .height(28.0)
                            .ink(t.colors.foreground)
                            .glyph_size(t.sizes.icon_md)
                            .show(ui, &t);
                        assert!((ghost.rect.width() - built_ghost.rect.width()).abs() < 0.5);
                    });
                    let toggle = ToggleButton::new("Bold")
                        .size(ActionSize::Icon)
                        .show(ui, &t);
                    assert!(
                        toggle.rect.width() > toggle.rect.height() + 1.0,
                        "a text label is not squared by an icon size"
                    );
                    let named = ToggleButton::icon(ph::PLUS, "Add mark").show(ui, &t);
                    assert!((named.rect.width() - named.rect.height()).abs() < 0.5);
                    if probe.arm {
                        probe.changed |= toggle.changed();
                    }
                    if Button::new("Wait").busy(true).show(ui, &t).clicked() {
                        probe.busy_clicks += 1;
                    }
                },
                Probe {
                    arm: false,
                    changed: false,
                    busy_clicks: 0,
                },
            );
        h.run_steps(2);
        assert!(h.query_all_by_label("Rename").next().is_some());
        assert_eq!(
            h.get_by_label("Add mark").accesskit_node().role(),
            egui::Role::Button
        );
        assert!(h.get_by_label("Wait").accesskit_node().is_busy());
        assert!(!h.get_by_label("Wait").accesskit_node().is_disabled());
        h.get_by_label("Wait").click();
        h.run();
        assert_eq!(h.state().busy_clicks, 0);
        h.state_mut().arm = true;
        h.get_by_label("Bold").click();
        h.run();
        assert!(h.state().changed);
        case.snapshot(&mut h, "actions/review-button-route");
    });
}

#[test]
fn button_state_matrix() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size(egui::vec2(980.0, 280.0))
            .build_ui(|ui| {
                ui.horizontal(|ui| {
                    for (variant, label) in [
                        (ActionVariant::Default, "Default"),
                        (ActionVariant::Secondary, "Secondary"),
                        (ActionVariant::Destructive, "Destructive"),
                        (ActionVariant::Outline, "Outline"),
                        (ActionVariant::Ghost, "Ghost"),
                        (ActionVariant::Link, "Link look"),
                    ] {
                        let _ = Button::new(label).variant(variant).show(ui, &t);
                    }
                    let _ = Button::icon(ph::PLUS).show(ui, &t);
                });
                theme::row(ui, |ui| {
                    for size in [
                        ActionSize::Sm,
                        ActionSize::Default,
                        ActionSize::Lg,
                        ActionSize::IconSm,
                        ActionSize::Icon,
                        ActionSize::IconLg,
                    ] {
                        let _ = Button::new("Size").size(size).show(ui, &t);
                    }
                });
                ui.horizontal(|ui| {
                    let _ = Button::new("Disabled").disabled(true).show(ui, &t);
                    let _ = Button::new("Busy").busy(true).show(ui, &t);
                    let _ = Button::new("Invalid").invalid(true).show(ui, &t);
                });
            });
        h.run_steps(2);
        case.snapshot(&mut h, "actions/review-buttons-matrix");
        let link = h.get_by_label("Link look").rect().center();
        h.hover_at(link);
        h.run_steps(2);
        case.snapshot(&mut h, "actions/review-link-variant-hover");
        h.event(egui::Event::PointerButton {
            pos: link,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: egui::Modifiers::NONE,
        });
        h.run_steps(1);
        case.snapshot(&mut h, "actions/review-link-variant-pressed");
        let icon = h.get_by_label("Add").rect().center();
        h.hover_at(icon);
        h.run_steps(2);
        case.snapshot(&mut h, "actions/review-icon-variant-hover");
        h.event(egui::Event::PointerButton {
            pos: icon,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: egui::Modifiers::NONE,
        });
        h.run_steps(1);
        case.snapshot(&mut h, "actions/review-icon-variant-pressed");
        let _ = t;
    });
}

#[test]
fn icon_and_text_link_states() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size(egui::vec2(360.0, 80.0))
            .build_ui(|ui| {
                theme::row(ui, |ui| {
                    icon_button(
                        ui,
                        &t,
                        ph::GEAR_SIX,
                        t.sizes.control_md,
                        t.colors.foreground,
                    );
                    ghost_icon_button(ui, &t, ph::X, t.sizes.control_md, t.colors.foreground);
                    let _ = Link::new("Docs").show(ui, &t);
                    ui.disable();
                    icon_button(ui, &t, ph::TRASH, t.sizes.control_md, t.colors.foreground);
                    ghost_icon_button(ui, &t, ph::EYE, t.sizes.control_md, t.colors.foreground);
                    let _ = Link::new("Hidden").disabled(true).show(ui, &t);
                });
            });
        h.run_steps(2);
        case.snapshot(&mut h, "actions/review-icon-rest");
        let gear = h.get_by_label("Settings").rect().center();
        h.hover_at(gear);
        h.run_steps(2);
        case.snapshot(&mut h, "actions/review-icon-hover");
        h.get_by_label("Settings").focus();
        h.run_steps(2);
        case.snapshot(&mut h, "actions/review-icon-focus");
        h.event(egui::Event::PointerButton {
            pos: gear,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: egui::Modifiers::NONE,
        });
        h.run_steps(1);
        case.snapshot(&mut h, "actions/review-icon-pressed");
        let docs = h.get_by_label("Docs").rect().center();
        h.hover_at(docs);
        h.run_steps(2);
        case.snapshot(&mut h, "actions/review-link-hover");
        h.get_by_label("Docs").focus();
        h.run_steps(2);
        case.snapshot(&mut h, "actions/review-link-focus");
        let _ = t;
    });
}

#[test]
fn button_groups() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size(egui::vec2(280.0, 220.0))
            .build_ui(|ui| {
                ButtonGroup::new().show(ui, &t, |ui| {
                    let _ = Button::new("Left")
                        .variant(ActionVariant::Outline)
                        .show(ui, &t);
                    let _ = Button::new("Right")
                        .variant(ActionVariant::Outline)
                        .show(ui, &t);
                });
                ButtonGroup::new()
                    .orientation(Orientation::Vertical)
                    .show(ui, &t, |ui| {
                        let _ = Button::new("Top")
                            .variant(ActionVariant::Outline)
                            .show(ui, &t);
                        let _ = Button::new("Bottom")
                            .variant(ActionVariant::Outline)
                            .show(ui, &t);
                    });
                ButtonGroup::new().show(ui, &t, |ui| {
                    let _ = Button::new("A")
                        .variant(ActionVariant::Outline)
                        .show(ui, &t);
                    let _ = button_group_separator(ui, &t);
                    let _ = Button::new("B")
                        .variant(ActionVariant::Outline)
                        .show(ui, &t);
                });
                ui.scope(|ui| {
                    ui.disable();
                    ButtonGroup::new().show(ui, &t, |ui| {
                        let _ = Button::new("Off left")
                            .variant(ActionVariant::Outline)
                            .show(ui, &t);
                        let _ = Button::new("Off right")
                            .variant(ActionVariant::Outline)
                            .show(ui, &t);
                    });
                });
                theme::set_direction(ui.ctx(), theme::Direction::Rtl);
                ButtonGroup::new().show(ui, &t, |ui| {
                    let _ = Button::new("Start")
                        .variant(ActionVariant::Outline)
                        .show(ui, &t);
                    let _ = Button::new("End")
                        .variant(ActionVariant::Outline)
                        .show(ui, &t);
                });
                theme::set_direction(ui.ctx(), theme::Direction::Ltr);
            });
        h.run_steps(2);
        h.get_by_label("Left").focus();
        h.run_steps(2);
        case.snapshot(&mut h, "actions/review-group-horizontal");
        let _ = t;
    });
}

#[test]
fn toggle_button_states() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size(egui::vec2(520.0, 120.0))
            .build_ui(|ui| {
                theme::row(ui, |ui| {
                    let _ = ToggleButton::new("Pressed").pressed(true).show(ui, &t);
                    let _ = ToggleButton::new("Rest").show(ui, &t);
                    let _ = ToggleButton::new("Outline")
                        .variant(ToggleVariant::Outline)
                        .show(ui, &t);
                    let _ = ToggleButton::new("Off").disabled(true).show(ui, &t);
                    for size in [ActionSize::Sm, ActionSize::Default, ActionSize::Lg] {
                        let _ = ToggleButton::new("Sz").size(size).show(ui, &t);
                    }
                });
            });
        h.run_steps(2);
        assert_eq!(
            h.get_by_label("Pressed").accesskit_node().data().toggled(),
            Some(Toggled::True)
        );
        h.get_by_label("Rest").focus();
        h.run_steps(2);
        case.snapshot(&mut h, "actions/review-toggle-pressed");
        let _ = t;
    });
}

/// One subject per snapshot, each on a canvas that fits it.
fn display_subject(name: &str, size: [f32; 2], mut draw: impl FnMut(&mut egui::Ui, &Tokens)) {
    testing::steps(|case| case.render(name, size, &mut draw));
}

#[test]
fn display_matrix_subjects() {
    display_subject("actions/review-badge-icon", [320.0, 90.0], |ui, t| {
        let _ = Badge::new("Star").icon(ph::SPARKLE).show(ui, t);
        theme::set_direction(ui.ctx(), theme::Direction::Rtl);
        ui.with_layout(theme::horizontal(ui.ctx(), egui::Align::Min), |ui| {
            let _ = Badge::new("Star").icon(ph::SPARKLE).show(ui, t);
        });
        theme::set_direction(ui.ctx(), theme::Direction::Ltr);
    });
    display_subject("actions/review-status-badges", [640.0, 70.0], |ui, t| {
        ui.horizontal(|ui| {
            let _ = accent_badge(ui, t, "Best");
            for kind in [
                BannerKind::Success,
                BannerKind::Danger,
                BannerKind::Warning,
                BannerKind::Info,
                BannerKind::Accent,
            ] {
                let _ = status_badge(ui, t, kind, Some(ph::CHECK), "State");
            }
        });
    });
    display_subject("actions/review-avatars", [320.0, 90.0], |ui, t| {
        ui.horizontal(|ui| {
            let _ = Avatar::new("Jane Lee").show(ui, t);
            let people = ["Alex", "Sam", "Jo"].map(AvatarMember::new);
            let _ = AvatarGroup::new("Reviewers", &people)
                .max_visible(2)
                .show(ui, t);
        });
    });
    display_subject(
        "actions/review-separator-vertical",
        [360.0, 200.0],
        |ui, t| {
            ui.horizontal(|ui| {
                let _ = Separator::new()
                    .orientation(Orientation::Vertical)
                    .show(ui, t);
                ui.label("Beside");
            });
            let _ = Separator::new()
                .decorative(false)
                .label("Details")
                .show(ui, t);
        },
    );
    display_subject("actions/review-type", [420.0, 640.0], |ui, t| {
        for style in [
            TypeStyle::H1,
            TypeStyle::H2,
            TypeStyle::H3,
            TypeStyle::H4,
            TypeStyle::P,
            TypeStyle::Lead,
            TypeStyle::Large,
            TypeStyle::Small,
            TypeStyle::Muted,
            TypeStyle::Blockquote,
            TypeStyle::InlineCode,
        ] {
            let _ = TypeText::new(style, "Sample").show(ui, t);
        }
        let _ = type_list(ui, t, &["One", "Two"], false);
        theme::set_direction(ui.ctx(), theme::Direction::Rtl);
        let _ = type_list(ui, t, &["Alpha", "Beta"], false);
        theme::set_direction(ui.ctx(), theme::Direction::Ltr);
    });
    display_subject("actions/review-progress", [360.0, 160.0], |ui, t| {
        let _ = Progress::determinate(0.0).label("Empty").show(ui, t);
        let _ = Progress::determinate(1.0).label("Full").show(ui, t);
    });
    display_subject("actions/review-spinner-reduced", [360.0, 160.0], |ui, t| {
        let _ = Progress::indeterminate("reduced")
            .label("Reduced")
            .show(ui, t);
        let _ = LoadingSpinner::new().label("Spin").show(ui, t);
    });
    display_subject("actions/review-skeleton", [360.0, 100.0], |ui, t| {
        theme::row(ui, |ui| {
            let _ = SkeletonView::new(egui::vec2(36.0, 36.0))
                .shape(SkeletonShape::Circle)
                .label("Circle")
                .show(ui, t);
            let _ = SkeletonView::new(egui::vec2(120.0, 14.0))
                .shape(SkeletonShape::Text)
                .label("Line")
                .show(ui, t);
        });
    });
}

#[test]
fn display_matrix() {
    for t in [Tokens::dark(), Tokens::light()] {
        let mut h = testing::builder(t)
            .with_size(egui::vec2(640.0, 900.0))
            .build_ui(|ui| {
                let _ = type_list(ui, &t, &["One", "Two"], false);
                theme::set_direction(ui.ctx(), theme::Direction::Rtl);
                let _ = type_list(ui, &t, &["Alpha", "Beta"], false);
                theme::set_direction(ui.ctx(), theme::Direction::Ltr);
                let _ = Separator::new()
                    .decorative(false)
                    .label("Details")
                    .show(ui, &t);
                let people = ["Alex", "Sam", "Jo"].map(AvatarMember::new);
                let _ = AvatarGroup::new("Reviewers", &people)
                    .max_visible(2)
                    .show(ui, &t);
                let _ = Avatar::new("Jane Lee").show(ui, &t);
            });
        h.run_steps(2);
        assert_eq!(h.query_all_by_role(egui::Role::List).count(), 2);
        assert_eq!(
            h.get_by_label("One").accesskit_node().role(),
            egui::Role::ListItem
        );
        assert_eq!(h.query_all_by_label("One, Two").count(), 0);
        assert_eq!(
            h.get_by_label("Details").accesskit_node().role(),
            egui::Role::Splitter
        );
        assert_eq!(
            h.get_by_label("Reviewers").accesskit_node().role(),
            egui::Role::Group
        );
        assert_eq!(
            h.get_by_label("Jane Lee").accesskit_node().role(),
            egui::Role::Image
        );
    }
}

#[test]
fn motion_frames() {
    for mut tokens in [Tokens::dark(), Tokens::light()] {
        tokens.motion.reduced = false;
        let mut h = testing::builder(tokens)
            .with_size(egui::vec2(360.0, 120.0))
            .build_ui(|ui| {
                let _ = Progress::indeterminate("sweep")
                    .label("Sweep")
                    .show(ui, &tokens);
                theme::set_direction(ui.ctx(), theme::Direction::Rtl);
                let _ = Progress::indeterminate("sweep-rtl")
                    .label("Sweep rtl")
                    .show(ui, &tokens);
                theme::set_direction(ui.ctx(), theme::Direction::Ltr);
                let _ = SkeletonView::new(egui::vec2(160.0, 16.0))
                    .label("Pulse")
                    .show(ui, &tokens);
            });
        testing::enable_motion(&h);
        h.run_steps(20);
        testing::assert_snapshot(&mut h, "actions/review-motion", &tokens);
    }
}

fn near(pixel: [u8; 4], ink: [u8; 4]) -> bool {
    pixel.iter().zip(ink).all(|(a, b)| a.abs_diff(b) <= 18)
}

#[test]
fn icon_buttons_are_frameless_until_hover() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size(egui::vec2(180.0, 60.0))
            .build_ui(|ui| {
                ui.horizontal(|ui| {
                    icon_button(
                        ui,
                        &t,
                        ph::GEAR_SIX,
                        t.sizes.control_md,
                        t.colors.foreground,
                    );
                    ghost_icon_button(ui, &t, ph::X, t.sizes.control_md, t.colors.foreground);
                });
            });
        h.run_steps(2);
        let border = t.colors.border.to_array();
        let image = h.render().unwrap();
        let scale = h.ctx.pixels_per_point();
        for label in ["Settings", "Close"] {
            let rect = h.get_by_label(label).rect();
            let x = (rect.left() * scale).round() as u32;
            let y = (rect.center().y * scale).round() as u32;
            assert!(
                !near(image.get_pixel(x, y).0, border),
                "{label} paints a border at rest"
            );
        }
        case.snapshot(&mut h, "actions/review-icon-frameless");
        let pos = h.get_by_label("Settings").rect().center();
        h.hover_at(pos);
        h.run_steps(2);
        let image = h.render().unwrap();
        let rect = h.get_by_label("Settings").rect();
        let x = (rect.left() * scale).round() as u32;
        let y = (rect.center().y * scale).round() as u32;
        assert!(
            near(image.get_pixel(x.saturating_add(1), y).0, border)
                || near(image.get_pixel(x, y).0, border),
            "icon_button has no hover border"
        );
        case.snapshot(&mut h, "actions/review-icon-frameless-hover");
    });
}

#[test]
fn disabled_ink_loses_and_busy_does_not_hover() {
    testing::steps(|case| {
        let t = case.tokens;
        let cursor = std::cell::Cell::new(egui::CursorIcon::Default);
        let mut h = testing::builder(t)
            .with_size(egui::vec2(280.0, 80.0))
            .build_ui(|ui| {
                ui.horizontal(|ui| {
                    let _ = Button::new("Plain").disabled(true).show(ui, &t);
                    let _ = Button::new("Inked")
                        .ink(t.colors.destructive)
                        .disabled(true)
                        .show(ui, &t);
                    let _ = Button::new("Wait").busy(true).show(ui, &t);
                });
                cursor.set(ui.ctx().output(|o| o.cursor_icon));
            });
        h.run_steps(2);
        let image = h.render().unwrap();
        let scale = h.ctx.pixels_per_point();
        let inked = h.get_by_label("Inked").rect();
        let custom = t.colors.destructive.to_array();
        let left = (inked.left() * scale).floor() as u32;
        let right = (inked.right() * scale).ceil() as u32;
        let top = (inked.top() * scale).floor() as u32;
        let bottom = (inked.bottom() * scale).ceil() as u32;
        for y in top..bottom {
            for x in left..right {
                assert!(
                    !near(image.get_pixel(x, y).0, custom),
                    "disabled button kept the custom ink"
                );
            }
        }
        let wait = h.get_by_label("Wait").rect();
        let rest = image
            .get_pixel(
                (wait.center().x * scale).round() as u32,
                (wait.center().y * scale).round() as u32,
            )
            .0;
        case.snapshot(&mut h, "actions/review-disabled-ink");
        h.hover_at(h.get_by_label("Wait").rect().center());
        h.run_steps(2);
        let image = h.render().unwrap();
        let wait = h.get_by_label("Wait").rect();
        let x = (wait.center().x * scale).round() as u32;
        let y = (wait.center().y * scale).round() as u32;
        assert_eq!(image.get_pixel(x, y).0, rest, "busy button eased on hover");
        assert_ne!(cursor.get(), egui::CursorIcon::PointingHand);
    });
}

#[test]
fn rtl_busy_spinner_sits_to_the_right_of_the_label() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size(egui::vec2(220.0, 64.0))
            .build_ui(|ui| {
                theme::set_direction(ui.ctx(), theme::Direction::Rtl);
                let _ = Button::new("Saving").busy(true).show(ui, &t);
            });
        h.run_steps(2);
        let (label_x, label_w) = testing::painted_text(&h)
            .into_iter()
            .find(|(text, _, _)| text == "Saving")
            .map(|(_, pos, width)| (pos.x, width))
            .expect("busy button paints its label");
        let mut spinner_x = None;
        testing::visit_shapes(h.output(), |shape| {
            if let egui::Shape::Circle(circle) = shape {
                if circle.stroke.width > 0.0 {
                    spinner_x = Some(circle.center.x);
                }
            }
        });
        let spinner_x = spinner_x.expect("busy button paints a spinner");
        assert!(
            spinner_x > label_x + label_w,
            "RTL busy spinner ({spinner_x}) sits to the right of the label ({label_x} + {label_w})"
        );
        case.snapshot(&mut h, "actions/review-busy-rtl");
    });
}

#[cfg(debug_assertions)]
#[test]
#[should_panic(expected = "an icon-only toggle group item requires a name")]
fn icon_only_toggle_group_item_without_a_name_panics() {
    let t = Tokens::dark();
    let mut harness = testing::builder(t).build_ui(|ui| {
        let items = [ToggleGroupItem::new("").icon(ph::PLUS)];
        let mut selected = 0usize;
        let _ = ToggleGroup::new("unnamed", "Unnamed", &items).show_single(ui, &t, &mut selected);
    });
    harness.run();
}

#[test]
fn focus_ring_stays_inside_the_scroll_viewport() {
    testing::steps(|case| {
        let t = case.tokens;
        let viewport = std::cell::Cell::new(egui::Rect::NOTHING);
        let mut h = testing::builder(t)
            .with_size(egui::vec2(180.0, 120.0))
            .build_ui(|ui| {
                ui.label("Above");
                egui::ScrollArea::vertical()
                    .id_salt("ring-clip")
                    .max_height(40.0)
                    .animated(false)
                    .vertical_scroll_offset(22.0)
                    .show(ui, |ui| {
                        viewport.set(ui.clip_rect());
                        let _ = Button::new("Clip").show(ui, &t);
                        ui.add_space(280.0);
                    });
            });
        h.run_steps(2);
        h.get_by_label("Clip").focus();
        h.run_steps(2);
        let image = h.render().unwrap();
        let scale = h.ctx.pixels_per_point();
        let ring = t.colors.ring.to_array();
        let view = viewport.get();
        assert!(view.height() > 0.0, "scroll viewport was not measured");
        let mut outside = 0;
        for (x, y, pixel) in image.enumerate_pixels() {
            if !near(pixel.0, ring) {
                continue;
            }
            let at = egui::pos2(x as f32 / scale, y as f32 / scale);
            if !view.expand(1.0).contains(at) {
                outside += 1;
            }
        }
        assert_eq!(outside, 0, "focus ring escaped the scroll viewport");
        case.snapshot(&mut h, "actions/review-ring-clip");
    });
}

/// An item made with `icon_named` draws only its glyph. Its name is the accessible name, the
/// tooltip on hover and what typing in the group matches.
#[test]
fn an_icon_named_toggle_item_draws_only_the_glyph() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut selected = 0usize;
        let mut h = testing::builder(t)
            .with_size(egui::vec2(360.0, 120.0))
            .build_ui(|ui| {
                ui.ctx()
                    .all_styles_mut(|s| s.interaction.tooltip_delay = 0.0);
                let items = [
                    ToggleGroupItem::new("Day").icon(ph::SUN),
                    ToggleGroupItem::icon_named(ph::PLUS, "Add"),
                    ToggleGroupItem::new("Zoom").icon(ph::PLUS),
                    ToggleGroupItem::icon_named(ph::MOON, "Night").disabled(true),
                ];
                let _ = ToggleGroup::new("icon-only", "Mode", &items).show_single(
                    ui,
                    &t,
                    &mut selected,
                );
            });
        h.run_steps(3);
        let shown = |h: &egui_kittest::Harness<'_, _>, text: &str| {
            testing::painted_text(h)
                .iter()
                .filter(|(s, ..)| s == text)
                .count()
        };
        assert_eq!(
            shown(&h, "Add"),
            0,
            "the name is not drawn beside the glyph"
        );
        assert_eq!(shown(&h, "Night"), 0);
        assert_eq!(
            shown(&h, "Zoom"),
            1,
            "a labelled item still draws its label"
        );
        let add = h.get_by_label("Add");
        assert_eq!(add.accesskit_node().role(), egui::Role::RadioButton);
        let glyph_only = add.rect().width();
        let labelled = h.get_by_label("Zoom").rect().width();
        assert!(
            glyph_only < labelled - 10.0,
            "icon-only item is narrower: {glyph_only} vs {labelled}"
        );
        case.snapshot(&mut h, "actions/toggle-group-icon-named");

        let at = h.get_by_label("Add").rect().center();
        h.hover_at(at);
        h.run_steps(6);
        assert_eq!(shown(&h, "Add"), 1, "the name shows as a tooltip");

        h.get_by_label("Day").focus();
        h.run_steps(1);
        h.event(egui::Event::Text("a".into()));
        h.run_steps(2);
        assert_eq!(
            h.get_by_role_and_label(egui::Role::RadioButton, "Add")
                .accesskit_node()
                .data()
                .toggled(),
            Some(Toggled::True),
            "typing the start of the name selects the icon-only item"
        );
    });
}

#[test]
fn a_status_badge_puts_its_icon_at_the_start() {
    testing::steps(|case| {
        let t = case.tokens;
        for dir in [theme::Direction::Ltr, theme::Direction::Rtl] {
            let mut h = testing::builder(t)
                .with_size(egui::vec2(200.0, 60.0))
                .build_ui(move |ui| {
                    theme::set_direction(ui.ctx(), dir);
                    let _ = status_badge(ui, &t, BannerKind::Success, Some(ph::CHECK), "Ready");
                });
            h.run_steps(3);
            let glyph = testing::text_span(&h, ph::CHECK);
            let text = testing::text_span(&h, "Ready");
            if dir == theme::Direction::Rtl {
                assert!(
                    text.1 <= glyph.0 && glyph.0 - text.1 < t.spacing.s2,
                    "RTL: the icon is first, at the right, with the text left of it: {glyph:?} {text:?}"
                );
                case.snapshot(&mut h, "actions/status-badge-rtl");
            } else {
                assert!(
                    glyph.1 <= text.0 && text.0 - glyph.1 < t.spacing.s2,
                    "LTR: the icon is first, at the left, with the text right of it: {glyph:?} {text:?}"
                );
            }
        }
    });
}

#[test]
fn a_vertical_button_group_lines_up_at_the_start_edge() {
    testing::steps(|case| {
        let t = case.tokens;
        for dir in [theme::Direction::Ltr, theme::Direction::Rtl] {
            let mut h = testing::builder(t)
                .with_size(egui::vec2(280.0, 120.0))
                .build_ui(move |ui| {
                    theme::set_direction(ui.ctx(), dir);
                    ButtonGroup::new()
                        .orientation(Orientation::Vertical)
                        .show(ui, &t, |ui| {
                            for label in ["Top", "A much longer second button"] {
                                let _ = Button::new(label)
                                    .variant(ActionVariant::Outline)
                                    .show(ui, &t);
                            }
                        });
                });
            h.run_steps(3);
            let short = h.get_by_label("Top").rect();
            let long = h.get_by_label("A much longer second button").rect();
            assert!(long.width() > short.width(), "the buttons differ in width");
            if dir == theme::Direction::Rtl {
                assert!(
                    (short.right() - long.right()).abs() < 1.0,
                    "RTL buttons share the right edge: {short:?} {long:?}"
                );
                case.snapshot(&mut h, "actions/button-group-vertical-rtl");
            } else {
                assert!(
                    (short.left() - long.left()).abs() < 1.0,
                    "LTR buttons share the left edge: {short:?} {long:?}"
                );
            }
        }
    });
}

#[test]
fn a_link_that_is_not_focusable_never_takes_tab_but_still_clicks() {
    let t = Tokens::dark();
    let mut h = testing::builder(t)
        .with_size(egui::vec2(240.0, 60.0))
        .build_ui_state(
            move |ui, clicks: &mut u32| {
                let _ = Link::new("After").show(ui, &t);
                let r = Link::new("Aside").focusable(false).show(ui, &t);
                *clicks += u32::from(r.clicked());
            },
            0u32,
        );
    h.run_steps(3);
    for _ in 0..3 {
        h.key_press(egui::Key::Tab);
        h.run_steps(2);
        assert!(
            !h.get_by_label("Aside").is_focused(),
            "Tab never lands on it"
        );
    }
    h.get_by_label("Aside").click();
    h.run_steps(3);
    assert_eq!(*h.state(), 1, "a click still reports clicked");
}

/// A pressed toggle button is the soft accent wash, not the solid accent fill (#150).
#[test]
fn a_pressed_toggle_button_is_a_soft_wash() {
    for mut t in [Tokens::dark(), Tokens::light()] {
        t.motion.reduced = true;
        let mut h = testing::builder(t)
            .with_size(egui::vec2(200.0, 80.0))
            .build_ui(|ui| {
                let _ = ToggleButton::new("Bold").pressed(true).show(ui, &t);
            });
        h.run_steps(3);
        let label = h.get_by_label("Bold").rect();
        let mut fills = Vec::new();
        testing::visit_shapes(h.output(), |shape| {
            if let egui::Shape::Rect(r) = shape {
                if r.rect.contains_rect(label) {
                    fills.push(r.fill);
                }
            }
        });
        let wash = tokito_ui::lerp_color(t.colors.primary_soft, t.colors.row_selected, 0.0);
        assert!(fills.contains(&wash), "soft wash: {fills:?}");
        assert!(
            !fills.contains(&t.colors.primary),
            "no solid fill: {fills:?}"
        );
    }
}
