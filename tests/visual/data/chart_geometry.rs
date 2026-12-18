//! Geometry checks on what the chart painters emit: shapes, not pixels.
use super::charts::gallery;
use egui::{Color32, Id, Pos2, Rect, Shape};
use egui_kittest::kittest::Queryable;
use tokito_ui::{components::*, testing, Tokens};

fn both(mut run: impl FnMut(Tokens)) {
    for mut t in [Tokens::dark(), Tokens::light()] {
        t.motion.reduced = true;
        run(t);
    }
}
/// A gallery chart in a harness, one frame settled.
fn gallery_harness<'a>(
    t: Tokens,
    size: [f32; 2],
    family: &'static str,
    preset: &'static str,
    state: ChartState,
) -> egui_kittest::Harness<'a, ChartState> {
    let mut h = testing::builder(t).with_size(size).build_ui_state(
        move |ui, s: &mut ChartState| {
            let _ = gallery::render(ui, &t, family, preset, s, ChartSize::Compact);
        },
        state,
    );
    h.run_steps(4);
    h
}
/// The polylines and fills of every `Shape::Path` in paint order.
fn paths<S>(
    h: &egui_kittest::Harness<'_, S>,
) -> Vec<(Vec<Pos2>, Color32, egui::epaint::PathStroke)> {
    let mut out = Vec::new();
    testing::visit_shapes(h.output(), |shape| {
        if let Shape::Path(p) = shape {
            out.push((p.points.clone(), p.fill, p.stroke.clone()));
        }
    });
    out
}
fn segment_hits(a: Pos2, b: Pos2, rect: Rect) -> bool {
    let (mut near, mut far) = (0_f32, 1_f32);
    let d = b - a;
    for (p, q) in [
        (-d.x, a.x - rect.min.x),
        (d.x, rect.max.x - a.x),
        (-d.y, a.y - rect.min.y),
        (d.y, rect.max.y - a.y),
    ] {
        if p == 0. {
            if q < 0. {
                return false;
            }
        } else if p < 0. {
            near = near.max(q / p);
        } else {
            far = far.min(q / p);
        }
    }
    near <= far
}
fn series_ink(t: &Tokens, i: usize) -> Color32 {
    [t.colors.chart_1, t.colors.chart_2, t.colors.chart_3][i]
}

#[test]
fn step_curves_are_horizontal_and_vertical_runs() {
    both(|t| {
        for (family, preset) in [("line", "step"), ("area", "step")] {
            let h = gallery_harness(t, [480., 470.], family, preset, ChartState::default());
            let lines: Vec<_> = paths(&h)
                .into_iter()
                .filter(|(pts, _, stroke)| {
                    pts.len() > 2
                        && matches!(stroke.color, egui::epaint::ColorMode::Solid(c) if c == t.colors.chart_1)
                })
                .collect();
            assert!(
                !lines.is_empty(),
                "{family}-{preset}: the staircase is a painted path"
            );
            for (pts, ..) in &lines {
                for w in pts.windows(2) {
                    assert!(
                        (w[0].x - w[1].x).abs() < 0.01 || (w[0].y - w[1].y).abs() < 0.01,
                        "{family}-{preset}: segment {:?}->{:?} is neither horizontal nor vertical",
                        w[0],
                        w[1]
                    );
                }
            }
        }
    });
}

#[test]
fn in_slice_labels_read_on_their_slice() {
    both(|t| {
        for (family, preset) in [("pie", "label"), ("radial", "label")] {
            let h = gallery_harness(t, [480., 470.], family, preset, ChartState::default());
            let paths = paths(&h);
            let mut checked = 0;
            for label in ["18", "31", "22", "14", "26", "20"] {
                let Some(colour) = testing::painted_text_colour(&h, label) else {
                    continue;
                };
                let ink = testing::ink_rect(&h, label);
                // The slice under the middle of the label.
                let slice = paths
                    .iter()
                    .rev()
                    .find(|(pts, fill, _)| {
                        *fill != Color32::TRANSPARENT
                            && Rect::from_points(pts).contains(ink.center())
                    })
                    .map(|(_, fill, _)| *fill)
                    .unwrap_or_else(|| panic!("{family}: no slice under `{label}`"));
                let ratio = testing::contrast(colour, slice);
                assert!(
                    ratio >= 4.5,
                    "{family}: `{label}` is {ratio:.2}:1 on its slice"
                );
                checked += 1;
            }
            assert!(checked >= 3, "{family}: labels were found");
        }
    });
}

