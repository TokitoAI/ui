use egui::Ui;
use egui_kittest::kittest::{NodeT, Queryable};
use tokito_ui::{components::*, testing};
/// A small button is 30 pt tall with 12 pt of padding either side.
#[test]
fn a_small_button_is_30_tall() {
    testing::steps(|case| {
        let palette = case.tokens;
        let t = palette;

        let mut h = testing::builder(palette).build_ui(move |ui| {
            text_button_sized(ui, &t, ButtonKind::Primary, ButtonSize::Sm, "Sign in");
        });
        h.run();
        assert!((h.get_by_label("Sign in").rect().height() - 30.0).abs() < 0.1);
        case.snapshot(&mut h, "actions/a_small_button_is_30_tall");
    });
}

/// A danger button is a button, and says its label.
#[test]
fn danger_button_clicks() {
    testing::steps(|case| {
        let palette = case.tokens;
        struct S(bool);
        let t = palette;

        let mut h = testing::builder(palette).build_ui_state(
            move |ui: &mut Ui, s: &mut S| {
                s.0 |= tokito_ui::components::text_button_sized(
                    ui,
                    &t,
                    tokito_ui::components::ButtonKind::Danger,
                    tokito_ui::components::ButtonSize::Sm,
                    "Uninstall now",
                )
                .clicked();
            },
            S(false),
        );
        for _ in 0..3 {
            h.step();
        }
        h.get_by_label("Uninstall now").click();
        h.run();
        assert!(h.state().0);
        case.snapshot(&mut h, "actions/danger_button_clicks");
    });
}

/// Pixels of `image` inside `rect` (points) within 18 per channel of `ink`.
fn ink_pixels(image: &image::RgbaImage, scale: f32, rect: egui::Rect, ink: egui::Color32) -> usize {
    let want = ink.to_array();
    let (x0, x1) = (
        (rect.left() * scale) as usize,
        (rect.right() * scale) as usize,
    );
    let (y0, y1) = (
        (rect.top() * scale) as usize,
        (rect.bottom() * scale) as usize,
    );
    let mut n = 0;
    for y in y0..y1 {
        for x in x0..x1 {
            let p = image.get_pixel(x as u32, y as u32).0;
            if p.iter().zip(want).all(|(a, b)| a.abs_diff(b) <= 18) {
                n += 1;
            }
        }
    }
    n
}

/// The measured width of a small Ghost button is the width it draws.
#[test]
fn ghost_small_width_matches_the_drawn_button() {
    let t = tokito_ui::Tokens::dark();
    let mut h = testing::builder(t)
        .with_size(egui::vec2(260.0, 70.0))
        .build_ui_state(
            move |ui: &mut Ui, w: &mut f32| {
                *w = text_button_width(ui, &t, ButtonKind::Ghost, ButtonSize::Sm, "Address line 2");
                text_button_sized(ui, &t, ButtonKind::Ghost, ButtonSize::Sm, "Address line 2");
            },
            0.0,
        );
    h.run_steps(3);
    let drawn = h.get_by_label("Address line 2").rect().width();
    assert!(
        (*h.state() - drawn).abs() < 0.5,
        "measured {} drawn {drawn}",
        h.state()
    );
}

/// A Ghost button is a button that clicks, shows the ring on Tab focus, and draws muted ink.
#[test]
fn ghost_button_clicks_focuses_and_is_muted() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size(egui::vec2(220.0, 70.0))
            .build_ui_state(
                move |ui: &mut Ui, clicked: &mut bool| {
                    *clicked |= text_button(
                        ui,
                        &t,
                        ButtonKind::Ghost,
                        "+ Address line 2",
                        t.sizes.control_md,
                    )
                    .clicked();
                },
                false,
            );
        h.run_steps(3);
        let node = h.get_by_label("+ Address line 2");
        assert_eq!(node.accesskit_node().role(), egui::Role::Button);
        let rect = node.rect();
        let image = h.render().unwrap();
        let scale = h.ctx.pixels_per_point();
        assert!(
            ink_pixels(&image, scale, rect, t.colors.muted_foreground) > 0,
            "ghost ink is muted_foreground"
        );
        // Anti-aliased foreground ink passes through the muted colour, but muted ink never
        // reaches the full foreground colour.
        assert_eq!(
            ink_pixels(&image, scale, rect, t.colors.foreground),
            0,
            "ghost ink is not foreground"
        );
        assert!(testing::ring_rects(&h).is_empty());
        case.snapshot(&mut h, "actions/ghost-button-rest");
        let pos = rect.center();
        h.hover_at(pos);
        h.run_steps(4);
        case.snapshot(&mut h, "actions/ghost-button-hover");
        h.hover_at(egui::pos2(210.0, 60.0));
        h.run_steps(4);
        h.key_press(egui::Key::Tab);
        h.run_steps(3);
        assert!(
            !testing::ring_rects(&h).is_empty(),
            "Tab shows the focus ring"
        );
        case.snapshot(&mut h, "actions/ghost-button-focus");
        h.get_by_label("+ Address line 2").click();
        h.run_steps(3);
        assert!(*h.state());
    });
}

