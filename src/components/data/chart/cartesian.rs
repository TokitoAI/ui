//! The plot renderer for area, bar and line charts, built on `egui_plot`.
//!
//! It turns the visible categories and series into bars and lines, stacks them
//! when asked, and reports where each sample landed so the explorer in the
//! parent module can hit-test and announce it.
use super::*;
use egui_plot::{AxisHints, Bar, BarChart, FilledArea, GridInput, GridMark, Line, Plot, PlotPoint};

/// (category, baseline, endpoint). Interpolate both boundaries together so
/// neighboring layers agree at every subdivision, including at step edges.
type Vertex = [f64; 3];
fn interpolate(input: &[Vertex], curve: Curve) -> Vec<Vertex> {
    let mut out = Vec::new();
    for (i, &end) in input.iter().enumerate() {
        if i > 0 {
            let start = input[i - 1];
            match curve {
                Curve::Linear => {}
                Curve::Step => out.push([end[0], start[1], start[2]]),
                Curve::Smooth => {
                    const SUBDIVISIONS: usize = 12;
                    for step in 1..SUBDIVISIONS {
                        let x = step as f64 / SUBDIVISIONS as f64;
                        let y = x * x * (3. - 2. * x);
                        out.push([
                            egui::lerp(start[0]..=end[0], x),
                            egui::lerp(start[1]..=end[1], y),
                            egui::lerp(start[2]..=end[2], y),
                        ]);
                    }
                }
            }
        }
        out.push(end);
    }
    out
}
/// Every how-manyth category gets a label: the smallest whole number that leaves
/// the widest label, plus one `spacing.s2` gap, room along the category axis.
/// The axis length is the chart height for horizontal bars; otherwise it is the
/// available width less one `spacing.s8` for the value axis.
fn label_step(ui: &Ui, t: &Tokens, v: &View<'_>, horizontal: bool, height: f32) -> usize {
    let font = egui::TextStyle::Body.resolve(ui.style());
    let widest = v
        .rows
        .iter()
        .map(|&d| {
            let size = ui
                .painter()
                .layout_no_wrap(
                    v.data[d].label.into(),
                    font.clone(),
                    egui::Color32::PLACEHOLDER,
                )
                .size();
            if horizontal {
                size.y
            } else {
                size.x
            }
        })
        .fold(0., f32::max);
    let length = if horizontal {
        height
    } else {
        ui.available_width() - t.spacing.s8
    };
    let pitch = length / v.rows.len().max(1) as f32;
    (((widest + t.spacing.s2) / pitch).ceil() as usize).max(1)
}
pub(super) fn paint(
    ui: &mut Ui,
    id: Id,
    height: f32,
    v: &View<'_>,
    samples: &mut Vec<Sample>,
) -> Rect {
    let opts = v.opts;
    let t = v.t;
    let horizontal = opts.kind == ChartKind::Bar && opts.horizontal;
    let mut positive = vec![0.; v.rows.len()];
    let mut negative = positive.clone();
    let totals: Vec<f64> = v
        .rows
        .iter()
        .map(|d| v.cols.iter().filter_map(|s| v.series[*s].values[*d]).sum())
        .collect();
    let mut gradients = Vec::new();
    let mut coords = Vec::new();
    let mut plot = Plot::new(id.with("plot"))
        .height(height)
        .width(ui.available_width())
        .show_background(false)
        .allow_scroll(false)
        .allow_drag(false)
        .allow_zoom(false)
        .allow_axis_zoom_drag(false)
        .allow_double_click_reset(false)
        .allow_boxed_zoom(false)
        .show_crosshair(false)
        .show_x(false)
        .show_y(false)
        .label_formatter(|_| None)
        .sense(Sense::hover())
        .show_axes(opts.axes)
        .show_grid(opts.grid == ChartGrid::Cartesian)
        .grid_color(t.colors.border)
        .reset();
    if matches!(opts.labels, LabelMode::Value | LabelMode::Custom) {
        let margin = t.spacing.s6 / height;
        plot = plot.set_margin_fraction(vec2(margin, margin));
    }
    let step = label_step(ui, t, v, horizontal, height);
    let label = move |mark: GridMark, _: &std::ops::RangeInclusive<f64>| {
        if mark.value.fract() != 0.
            || mark.value < 0.
            || !(mark.value as usize).is_multiple_of(step)
        {
            return String::new();
        }
        v.rows
            .get(mark.value as usize)
            .map_or_else(String::new, |d| v.data[*d].label.into())
    };
    let rows = v.rows.len();
    let marks = move |input: GridInput| {
        let (low, high) = input.bounds;
        (low.ceil().max(0.) as usize..=(high.floor().max(0.) as usize).min(rows.saturating_sub(1)))
            .map(|i| GridMark {
                value: i as f64,
                step_size: if i.is_multiple_of(step) {
                    step as f64
                } else {
                    1.
                },
            })
            .collect()
    };
    // egui_plot only labels marks at least 60 points apart, which drops most
    // category labels. `label_step` already keeps the labels that are drawn apart.
    let hints = |axis: fn() -> AxisHints<'static>| axis().formatter(label).label_spacing(0.0..=1.0);
    let limit = v.rows.len() as f64 - 0.5;
    plot = if horizontal {
        plot.include_x(0.)
            .include_y(-0.5)
            .include_y(limit)
            .y_grid_spacer(marks)
            .custom_y_axes(vec![hints(AxisHints::new_y)])
    } else {
        plot.include_y(0.)
            .include_x(-0.5)
            .include_x(limit)
            .x_grid_spacer(marks)
            .custom_x_axes(vec![hints(AxisHints::new_x)])
    };
    let out = plot.show(ui, |plot| {
        for (col, &s) in v.cols.iter().enumerate() {
            let series = &v.series[s];
            let color = ink(t, series.slot.unwrap_or(s));
            let mut bars = Vec::new();
            let mut runs = vec![Vec::new()];
            for (x, &d) in v.rows.iter().enumerate() {
                let Some(raw) =
                    series.values[d].filter(|_| opts.stack != StackMode::Percent || totals[x] > 0.)
                else {
                    runs.push(Vec::new());
                    continue;
                };
                let y = if opts.stack == StackMode::Percent {
                    raw / totals[x] * 100.
                } else {
                    raw
                };
                let base = if y < 0. {
                    &mut negative[x]
                } else {
                    &mut positive[x]
                };
                let lo = if opts.stack == StackMode::None {
                    0.
                } else {
                    *base
                };
                let hi = lo + y;
                *base = hi;
                let mut category = x as f64;
                if opts.kind == ChartKind::Bar {
                    let count = if opts.stack == StackMode::None {
                        v.cols.len()
                    } else {
                        1
                    };
                    let width = 0.8 / count as f64;
                    if count > 1 {
                        category += (col as f64 - (count - 1) as f64 * 0.5) * width;
                    }
                    let fill = v.color(s, d);
                    bars.push(
                        Bar::new(category, y)
                            .base_offset(lo)
                            .width(width)
                            .fill(fill)
                            .stroke(Stroke::new(t.sizes.stroke, fill)),
                    );
                } else if let Some(run) = runs.last_mut() {
                    run.push([category, lo, hi]);
                }
                coords.push((
                    s,
                    d,
                    raw,
                    if horizontal {
                        PlotPoint::new(hi, category)
                    } else {
                        PlotPoint::new(category, hi)
                    },
                ));
            }
            if !bars.is_empty() {
                let chart = BarChart::new(series.name, bars).color(color);
                plot.bar_chart(if horizontal {
                    chart.horizontal()
                } else {
                    chart
                });
            }
            for (i, run) in runs.iter().enumerate().filter(|(_, r)| !r.is_empty()) {
                let path = interpolate(run, opts.curve);
                let name = format!("{s}:{i}");
                if opts.kind == ChartKind::Area && opts.fill {
                    if opts.gradient {
                        gradients.push((path.clone(), color));
                    } else {
                        let xs = path.iter().map(|p| p[0]).collect::<Vec<_>>();
                        let lo = path.iter().map(|p| p[1]).collect::<Vec<_>>();
                        let hi = path.iter().map(|p| p[2]).collect::<Vec<_>>();
                        plot.add(
                            FilledArea::new(format!("fill-{name}"), &xs, &lo, &hi)
                                .fill_color(color.gamma_multiply(t.opacity.banner_border)),
                        );
                    }
                }
                plot.line(
                    Line::new(name, path.iter().map(|p| [p[0], p[2]]).collect::<Vec<_>>())
                        .color(color)
                        .width(t.sizes.stroke_heavy),
                );
            }
        }
    });
    let tr = &out.transform;
    let rect = *tr.frame();
    let painter = ui.painter_at(rect);
    for (path, color) in gradients {
        let mut mesh = egui::Mesh::default();
        for [x, lo, hi] in path {
            let index = mesh.vertices.len() as u32;
            mesh.colored_vertex(
                tr.position_from_point(&PlotPoint::new(x, lo)),
                color.gamma_multiply(t.opacity.notice),
            );
            mesh.colored_vertex(
                tr.position_from_point(&PlotPoint::new(x, hi)),
                color.gamma_multiply(t.opacity.selection),
            );
            if index > 0 {
                mesh.add_triangle(index - 2, index - 1, index);
                mesh.add_triangle(index - 1, index, index + 1);
            }
        }
        painter.add(mesh);
    }
    for (s, d, value, point) in coords {
        samples.push(v.sample(s, d, value, tr.position_from_point(&point)));
    }
    if let Some(grid) = opts.paint_grid {
        grid(&painter, rect, t);
    }
    rect
}
