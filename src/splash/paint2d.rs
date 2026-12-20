//! The 2D phase (t >= 2.0) drawn with `egui::Painter`.
//!
//! Static circuitry is tessellated once per part into meshes in part-local
//! coordinates (relative to the part centre, at the stage scale of t = 2.0)
//! and re-posed each frame with an affine transform. Concave fills are
//! CPU-rasterised once into textures.

#![allow(clippy::needless_range_loop, clippy::type_complexity)]

use super::camera::{project_with, set_cam, smooth01, Cam};
use super::circuits::{
    base_at, clamp01, disp_point, inter_route, lerp, mix, Circuits, PartCircuit, PulseTarget, OFFS,
    P,
};
use super::dock::HOLD_T;
use super::geom::{PartGeom, LIGHT, V2};
use super::timeline::*;
use egui::epaint::{CornerRadius, Mesh, PathStroke, TessellationOptions, Tessellator, Vertex};
use egui::{
    pos2, vec2, Color32, ColorImage, Context, FontFamily, FontId, Painter, Pos2, Rect, Shape,
    Stroke, TextureHandle, TextureOptions,
};
use std::f64::consts::PI;

pub const BG: Color32 = Color32::from_rgb(0x07, 0x09, 0x0D);
pub const ACCENT: [f64; 3] = [110.0, 103.0, 255.0]; // #6E67FF
const TEXT_COL: Color32 = Color32::from_rgb(0xED, 0xEF, 0xF5);
pub const FONT_NAME: &str = "kode_mono";

const LAYER_W: [f64; 3] = [0.28 * P, 0.42 * P, 0.6 * P];
const LAYER_LIGHT: [f64; 3] = [0.0, 0.12, 0.22];
const LAYER_ALPHA: [f64; 3] = [0.55, 0.85, 1.0];
const VS: f64 = 0.75 * P;
/// Maximum segment length of resampled polylines in the bright mesh, so the
/// per-vertex wave alpha has something to interpolate between.
const RESAMPLE: f64 = 2.0;
/// Fill texture resolution, pixels per mark unit.
const FILL_PX: f64 = 4.0;
const FILL_MARGIN: f64 = 1.0;

// ---------- colour helpers ----------

fn rgba(c: [f64; 3], a: f64) -> Color32 {
    Color32::from_rgba_unmultiplied(
        c[0].round().clamp(0.0, 255.0) as u8,
        c[1].round().clamp(0.0, 255.0) as u8,
        c[2].round().clamp(0.0, 255.0) as u8,
        (a * 255.0).round().clamp(0.0, 255.0) as u8,
    )
}
/// 'lighter' blending: premultiplied colour with alpha 0 adds to the target.
fn additive(c: [f64; 3], a: f64) -> Color32 {
    let f = |v: f64| (v * a).round().clamp(0.0, 255.0) as u8;
    Color32::from_rgba_premultiplied(f(c[0]), f(c[1]), f(c[2]), 0)
}
fn layer_style(base: [f64; 3], layer: usize, extra: f64, light: Option<f64>) -> Color32 {
    rgba(
        mix(
            base,
            LIGHT,
            (light.unwrap_or(LAYER_LIGHT[layer]) + extra).min(1.0),
        ),
        LAYER_ALPHA[layer],
    )
}

// ---------- stage mapping ----------

/// Stage (1600x900, "contain") to screen points.
#[derive(Clone, Copy, Debug)]
pub struct Stage {
    pub origin: Pos2,
    pub fit: f32,
}

impl Stage {
    /// `rect`: where the stage is fitted ("contain", centred).
    pub fn fit_to(rect: Rect) -> Self {
        let fit = (rect.width() / SW as f32).min(rect.height() / SH as f32);
        let size = vec2(SW as f32 * fit, SH as f32 * fit);
        Self {
            origin: rect.center() - size / 2.0,
            fit,
        }
    }
    pub fn p(&self, x: f64, y: f64) -> Pos2 {
        pos2(
            self.origin.x + x as f32 * self.fit,
            self.origin.y + y as f32 * self.fit,
        )
    }
    pub fn rect(&self) -> Rect {
        Rect::from_min_size(
            self.origin,
            vec2(SW as f32 * self.fit, SH as f32 * self.fit),
        )
    }
}

/// Affine map of a vector relative to a part centre to screen points.
#[derive(Clone, Copy)]
pub(super) struct Xf {
    t: Pos2,
    c: f32,
    s: f32,
}

impl Xf {
    pub(super) fn apply(&self, v: Pos2) -> Pos2 {
        pos2(
            self.t.x + self.c * v.x - self.s * v.y,
            self.t.y + self.s * v.x + self.c * v.y,
        )
    }
}

/// `camera` then `partXf`: stage-level pose of part `i`, for vectors that are
/// (local - centre) * `k` (`k` = 1 for plain mark units).
pub(super) fn part_xf(stage: &Stage, st: &StageState, i: usize, part: &PartGeom, k: f64) -> Xf {
    let o = &st.off[i];
    let (wx, wy) = (part.cx + o.x, part.cy + o.y);
    let t = stage.p(
        SW / 2.0 + st.z * (wx - st.cx),
        SH / 2.0 + st.z * (wy - st.cy),
    );
    let sc = (o.s * st.z * f64::from(stage.fit) / k) as f32;
    Xf {
        t,
        c: o.rot.cos() as f32 * sc,
        s: o.rot.sin() as f32 * sc,
    }
}