#[test]
fn value_labels_do_not_sit_on_the_line() {
    both(|t| {
        let h = gallery_harness(t, [480., 470.], "line", "label", ChartState::default());
        let line = paths(&h)
            .into_iter()
            .find(|(pts, _, s)| {
                pts.len() > 6
                    && matches!(s.color, egui::epaint::ColorMode::Solid(c) if c == t.colors.chart_1)
            })
            .expect("the series line")
            .0;
        for label in ["18", "31", "22", "14", "26", "20"] {
            let ink = testing::ink_rect(&h, label);
            for w in line.windows(2) {
                assert!(
                    !segment_hits(w[0], w[1], ink),
                    "`{label}` at {ink:?} is crossed by the line"
                );
            }
        }
    });
}

#[test]
fn radar_value_labels_clear_the_polygon_and_axis_labels_clear_its_vertices() {
    both(|t| {
        let h = gallery_harness(
            t,
            [480., 470.],
            "radar",
            "label-custom",
            ChartState::default(),
        );
        let mut edges = Vec::new();
        testing::visit_shapes(h.output(), |shape| {
            if let Shape::LineSegment { points, stroke } = shape {
                if stroke.color == t.colors.chart_1 {
                    edges.push((points[0], points[1]));
                }
            }
        });
        assert!(edges.len() >= 6, "the polygon has an edge per spoke");
        for label in ["31 u", "14 u", "26 u", "22 u", "20 u", "18 u"] {
            let ink = testing::ink_rect(&h, label);
            for axis in ["Jan", "Feb", "Mar", "Apr", "May", "Jun"] {
                assert!(
                    !ink.intersects(testing::ink_rect(&h, axis)),
                    "`{label}` overlaps `{axis}`"
                );
            }
            for &(a, b) in &edges {
                assert!(
                    !segment_hits(a, b, ink),
                    "`{label}` {ink:?} sits on the polygon"
                );
            }
        }
        for axis in ["Jan", "Feb", "Mar", "Apr", "May", "Jun"] {
            let ink = testing::ink_rect(&h, axis);
            for &(a, _) in &edges {
                let dx = (ink.left() - a.x).max(a.x - ink.right()).max(0.);
                let dy = (ink.top() - a.y).max(a.y - ink.bottom()).max(0.);
                assert!(
                    dx.hypot(dy) >= t.spacing.s2 - 1.0,
                    "`{axis}` {ink:?} is {:.1} from the vertex {a:?}",
                    dx.hypot(dy)
                );
            }
        }
    });
}

#[test]
fn polar_sectors_are_feathered_paths_with_one_gap_width() {
    both(|t| {
        let mut h = testing::builder(t)
            .with_size([420., 420.])
            .build_ui(move |ui| {
                let data = ["A", "B", "C", "D"].map(|s| ChartDatum::new(Id::unique(s), s));
                let values = [Some(1.); 4];
                let series = [ChartSeries::new(Id::unique("s"), "S", &values)];
                let _ = chart(
                    ui,
                    &t,
                    "quarters",
                    &data,
                    &series,
                    &mut ChartState::default(),
                    ChartOptions::new(ChartKind::Pie, "Quarters", "Four equal slices")
                        .size(ChartSize::Compact)
                        .tooltip(None),
                );
            });
        h.run_steps(4);
        let mut meshes = 0;
        testing::visit_shapes(h.output(), |s| {
            if matches!(s, Shape::Mesh(_)) {
                meshes += 1;
            }
        });
        assert_eq!(meshes, 0, "no raw triangle meshes: every sector is a path");
        let filled: Vec<_> = paths(&h)
            .into_iter()
            .filter(|(pts, fill, _)| {
                pts.len() >= 3
                    && [
                        t.colors.chart_1,
                        t.colors.chart_2,
                        t.colors.chart_3,
                        t.colors.chart_4,
                    ]
                    .contains(fill)
            })
            .collect();
        let slices: Vec<&[(Vec<Pos2>, Color32, _)]> = filled.chunk_by(|a, b| a.1 == b.1).collect();
        assert_eq!(
            slices.len(),
            4,
            "{} triangles: {:?}",
            filled.len(),
            filled.iter().map(|f| f.1).collect::<Vec<_>>()
        );
        for pair in slices.windows(2) {
            // The edge that closes one slice and the edge that opens the next are parallel;
            // the gap is their distance, at the centre and at the rim.
            let closing = &pair[0].last().unwrap().0;
            let opening = &pair[1].first().unwrap().0;
            let (a, b) = (closing[0], *closing.last().unwrap());
            let along = (b - a).normalized();
            let distance = |p: Pos2| ((p - a).x * along.y - (p - a).y * along.x).abs();
            for p in [opening[0], opening[1]] {
                assert!(
                    (distance(p) - t.sizes.stroke_medium).abs() < 0.05,
                    "gap {:.3} should be {}",
                    distance(p),
                    t.sizes.stroke_medium
                );
            }
        }
    });
}

