use egui::accesskit::Role;
use egui_kittest::kittest::Queryable;
use tokito_ui::{components::*, testing, theme};

const WIDTH: f32 = 320.0;

fn labelled(direction: theme::Direction, name: &str) {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size(egui::vec2(WIDTH, 60.0))
            .build_ui(move |ui| {
                theme::set_direction(ui.ctx(), direction);
                ui.add_space(t.spacing.s2);
                let _ = Separator::new().label("or").show(ui, &t);
            });
        h.run_steps(3);

        let text = testing::painted_text(&h)
            .into_iter()
            .find(|(text, _, _)| text == "or")
            .expect("the label is painted");
        let (_, origin, width) = text;
        let mut lines = Vec::new();
        testing::visit_shapes(h.output(), |shape| {
            if let egui::Shape::LineSegment { points, .. } = shape {
                lines.push(*points);
            }
        });
        lines.sort_by(|a, b| a[0].x.total_cmp(&b[0].x));
        assert_eq!(lines.len(), 2, "one line either side of the label");
        let (left, right) = (lines[0], lines[1]);
        assert_eq!(left[0].y, right[0].y, "both lines sit on one row");
        assert!(left[1].x <= origin.x, "the left line ends before the label");
        assert!(
            right[0].x >= origin.x + width,
            "the right line starts after the label"
        );
        let centre = origin.x + width / 2.0;
        let rect = h.get_by_role_and_label(Role::Splitter, "or").rect();
        assert!(
            (centre - rect.center().x).abs() <= 1.0,
            "the label is centred: {centre} vs {}",
            rect.center().x
        );
        assert!(
            (left[0].x - rect.left()).abs() <= 1.0 && (right[1].x - rect.right()).abs() <= 1.0,
            "the lines reach both edges"
        );
        case.snapshot(&mut h, name);
    });
}

#[test]
fn labelled_separator_draws_its_label_between_two_lines() {
    labelled(theme::Direction::Ltr, "actions/separator-label");
}

#[test]
fn labelled_separator_is_centred_in_rtl() {
    labelled(theme::Direction::Rtl, "actions/separator-label-rtl");
}

#[test]
fn unlabelled_separator_stays_one_line_and_hidden() {
    testing::snapshot(
        "actions/separator-plain",
        egui::vec2(WIDTH, 40.0),
        |ui, t| {
            let _ = Separator::new().show(ui, t);
        },
        |h, _| {
            let mut lines = 0;
            testing::visit_shapes(h.output(), |shape| {
                lines += matches!(shape, egui::Shape::LineSegment { .. }) as usize;
            });
            assert_eq!(lines, 1);
            assert!(h.query_by_role(Role::Splitter).is_none());
        },
    );
}