/// Screen position of a cached-mesh vertex (`v`: part-local mark offset from
/// the part centre, times `k0`) in the 3D phase: undo `k0`, apply the part's
/// displacement (`dispPoint`), project through the flight camera.
pub(super) fn overlay_pos(
    cam: &Cam,
    stage: &Stage,
    part: &PartGeom,
    i: usize,
    k0: f64,
    v: Pos2,
) -> Option<Pos2> {
    let (x, y) = (f64::from(v.x) / k0 + part.cx, f64::from(v.y) / k0 + part.cy);
    let w = disp_point(part, x, y, &OFFS[i]);
    let q = project_with(cam, w[0], w[1], 0.0);
    (q[2] > 1e-6).then(|| stage.p(q[0], q[1]))
}

pub(super) fn world_pt(stage: &Stage, st: &StageState, x: f64, y: f64) -> Pos2 {
    stage.p(SW / 2.0 + st.z * (x - st.cx), SH / 2.0 + st.z * (y - st.cy))
}

// ---------- polylines ----------

/// `polyRange`: the sub-polyline between arc lengths `a` and `b`.
fn poly_range(pts: &[f64], cum: &[f64], a: f64, b: f64) -> Vec<[f64; 2]> {
    let mut out: Vec<[f64; 2]> = Vec::new();
    for i in 0..cum.len().saturating_sub(1) {
        let (s0, s1) = (cum[i], cum[i + 1]);
        if s1 <= a {
            continue;
        }
        if s0 >= b {
            break;
        }
        let ua = if s1 > s0 {
            ((a - s0) / (s1 - s0)).max(0.0)
        } else {
            0.0
        };
        let ub = if s1 > s0 {
            ((b - s0) / (s1 - s0)).min(1.0)
        } else {
            1.0
        };
        let (x0, y0, x1, y1) = (pts[2 * i], pts[2 * i + 1], pts[2 * i + 2], pts[2 * i + 3]);
        if out.is_empty() {
            out.push([lerp(x0, x1, ua), lerp(y0, y1, ua)]);
        }
        out.push([lerp(x0, x1, ub), lerp(y0, y1, ub)]);
    }
    out
}

fn cum_of(pts: &[f64]) -> Vec<f64> {
    let mut cum = vec![0.0];
    let mut i = 2;
    while i < pts.len() {
        let l = *cum.last().unwrap();
        cum.push(l + (pts[i] - pts[i - 2]).hypot(pts[i + 1] - pts[i - 1]));
        i += 2;
    }
    cum
}

fn resample(pts: &[f64], max_len: f64) -> Vec<[f64; 2]> {
    let mut out = vec![[pts[0], pts[1]]];
    let mut i = 2;
    while i < pts.len() {
        let (x0, y0, x1, y1) = (pts[i - 2], pts[i - 1], pts[i], pts[i + 1]);
        let n = ((x1 - x0).hypot(y1 - y0) / max_len).ceil().max(1.0) as usize;
        for k in 1..=n {
            let u = k as f64 / n as f64;
            out.push([lerp(x0, x1, u), lerp(y0, y1, u)]);
        }
        i += 2;
    }
    out
}

// ---------- cached meshes ----------

#[derive(Clone, Copy, PartialEq)]
enum Style {
    Full,
    Bright,
    Etch,
}

struct PartMeshes {
    full: Mesh,
    bright: Mesh,
    etch: Mesh,
    seal: Mesh,
}

struct Cache {
    ppp: f32,
    k0: f64,
    parts: [PartMeshes; 3],
}

struct Builder {
    tess: Tessellator,
    mesh: Mesh,
    cx: f64,
    cy: f64,
    k: f64,
}

impl Builder {
    fn new(ppp: f32, part: &PartGeom, k: f64) -> Self {
        Self {
            tess: Tessellator::new(ppp, TessellationOptions::default(), [1, 1], vec![]),
            mesh: Mesh::default(),
            cx: part.cx,
            cy: part.cy,
            k,
        }
    }
    fn pt(&self, x: f64, y: f64) -> Pos2 {
        pos2(
            ((x - self.cx) * self.k) as f32,
            ((y - self.cy) * self.k) as f32,
        )
    }
    fn add(&mut self, shape: Shape) {
        self.tess.tessellate_shape(shape, &mut self.mesh);
    }
    fn line(&mut self, pts: &[[f64; 2]], w: f64, col: Color32) {
        let v: Vec<Pos2> = pts.iter().map(|p| self.pt(p[0], p[1])).collect();
        self.add(Shape::line(v, Stroke::new((w * self.k) as f32, col)));
    }
    fn seg(&mut self, s: [f64; 4], w: f64, col: Color32) {
        let (a, b) = (self.pt(s[0], s[1]), self.pt(s[2], s[3]));
        self.add(Shape::line_segment(
            [a, b],
            Stroke::new((w * self.k) as f32, col),
        ));
    }
    fn square(&mut self, x: f64, y: f64, col: Color32) {
        let c = self.pt(x, y);
        let h = (VS * self.k) as f32;
        self.add(Shape::rect_filled(
            Rect::from_center_size(c, vec2(h, h)),
            0.0,
            col,
        ));
    }
}

