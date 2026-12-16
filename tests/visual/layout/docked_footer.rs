use egui::{vec2, Pos2, Rect};
use tokito_ui::{components::*, testing};

#[test]
fn real_input_and_card_text_cannot_escape_body_clip_57() {
    testing::steps(|case| {
        let palette = case.tokens;
        for size in [vec2(280.0, 360.0), vec2(520.0, 800.0)] {
            let ctx = egui::Context::default();
            let t = palette;
            for _ in 0..3 {
                let mut body_clip = Rect::NOTHING;
                let output = testing::measure(
                    &ctx,
                    egui::RawInput {
                        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
                        ..Default::default()
                    },
                    |ui| {
                        docked_footer(ui, &t, "footer", 80.0, |ui| {
                            ui.label("Persistent footer");
                        });
                        scrollable_content(ui, &t, "body", |ui| {
                            body_clip = ui.clip_rect();
                            for index in 0..30 {
                                let mut value = format!("CLIP_GUARD input {index}");
                                text_input(ui, &t, index, &mut value, "", 180.0);
                                card(
                                    ui,
                                    &t,
                                    &format!("Open card {index}"),
                                    vec2(200.0, 60.0),
                                    |ui| {
                                        ui.label(format!("CLIP_GUARD card {index}"));
                                    },
                                );
                            }
                        });
                    },
                );
                let mut checked = 0;
                for clipped in &output.shapes {
                    if let egui::epaint::Shape::Text(text) = &clipped.shape {
                        if text.galley.job.text.contains("CLIP_GUARD")
                            && clipped.clip_rect.is_positive()
                        {
                            assert!(
                                body_clip.expand(1.0).contains_rect(clipped.clip_rect),
                                "nested text enlarged parent clip: {:?} outside {:?}",
                                clipped.clip_rect,
                                body_clip
                            );
                            checked += 1;
                        }
                    }
                }
                assert!(checked > 0, "real primitive text was rendered");
            }
        }
        case.render(
            "layout/real_input_and_card_text_cannot_escape_body_clip_57",
            [280.0, 360.0],
            |ui, t| {
                docked_footer(ui, t, "footer", t.sizes.header_height, |ui| {
                    ui.label("Save changes");
                });
                scrollable_content(ui, t, "body", |ui| {
                    for i in 0..15 {
                        ui.push_id(i, |ui| {
                            tokito_ui::components::text_input(
                                ui,
                                t,
                                i,
                                &mut format!("Entry {i}"),
                                "Name",
                                200.0,
                            );
                        });
                    }
                });
            },
        );
    });
}

#[test]
fn long_body_cannot_push_footer_outside_short_or_narrow_viewport() {
    testing::steps(|case| {
        let palette = case.tokens;
        for size in [vec2(280.0, 360.0), vec2(520.0, 800.0)] {
            let ctx = egui::Context::default();
            let t = palette;
            for _ in 0..3 {
                let mut footer = Rect::NOTHING;
                let mut body_clip = Rect::NOTHING;
                let _ = testing::measure(
                    &ctx,
                    egui::RawInput {
                        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
                        ..Default::default()
                    },
                    |ui| {
                        docked_footer(ui, &t, "footer", 80.0, |ui| {
                            footer =
                                text_button(ui, &t, ButtonKind::Secondary, "All issues", 34.0).rect;
                        });
                        scrollable_content(ui, &t, "body", |ui| {
                            body_clip = ui.clip_rect();
                            for _ in 0..60 {
                                ui.label("Long component property");
                            }
                        });
                    },
                );
                assert!(Rect::from_min_size(Pos2::ZERO, size).contains_rect(footer));
                assert!(body_clip.bottom() <= footer.top());
                assert!(body_clip.height() > 0.0);
            }
        }
        case.render(
            "layout/long_body_cannot_push_footer_outside_short_or_narrow_viewport",
            [280.0, 360.0],
            |ui, t| {
                docked_footer(ui, t, "footer", t.sizes.header_height, |ui| {
                    ui.label("Save changes");
                });
                scrollable_content(ui, t, "body", |ui| {
                    for i in 0..15 {
                        ui.push_id(i, |ui| {
                            tokito_ui::components::text_input(
                                ui,
                                t,
                                i,
                                &mut format!("Entry {i}"),
                                "Name",
                                200.0,
                            );
                        });
                    }
                });
            },
        );
    });
}
