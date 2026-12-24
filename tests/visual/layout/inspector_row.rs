use tokito_ui::{components::*, testing};

#[test]
fn a_wrapping_label_is_never_justified() {
    for tokens in [tokito_ui::Tokens::dark(), tokito_ui::Tokens::light()] {
        for direction in [
            tokito_ui::theme::Direction::Ltr,
            tokito_ui::theme::Direction::Rtl,
        ] {
            for width in [100.0, 120.0] {
                let ctx = egui::Context::default();
                tokito_ui::theme::set_direction(&ctx, direction);
                let output = testing::measure(&ctx, Default::default(), |ui| {
                    ui.set_width(width);
                    inspector_row(ui, &tokens, "Blocking findings", "3");
                });
                let text = output
                    .shapes
                    .iter()
                    .find_map(|clipped| match &clipped.shape {
                        egui::epaint::Shape::Text(text)
                            if text.galley.job.text == "Blocking findings" =>
                        {
                            Some(text.clone())
                        }
                        _ => None,
                    })
                    .expect("label retains the complete text");
                assert!(!text.galley.job.justify, "label justified at {width}");
                assert!(text.galley.rows.len() >= 2, "label should wrap at {width}");
            }
        }
    }
}

#[test]
fn long_values_wrap_without_overlapping_labels() {
    testing::steps(|case| {
        let label = "Catalog part";
        let value = "Device:R 330 [Resistor_SMD:R_0603_1608Metric]";
        for width in [180.0, 300.0, 600.0] {
            {
                let tokens = case.tokens;
                let ctx = egui::Context::default();
                let output = testing::measure(&ctx, Default::default(), |ui| {
                    ui.set_width(width);
                    inspector_row(ui, &tokens, label, value);
                });
                let text_rect = |needle: &str| {
                    output
                        .shapes
                        .iter()
                        .find_map(|clipped| match &clipped.shape {
                            egui::epaint::Shape::Text(text) if text.galley.job.text == needle => {
                                Some(text.galley.rect.translate(text.pos.to_vec2()))
                            }
                            _ => None,
                        })
                        .expect("label retains the complete text")
                };
                let key = text_rect(label);
                let val = text_rect(value);
                assert!(key.right() <= val.left(), "key/value overlap at {width}");
                assert!(val.right() - key.left() <= width + 1.0);
                if width <= 300.0 {
                    assert!(val.height() > key.height(), "long value should wrap");
                }
            }
        }
        case.render(
            "layout/long_values_wrap_without_overlapping_labels",
            [360.0, 100.0],
            |ui, t| {
                inspector_row(
                    ui,
                    t,
                    label,
                    "A long catalog part with a narrow value column",
                );
            },
        );
    });
}