fn build_circuit_mesh(ppp: f32, part: &PartGeom, pc: &PartCircuit, k: f64, style: Style) -> Mesh {
    let mut b = Builder::new(ppp, part, k);
    let extra = if style == Style::Bright { 0.35 } else { 0.0 };
    let dark = rgba(mix(part.dark, [0.0; 3], 0.35), 1.0);
    let resampled = style == Style::Bright;
    let poly = |pts: &[f64]| -> Vec<[f64; 2]> {
        if resampled {
            resample(pts, RESAMPLE)
        } else {
            pts.chunks(2).map(|c| [c[0], c[1]]).collect()
        }
    };
    for layer in 0..3 {
        if layer == 0 {
            for a in &pc.arrays {
                if style == Style::Etch {
                    for s in &a.segs {
                        b.seg(*s, LAYER_W[0], dark);
                    }
                    continue;
                }
                let base = base_at(part, a.ymid);
                let dash = rgba(mix(base, LIGHT, 0.0), LAYER_ALPHA[0]);
                for s in &a.segs {
                    b.seg(*s, 0.22 * P, dash);
                }
                let _ = &a.cx;
            }
        }
        if layer == 1 {
            for a in &pc.arrays {
                if let Some(r) = a.rect {
                    let outline: Vec<f64> =
                        vec![r[0], r[1], r[2], r[1], r[2], r[3], r[0], r[3], r[0], r[1]];
                    if style == Style::Etch {
                        b.line(&poly(&outline), LAYER_W[1], dark);
                    } else {
                        let base = base_at(part, a.ymid);
                        let col = rgba(mix(base, LIGHT, 0.12), LAYER_ALPHA[1]);
                        b.line(&poly(&outline), 0.15 * P, col);
                    }
                }
            }
        }
        for tr in pc.traces.iter().filter(|t| t.layer == layer) {
            let (w, col) = if style == Style::Etch {
                (LAYER_W[layer], dark)
            } else {
                (
                    tr.width.unwrap_or(LAYER_W[layer]),
                    layer_style(tr.base, layer, extra, tr.light),
                )
            };
            b.line(&poly(&tr.pts), w, col);
            if tr.start_via {
                b.square(tr.pts[0], tr.pts[1], col);
            }
            if tr.end_via {
                b.square(tr.pts[tr.pts.len() - 2], tr.pts[tr.pts.len() - 1], col);
            }
        }
    }
    b.mesh
}

fn build_seal_mesh(ppp: f32, part: &PartGeom, k: f64) -> Mesh {
    let mut b = Builder::new(ppp, part, k);
    let (y0, y1) = (part.bbox[1], part.bbox[3]);
    let (c0, c1) = (mix(part.c0, LIGHT, 0.22), mix(part.c1, LIGHT, 0.22));
    let cy = part.cy;
    let pts: Vec<Pos2> = part.fine.iter().map(|p| b.pt(p[0], p[1])).collect();
    let stroke = PathStroke::new_uv((0.35 * P * k) as f32, move |_rect, pos| {
        let y = f64::from(pos.y) / k + cy;
        rgba(mix(c0, c1, clamp01((y - y0) / (y1 - y0))), 1.0)
    });
    b.add(Shape::closed_line(pts, stroke));
    b.mesh
}

// ---------- fill textures ----------

struct Fill {
    tex: TextureHandle,
    /// Local rect the texture covers: `[x0, y0, x1, y1]`.
    rect: [f64; 4],
}

/// CPU-rasterise a part: non-zero winding, 4x4 supersampled coverage, the
/// part's vertical gradient, premultiplied.
fn raster_fill(part: &PartGeom) -> (ColorImage, [f64; 4]) {
    let b = part.bbox;
    let rect = [
        b[0] - FILL_MARGIN,
        b[1] - FILL_MARGIN,
        b[2] + FILL_MARGIN,
        b[3] + FILL_MARGIN,
    ];
    let w = ((rect[2] - rect[0]) * FILL_PX).ceil() as usize;
    let h = ((rect[3] - rect[1]) * FILL_PX).ceil() as usize;
    const SS: usize = 4;
    let sub = FILL_PX * SS as f64;
    let mut cov = vec![0u8; w * h];
    let poly: &[V2] = &part.fine;
    let n = poly.len();
    let mut xs: Vec<(f64, i32)> = Vec::new();
    for sy in 0..h * SS {
        let y = rect[1] + (sy as f64 + 0.5) / sub;
        xs.clear();
        for i in 0..n {
            let (a, c) = (poly[i], poly[(i + 1) % n]);
            if (a[1] <= y) != (c[1] <= y) {
                let x = a[0] + (y - a[1]) / (c[1] - a[1]) * (c[0] - a[0]);
                xs.push((x, if c[1] > a[1] { 1 } else { -1 }));
            }
        }
        xs.sort_by(|p, q| p.0.partial_cmp(&q.0).unwrap());
        let mut wn = 0;
        for k in 0..xs.len().saturating_sub(1) {
            wn += xs[k].1;
            if wn == 0 {
                continue;
            }
            let ia = (((xs[k].0 - rect[0]) * sub - 0.5).ceil().max(0.0)) as usize;
            let ib = ((((xs[k + 1].0 - rect[0]) * sub - 0.5).ceil()).max(0.0) as usize).min(w * SS);
            for sx in ia..ib {
                cov[(sy / SS) * w + sx / SS] += 1;
            }
        }
    }
    let mut pixels = Vec::with_capacity(w * h);
    for py in 0..h {
        let y = rect[1] + (py as f64 + 0.5) / FILL_PX;
        let c = mix(part.c0, part.c1, clamp01((y - b[1]) / (b[3] - b[1])));
        for px in 0..w {
            let a = f64::from(cov[py * w + px]) / (SS * SS) as f64;
            let f = |v: f64| (v * a).round().clamp(0.0, 255.0) as u8;
            pixels.push(Color32::from_rgba_premultiplied(
                f(c[0]),
                f(c[1]),
                f(c[2]),
                (a * 255.0).round() as u8,
            ));
        }
    }
    (
        ColorImage {
            size: [w, h],
            source_size: vec2(w as f32, h as f32),
            pixels,
        },
        rect,
    )
}

