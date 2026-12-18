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
/// How the category labels fit along their axis: a label shows on every `step`th category,
/// shortened to `width` (when set) so that none has to be dropped.
///
/// The axis length is the chart height for horizontal bars; otherwise it is the available
/// width less one `spacing.s8` for the value axis. Labels are shortened to the pitch less one
/// `spacing.s2` gap while that leaves `sizes.control_sm` of text; below that, whole labels
/// are kept on every few categories, the smallest whole number that leaves the widest label,
/// plus the gap, room.
struct Labels {
    step: usize,
    width: Option<f32>,
}
fn label_step(ui: &Ui, t: &Tokens, v: &View<'_>, horizontal: bool, height: f32) -> Labels {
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
    let room = pitch - t.spacing.s2;
    if !horizontal && widest > room && room >= t.sizes.control_sm {
        return Labels {
            step: 1,
            width: Some(room),
        };
    }
    Labels {
        step: (((widest + t.spacing.s2) / pitch).ceil() as usize).max(1),
        width: None,
    }
}
/// The value-axis range the data needs: zero and every sample or stacked total.
fn value_extent(v: &View<'_>) -> (f64, f64) {
    if v.opts.stack == StackMode::Percent {
        return (0., 100.);
    }
    let (mut low, mut high) = (0_f64, 0_f64);
    for &d in &v.rows {
        let (mut up, mut down) = (0_f64, 0_f64);
        for &s in &v.cols {
            let Some(value) = v.series[s].values[d] else {
                continue;
            };
            if v.opts.stack == StackMode::None {
                low = low.min(value);
                high = high.max(value);
            } else if value < 0. {
                down += value;
            } else {
                up += value;
            }
        }
        low = low.min(down);
        high = high.max(up);
    }
    (low, high)
}
/// Evenly spaced value ticks, about four to six of them, on 1, 2 or 5 times a power of ten.
fn value_ticks((low, high): (f64, f64)) -> Vec<f64> {
    const TARGET: f64 = 4.;
    let span = (high - low).max(f64::MIN_POSITIVE);
    let raw = span / TARGET;
    let power = 10_f64.powf(raw.log10().floor());
    let step = [1., 2., 5., 10.]
        .iter()
        .map(|m| m * power)
        .find(|s| *s >= raw)
        .unwrap_or(power * 10.);
    let first = (low / step).floor() as i64;
    let last = (high / step).ceil() as i64;
    (first..=last).map(|i| i as f64 * step).collect()
}
/// `text` cut to the longest prefix that, with a closing `…`, is no wider than `width`.
/// A label that already fits comes back whole.
fn abbreviate(ui: &Ui, text: &str, width: f32) -> String {
    let font = egui::TextStyle::Body.resolve(ui.style());
    let wide = |s: &str| {
        ui.painter()
            .layout_no_wrap(s.to_owned(), font.clone(), egui::Color32::PLACEHOLDER)
            .size()
            .x
    };
    if wide(text) <= width {
        return text.to_owned();
    }
    let mut out = String::new();
    for c in text.chars() {
        let next = format!("{out}{c}…");
        if wide(&next) > width {
            break;
        }
        out.push(c);
    }
    format!("{}…", out.trim_end())
}
/// Paints the plot and returns its frame, and the allocation that holds the plot with its
/// axes and a ring's reach on every side.
pub(super) fn paint(
    ui: &mut Ui,
    id: Id,
    height: f32,
    v: &View<'_>,
    samples: &mut Vec<Sample>,
) -> (Rect, Rect) {
    let opts = v.opts;
    let t = v.t;
    let horizontal = opts.kind == ChartKind::Bar && opts.horizontal;
    let (outer, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    let inner = outer.shrink(focus::reach(t));
    let mut body = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(inner)
            .layout(theme::vertical(ui.ctx())),
    );
    let ui = &mut body;
    let mut positive = vec![0.; v.rows.len()];
    let mut negative = positive.clone();
    let totals: Vec<f64> = v
        .rows
        .iter()
        .map(|d| v.cols.iter().filter_map(|s| v.series[*s].values[*d]).sum())
        .collect();
    let mut gradients = Vec::new();
    let mut coords = Vec::new();
    let ticks = value_ticks(value_extent(v));
    let (tick_low, tick_high) = (ticks[0], ticks[ticks.len() - 1]);
    let limit = v.rows.len() as f64 - 0.5;
    let mut plot = Plot::new(id.with("plot"))
        .height(inner.height())
        .width(inner.width())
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
        .show_grid(false)
        .reset();
    let margin = if matches!(opts.labels, LabelMode::Value | LabelMode::Custom) {
        t.spacing.s6
    } else {
        t.spacing.s2
    };
    plot = plot.set_margin_fraction(vec2(margin / inner.width(), margin / inner.height()));
    let Labels { step, width } = label_step(ui, t, v, horizontal, inner.height());
    let shown: Vec<String> = v
        .rows
        .iter()
        .map(|&d| match width {
            Some(w) => abbreviate(ui, v.data[d].label, w),
            None => v.data[d].label.into(),
        })
        .collect();
    let label = move |mark: GridMark, _: &std::ops::RangeInclusive<f64>| {
        if mark.value.fract() != 0.
            || mark.value < 0.
            || !(mark.value as usize).is_multiple_of(step)
        {
            return String::new();
        }
        shown.get(mark.value as usize).cloned().unwrap_or_default()
    };
    let rows = v.rows.len();
    let marks = move |input: GridInput| {
        let (low, high) = input.bounds;
        (low.ceil().max(0.) as usize..=(high.floor().max(0.) as usize).min(rows.saturating_sub(1)))
            .filter(|i| i.is_multiple_of(step))
            .map(|i| GridMark {
                value: i as f64,
                step_size: step as f64,
            })
            .collect()
    };
    let value_marks = {
        let ticks = ticks.clone();
        move |input: GridInput| {
            let span = ticks[ticks.len() - 1] - ticks[0];
            ticks
                .iter()
                .filter(|v| (input.bounds.0..=input.bounds.1).contains(v))
                .map(|&value| GridMark {
                    value,
                    step_size: span,
                })
                .collect()
        }
    };
    // egui_plot only labels marks at least 60 points apart, which drops most
    // category labels. `label_step` already keeps the labels that are drawn apart.
    let tick = |hints: AxisHints<'static>| {
        hints
            .tick_label_color(t.colors.muted_foreground)
            .label_spacing(0.0..=1.0)
    };
    plot = if horizontal {
        plot.include_x(tick_low)
            .include_x(tick_high)
            .include_y(-0.5)
            .include_y(limit)
            .y_grid_spacer(marks)
            .x_grid_spacer(value_marks)
            .custom_y_axes(vec![tick(AxisHints::new_y().formatter(label))])
            .custom_x_axes(vec![tick(AxisHints::new_x())])
    } else {
        plot.include_y(tick_low)
            .include_y(tick_high)
            .include_x(-0.5)
            .include_x(limit)
            .x_grid_spacer(marks)
            .y_grid_spacer(value_marks)
            .custom_x_axes(vec![tick(AxisHints::new_x().formatter(label))])
            .custom_y_axes(vec![tick(AxisHints::new_y())])
    };
    let out = plot.show(ui, |plot| {
        if opts.grid == ChartGrid::Cartesian {
            let line = t.colors.border;
            let segment = |name: String, a: [f64; 2], b: [f64; 2]| {
                Line::new(name, vec![a, b])
                    .color(line)
                    .width(t.sizes.stroke)
                    .allow_hover(false)
            };
            for (n, &tick) in ticks.iter().enumerate() {
                // Value lines run the full category range.
                let name = format!("grid-value-{n}");
                plot.line(if horizontal {
                    segment(name, [tick, -0.5], [tick, limit])
                } else {
                    segment(name, [-0.5, tick], [limit, tick])
                });
            }
            for i in (0..rows).filter(|i| i.is_multiple_of(step)) {
                // Category lines stop at the first and last value line.
                let at = i as f64;
                let name = format!("grid-category-{i}");
                plot.line(if horizontal {
                    segment(name, [tick_low, at], [tick_high, at])
                } else {
                    segment(name, [at, tick_low], [at, tick_high])
                });
            }
        }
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
                // egui_plot folds a line whose points are less than a point apart in x into
                // one vertical band, which slants every riser of a staircase.
                plot.line(
                    Line::new(name, path.iter().map(|p| [p[0], p[2]]).collect::<Vec<_>>())
                        .color(color)
                        .width(t.sizes.stroke_heavy)
                        .allow_band(opts.curve != Curve::Step),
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
    (rect, outer)
}