#[test]
fn stacked_rings_are_opaque_and_each_is_distinct() {
    both(|t| {
        let mut h = testing::builder(t)
            .with_size([400., 390.])
            .build_ui(move |ui| {
                let data = ["Jan", "Feb", "Mar"].map(|s| ChartDatum::new(Id::unique(s), s));
                let values = [Some(1.), Some(2.), Some(3.)];
                let series =
                    ["First", "Second"].map(|s| ChartSeries::new(Id::unique(s), s, &values));
                let _ = chart(
                    ui,
                    &t,
                    "rings",
                    &data,
                    &series,
                    &mut ChartState::default(),
                    ChartOptions::new(ChartKind::Pie, "Production", "Two periods")
                        .separator(false)
                        .size(ChartSize::Compact),
                );
            });
        h.run_steps(4);
        let mut fills: Vec<Color32> = Vec::new();
        for (_, fill, _) in paths(&h) {
            if fill != Color32::TRANSPARENT && !fills.contains(&fill) {
                fills.push(fill);
            }
        }
        assert!(
            fills.iter().all(|c| c.a() == 255),
            "ring colours are opaque"
        );
        for (outer, inner) in [
            (t.colors.chart_1, 0),
            (t.colors.chart_2, 1),
            (t.colors.chart_3, 2),
        ]
        .iter()
        .map(|(c, _)| {
            (
                *c,
                tokito_ui::lerp_color(*c, t.colors.card, t.opacity.ring_step),
            )
        }) {
            assert!(fills.contains(&outer) && fills.contains(&inner));
            assert!(
                testing::contrast(outer, inner) >= 1.2,
                "adjacent rings differ by {:.2}:1",
                testing::contrast(outer, inner)
            );
        }
    });
}

#[test]
fn bars_have_no_dots() {
    both(|t| {
        let h = gallery_harness(t, [480., 470.], "bar", "mixed", ChartState::default());
        let mut circles = 0;
        testing::visit_shapes(h.output(), |s| {
            if matches!(s, Shape::Circle(_)) {
                circles += 1;
            }
        });
        assert_eq!(circles, 0);
    });
}

#[test]
fn a_range_narrowed_to_one_category_keeps_a_dot_per_series() {
    both(|t| {
        let mut state = ChartState::default();
        state.range = Some(5..6);
        let h = gallery_harness(t, [510., 520.], "line", "interactive", state);
        let mut dots = 0;
        testing::visit_shapes(h.output(), |s| {
            if let Shape::Circle(c) = s {
                if c.radius == t.sizes.slider_marker_radius && c.fill.a() == 255 {
                    dots += 1;
                }
            }
        });
        let series = 2;
        assert_eq!(dots, series, "one dot for each series");
        assert!(
            h.query_by_label("Through").is_none(),
            "a rail with one value is hidden"
        );
        assert!(h.query_by_label("From").is_some());
    });
}

#[test]
fn range_sliders_use_the_library_track() {
    both(|t| {
        let h = gallery_harness(
            t,
            [510., 520.],
            "line",
            "interactive",
            ChartState::default(),
        );
        let mut track = false;
        testing::visit_shapes(h.output(), |s| {
            if let Shape::LineSegment { stroke, .. } = s {
                track |= stroke.color == t.colors.slider_track;
            }
        });
        assert!(track, "the rail is painted with slider_track");
    });
}

#[test]
fn the_plot_ring_wraps_the_whole_figure_and_misses_the_axis_labels() {
    both(|t| {
        let mut h = gallery_harness(t, [480., 470.], "bar", "default", ChartState::default());
        h.get_by_role(egui::Role::ListBox).focus();
        h.run_steps(3);
        // The active sample's marker is a small ring of its own; the figure's is the largest.
        let rings = testing::ring_rects(&h);
        let (outer, clip) = *rings
            .iter()
            .max_by(|a, b| a.0.area().total_cmp(&b.0.area()))
            .expect("a focus ring");
        assert!(clip.contains_rect(outer), "the ring is not clipped");
        let viewport = h.ctx.content_rect();
        assert!(viewport.contains_rect(outer));
        let inside = outer.shrink(t.sizes.ring_width);
        for label in ["Jan", "Jun"] {
            let ink = testing::ink_rect(&h, label);
            assert!(
                inside.contains_rect(ink),
                "`{label}` {ink:?} is under the ring {outer:?}"
            );
        }
    });
}