// ---------- the painter ----------

pub struct Paint2d {
    fills: [Fill; 3],
    cache: Option<Cache>,
    /// Current inter-part link routes in world space (`lk.cur`).
    inter_cur: Vec<Option<(Vec<f64>, Vec<f64>)>>,
}

impl Paint2d {
    pub fn new(ctx: &Context, parts: &[PartGeom; 3], n_inter: usize) -> Self {
        let mk = |i: usize| {
            let (img, rect) = raster_fill(&parts[i]);
            Fill {
                tex: ctx.load_texture(format!("splash_fill_{i}"), img, TextureOptions::LINEAR),
                rect,
            }
        };
        Self {
            fills: [mk(0), mk(1), mk(2)],
            cache: None,
            inter_cur: vec![None; n_inter],
        }
    }

    fn ensure_cache(&mut self, ppp: f32, k0: f64, parts: &[PartGeom; 3], circ: &Circuits) {
        if let Some(c) = &self.cache {
            if c.ppp == ppp && c.k0 == k0 {
                return;
            }
        }
        let mk = |i: usize| PartMeshes {
            full: build_circuit_mesh(ppp, &parts[i], &circ.parts[i], k0, Style::Full),
            bright: build_circuit_mesh(ppp, &parts[i], &circ.parts[i], k0, Style::Bright),
            etch: build_circuit_mesh(ppp, &parts[i], &circ.parts[i], k0, Style::Etch),
            seal: if i < 2 {
                build_seal_mesh(ppp, &parts[i], k0)
            } else {
                Mesh::default()
            },
        };
        self.cache = Some(Cache {
            ppp,
            k0,
            parts: [mk(0), mk(1), mk(2)],
        });
    }

    /// Draw the 2D phase at time `t` (>= T3D).
    pub fn paint(
        &mut self,
        ctx: &Context,
        painter: &Painter,
        stage: &Stage,
        t: f64,
        lock: &Lockup,
        parts: &[PartGeom; 3],
        circ: &Circuits,
    ) {
        let k0 = ZOOM_FROM * Z1 * f64::from(stage.fit);
        self.ensure_cache(ctx.pixels_per_point(), k0, parts, circ);
        let st = state_at(t, lock);
        let fill_a = clamp01((t - FILL_START) / FILL_DUR);

        if fill_a < 1.0 {
            self.paint_circuits(painter, stage, &st, t, parts, circ, k0);
        }
        if fill_a > 0.0 {
            self.paint_fuse(painter, stage, &st, parts, k0, fill_a, 0..2);
        }
        if (ILINK_START..ILINK_END).contains(&t) {
            self.paint_inter_links(painter, stage, &st, t, parts, circ);
        }
        if (PULSE_START..=PULSE_END).contains(&t) {
            self.paint_pulses(painter, stage, &st, t, parts, circ);
        }
        let tittle = self.paint_lockup(ctx, painter, stage, &st, t, lock);
        // halves, wordmark, then the ring piece / disc, then the dot on top
        let fit = stage.fit;
        let xf = part_xf(stage, &st, 2, &parts[2], 1.0);
        let dot = xf.t;
        let r = (RING_R * st.z * f64::from(fit)) as f32;
        if let Some(tit) = tittle {
            if (TITTLE_START..TITTLE_START + TITTLE_FLY).contains(&t) {
                let mut bounds = (f32::MAX, f32::MIN);
                for i in 0..2 {
                    let (xf, b) = (part_xf(stage, &st, i, &parts[i], 1.0), parts[i].bbox);
                    for (x, y) in [(b[0], b[1]), (b[2], b[1]), (b[0], b[3]), (b[2], b[3])] {
                        let q = xf.apply(pos2((x - parts[i].cx) as f32, (y - parts[i].cy) as f32));
                        bounds = (bounds.0.min(q.y), bounds.1.max(q.y));
                    }
                }
                let mark = (bounds.0, bounds.1 - bounds.0);
                paint_flight(painter, fit, flight_u(t), tit, dot, r, mark);
            }
        }
        if let (Some(v), Some(sc)) = (settle_v(t), disc_scale(t)) {
            let a = 0.35 * (1.0 - v);
            let r = r * sc as f32;
            for (w, k) in [(10.0, 0.04), (7.0, 0.08), (4.0, 0.15)] {
                painter.circle_stroke(
                    dot,
                    r,
                    Stroke::new(w * fit, additive([255.0; 3], a * k / 0.15)),
                );
            }
        }
        if let Some(sc) = disc_scale(t) {
            painter.circle_filled(dot, r * sc as f32, Color32::WHITE);
        }
        if fill_a > 0.0 {
            self.paint_fuse(painter, stage, &st, parts, k0, fill_a, 2..3);
        }
    }

