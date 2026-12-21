//! A stacked field label is small and muted; a side label stays Body in `foreground`.
use egui::{Id, Role};
use egui_kittest::kittest::Queryable;
use tokito_ui::{components::*, testing, Tokens};

/// The font size and colour of the first section of the painted label `text`.
#[track_caller]
fn label_look<S>(h: &egui_kittest::Harness<'_, S>, text: &str) -> (f32, egui::Color32) {
    let mut found = None;
    testing::visit_shapes(h.output(), |shape| {
        if let egui::Shape::Text(t) = shape {
            if found.is_none() && t.galley.text() == text {
                let f = &t.galley.job.sections[0].format;
                found = Some((f.font_id.size, f.color));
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
            let (size, color) = label_look(&h, "Project name");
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
