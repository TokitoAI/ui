#[path = "../../../src/components/data/chart/gallery.rs"]
pub(super) mod gallery;
use egui::{vec2, Id, Key, Role};
use egui_kittest::kittest::{NodeT, Queryable};
use tokito_ui::{components::*, testing, theme};

#[test]
fn chart_gallery() {
    testing::steps(|case| {
        let t = case.tokens;
        type Fixture = (&'static str, &'static str, ChartState);
        let mut h = testing::builder(t).with_size([480., 470.]).build_ui_state(
            move |ui, s: &mut Fixture| {
                let _ = gallery::render(ui, &t, s.0, s.1, &mut s.2, ChartSize::Compact);
            },
            ("area", "default", ChartState::default()),
        );
        for &(family, names) in gallery::PRESETS {
            for preset in names.split_whitespace() {
                h.ctx.memory_mut(|m| {
                    if let Some(id) = m.focused() {
                        m.surrender_focus(id);
                    }
                });
                *h.state_mut() = (family, preset, ChartState::default());
                h.run_steps(4);
                assert!(h
                    .get_by_role(Role::Figure)
                    .accesskit_node()
                    .description()
                    .is_some());
                let explorer = h.get_by_role(Role::ListBox);
                if family == "tooltip" || matches!(preset, "active" | "donut-active") {
                    explorer.focus();
                    h.run_steps(3);
                }
                case.snapshot(&mut h, &format!("data/chart-{family}-{preset}"));
            }
        }
    });
}
#[test]
fn explorer_and_disclosure() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t).with_size([530., 760.]).build_ui_state(
            move |ui, s: &mut ChartState| {
                let _ = gallery::render(ui, &t, "area", "interactive", s, ChartSize::Default);
            },
            ChartState::default(),
        );
        h.run_steps(4);
        h.get_by_role(Role::ListBox).focus();
        h.run_steps(2);
        case.snapshot(&mut h, "data/chart-focus");
        h.key_press(Key::ArrowRight);
        h.run_steps(2);
        assert_eq!(h.state().active.unwrap().datum, Id::unique("Feb"));
        case.snapshot(&mut h, "data/chart-right");
        h.key_press(Key::Enter);
        h.run_steps(2);
        // A pinned tooltip stays when focus leaves the chart.
        h.key_press(Key::Tab);
        h.run_steps(2);
        case.snapshot(&mut h, "data/chart-pin");
        h.get_by_role(Role::ListBox).focus();
        h.run_steps(2);
        h.key_press(Key::Escape);
        h.run_steps(2);
        case.snapshot(&mut h, "data/chart-escape");
        h.get_by_label("Boards").click();
        h.run_steps(3);
        assert!(h.state().hidden.contains(&Id::unique("boards")));
        case.snapshot(&mut h, "data/chart-hidden");
        h.get_by_label("Modules").click();
        h.run_steps(3);
        assert!(h.query_by_role(Role::ListBox).is_none());
        case.snapshot(&mut h, "data/chart-all-hidden");
        h.get_by_label("Show data").click();
        h.run_steps(4);
        assert!(h.query_by_role(Role::Table).is_some());
        case.snapshot(&mut h, "data/chart-table");
    });
}
#[test]
fn chart_edge_cases() {
    for (name, status, kind, values) in [
        (
            "invalid",
            DataStatus::Ready,
            ChartKind::Pie,
            vec![Some(-1.)],
        ),
        ("zero", DataStatus::Ready, ChartKind::Radial, vec![Some(0.)]),
        (
            "loading",
            DataStatus::Loading,
            ChartKind::Area,
            vec![Some(2.)],
        ),
        (
            "empty",
            DataStatus::Empty("No measurements"),
            ChartKind::Line,
            vec![],
        ),
        (
            "error",
            DataStatus::Error("Could not read values"),
            ChartKind::Bar,
            vec![],
        ),
        (
            "gap",
            DataStatus::Ready,
            ChartKind::Line,
            vec![Some(3.), Some(1.), None, Some(4.), Some(3.)],
        ),
    ] {
        testing::snapshot_both(&format!("data/chart-{name}"), vec2(430., 600.), |ui, t| {
            let data = (0..values.len())
                .map(|i| ChartDatum::new(Id::unique(i), "Run"))
                .collect::<Vec<_>>();
            let _ = chart(
                ui,
                t,
                "runs",
                &data,
                &[ChartSeries::new(Id::unique("run"), "Yield", &values)],
                &mut ChartState::default(),
                ChartOptions::new(kind, "Yield", "Run measurements")
                    .status(status)
                    .mark(Mark::Dot)
                    .size(ChartSize::Large),
            );
        });
    }
}
#[test]
fn every_chart_size_and_legend() {
    for size in [
        ChartSize::Default,
        ChartSize::Large,
        ChartSize::Fit,
        ChartSize::Compact,
    ] {
        testing::snapshot(
            &format!("data/chart-size-{size:?}"),
            vec2(480., 800.),
            |ui, t| {
                let _ =
                    gallery::render(ui, t, "radar", "multiple", &mut ChartState::default(), size);
            },
            |h, _| testing::assert_all_visible(h, &["Show data"]),
        );
    }
    for pos in [LegendPosition::Start, LegendPosition::End] {
        testing::snapshot_both(
            &format!("data/chart-legend-{pos:?}"),
            vec2(480., 580.),
            |ui, t| {
                let data = [
                    ChartDatum::new(Id::unique("a"), "A"),
                    ChartDatum::new(Id::unique("b"), "B"),
                ];
                let series = [
                    ChartSeries::new(Id::unique("one"), "One", &[Some(3.), Some(5.)]),
                    ChartSeries::new(Id::unique("two"), "Two", &[Some(4.), Some(1.)]),
                ];
                let _ = chart(
                    ui,
                    t,
                    "sides",
                    &data,
                    &series,
                    &mut ChartState::default(),
                    ChartOptions::new(ChartKind::Bar, "Yield", "Two tests").legend(pos),
                );
            },
        );
    }
}