    /// The held lockup's mark (fill plus etch) at the hold pose.
    pub fn paint_hold_mark(
        &mut self,
        ctx: &Context,
        painter: &Painter,
        stage: &Stage,
        lock: &Lockup,
        parts: &[PartGeom; 3],
        circ: &Circuits,
    ) {
        let k0 = ZOOM_FROM * Z1 * f64::from(stage.fit);
        self.ensure_cache(ctx.pixels_per_point(), k0, parts, circ);
        let st = state_at(HOLD_T, lock);
        self.paint_fuse(painter, stage, &st, parts, k0, 1.0, 0..2);
        let dot = part_xf(stage, &st, 2, &parts[2], 1.0).t;
        let r = (RING_R * st.z * f64::from(stage.fit) * disc_scale(HOLD_T).unwrap_or(1.0)) as f32;
        painter.circle_filled(dot, r, Color32::WHITE);
        self.paint_fuse(painter, stage, &st, parts, k0, 1.0, 2..3);
    }

    /// The held lockup's wordmark at the hold pose.
    pub fn paint_hold_word(&self, ctx: &Context, painter: &Painter, stage: &Stage, lock: &Lockup) {
        let st = state_at(HOLD_T, lock);
        let _ = self.paint_lockup(ctx, painter, stage, &st, HOLD_T, lock);
    }

    /// The 3D phase (t < T3D): the static circuit meshes, projected through
    /// the flight camera onto the displaced parts, over the GL plane.
    pub fn paint_overlay_3d(
        &mut self,
        ctx: &Context,
        painter: &Painter,
        stage: &Stage,
        t: f64,
        parts: &[PartGeom; 3],
        circ: &Circuits,
    ) {
        let c = smooth01(1.0, 1.7, t);
        if c <= 0.0 {
            return;
        }
        let k0 = ZOOM_FROM * Z1 * f64::from(stage.fit);
        self.ensure_cache(ctx.pixels_per_point(), k0, parts, circ);
        let cache = self.cache.as_ref().unwrap();
        let cam = set_cam(t);
        for i in 0..3 {
            let m = &cache.parts[i].full;
            Self::emit_projected(painter, m, stage, &cam, &parts[i], i, k0, c as f32);
        }
        let seal = smooth01(1.4, 1.9, t) as f32;
        if seal > 0.0 {
            for i in 0..2 {
                let m = &cache.parts[i].seal;
                Self::emit_projected(painter, m, stage, &cam, &parts[i], i, k0, seal);
            }
        }
    }

    fn emit_projected(
        painter: &Painter,
        src: &Mesh,
        stage: &Stage,
        cam: &Cam,
        part: &PartGeom,
        i: usize,
        k0: f64,
        alpha: f32,
    ) {
        let pos: Vec<Option<Pos2>> = src
            .vertices
            .iter()
            .map(|v| overlay_pos(cam, stage, part, i, k0, v.pos))
            .collect();
        let indices: Vec<u32> = src
            .indices
            .chunks(3)
            .filter(|c| c.iter().all(|&j| pos[j as usize].is_some()))
            .flatten()
            .copied()
            .collect();
        let vertices: Vec<Vertex> = src
            .vertices
            .iter()
            .zip(&pos)
            .map(|(v, p)| Vertex {
                pos: p.unwrap_or(Pos2::ZERO),
                uv: v.uv,
                color: v.color.gamma_multiply(alpha),
            })
            .collect();
        painter.add(Shape::mesh(Mesh {
            indices,
            vertices,
            texture_id: src.texture_id,
        }));
    }

    fn emit(painter: &Painter, src: &Mesh, xf: &Xf, color: impl Fn(&Vertex) -> Color32) {
        let vertices: Vec<Vertex> = src
            .vertices
            .iter()
            .map(|v| Vertex {
                pos: xf.apply(v.pos),
                uv: v.uv,
                color: color(v),
            })
            .collect();
        painter.add(Shape::mesh(Mesh {
            indices: src.indices.clone(),
            vertices,
            texture_id: src.texture_id,
        }));
    }

