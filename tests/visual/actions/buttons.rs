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
