//! The polar renderer for pie, donut, radial and radar charts.
//!
//! Pie, donut and radial charts are built from ring sectors that double as hit
//! areas; radar charts draw a polygon per series over a spoked grid. Each
//! sample is reported back to the explorer in the parent module.
use super::*;
use std::f32::consts::{FRAC_PI_2, TAU};

pub(super) struct Sector {
    center: Pos2,
    inner: f32,
    outer: f32,
    start: f32,
    end: f32,
}
impl Sector {
    pub(super) fn contains(&self, p: Pos2) -> bool {
        let delta = p - self.center;
        let angle = (delta.angle() + FRAC_PI_2).rem_euclid(TAU);
        (self.inner..=self.outer).contains(&delta.length())
            && (self.start..=self.end).contains(&angle)
    }
    fn at(&self, angle: f32, r: f32) -> Pos2 {
        self.center + egui::Vec2::angled(angle - FRAC_PI_2) * r
    }
    fn draw(&self, p: &Painter, ink: Color32) {
        let mut mesh = egui::Mesh::default();
        let steps = ((self.end - self.start) * self.outer)
            .ceil()
            .clamp(2., 512.) as u32;
        for i in 0..=steps {
            let a = egui::lerp(self.start..=self.end, i as f32 / steps as f32);
            mesh.colored_vertex(self.at(a, self.inner), ink);
            mesh.colored_vertex(self.at(a, self.outer), ink);
            let j = i * 2;
            if i > 0 {
                mesh.add_triangle(j - 2, j - 1, j);
                mesh.add_triangle(j - 1, j, j + 1);
            }
        }
        p.add(mesh);
    }
}
pub(super) fn paint(ui: &mut Ui, height: f32, v: &View<'_>, samples: &mut Vec<Sample>) -> Rect {
    let opts = v.opts;
    let t = v.t;
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    let p = ui.painter_at(rect);
    let center = rect.center();
    let radius = (rect.width().min(rect.height()) * 0.5 - t.spacing.s3).max(0.)
        * opts.radius_fraction.clamp(0., 1.);
    if let Some(f) = opts.paint_grid {
        f(&p, rect, t);
    }
    if opts.kind == ChartKind::Radar {
        radar(&p, center, (radius - t.spacing.s6).max(0.), v, samples);
        return rect;
    }
    let radial = opts.kind == ChartKind::Radial;
    let hole = if opts.kind == ChartKind::Pie {
        0.
    } else {
        radius * 0.46
    };
    let bands = if radial { v.rows.len() } else { v.cols.len() };
    let band = (radius - hole) / bands as f32;
    let totals: Vec<f64> = v
        .rows
        .iter()
        .map(|d| v.cols.iter().filter_map(|s| v.series[*s].values[*d]).sum())
        .collect();
    let max = totals.iter().copied().fold(0., f64::max);
    let mut starts = vec![0.; v.rows.len()];
    for (j, &s) in v.cols.iter().enumerate() {
        let series = &v.series[s];
        let total: f64 = v.rows.iter().filter_map(|d| series.values[*d]).sum();
        if total <= 0. {
            continue;
        }
        let mut angle = 0.;
        for (i, &d) in v.rows.iter().enumerate() {
            let Some(value) = series.values[d].filter(|v| *v > 0.) else {
                continue;
            };
            let outer = radius - band * if radial { i } else { j } as f32;
            let gap = if opts.separator { t.sizes.stroke } else { 0. };
            let inner = (outer - band + gap).min(outer);
            let denom = if radial {
                if opts.stack == StackMode::Percent {
                    totals[i]
                } else {
                    max
                }
            } else {
                total
            };
            let start = if radial { starts[i] } else { angle };
            let end = start + TAU * (value / denom) as f32;
            if radial && starts[i] == 0. && opts.grid != ChartGrid::None {
                Sector {
                    center,
                    inner,
                    outer,
                    start: 0.,
                    end: TAU,
                }
                .draw(&p, t.colors.muted);
            }
            starts[i] = end;
            angle = end;
            let trim = (gap / outer.max(1.)).min((end - start) * 0.25);
            let sector = Sector {
                center,
                inner,
                outer,
                start: start + trim,
                end: end - trim,
            };
            let at = sector.at((start + end) * 0.5, (inner + outer) * 0.5);
            let mut sample = v.sample(s, d, value, at);
            sector.draw(&p, sample.color);
            if let Some(shape) = opts.paint_shape {
                shape(
                    &p,
                    Rect::from_center_size(at, egui::Vec2::splat(band)),
                    sample.key,
                    t,
                );
            }
            sample.hit = Some(sector);
            samples.push(sample);
        }
    }
    if !opts.center.is_empty() {
        p.text(
            center,
            Align2::CENTER_CENTER,
            opts.center,
            FontId::proportional(t.typography.title),
            t.colors.foreground,
        );
    }
    rect
}
fn radar(p: &Painter, center: Pos2, radius: f32, v: &View<'_>, samples: &mut Vec<Sample>) {
    let t = v.t;
    let opts = v.opts;
    let n = v.rows.len();
    if n < 3 {
        return;
    }
    let point = |i: usize, f: f32| {
        center + egui::Vec2::angled(i as f32 * TAU / n as f32 - FRAC_PI_2) * radius * f
    };
    let grid = Stroke::new(t.sizes.stroke, t.colors.border);
    if !matches!(opts.grid, ChartGrid::None | ChartGrid::Custom) {
        const LEVELS: usize = 4;
        for k in (1..=LEVELS).rev() {
            let f = k as f32 / LEVELS as f32;
            let fill = if matches!(opts.grid, ChartGrid::CircleFill | ChartGrid::PolygonFill)
                && k % 2 == 0
            {
                t.colors.muted
            } else {
                t.colors.background
            };
            let filled = matches!(opts.grid, ChartGrid::CircleFill | ChartGrid::PolygonFill);
            if matches!(
                opts.grid,
                ChartGrid::Circle | ChartGrid::CircleFill | ChartGrid::CircleNoSpokes
            ) {
                if filled {
                    p.circle_filled(center, radius * f, fill);
                }
                p.circle_stroke(center, radius * f, grid);
            } else {
                let vertices = (0..n).map(|i| point(i, f)).collect();
                p.add(egui::Shape::convex_polygon(
                    vertices,
                    if filled { fill } else { Color32::TRANSPARENT },
                    grid,
                ));
            }
        }
    }
    for (i, &d) in v.rows.iter().enumerate() {
        if !matches!(
            opts.grid,
            ChartGrid::None | ChartGrid::CircleNoSpokes | ChartGrid::Custom
        ) {
            p.line_segment([center, point(i, 1.)], grid);
        }
        let axis = &v.data[d];
        let at =
            point(i, 1.) + egui::Vec2::angled(i as f32 * TAU / n as f32 - FRAC_PI_2) * t.spacing.s4;
        if axis.icon.is_empty() {
            p.text(
                at,
                Align2::CENTER_CENTER,
                axis.label,
                FontId::proportional(t.typography.small),
                t.colors.muted_foreground,
            );
        } else {
            p.text(
                at,
                Align2::CENTER_CENTER,
                axis.icon,
                icons::font(t.sizes.icon_md),
                t.colors.foreground,
            );
        }
    }
    let max = v
        .cols
        .iter()
        .flat_map(|s| v.rows.iter().filter_map(move |d| v.series[*s].values[*d]))
        .fold(0., f64::max)
        .max(f64::MIN_POSITIVE);
    for &s in &v.cols {
        let mut points = vec![None; n];
        for (i, &d) in v.rows.iter().enumerate() {
            if let Some(raw) = v.series[s].values[d] {
                let at = point(i, (raw / max) as f32);
                points[i] = Some(at);
                samples.push(v.sample(s, d, raw, at));
            }
        }
        let color = ink(t, v.series[s].slot.unwrap_or(s));
        for i in 0..n {
            if let (Some(a), Some(b)) = (points[i], points[(i + 1) % n]) {
                if opts.fill {
                    p.add(egui::Shape::convex_polygon(
                        vec![center, a, b],
                        color.gamma_multiply(t.opacity.badge),
                        Stroke::NONE,
                    ));
                }
                p.line_segment([a, b], (t.sizes.stroke_heavy, color));
            }
        }
    }
}