    #[allow(clippy::too_many_arguments)]
    fn paint_circuits(
        &self,
        painter: &Painter,
        stage: &Stage,
        st: &StageState,
        t: f64,
        parts: &[PartGeom; 3],
        circ: &Circuits,
        k0: f64,
    ) {
        let cache = self.cache.as_ref().unwrap();
        for i in 0..3 {
            let xf = part_xf(stage, st, i, &parts[i], k0);
            Self::emit(painter, &cache.parts[i].full, &xf, |v| v.color);
            if (WAVE_START..WAVE_END).contains(&t) {
                let ro = WAVE_R * (t - WAVE_OUTER_START) / WAVE_DUR;
                let ri = WAVE_R * (t - WAVE_INNER_START) / WAVE_DUR;
                let (cx, cy) = (parts[i].cx, parts[i].cy);
                let mesh = &cache.parts[i].bright;
                let inside = |v: &Vertex| {
                    let (x, y) = (
                        f64::from(v.pos.x) / k0 + cx - WAVE_CX,
                        f64::from(v.pos.y) / k0 + cy - WAVE_CY,
                    );
                    let d = x.hypot(y);
                    d <= ro && !(ri > 0.0 && d <= ri)
                };
                let live: Vec<bool> = mesh.vertices.iter().map(inside).collect();
                let indices: Vec<u32> = mesh
                    .indices
                    .chunks(3)
                    .filter(|c| c.iter().any(|&i| live[i as usize]))
                    .flatten()
                    .copied()
                    .collect();
                let vertices: Vec<Vertex> = mesh
                    .vertices
                    .iter()
                    .zip(&live)
                    .map(|(v, &on)| {
                        let c = if on {
                            Color32::from_rgba_premultiplied(
                                v.color.r(),
                                v.color.g(),
                                v.color.b(),
                                0,
                            )
                        } else {
                            Color32::TRANSPARENT
                        };
                        Vertex {
                            pos: xf.apply(v.pos),
                            uv: v.uv,
                            color: c,
                        }
                    })
                    .collect();
                painter.add(Shape::mesh(Mesh {
                    indices,
                    vertices,
                    texture_id: mesh.texture_id,
                }));
            }
        }
        for i in 0..3 {
            let part = &parts[i];
            let xf = part_xf(stage, st, i, part, 1.0);
            let loc = |x: f64, y: f64| xf.apply(pos2((x - part.cx) as f32, (y - part.cy) as f32));
            let scale = (st.off[i].s * st.z * f64::from(stage.fit)) as f32;
            for lk in circ.links.iter().filter(|l| l.part == i) {
                let p = clamp01((t - lk.ls) / lk.lg);
                if p <= 0.0 {
                    continue;
                }
                let tr = &lk.trace;
                let col = rgba(mix(tr.base, LIGHT, 0.30), 1.0);
                let pts: Vec<Pos2> = poly_range(&tr.pts, &tr.cum, 0.0, p * tr.len)
                    .iter()
                    .map(|q| loc(q[0], q[1]))
                    .collect();
                if pts.len() >= 2 {
                    painter.add(Shape::line(
                        pts,
                        Stroke::new(LAYER_W[2] as f32 * 1.3 * scale, col),
                    ));
                }
                let f = (t - lk.ls - lk.lg) / LINK_FLASH_DUR;
                if (0.0..1.0).contains(&f) {
                    let c = loc(lk.ex, lk.ey);
                    let h = VS as f32 * scale;
                    painter.add(Shape::rect_filled(
                        Rect::from_center_size(c, vec2(h, h)),
                        0.0,
                        rgba(mix(tr.base, LIGHT, 0.75), 1.0 - f),
                    ));
                }
            }
            Self::emit(
                painter,
                &cache.parts[i].seal,
                &part_xf(stage, st, i, part, k0),
                |v| v.color,
            );
        }
    }

    fn paint_fuse(
        &self,
        painter: &Painter,
        stage: &Stage,
        st: &StageState,
        parts: &[PartGeom; 3],
        k0: f64,
        fill_a: f64,
        which: std::ops::Range<usize>,
    ) {
        let cache = self.cache.as_ref().unwrap();
        for i in which {
            let part = &parts[i];
            let f = &self.fills[i];
            let xf = part_xf(stage, st, i, part, 1.0);
            let r = f.rect;
            let corner =
                |x: f64, y: f64| xf.apply(pos2((x - part.cx) as f32, (y - part.cy) as f32));
            let col = Color32::from_white_alpha((fill_a * 255.0).round() as u8);
            let mut m = Mesh::with_texture(f.tex.id());
            for (x, y, u, v) in [
                (r[0], r[1], 0.0, 0.0),
                (r[2], r[1], 1.0, 0.0),
                (r[2], r[3], 1.0, 1.0),
                (r[0], r[3], 0.0, 1.0),
            ] {
                m.vertices.push(Vertex {
                    pos: corner(x, y),
                    uv: pos2(u, v),
                    color: col,
                });
            }
            m.indices.extend([0, 1, 2, 0, 2, 3]);
            painter.add(Shape::mesh(m));
            let a = (ETCH_ALPHA * fill_a) as f32;
            let xf = part_xf(stage, st, i, part, k0);
            Self::emit(painter, &cache.parts[i].etch, &xf, |v| {
                v.color.gamma_multiply(a)
            });
        }
    }

    fn paint_inter_links(
        &mut self,
        painter: &Painter,
        stage: &Stage,
        st: &StageState,
        t: f64,
        parts: &[PartGeom; 3],
        circ: &Circuits,
    ) {
        let fade = 1.0 - clamp01((t - ILINK_FADE_START) / ILINK_FADE_DUR);
        for (n, lk) in circ.ilinks.iter().enumerate() {
            let p = clamp01((t - lk.start) / lk.grow);
            if p <= 0.0 {
                continue;
            }
            let wp = |pi: usize, x: f64, y: f64| {
                super::circuits::disp_point(&parts[pi], x, y, &st.off[pi])
            };
            let (a, b) = (wp(lk.pa, lk.ax, lk.ay), wp(lk.pb, lk.bx, lk.by));
            let pts = inter_route(a[0], a[1], b[0], b[1]);
            let cum = cum_of(&pts);
            let len = *cum.last().unwrap();
            let line = poly_range(&pts, &cum, 0.0, p * len);
            self.inter_cur[n] = Some((pts, cum));
            let col = mix(lk.base, LIGHT, 0.40);
            let screen: Vec<Pos2> = line
                .iter()
                .map(|q| world_pt(stage, st, q[0], q[1]))
                .collect();
            let w = LAYER_W[2] as f32 * 1.3 * (st.z * f64::from(stage.fit)) as f32;
            glow(painter, screen, w, |a| rgba(col, fade * a));
        }
    }