/// A flush Ghost button under a stacked field: its text sits on the column edge, its hit
/// area reaches the side padding past it, and a click in that gutter clicks it.
fn flush_harness(
    t: tokito_ui::Tokens,
    flush: bool,
    icon: bool,
) -> egui_kittest::Harness<'static, (String, bool)> {
    testing::builder(t)
        .with_size(egui::vec2(300.0, 140.0))
        .build_ui_state(
            move |ui: &mut Ui, st: &mut (String, bool)| {
                ui.allocate_ui(egui::vec2(200.0, 100.0), |ui| {
                    ui.set_max_width(200.0);
                    let c = Control::new(ui.scope_id().with("flush-address-1"), "Address line 1")
                        .width(200.0);
                    field(ui, &t, FieldOptions::new(c), |ui, c| {
                        input(ui, &t, InputOptions::new(c), &mut st.0)
                    });
                    let mut b = Button::new("Address line 2")
                        .kind(ButtonKind::Ghost)
                        .size(ActionSize::Sm)
                        .flush(flush);
                    if icon {
                        b = b.leading_icon(tokito_ui::icons::ph::PLUS);
                    }
                    let layout = tokito_ui::theme::vertical(ui.ctx());
                    st.1 |= ui.with_layout(layout, |ui| b.show(ui, &t)).inner.clicked();
                });
            },
            (String::new(), false),
        )
}

#[test]
fn flush_ghost_button_lines_up_with_the_column_edge() {
    for dir in [
        tokito_ui::theme::Direction::Ltr,
        tokito_ui::theme::Direction::Rtl,
    ] {
        let t = tokito_ui::Tokens::dark();
        let mut h = flush_harness(t, true, false);
        h.run_steps(2);
        tokito_ui::theme::set_direction(&h.ctx, dir);
        h.run_steps(3);
        let rtl = dir == tokito_ui::theme::Direction::Rtl;
        let input = h.get_by_role(egui::Role::TextInput).rect();
        let button = h.get_by_label("Address line 2").rect();
        let mut text = None;
        testing::visit_shapes(h.output(), |shape| {
            if let egui::Shape::Text(s) = shape {
                if s.galley.text() == "Address line 2" {
                    text = Some(egui::Rect::from_min_size(s.pos, s.galley.size()));
                }
            }
        });
        let text = text.expect("label painted");
        let pad = t.spacing.s3;
        if rtl {
            assert!(
                (text.right() - input.right()).abs() < 0.5,
                "{dir:?} text edge {text:?} input {input:?} button {button:?}"
            );
            assert!(
                (button.right() - (input.right() + pad)).abs() < 0.5,
                "{dir:?} hit rect"
            );
        } else {
            assert!(
                (text.left() - input.left()).abs() < 0.5,
                "{dir:?} text edge"
            );
            assert!(
                (button.left() - (input.left() - pad)).abs() < 0.5,
                "{dir:?} hit rect"
            );
        }
        // A click in the gutter, outside the column, clicks the button.
        let x = if rtl {
            button.right() - 2.0
        } else {
            button.left() + 2.0
        };
        let pos = egui::pos2(x, button.center().y);
        h.hover_at(pos);
        h.run_steps(2);
        h.drag_at(pos);
        h.run_steps(2);
        h.drop_at(pos);
        h.run_steps(3);
        assert!(h.state().1, "{dir:?}: gutter click");
    }
}

/// A short flush label in a wider rect (`min_width`) still starts on the column edge.
#[test]
fn a_short_flush_label_stays_on_the_column_edge() {
    for dir in [
        tokito_ui::theme::Direction::Ltr,
        tokito_ui::theme::Direction::Rtl,
    ] {
        let t = tokito_ui::Tokens::dark();
        let mut h = testing::builder(t)
            .with_size(egui::vec2(300.0, 140.0))
            .build_ui_state(
                move |ui: &mut Ui, col: &mut egui::Rect| {
                    ui.allocate_ui(egui::vec2(200.0, 100.0), |ui| {
                        ui.set_max_width(200.0);
                        *col = ui.max_rect();
                        let layout = tokito_ui::theme::vertical(ui.ctx());
                        let _ = ui
                            .with_layout(layout, |ui| {
                                Button::new("Add")
                                    .kind(ButtonKind::Ghost)
                                    .size(ActionSize::Sm)
                                    .min_width(120.0)
                                    .flush(true)
                                    .show(ui, &t)
                            })
                            .inner;
                    });
                },
                egui::Rect::NOTHING,
            );
        h.run_steps(2);
        tokito_ui::theme::set_direction(&h.ctx, dir);
        h.run_steps(3);
        let rtl = dir == tokito_ui::theme::Direction::Rtl;
        let col = *h.state();
        let mut text = None;
        testing::visit_shapes(h.output(), |shape| {
            if let egui::Shape::Text(s) = shape {
                if s.galley.text() == "Add" {
                    text = Some(egui::Rect::from_min_size(s.pos, s.galley.size()));
                }
            }
        });
        let text = text.expect("label painted");
        if rtl {
            assert!(
                (text.right() - col.right()).abs() < 0.5,
                "{dir:?} text {text:?} column {col:?}"
            );
        } else {
            assert!(
                (text.left() - col.left()).abs() < 0.5,
                "{dir:?} text {text:?} column {col:?}"
            );
        }
    }
}

#[test]
fn flush_ghost_button_focus_ring_snapshot() {
    testing::steps(|case| {
        let mut h = flush_harness(case.tokens, true, true);
        h.run_steps(3);
        h.key_press(egui::Key::Tab);
        h.run_steps(3);
        h.key_press(egui::Key::Tab);
        h.run_steps(3);
        assert!(
            !testing::ring_rects(&h).is_empty(),
            "Tab shows the focus ring"
        );
        case.snapshot(&mut h, "actions/ghost-button-flush-focus");
    });
}