#[test]
fn range_and_pointer_exploration() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t).with_size([510., 520.]).build_ui_state(
            move |ui, s: &mut ChartState| {
                let _ = gallery::render(ui, &t, "line", "interactive", s, ChartSize::Compact);
            },
            ChartState::default(),
        );
        h.run_steps(4);
        h.get_by_role(Role::ListBox).hover();
        h.run_steps(3);
        assert!(h.state().active.is_some());
        case.snapshot(&mut h, "data/chart-hover");
        h.hover_at(egui::pos2(1., 1.));
        h.get_by_label("From").focus();
        h.run_steps(2);
        case.snapshot(&mut h, "data/chart-range-focus");
        h.key_press(Key::End);
        h.run_steps(3);
        assert_eq!(h.state().range, Some(5..6));
        case.snapshot(&mut h, "data/chart-range-end");
        h.key_press(Key::Home);
        h.run_steps(3);
        assert_eq!(h.state().range, Some(0..6));
        case.snapshot(&mut h, "data/chart-range-home");
    });
}

#[test]
fn concentric_pie_slices_are_distinct_without_separators() {
    testing::snapshot(
        "data/chart-concentric-no-gap",
        vec2(400., 390.),
        |ui, t| {
            let data = ["Jan", "Feb", "Mar"].map(|s| ChartDatum::new(Id::unique(s), s));
            let values = [Some(1.), Some(2.), Some(3.)];
            let series = ["First", "Second"].map(|s| ChartSeries::new(Id::unique(s), s, &values));
            let _ = chart(
                ui,
                t,
                "rings",
                &data,
                &series,
                &mut ChartState::default(),
                ChartOptions::new(ChartKind::Pie, "Production", "Two periods")
                    .separator(false)
                    .size(ChartSize::Compact),
            );
        },
        |h, t| {
            let mut colors: Vec<egui::Color32> = Vec::new();
            testing::visit_shapes(h.output(), |shape| {
                if let egui::Shape::Path(path) = shape {
                    if path.fill != egui::Color32::TRANSPARENT && colors.last() != Some(&path.fill)
                    {
                        colors.push(path.fill);
                    }
                }
            });
            // The disclosure arrow below the chart is a path too, after the six rings.
            let rings = &colors[..6];
            assert_eq!(
                &rings[..3],
                &[t.colors.chart_1, t.colors.chart_2, t.colors.chart_3]
            );
            assert_eq!(
                rings.iter().collect::<std::collections::HashSet<_>>().len(),
                6
            );
        },
    );
}
#[test]
fn custom_labels_are_painted_by_the_label_painter() {
    let values = [Some(3.), Some(1.), Some(4.)];
    for painted in [true, false] {
        let name = if painted {
            "data/chart-label-painter"
        } else {
            "data/chart-label-format-only"
        };
        testing::snapshot(
            name,
            vec2(430., 560.),
            |ui, t| {
                let data = (0..values.len())
                    .map(|i| ChartDatum::new(Id::unique(i), "Run"))
                    .collect::<Vec<_>>();
                let options = ChartOptions::new(ChartKind::Bar, "Yield", "Run measurements")
                    .labels(LabelMode::Custom)
                    .label_format(&|_, v| format!("{v} u"));
                let options = if painted {
                    options.paint_label(&|p, r, _, t| {
                        p.text(
                            r.center(),
                            egui::Align2::CENTER_CENTER,
                            "painted",
                            egui::FontId::proportional(t.typography.small),
                            t.colors.chart_3,
                        );
                    })
                } else {
                    options
                };
                let _ = chart(
                    ui,
                    t,
                    "runs",
                    &data,
                    &[ChartSeries::new(Id::unique("run"), "Yield", &values)],
                    &mut ChartState::default(),
                    options,
                );
            },
            |h, _| {
                testing::assert_all_visible(h, &["Show data"]);
                let text = testing::painted_text(h);
                let count = |wanted: &str| text.iter().filter(|(s, ..)| s == wanted).count();
                if painted {
                    assert_eq!(count("painted"), 3, "the painter runs once per sample");
                    assert_eq!(count("3 u"), 0, "the painter replaces the default label");
                } else {
                    assert_eq!(
                        count("3 u"),
                        1,
                        "without a painter the formatter's text prints"
                    );
                }
            },
        );
    }
}