    fn paint_pulses(
        &self,
        painter: &Painter,
        stage: &Stage,
        st: &StageState,
        t: f64,
        parts: &[PartGeom; 3],
        circ: &Circuits,
    ) {
        for pu in &circ.pulses {
            let u = (t - pu.start) / pu.dur;
            if !(0.0..=1.0).contains(&u) {
                continue;
            }
            // (pts, cum, base, width, part index for the pose)
            let (pts, cum, base, width, part): (
                &[f64],
                &[f64],
                [f64; 3],
                Option<f64>,
                Option<usize>,
            ) = match pu.target {
                PulseTarget::Trace(p, i) => {
                    let tr = &circ.parts[p].traces[i];
                    (&tr.pts, &tr.cum, tr.base, tr.width, Some(p))
                }
                PulseTarget::Link(i) => {
                    let l = &circ.links[i];
                    (
                        &l.trace.pts,
                        &l.trace.cum,
                        l.trace.base,
                        l.trace.width,
                        Some(l.part),
                    )
                }
                PulseTarget::Inter(i) => match &self.inter_cur[i] {
                    Some((p, c)) => (p, c, circ.ilinks[i].base, None, None),
                    None => continue,
                },
            };
            let len = *cum.last().unwrap();
            let head = u * len * 1.08;
            let (a, b) = ((head - 0.08 * len).max(0.0), len.min(head));
            if b <= a {
                continue;
            }
            let col = mix(base, LIGHT, 0.45);
            let w = width.unwrap_or(LAYER_W[2]) as f32;
            let sub = poly_range(pts, cum, a, b);
            let (screen, wpx, ga): (Vec<Pos2>, f32, f64) = match part {
                Some(pi) => {
                    let xf = part_xf(stage, st, pi, &parts[pi], 1.0);
                    let scale = (st.off[pi].s * st.z * f64::from(stage.fit)) as f32;
                    (
                        sub.iter()
                            .map(|q| {
                                xf.apply(pos2(
                                    (q[0] - parts[pi].cx) as f32,
                                    (q[1] - parts[pi].cy) as f32,
                                ))
                            })
                            .collect(),
                        w * scale,
                        1.0,
                    )
                }
                None => (
                    sub.iter()
                        .map(|q| world_pt(stage, st, q[0], q[1]))
                        .collect(),
                    w * (st.z * f64::from(stage.fit)) as f32,
                    1.0 - clamp01((t - ILINK_FADE_START) / ILINK_FADE_DUR),
                ),
            };
            glow(painter, screen, wpx, |a| additive(col, ga * a));
        }
    }

    fn paint_lockup(
        &self,
        ctx: &Context,
        painter: &Painter,
        stage: &Stage,
        st: &StageState,
        t: f64,
        lock: &Lockup,
    ) -> Option<Rect> {
        let mut tittle = None;
        let fit = f64::from(stage.fit);
        if (CONN_START..CONN_END).contains(&t) {
            let prog = clamp01((t - CONN_START) / CONN_DRAW_DUR);
            let fade = 1.0 - clamp01((t - CONN_FADE_START) / CONN_FADE_DUR);
            let x0 = SW / 2.0 + (178.0 - st.cx) * st.z;
            let y0 = SH / 2.0;
            let x1 = lock.tx;
            let mid = (x0 + x1) / 2.0;
            let pts = [
                [x0, y0],
                [mid - 6.0, y0],
                [mid + 6.0, y0 - 12.0],
                [x1, y0 - 12.0],
            ];
            let mut cl = vec![0.0];
            for i in 1..pts.len() {
                let l = *cl.last().unwrap();
                cl.push(l + (pts[i][0] - pts[i - 1][0]).hypot(pts[i][1] - pts[i - 1][1]));
            }
            let lim = cl[cl.len() - 1] * prog;
            let mut line = vec![stage.p(pts[0][0], pts[0][1])];
            for i in 1..pts.len() {
                if cl[i - 1] >= lim {
                    break;
                }
                let u = ((lim - cl[i - 1]) / (cl[i] - cl[i - 1])).min(1.0);
                line.push(stage.p(
                    lerp(pts[i - 1][0], pts[i][0], u),
                    lerp(pts[i - 1][1], pts[i][1], u),
                ));
            }
            if line.len() >= 2 {
                painter.add(Shape::line(
                    line,
                    Stroke::new(2.0 * fit as f32, rgba(ACCENT, fade)),
                ));
            }
        }
        if t < PRINT_START {
            return None;
        }
        let hp = clamp01((t - PRINT_START) / PRINT_DUR);
        let hx = lock.tx + hp * lock.w;
        let top = lock.ty0;
        let th = lock.asc + lock.desc + 2.0 * lock.pad;
        let fam = FontFamily::Name(FONT_NAME.into());
        let have_font = ctx.fonts(|f| f.families().contains(&fam));
        if have_font {
            let galley = painter.layout_no_wrap(
                WORD.to_owned(),
                FontId::new((lock.fs * fit) as f32, fam),
                TEXT_COL,
            );
            let row = &galley.rows[0];
            let base_off = row.pos.y + row.row.glyphs.first().map_or(0.0, |g| g.pos.y);
            let origin = pos2(
                stage.p(lock.tx, 0.0).x,
                stage.p(0.0, lock.base).y - base_off,
            );
            // the i's tittle, once it has lifted off: left out of the text
            let fs_px = (lock.fs * fit) as f32;
            let base_y = stage.p(0.0, lock.base).y;
            let g3 = &row.row.glyphs[3];
            let tit = Rect::from_min_size(
                pos2(
                    origin.x + row.pos.x + g3.pos.x + TITTLE_EM[0] * fs_px,
                    base_y + TITTLE_EM[1] * fs_px,
                ),
                vec2(TITTLE_EM[2] * fs_px, TITTLE_EM[3] * fs_px),
            );
            tittle = Some(tit);
            let excl = (t >= TITTLE_START).then(|| tit.expand(1.0));
            let draw = |x0: f64, x1: f64, rows: bool| {
                let x0 = x0.max(lock.tx - lock.pad);
                let x1 = x1.min(lock.tx + lock.w + lock.pad);
                if x1 <= x0 {
                    return;
                }
                if !rows {
                    let r = Rect::from_min_max(stage.p(x0, top), stage.p(x1, top + th))
                        .intersect(painter.clip_rect());
                    let clips = match excl {
                        None => vec![r],
                        Some(ex) => vec![
                            Rect::everything_left_of(ex.min.x).intersect(r),
                            Rect::everything_right_of(ex.max.x).intersect(r),
                            Rect::everything_below(ex.max.y)
                                .intersect(Rect::everything_right_of(ex.min.x))
                                .intersect(Rect::everything_left_of(ex.max.x))
                                .intersect(r),
                        ],
                    };
                    for c in clips.into_iter().filter(|c| c.is_positive()) {
                        painter
                            .with_clip_rect(c)
                            .galley(origin, galley.clone(), TEXT_COL);
                    }
                } else {
                    let mut y = (top / 3.0).floor() * 3.0;
                    while y < top + th {
                        let r = Rect::from_min_max(stage.p(x0, y), stage.p(x1, y + 1.5))
                            .intersect(painter.clip_rect());
                        if r.is_positive() {
                            painter
                                .with_clip_rect(r)
                                .galley(origin, galley.clone(), TEXT_COL);
                        }
                        y += 3.0;
                    }
                }
            };
            if hp >= 1.0 {
                draw(-1e4, 1e4, false);
            } else {
                draw(-1e4, hx - PRINT_ROWS_BAND, false);
                draw(hx - PRINT_ROWS_BAND, hx, true);
            }
        } else {
            ctx.request_repaint();
        }
        let ha = if t < PRINT_END {
            1.0
        } else {
            1.0 - clamp01((t - PRINT_END) / HEAD_FADE_DUR)
        };
        if ha > 0.0 {
            let hh = 1.25 * lock.cap;
            let cy = SH / 2.0;
            let pts = vec![stage.p(hx, cy - hh / 2.0), stage.p(hx, cy + hh / 2.0)];
            for (w, a) in [(10.0, 0.04), (7.0, 0.08), (4.0, 0.15)] {
                painter.add(Shape::line(
                    pts.clone(),
                    Stroke::new(w * fit as f32, additive(ACCENT, ha * a)),
                ));
            }
            painter.add(Shape::line(
                pts,
                Stroke::new(2.0 * fit as f32, rgba(ACCENT, ha)),
            ));
        }
        tittle
    }
}