#[test]
fn tooltip_values_share_a_right_edge_and_the_name_centre() {
    both(|t| {
        let mut h = gallery_harness(t, [480., 470.], "tooltip", "default", ChartState::default());
        h.get_by_role(egui::Role::ListBox).focus();
        h.run_steps(3);
        // March: Boards 22, Modules 16.
        let a = testing::text_span(&h, "22");
        let b = testing::text_span(&h, "16");
        assert!((a.1 - b.1).abs() < 0.5, "values end together: {a:?} {b:?}");
        let name = testing::ink_rect(&h, "B");
        let value = testing::ink_rect(&h, "22");
        assert!(
            (name.center().y - value.center().y).abs() <= 0.5,
            "name {name:?} value {value:?}"
        );
    });
}

#[test]
fn a_zero_chart_shows_its_message_in_the_middle_of_the_plot() {
    both(|t| {
        let mut h = testing::builder(t)
            .with_size([430., 600.])
            .build_ui(move |ui| {
                let data = [ChartDatum::new(Id::unique("a"), "Run")];
                let _ = chart(
                    ui,
                    &t,
                    "zero",
                    &data,
                    &[ChartSeries::new(Id::unique("s"), "Yield", &[Some(0.)])],
                    &mut ChartState::default(),
                    ChartOptions::new(ChartKind::Radial, "Yield", "Run measurements")
                        .size(ChartSize::Large),
                );
            });
        h.run_steps(4);
        let title = testing::ink_rect(&h, "Yield");
        let message = testing::ink_rect(&h, "No visible values");
        let plot = t.sizes.panel_width + t.sizes.header_height;
        assert!(
            message.center().y > title.bottom() && message.center().y < title.bottom() + plot,
            "message {message:?} lies inside the {plot} tall plot area below {title:?}"
        );
        assert!(
            (message.center().y - (title.bottom() + plot / 2.)).abs() < t.spacing.s6,
            "the message is centred in the plot area"
        );
    });
}

#[test]
fn vertical_grid_lines_stop_at_the_top_horizontal_line() {
    both(|t| {
        let h = gallery_harness(t, [480., 470.], "bar", "default", ChartState::default());
        let mut vertical_top = f32::INFINITY;
        let mut horizontal_top = f32::INFINITY;
        for (pts, _, stroke) in paths(&h) {
            let matches_border =
                matches!(stroke.color, egui::epaint::ColorMode::Solid(c) if c == t.colors.border);
            if pts.len() != 2 || !matches_border {
                continue;
            }
            if (pts[0].x - pts[1].x).abs() < 0.01 {
                vertical_top = vertical_top.min(pts[0].y.min(pts[1].y));
            } else {
                horizontal_top = horizontal_top.min(pts[0].y);
            }
        }
        assert!(horizontal_top.is_finite() && vertical_top.is_finite());
        assert!(
            vertical_top >= horizontal_top - 0.5,
            "vertical lines reach {vertical_top}, above the top line at {horizontal_top}"
        );
    });
}

#[test]
fn the_triangle_legend_marker_is_centred_on_its_entry() {
    both(|t| {
        let h = gallery_harness(t, [480., 520.], "area", "legend", ChartState::default());
        let triangle = paths(&h)
            .into_iter()
            .find(|(pts, fill, _)| pts.len() == 3 && *fill == series_ink(&t, 2))
            .expect("the triangle marker for the second series")
            .0;
        let marker = Rect::from_points(&triangle);
        let entry = h.get_by_label("Modules").rect();
        assert!(
            (marker.center().y - entry.center().y).abs() <= 0.5,
            "marker {marker:?} entry {entry:?}"
        );
    });
}