#[test]
fn a_side_legend_starts_at_the_inline_start_edge() {
    testing::steps(|case| {
        let t = case.tokens;
        for dir in [theme::Direction::Ltr, theme::Direction::Rtl] {
            let mut h = testing::builder(t)
                .with_size([480., 380.])
                .build_ui(move |ui| {
                    theme::set_direction(ui.ctx(), dir);
                    let data = [
                        ChartDatum::new(Id::unique("a"), "A"),
                        ChartDatum::new(Id::unique("b"), "B"),
                    ];
                    let series = [
                        ChartSeries::new(Id::unique("one"), "One", &[Some(3.), Some(5.)]),
                        ChartSeries::new(
                            Id::unique("long"),
                            "A much longer name",
                            &[Some(4.), Some(1.)],
                        ),
                    ];
                    let _ = chart(
                        ui,
                        &t,
                        "sides",
                        &data,
                        &series,
                        &mut ChartState::default(),
                        ChartOptions::new(ChartKind::Bar, "Yield", "Two tests")
                            .size(ChartSize::Compact)
                            .legend(LegendPosition::Start),
                    );
                });
            h.run_steps(4);
            testing::assert_all_visible(&h, &["Show data"]);
            let short = testing::text_span(&h, "One");
            let long = testing::text_span(&h, "A much longer name");
            let title = testing::text_span(&h, "Yield");
            if dir == theme::Direction::Rtl {
                assert!(
                    (short.1 - long.1).abs() < 1.0,
                    "RTL legend entries share the right (start) edge: {short:?} {long:?}"
                );
                assert!(
                    title.1 > 240.0,
                    "RTL chart title starts at the right edge: {title:?}"
                );
                case.snapshot(&mut h, "data/chart-legend-start-rtl");
            } else {
                assert!(
                    (short.0 - long.0).abs() < 1.0,
                    "LTR legend entries share the left (start) edge: {short:?} {long:?}"
                );
                assert!(
                    title.0 < 240.0,
                    "LTR chart title starts at the left edge: {title:?}"
                );
            }
        }
    });
}

#[test]
fn the_label_list_runs_in_the_reading_direction() {
    testing::steps(|case| {
        let t = case.tokens;
        for dir in [theme::Direction::Ltr, theme::Direction::Rtl] {
            let mut h = testing::builder(t)
                .with_size([480., 600.])
                .build_ui(move |ui| {
                    theme::set_direction(ui.ctx(), dir);
                    let data = [
                        ChartDatum::new(Id::unique("a"), "Alpha"),
                        ChartDatum::new(Id::unique("b"), "Beta"),
                    ];
                    let series = [ChartSeries::new(
                        Id::unique("one"),
                        "One",
                        &[Some(3.), Some(5.)],
                    )];
                    let _ = chart(
                        ui,
                        &t,
                        "list",
                        &data,
                        &series,
                        &mut ChartState::default(),
                        ChartOptions::new(ChartKind::Pie, "Yield", "Two runs")
                            .labels(LabelMode::List),
                    );
                });
            h.run_steps(4);
            testing::assert_all_visible(&h, &["Show data"]);
            let painted = testing::painted_text(&h);
            let find = |prefix: &str| {
                painted
                    .iter()
                    .map(|(s, ..)| s.clone())
                    .find(|s| s.starts_with(prefix) && s.contains("  "))
                    .unwrap_or_else(|| panic!("no `{prefix}` list entry was painted"))
            };
            let first = testing::text_span(&h, &find("Alpha"));
            let second = testing::text_span(&h, &find("Beta"));
            // A label wrapped into a row after the first has its indent inside its galley, so
            // the edge that faces the start of the row is not the text's own edge.
            if dir == theme::Direction::Rtl {
                assert!(
                    first.1 > 400. && second.0 < first.0,
                    "RTL list starts at the right edge and runs left: {first:?} {second:?}"
                );
                case.snapshot(&mut h, "data/chart-label-list-rtl");
            } else {
                assert!(
                    first.0 < 80. && second.1 > first.1,
                    "LTR list starts at the left edge and runs right: {first:?} {second:?}"
                );
            }
        }
    });
}
