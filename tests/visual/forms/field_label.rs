//! A stacked field label is small and muted; a side label stays Body in `foreground`.
use egui::epaint::text::VariationCoords;
use egui::{Id, Role};
use egui_kittest::kittest::Queryable;
use tokito_ui::{components::*, testing, theme, Tokens};

/// The font size and colour of the first section of the painted label `text`.
#[track_caller]
fn label_look<S>(h: &egui_kittest::Harness<'_, S>, text: &str) -> (f32, egui::Color32) {
    let (size, color, _) = label_look_weighted(h, text);
    (size, color)
}

/// [`label_look`] plus the variation coordinates (the weight) of the section.
#[track_caller]
fn label_look_weighted<S>(
    h: &egui_kittest::Harness<'_, S>,
    text: &str,
) -> (f32, egui::Color32, VariationCoords) {
    let mut found = None;
    testing::visit_shapes(h.output(), |shape| {
        if let egui::Shape::Text(t) = shape {
            if found.is_none() && t.galley.text() == text {
                let f = &t.galley.job.sections[0].format;
                found = Some((f.font_id.size, f.color, f.coords.clone()));
            }
        }
    });
    found.unwrap_or_else(|| panic!("`{text}` was not painted"))
}

fn draw_field(
    t: Tokens,
    layout: FieldLayout,
    enabled: bool,
) -> egui_kittest::Harness<'static, String> {
    let mut h = testing::builder(t)
        .with_size([460.0, 140.0])
        .build_ui_state(
            move |ui, value: &mut String| {
                let c = Control::new(Id::unique("label-look"), "Project name")
                    .width(220.0)
                    .enabled(enabled);
                field(ui, &t, FieldOptions::new(c).layout(layout), |ui, c| {
                    input(ui, &t, InputOptions::new(c), value)
                });
            },
            String::from("tokito"),
        );
    h.run_steps(3);
    h
}

#[test]
fn stacked_labels_are_small_and_muted_and_side_labels_are_not() {
    for t in [Tokens::dark(), Tokens::light()] {
        let body = |h: &egui_kittest::Harness<'_, String>| {
            h.ctx.global_style().text_styles[&egui::TextStyle::Body].size
        };
        for enabled in [true, false] {
            let h = draw_field(t, FieldLayout::Vertical, enabled);
            let (size, color, coords) = label_look_weighted(&h, "Project name");
            assert_eq!(
                coords,
                VariationCoords::new([("wght", t.typography.weight_medium)]),
                "stacked label weight"
            );
            let want = if enabled {
                t.colors.muted_foreground
            } else {
                t.colors.disabled_foreground
            };
            assert_eq!(size, t.typography.small, "stacked label size");
            assert_eq!(color, want, "stacked label colour, enabled {enabled}");
        }
        let h = draw_field(t, FieldLayout::Horizontal, true);
        let (size, color) = label_look(&h, "Project name");
        assert_eq!(size, body(&h), "side label stays Body");
        assert_eq!(color, t.colors.foreground, "side label stays foreground");
        let h = draw_field(t, FieldLayout::Horizontal, false);
        assert_eq!(
            label_look(&h, "Project name").1,
            t.colors.disabled_foreground
        );
        // A narrow Responsive field stacks, so it takes the stacked look.
        let mut h = testing::builder(t)
            .with_size([150.0, 140.0])
            .build_ui_state(
                move |ui, value: &mut String| {
                    let c = Control::new(Id::unique("label-look-r"), "Project name").width(120.0);
                    field(
                        ui,
                        &t,
                        FieldOptions::new(c).layout(FieldLayout::Responsive),
                        |ui, c| input(ui, &t, InputOptions::new(c), value),
                    );
                },
                String::new(),
            );
        h.run_steps(3);
        let (size, color) = label_look(&h, "Project name");
        assert_eq!(size, t.typography.small);
        assert_eq!(color, t.colors.muted_foreground);
    }
}

#[test]
fn stacked_required_label_keeps_its_star_and_clicks_to_focus() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size([300.0, 120.0])
            .build_ui_state(
                move |ui, value: &mut String| {
                    let c = Control::new(Id::unique("label-req"), "Email").required(true);
                    field(ui, &t, FieldOptions::new(c), |ui, c| {
                        input(ui, &t, InputOptions::new(c), value)
                    });
                },
                String::new(),
            );
        h.run_steps(3);
        assert_eq!(label_look(&h, "Email *").0, t.typography.small);
        h.get_by_role_and_label(Role::Label, "Email").click();
        h.run_steps(4);
        assert!(h.get_by_role(Role::TextInput).is_focused());
        case.snapshot(&mut h, "forms/stacked-label-required");
    });
}