#[test]
fn a_side_legend_wider_than_the_default_keeps_the_plot_on_screen_in_rtl() {
    both(|t| {
        let mut h = testing::builder(t)
            .with_size([480., 380.])
            .build_ui(move |ui| {
                tokito_ui::theme::set_direction(ui.ctx(), tokito_ui::theme::Direction::Rtl);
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
        let viewport = h.ctx.content_rect();
        let mut outside = Vec::new();
        testing::visit_shapes(h.output(), |shape| {
            let bounds = shape.visual_bounding_rect();
            if bounds.is_positive() && !viewport.expand(0.5).contains_rect(bounds) {
                outside.push(bounds);
            }
        });
        assert!(outside.is_empty(), "shapes outside the screen: {outside:?}");
        testing::assert_all_visible(&h, &["Show data"]);
    });
}

#[test]
fn five_rings_keep_their_category_visible() {
    both(|t| {
        for kind in [ChartKind::Pie, ChartKind::Donut] {
            let mut h = testing::builder(t)
                .with_size([400., 390.])
                .build_ui(move |ui| {
                    let data = [ChartDatum::new(Id::unique("a"), "A")];
                    let series = ["A", "B", "C", "D", "E"]
                        .map(|s| ChartSeries::new(Id::unique(s), s, &[Some(1.)]));
                    let _ = chart(
                        ui,
                        &t,
                        "five",
                        &data,
                        &series,
                        &mut ChartState::default(),
                        ChartOptions::new(kind, "Yield", "Five periods"),
                    );
                });
            h.run_steps(4);
            let mut fills = paths(&h)
                .into_iter()
                .map(|(_, c, _)| c)
                .filter(|c| *c != Color32::TRANSPARENT && *c != t.colors.card)
                .collect::<Vec<_>>();
            fills.dedup();
            assert_eq!(fills.len(), 5, "{kind:?} {fills:?}");
        }
    });
}

#[test]
fn narrow_radar_keeps_side_labels_inside_the_figure() {
    both(|t| {
        for dir in [
            tokito_ui::theme::Direction::Ltr,
            tokito_ui::theme::Direction::Rtl,
        ] {
            let mut h = testing::builder(t)
                .with_size([240., 400.])
                .build_ui(move |ui| {
                    tokito_ui::theme::set_direction(ui.ctx(), dir);
                    let data = ["Top", "February", "Base", "Thursday"]
                        .map(|s| ChartDatum::new(Id::unique(s), s));
                    let series = [ChartSeries::new(Id::unique("s"), "S", &[Some(1.); 4])];
                    let _ = chart(
                        ui,
                        &t,
                        "radar",
                        &data,
                        &series,
                        &mut ChartState::default(),
                        ChartOptions::new(ChartKind::Radar, "Yield", "Four axes"),
                    );
                });
            h.run_steps(4);
            let figure = h.get_by_role(egui::Role::ListBox).rect();
            for label in ["February", "Thursday"] {
                let ink = testing::ink_rect(&h, label);
                assert!(
                    figure.contains_rect(ink),
                    "{label} {ink:?} outside {figure:?}"
                );
            }
        }
    });
}

fn check_empty_space(kind: ChartKind, wide_slice: bool) {
    let t = Tokens::dark();
    let mut h = testing::builder(t).with_size([420., 420.]).build_ui_state(
        move |ui, s: &mut (ChartState, bool, bool)| {
            let data = ["Jan", "Feb", "Mar", "Apr"].map(|s| ChartDatum::new(Id::unique(s), s));
            let values = if wide_slice {
                [Some(3.), Some(1.), None, None]
            } else {
                [Some(1.); 4]
            };
            let series = [ChartSeries::new(Id::unique("s"), "S", &values)];
            let radial =
                ["A", "B", "C", "D"].map(|s| ChartSeries::new(Id::unique(s), s, &[Some(1.); 4]));
            let series: &[_] = if kind == ChartKind::Radial {
                &radial
            } else {
                &series
            };
            let result = chart(
                ui,
                &t,
                "quarters",
                &data,
                series,
                &mut s.0,
                ChartOptions::new(kind, "Yield", "Four quarters").size(ChartSize::Compact),
            );
            s.1 = result.hovered.is_some();
            s.2 |= result.activated.is_some();
        },
        (ChartState::default(), false, false),
    );
    h.run_steps(4);
    let figure = h.get_by_role(egui::Role::ListBox).rect();
    let pos = if kind == ChartKind::Bar {
        testing::ink_rect(&h, "Jan").center()
    } else if wide_slice {
        // On the bisector of the 270-degree wedge, inside its unpainted tip.
        figure.center() + egui::vec2(0.25, 0.25)
    } else {
        figure.center() + egui::vec2(figure.height() * 0.35, 0.)
    };
    h.hover_at(pos);
    h.run_steps(3);
    assert!(!h.state().1, "hovered empty space at {pos:?}");
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
    }
    h.run_steps(3);
    assert!(!h.state().2);
    h.get_by_role(egui::Role::ListBox).focus();
    h.run_steps(2);
    h.key_press(egui::Key::ArrowRight);
    h.run_steps(2);
    h.key_press(egui::Key::Enter);
    h.run_steps(2);
    assert!(h.state().2);
}

#[test]
fn separators_ignore_pointer_input() {
    check_empty_space(ChartKind::Pie, true);
    for kind in [ChartKind::Pie, ChartKind::Donut, ChartKind::Radial] {
        check_empty_space(kind, false);
    }
}
#[test]
fn cartesian_axis_labels_ignore_pointer_input() {
    check_empty_space(ChartKind::Bar, false);
}