/// The tittle in flight to the dot (above everything): the white piece with
/// the print-head glow stack around it.
fn paint_flight(
    painter: &Painter,
    fit: f32,
    u: f64,
    tit: Rect,
    dot: Pos2,
    r: f32,
    mark: (f32, f32),
) {
    let p = piece_at(u, tit, dot, r, TITTLE_LIFT_Y as f32 * fit, mark);
    let rect = Rect::from_center_size(p.centre, vec2(p.w, p.h));
    let g = (PI * u).sin();
    for (w, a) in [(10.0, 0.04), (7.0, 0.08), (4.0, 0.15)] {
        let grow = w * fit / 2.0;
        painter.rect_filled(
            rect.expand(grow),
            CornerRadius::from(p.radius + grow),
            additive(ACCENT, a * g),
        );
    }
    painter.rect_filled(rect, CornerRadius::from(p.radius), Color32::WHITE);
}

/// `glowStroke`: a wide faint pass, then the core.
fn glow(painter: &Painter, pts: Vec<Pos2>, w: f32, col: impl Fn(f64) -> Color32) {
    if pts.len() < 2 {
        return;
    }
    painter.add(Shape::line(pts.clone(), Stroke::new(w * 3.0, col(0.28))));
    painter.add(Shape::line(pts, Stroke::new(w, col(1.0))));
}

/// The scan line under the wordmark while the app is still starting.
pub fn paint_scan_line(painter: &Painter, stage: &Stage, lock: &Lockup, t: f64) {
    let t0 = RING_END + SCAN_DELAY;
    if t < t0 {
        return;
    }
    let u = ((t - t0) / SCAN_PERIOD).fract();
    let tri = if u < 0.5 { 2.0 * u } else { 2.0 - 2.0 * u };
    let e = ease_in_out_sine(tri);
    let len = SCAN_FRAC * lock.w;
    let x = lock.tx + e * (lock.w - len);
    let y = lock.base + SCAN_DROP;
    let pts = vec![stage.p(x, y), stage.p(x + len, y)];
    for (w, a) in [(10.0, 0.04), (7.0, 0.08), (4.0, 0.15)] {
        painter.add(Shape::line(
            pts.clone(),
            Stroke::new(w, additive(ACCENT, a)),
        ));
    }
    painter.add(Shape::line(pts, Stroke::new(2.0, rgba(ACCENT, 0.6))));
}

pub const SCAN_DELAY: f64 = 0.4;
pub const SCAN_PERIOD: f64 = 1.6;
pub const SCAN_FRAC: f64 = 0.30;
/// Stage units below the baseline.
pub const SCAN_DROP: f64 = 24.0;
