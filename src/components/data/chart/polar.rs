//! The polar renderer for pie, donut, radial and radar charts.
//!
//! Pie, donut and radial charts are built from ring sectors that double as hit
//! areas; radar charts draw a polygon per series over a spoked grid. Each
//! sample is reported back to the explorer in the parent module.
use super::*;
use egui::Align;
use std::f32::consts::{FRAC_PI_2, TAU};

pub(super) struct Sector {
    center: Pos2,
    inner: f32,
    outer: f32,
    start: f32,
    end: f32,
    gap: f32,
}
impl Sector {
    pub(super) fn contains(&self, p: Pos2) -> bool {
        let delta = p - self.center;
        let radius = delta.length();
        if !(self.inner..=self.outer).contains(&radius) {
            return false;
        }
        if self.inner == 0. && self.half_gap() > 0. {
            // The painted fan starts at the shifted tip. For a slice wider than
            // half a turn, angular insets around the centre also hit the gap.
            let apex = self.apex();
            let inset = self.inset(self.outer);
            let from = (self.at(self.start + inset, self.outer) - apex).angle();
            let to = (self.at(self.end - inset, self.outer) - apex).angle();
            return self.start + inset < self.end - inset
                && ((p - apex).angle() - from).rem_euclid(TAU) <= (to - from).rem_euclid(TAU);
        }
        let angle = (delta.angle() + FRAC_PI_2).rem_euclid(TAU);
        let inset = self.inset(radius);
        (self.start + inset..=self.end - inset).contains(&angle)
    }
    // The moved edges of a wedge meet on its bisector.
    fn apex(&self) -> Pos2 {
        let span = (self.end - self.start) * 0.5;
        self.at(
            (self.start + self.end) * 0.5,
            self.half_gap() / span.sin().max(f32::EPSILON),
        )
    }
    fn half_gap(&self) -> f32 {
        if self.end - self.start >= TAU - 1e-3 {
            0.
        } else {
            self.gap * 0.5
        }
    }
    // A straight edge shifted sideways by half the gap subtends this angle.
    fn inset(&self, radius: f32) -> f32 {
        let half = self.half_gap();
        if half == 0. {
            0.
        } else {
            (half / radius.max(half)).asin()
        }
    }
    fn at(&self, angle: f32, r: f32) -> Pos2 {
        self.center + egui::Vec2::angled(angle - FRAC_PI_2) * r
    }
    /// Paints the sector as small convex pieces, each a feathered `Shape::Path`, leaving a gap
    /// of `gap` to its neighbours. The gap has the same width at the rim and near the centre:
    /// each straight edge moves `gap / 2` sideways instead of turning. A piece reaches
    /// `overlap` into the next one so that their feathered edges never show a seam.
    fn draw(&self, p: &Painter, ink: Color32, step: f32, overlap: f32) {
        let span = (self.end - self.start) * 0.5;
        let turn = |r: f32| self.inset(r).min(span);
        let outer = (self.start + turn(self.outer), self.end - turn(self.outer));
        let inner = (self.start + turn(self.inner), self.end - turn(self.inner));
        let arc = (outer.1 - outer.0) * self.outer;
        let polygon = |points: Vec<Pos2>| {
            p.add(egui::epaint::PathShape::convex_polygon(
                points,
                ink,
                Stroke::NONE,
            ));
        };
        if self.inner <= 0. {
            let apex = self.apex();
            // A wedge is convex up to half a turn, so it is cut into pieces of at most that,
            // each a fan from the apex over its part of the rim.
            let chunks = ((outer.1 - outer.0) / std::f32::consts::PI).ceil().max(1.) as usize;
            let reach = overlap / arc.max(1.);
            for c in 0..chunks {
                let from = c as f32 / chunks as f32;
                let to = if c + 1 == chunks {
                    1.
                } else {
                    ((c + 1) as f32 / chunks as f32 + reach).min(1.)
                };
                let along = ((to - from) * arc / step.max(1.)).ceil().clamp(2., 256.) as usize;
                let mut points = vec![apex];
                points.extend((0..=along).map(|i| {
                    let f = egui::lerp(from..=to, i as f32 / along as f32);
                    self.at(egui::lerp(outer.0..=outer.1, f), self.outer)
                }));
                polygon(points);
            }
            return;
        }
        let pieces = (arc / step.max(1.)).ceil().clamp(1., 256.) as usize;
        let reach = overlap / arc.max(1.);
        let inner_at = |f: f32| self.at(egui::lerp(inner.0..=inner.1, f), self.inner);
        let outer_at = |f: f32| self.at(egui::lerp(outer.0..=outer.1, f), self.outer);
        for i in 0..pieces {
            let from = i as f32 / pieces as f32;
            let to = if i + 1 == pieces {
                1.
            } else {
                ((i + 1) as f32 / pieces as f32 + reach).min(1.)
            };
            polygon(vec![
                inner_at(from),
                outer_at(from),
                outer_at(to),
                inner_at(to),
            ]);
        }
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
        radar(&p, rect, v, samples);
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
            let gap = if opts.separator {
                t.sizes.stroke_medium
            } else {
                0.
            };
            // Rings are `gap` apart; the innermost starts at the hole itself.
            let inner = if outer - band <= hole + f32::EPSILON {
                hole
            } else {
                (outer - band + gap).min(outer)
            };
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
                    gap: 0.,
                }
                .draw(&p, t.colors.muted, t.spacing.s2, t.sizes.stroke_heavy);
            }
            starts[i] = end;
            angle = end;
            let sector = Sector {
                center,
                inner,
                outer,
                start,
                end,
                gap,
            };
            let at = sector.at((start + end) * 0.5, (inner + outer) * 0.5);
            let mut sample = v.sample(s, d, value, at);
            sector.draw(&p, sample.color, t.spacing.s2, t.sizes.stroke_heavy);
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
/// The centre and radius of a radar's outermost ring inside `rect`, leaving room for the axis labels.
fn radar_ring(rect: Rect, v: &View<'_>) -> (Pos2, f32) {
    let t = v.t;
    let radius = (rect.width().min(rect.height()) * 0.5 - t.spacing.s3).max(0.)
        * v.opts.radius_fraction.clamp(0., 1.);
    (rect.center(), (radius - t.spacing.s6).max(0.))
}
/// The unit direction of spoke `i` of `n` in screen space; spoke 0 points up.
fn spoke(i: usize, n: usize) -> egui::Vec2 {
    egui::Vec2::angled(i as f32 * TAU / n as f32 - FRAC_PI_2)
}
/// Where each radar axis label sits, and its text. A label is anchored by its spoke's angle on
/// the side that faces away from the centre, `spacing.s2` beyond the tip, so its near edge
/// clears the vertex. With an icon, the glyph leads the label.
pub(super) struct RadarLayout {
    radius: f32,
    pub(super) labels: Vec<(Rect, std::sync::Arc<egui::Galley>)>,
}
pub(super) fn radar_layout(p: &Painter, rect: Rect, v: &View<'_>) -> RadarLayout {
    let t = v.t;
    let (center, radius) = radar_ring(rect, v);
    let n = v.rows.len();
    let mut labels: Vec<_> = v
        .rows
        .iter()
        .enumerate()
        .map(|(i, &d)| {
            let axis = &v.data[d];
            let dir = spoke(i, n);
            let mut job = egui::text::LayoutJob::default();
            if !axis.icon.is_empty() {
                job.append(
                    axis.icon,
                    0.,
                    egui::TextFormat {
                        font_id: icons::font(t.sizes.icon_base),
                        color: t.colors.foreground,
                        ..Default::default()
                    },
                );
            }
            job.append(
                axis.label,
                if axis.icon.is_empty() {
                    0.
                } else {
                    t.spacing.s1
                },
                egui::TextFormat {
                    font_id: FontId::proportional(t.typography.small),
                    color: t.colors.muted_foreground,
                    valign: Align::Center,
                    ..Default::default()
                },
            );
            let galley = p.layout_job(job);
            // A spoke within `STRAIGHT` of vertical or horizontal counts as straight up, down or across.
            const STRAIGHT: f32 = 0.3;
            let anchor = Align2([
                if dir.x > STRAIGHT {
                    Align::LEFT
                } else if dir.x < -STRAIGHT {
                    Align::RIGHT
                } else {
                    Align::Center
                },
                if dir.y > STRAIGHT {
                    Align::TOP
                } else if dir.y < -STRAIGHT {
                    Align::BOTTOM
                } else {
                    Align::Center
                },
            ]);
            let at = center + dir * (radius + t.spacing.s2);
            (anchor.anchor_size(at, galley.size()), galley)
        })
        .collect();
    // Pull every spoke in by the same distance so the polygon stays regular.
    // Project each label's overhang back onto the spoke that carries it.
    let mut shrink = 0_f32;
    let rect = rect.shrink(t.spacing.s1);
    for (i, (label, _)) in labels.iter().enumerate() {
        let dir = spoke(i, n);
        for axis in 0..2 {
            let overflow = (rect.min[axis] - label.min[axis]).max(label.max[axis] - rect.max[axis]);
            if overflow > 0. && dir[axis].abs() > f32::EPSILON {
                shrink = shrink.max(overflow / dir[axis].abs());
            }
        }
    }
    let shrink = shrink.min(radius);
    for (i, (label, _)) in labels.iter_mut().enumerate() {
        *label = label.translate(-spoke(i, n) * shrink);
    }
    RadarLayout {
        radius: radius - shrink,
        labels,
    }
}
fn radar(p: &Painter, rect: Rect, v: &View<'_>, samples: &mut Vec<Sample>) {
    let t = v.t;
    let center = rect.center();
    let RadarLayout { radius, labels } = radar_layout(p, rect, v);
    let opts = v.opts;
    let n = v.rows.len();
    if n < 3 {
        return;
    }
    let point = |i: usize, f: f32| center + spoke(i, n) * radius * f;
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
    for i in 0..n {
        if !matches!(
            opts.grid,
            ChartGrid::None | ChartGrid::CircleNoSpokes | ChartGrid::Custom
        ) {
            p.line_segment([center, point(i, 1.)], grid);
        }
    }
    for (label, galley) in labels {
        p.galley(label.min, galley, t.colors.muted_foreground);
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