/// A field's description and error line are drawn at the small text size, in their colours.
#[test]
fn descriptions_and_errors_are_small() {
    for t in [Tokens::dark(), Tokens::light()] {
        for layout in [FieldLayout::Vertical, FieldLayout::Horizontal] {
            let mut h = testing::builder(t)
                .with_size([460.0, 160.0])
                .build_ui_state(
                    move |ui, value: &mut String| {
                        let c = Control::new(Id::unique("label-desc"), "Project name")
                            .width(220.0)
                            .description("Shown to your team.")
                            .validation(Validation::Invalid("Enter a name."));
                        field(ui, &t, FieldOptions::new(c).layout(layout), |ui, c| {
                            input(ui, &t, InputOptions::new(c), value)
                        });
                    },
                    String::new(),
                );
            h.run_steps(3);
            let (size, color) = label_look(&h, "Shown to your team.");
            assert_eq!(size, t.typography.small, "description size");
            assert_eq!(color, t.colors.muted_foreground, "description colour");
            let (size, color) = label_look(&h, "Enter a name.");
            assert_eq!(size, t.typography.small, "error size");
            assert_eq!(color, t.colors.destructive, "error colour");
        }
    }
}

/// A stacked label longer than its column wraps inside it, in both directions, and still
/// clicks to focus the control.
#[test]
fn a_long_stacked_label_wraps_inside_its_column() {
    const NAME: &str = "Organization billing contact email address for invoices";
    for dir in [theme::Direction::Ltr, theme::Direction::Rtl] {
        let t = Tokens::dark();
        let mut h = testing::builder(t)
            .with_size([300.0, 200.0])
            .build_ui_state(
                move |ui, st: &mut (String, egui::Rect)| {
                    ui.allocate_ui(egui::vec2(160.0, 160.0), |ui| {
                        ui.set_max_width(160.0);
                        st.1 = ui.max_rect();
                        let c = Control::new(Id::unique("label-long"), NAME)
                            .required(true)
                            .width(140.0);
                        field(ui, &t, FieldOptions::new(c), |ui, c| {
                            input(ui, &t, InputOptions::new(c), &mut st.0)
                        });
                    });
                },
                (String::new(), egui::Rect::NOTHING),
            );
        h.run_steps(2);
        theme::set_direction(&h.ctx, dir);
        h.run_steps(3);
        let col = h.state().1;
        let label = h.get_by_role_and_label(Role::Label, NAME).rect();
        assert!(
            label.left() >= col.left() - 0.5 && label.right() <= col.right() + 0.5,
            "{dir:?}: label {label:?} outside column {col:?}"
        );
        let line = t.typography.small;
        assert!(
            label.height() > line * 1.5 * 1.2,
            "{dir:?}: label is one line: height {}",
            label.height()
        );
        if dir == theme::Direction::Rtl {
            // Every wrapped row ends on the label's right edge.
            let mut rows = Vec::new();
            testing::visit_shapes(h.output(), |shape| {
                if let egui::Shape::Text(s) = shape {
                    if s.galley.text().starts_with("Organization") {
                        for row in &s.galley.rows {
                            rows.push(s.pos.x + row.rect().max.x);
                        }
                    }
                }
            });
            assert!(rows.len() >= 2, "wrapped label rows: {rows:?}");
            for r in &rows {
                assert!(
                    (r - label.right()).abs() < 0.5,
                    "row right edge {r} vs label {label:?}"
                );
            }
        }
        h.get_by_role_and_label(Role::Label, NAME).click();
        h.run_steps(4);
        assert!(h.get_by_role(Role::TextInput).is_focused(), "{dir:?}");
    }
}

/// A stacked label's row is its text, so the control sits `spacing.s1` under the text; clicking
/// the label's rect focuses the control.
#[test]
fn stacked_label_gap_to_the_control() {
    for t in [Tokens::dark(), Tokens::light()] {
        let mut h = draw_field(t, FieldLayout::Vertical, true);
        let mut bottom = None;
        testing::visit_shapes(h.output(), |shape| {
            if let egui::Shape::Text(s) = shape {
                if bottom.is_none() && s.galley.text() == "Project name" {
                    bottom = Some(s.pos.y + s.galley.size().y);
                }
            }
        });
        let bottom = bottom.expect("label painted");
        let editor = h.get_by_role(Role::TextInput).rect();
        let gap = editor.top() - bottom;
        assert!(
            (t.spacing.s1 - 0.5..=t.spacing.s1 + 1.5).contains(&gap),
            "gap from label text to control: {gap}"
        );
        h.get_by_role_and_label(Role::Label, "Project name").click();
        h.run_steps(4);
        assert!(h.get_by_role(Role::TextInput).is_focused());
    }
}
