//! The share image and the touch icon, rendered from the real components.
//! `just site-snapshots` rewrites them.
mod common;

use egui::{pos2, vec2, Rect, UiBuilder};
use std::path::PathBuf;
use tokito_ui::components as c;
use tokito_ui::{brand_mark, brand_tile, testing, Tokens};
use tokito_ui_site::layout::Cx;
use tokito_ui_site::widgets::{caption, heading, hero_backdrop, lead};

fn asset(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("assets")
        .join(name)
}

struct Form {
    name: String,
    on: bool,
    period: usize,
}

#[test]
fn the_share_image_is_fresh() {
    let size = vec2(600.0, 315.0);
    let mut t = Tokens::dark();
    t.motion.reduced = true;
    let mut h = testing::builder(t)
        .with_size(size)
        .with_pixels_per_point(2.0)
        .build_ui_state(
            move |ui, form: &mut Form| {
                let t = tokito_ui::theme::tokens(ui.ctx());
                let cx = Cx::new(&t, 1280.0);
                let window = Rect::from_min_size(pos2(0.0, 0.0), size);
                ui.painter().rect_filled(window, 0.0, t.colors.background);
                let left = Rect::from_min_size(window.min, vec2(size.x * 0.56, size.y));
                ui.painter().add(hero_backdrop(
                    &cx,
                    left,
                    pos2(left.left() + 120.0, left.center().y),
                ));
                ui.scope_builder(
                    UiBuilder::new()
                        .max_rect(left.shrink2(vec2(40.0, 0.0)).translate(vec2(0.0, 56.0))),
                    |ui| {
                        ui.spacing_mut().item_spacing.y = t.spacing.s2;
                        brand_mark(ui, 48.0);
                        ui.add_space(t.spacing.s2);
                        heading(ui, &cx, 1, "TokitoUI");
                        lead(ui, &cx, "Accessible components\nfor egui");
                        ui.add_space(t.spacing.s2);
                        caption(ui, &cx, "Rust \u{b7} egui 0.38 \u{b7} MIT licence");
                    },
                );
                let right =
                    Rect::from_min_max(pos2(size.x * 0.58, 0.0), pos2(size.x - 28.0, size.y));
                ui.scope_builder(
                    UiBuilder::new().max_rect(right.translate(vec2(0.0, 46.0))),
                    |ui| {
                        let _ = c::Card::new().id(ui, "og-card").show(ui, &t, |ui, slots| {
                            slots.header_simple(ui, "New project", None, |_| {});
                            slots.content(ui, |ui| {
                                let control =
                                    c::Control::new(ui.scope_id().with("name"), "Project name");
                                c::field(ui, &t, c::FieldOptions::new(control), |ui, control| {
                                    c::input(ui, &t, c::InputOptions::new(control), &mut form.name)
                                });
                                let _ = c::toggle(ui, &t, &mut form.on, "Share with the team");
                                let _ = c::segmented(
                                    ui,
                                    &t,
                                    "Period",
                                    &["Day", "Week", "Month"],
                                    &mut form.period,
                                    ui.available_width(),
                                );
                            });
                            slots.footer(ui, false, |ui| {
                                let _ = c::Button::new("Create project").show(ui, &t);
                            });
                        });
                    },
                );
            },
            Form {
                name: "Arduino shield".to_owned(),
                on: true,
                period: 1,
            },
        );
    h.run_steps(6);
    let image = h.render().expect("the harness renders");
    assert_eq!(image.dimensions(), (1200, 630));
    common::check(&asset("og.png"), &image);
    let bytes = std::fs::metadata(asset("og.png"))
        .map(|m| m.len())
        .unwrap_or(0);
    assert!(
        bytes <= 200_000,
        "og.png is {bytes} bytes; the budget is 200000"
    );
}

#[test]
fn the_touch_icon_is_fresh() {
    let size = vec2(180.0, 180.0);
    let t = Tokens::dark();
    let mut h = testing::builder(t)
        .with_size(size)
        .with_pixels_per_point(1.0)
        .build_ui(move |ui| {
            let t = tokito_ui::theme::tokens(ui.ctx());
            let window = Rect::from_min_size(pos2(0.0, 0.0), size);
            ui.painter().rect_filled(window, 0.0, t.colors.brand_tile);
            ui.scope_builder(UiBuilder::new().max_rect(window), |ui| {
                ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                brand_tile(ui, 180.0);
            });
        });
    h.run_steps(4);
    let image = h.render().expect("the harness renders");
    assert_eq!(image.dimensions(), (180, 180));
    common::check(&asset("apple-touch-icon.png"), &image);
}
