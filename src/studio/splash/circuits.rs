//! Port of the prototype's circuit generation (`routeSet`, `buildCircuits`,
//! `makeTrace`): plain data, no egui.

use super::geom::{point_in_poly, PartGeom, DOT};
use super::rng::Mulberry32;
use std::f64::consts::PI;

/// Grid pitch and line scale, in mark units.
pub const P: f64 = 1.6;
pub const DEFAULT_SEED: u32 = 12345;
const GW: i64 = (178.0 / P + 0.999_999_999) as i64; // ceil(178 / P)
const GH: i64 = (190.0 / P + 0.999_999_999) as i64; // ceil(190 / P)
const DIRS: [[i64; 2]; 4] = [[1, 0], [0, 1], [-1, 0], [0, -1]];

pub fn clamp01(x: f64) -> f64 {
    x.clamp(0.0, 1.0)
}
pub fn lerp(a: f64, b: f64, u: f64) -> f64 {
    a + (b - a) * u
}
pub fn mix(c: [f64; 3], d: [f64; 3], u: f64) -> [f64; 3] {
    [
        lerp(c[0], d[0], u),
        lerp(c[1], d[1], u),
        lerp(c[2], d[2], u),
    ]
}
pub fn base_at(part: &PartGeom, y: f64) -> [f64; 3] {
    let b = part.bbox;
    mix(part.c0, part.c1, clamp01((y - b[1]) / (b[3] - b[1])))
}

/// Displacement of a part while the pieces are apart (offset, rotation,
/// scale about the part centre).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PartXf {
    pub x: f64,
    pub y: f64,
    pub rot: f64,
    pub s: f64,
}

/// Starting offsets, indexed like the parts: left, right, dot.
pub const OFFS: [PartXf; 3] = [
    PartXf {
        x: -38.0,
        y: -8.0,
        rot: -6.0 * PI / 180.0,
        s: 1.0,
    },
    PartXf {
        x: 38.0,
        y: 8.0,
        rot: 6.0 * PI / 180.0,
        s: 1.0,
    },
    PartXf {
        x: 0.0,
        y: -62.0,
        rot: 0.0,
        s: 0.85,
    },
];

/// `dispPoint`: a part-local point in world space under `o`.
pub fn disp_point(part: &PartGeom, x: f64, y: f64, o: &PartXf) -> [f64; 2] {
    let (vx, vy) = ((x - part.cx) * o.s, (y - part.cy) * o.s);
    let (c, sn) = (o.rot.cos(), o.rot.sin());
    [
        part.cx + o.x + vx * c - vy * sn,
        part.cy + o.y + vx * sn + vy * c,
    ]
}

#[derive(Clone, Debug)]
#[allow(dead_code)] // kept for parity with the prototype
pub struct Trace {
    /// Flat `x0, y0, x1, y1, ...`
    pub pts: Vec<f64>,
    pub cum: Vec<f64>,
    pub len: f64,
    pub layer: usize,
    pub is_bus: bool,
    pub width: Option<f64>,
    pub cx: f64,
    pub cy: f64,
    pub base: [f64; 3],
    pub delay: f64,
    pub start_via: bool,
    pub end_via: bool,
    pub bus: Option<usize>,
    pub light: Option<f64>,
    /// Layer the trace sits on in 3D (spokes sit on the top layer).
    pub zl: Option<usize>,
}

pub fn make_trace(
    part: &PartGeom,
    pts: Vec<f64>,
    layer: usize,
    is_bus: bool,
    width: Option<f64>,
) -> Trace {
    let mut cum = vec![0.0];
    let mut i = 2;
    while i < pts.len() {
        let last = *cum.last().unwrap();
        cum.push(last + (pts[i] - pts[i - 2]).hypot(pts[i + 1] - pts[i - 1]));
        i += 2;
    }
    let n = (pts.len() / 2) as f64;
    let (mut sx, mut sy) = (0.0, 0.0);
    for k in (0..pts.len()).step_by(2) {
        sx += pts[k];
        sy += pts[k + 1];
    }
    let (midx, midy) = (sx / n, sy / n);
    let dist = (midx - 89.0).hypot(midy - 100.0) / 190.0 * 0.25;
    Trace {
        len: *cum.last().unwrap(),
        cum,
        pts,
        layer,
        is_bus,
        width,
        cx: midx,
        cy: midy,
        base: base_at(part, midy),
        delay: dist,
        start_via: false,
        end_via: false,
        bus: None,
        light: None,
        zl: None,
    }
}

/// A memory array: dash segments and (for the real arrays) an outline rect.
#[derive(Clone, Debug)]
pub struct Array {
    /// `[x0, y0, x1, y1]` per dash.
    pub segs: Vec<[f64; 4]>,
    /// `[x0, y0, x1, y1]`; `None` for the dot's dash field.
    pub rect: Option<[f64; 4]>,
    pub ymid: f64,
    pub cx: f64,
}

#[derive(Default, Debug)]
pub struct PartCircuit {
    pub traces: Vec<Trace>,
    pub arrays: Vec<Array>,
    /// Grid cells inside the part (left and right only).
    pub cells: Vec<[f64; 2]>,
}

#[derive(Debug)]
pub struct Link {
    pub trace: Trace,
    pub ls: f64,
    pub lg: f64,
    pub ex: f64,
    pub ey: f64,
    pub part: usize,
}

#[derive(Debug)]
pub struct InterLink {
    pub pa: usize,
    pub pb: usize,
    pub ax: f64,
    pub ay: f64,
    pub bx: f64,
    pub by: f64,
    pub start: f64,
    pub grow: f64,
    pub base: [f64; 3],
}

#[derive(Debug, Clone, Copy)]
pub enum PulseTarget {
    /// `(part, trace index)`
    Trace(usize, usize),
    Link(usize),
    Inter(usize),
}

#[derive(Debug)]
pub struct Pulse {
    pub target: PulseTarget,
    pub start: f64,
    pub dur: f64,
}

#[derive(Debug)]
#[allow(dead_code)] // kept for parity with the prototype
pub struct Circuits {
    pub seed: u32,
    pub parts: [PartCircuit; 3],
    pub links: Vec<Link>,
    pub ilinks: Vec<InterLink>,
    pub pulses: Vec<Pulse>,
    /// Camera start for the 3D phase: centroid of the displaced left half.
    pub cam0: [f64; 3],
}

struct RawTrace {
    pts: Vec<f64>,
    layer: usize,
    is_bus: bool,
    bus: Option<usize>,
    sv: bool,
    ev: bool,
}

struct Router<'a> {
    rng: &'a mut Mulberry32,
    occ: Vec<u8>,
    traces: Vec<RawTrace>,
    arrays: Vec<Array>,
}

impl Router<'_> {
    fn ri(&mut self, a: i64, b: i64) -> i64 {
        a + (self.rng.next_f64() * (b - a + 1) as f64).floor() as i64
    }
    fn is_free(&self, i: i64, j: i64) -> bool {
        i >= 0 && j >= 0 && i < GW && j < GH && self.occ[(j * GW + i) as usize] == 1
    }
    fn set(&mut self, i: i64, j: i64, v: u8) {
        self.occ[(j * GW + i) as usize] = v;
    }
    fn cell_pt(i: i64, j: i64) -> [f64; 2] {
        [(i as f64 + 0.5) * P, (j as f64 + 0.5) * P]
    }
    fn add_trace(&mut self, cells: &[(i64, i64)], layer: usize, is_bus: bool, bus: Option<usize>) {
        let mut pts = Vec::new();
        for n in 0..cells.len() {
            if n > 0 && n < cells.len() - 1 {
                let (a, b, c) = (cells[n - 1], cells[n], cells[n + 1]);
                if b.0 - a.0 == c.0 - b.0 && b.1 - a.1 == c.1 - b.1 {
                    continue;
                }
            }
            let q = Self::cell_pt(cells[n].0, cells[n].1);
            pts.push(q[0]);
            pts.push(q[1]);
        }
        let sv = self.rng.next_f64() < 0.5;
        let ev = self.rng.next_f64() < 0.5;
        self.traces.push(RawTrace {
            pts,
            layer,
            is_bus,
            bus,
            sv,
            ev,
        });
    }

    fn run(&mut self, n_arr: usize, n_bus: usize, use_frac: f64, attempts: usize) {
        // 1. memory arrays
        for _ in 0..n_arr {
            for _ in 0..300 {
                let (w, h) = (self.ri(6, 14), self.ri(5, 10));
                let (ci, cj) = (self.ri(0, GW - w), self.ri(0, GH - h));
                let mut ok = true;
                'chk: for j in cj..cj + h {
                    for i in ci..ci + w {
                        if !self.is_free(i, j) {
                            ok = false;
                            break 'chk;
                        }
                    }
                }
                if !ok {
                    continue;
                }
                for j in cj..cj + h {
                    for i in ci..ci + w {
                        self.set(i, j, 2);
                    }
                }
                let (x0, x1) = (ci as f64 * P, (ci + w) as f64 * P);
                let (y0, y1) = (cj as f64 * P, (cj + h) as f64 * P);
                let mut segs = Vec::new();
                let mut y = y0 + 0.25 * P;
                while y < y1 {
                    let mut x = x0 + 0.1 * P;
                    while x + 0.8 * P <= x1 {
                        segs.push([x, y, x + 0.8 * P, y]);
                        x += 1.2 * P;
                    }
                    y += 0.5 * P;
                }
                self.arrays.push(Array {
                    segs,
                    rect: Some([x0, y0, x1, y1]),
                    ymid: (y0 + y1) / 2.0,
                    cx: (x0 + x1) / 2.0,
                });
                break;
            }
        }

        // 2. buses
        for n in 0..n_bus {
            for _ in 0..60 {
                let k = self.ri(4, 8);
                let nseg = self.ri(2, 4) as usize;
                let mut d = self.ri(0, 3) as usize;
                let mut segs: Vec<(usize, i64)> = Vec::new();
                for _ in 0..nseg {
                    let len = self.ri(10, 40);
                    segs.push((d, len));
                    d = (d + if self.rng.next_f64() < 0.5 { 1 } else { 3 }) % 4;
                }
                let (si, sj) = (self.ri(0, GW - 1), self.ri(0, GH - 1));
                if !self.is_free(si, sj) {
                    continue;
                }
                let mut p0 = vec![(si, sj)];
                for s in &segs {
                    let l = *p0.last().unwrap();
                    p0.push((l.0 + DIRS[s.0][0] * s.1, l.1 + DIRS[s.0][1] * s.1));
                }
                let normal = |dd: usize| (-DIRS[dd][1], DIRS[dd][0]);
                let mut made = 0;
                for t in 0..k {
                    let sp: Vec<(i64, i64)> = segs
                        .iter()
                        .enumerate()
                        .map(|(idx, s)| {
                            let nn = normal(s.0);
                            (p0[idx].0 + t * nn.0, p0[idx].1 + t * nn.1)
                        })
                        .collect();
                    let mut corners = vec![sp[0]];
                    for idx in 0..segs.len() - 1 {
                        let (a, b) = (sp[idx], sp[idx + 1]);
                        corners.push(if DIRS[segs[idx].0][1] == 0 {
                            (b.0, a.1)
                        } else {
                            (a.0, b.1)
                        });
                    }
                    let nl = normal(segs[segs.len() - 1].0);
                    corners.push((p0[segs.len()].0 + t * nl.0, p0[segs.len()].1 + t * nl.1));
                    let mut cells: Vec<(i64, i64)> = Vec::new();
                    let mut stop = false;
                    let mut idx = 0;
                    while idx < segs.len() && !stop {
                        let (a, b) = (corners[idx], corners[idx + 1]);
                        let (dx, dy) = (DIRS[segs[idx].0][0], DIRS[segs[idx].0][1]);
                        let len = (b.0 - a.0) * dx + (b.1 - a.1) * dy;
                        if len < 0 {
                            break;
                        }
                        let mut s = if idx == 0 { 0 } else { 1 };
                        while s <= len {
                            let (ci, cj) = (a.0 + dx * s, a.1 + dy * s);
                            if !self.is_free(ci, cj) {
                                stop = true;
                                break;
                            }
                            cells.push((ci, cj));
                            self.set(ci, cj, 2);
                            s += 1;
                        }
                        idx += 1;
                    }
                    if cells.len() >= 6 {
                        self.add_trace(&cells, 2, true, Some(n));
                        made += 1;
                    } else {
                        for c in &cells {
                            self.set(c.0, c.1, 1);
                        }
                    }
                }
                if made > 0 {
                    break;
                }
            }
        }

        // 3. random traces
        let free_total = self.occ.iter().filter(|&&v| v == 1).count() as f64;
        let mut used = 0.0;
        let mut attempt = 0;
        while attempt < attempts && used < use_frac * free_total {
            attempt += 1;
            let (mut ci, mut cj) = (self.ri(0, GW - 1), self.ri(0, GH - 1));
            if !self.is_free(ci, cj) {
                continue;
            }
            let mut d = DIRS[self.ri(0, 3) as usize];
            let target = self.ri(5, 55) as usize;
            let mut cells = vec![(ci, cj)];
            self.set(ci, cj, 2);
            while cells.len() < target {
                let r = self.rng.next_f64();
                let mv;
                if r < 0.86 {
                    mv = d;
                } else if r < 0.97 {
                    d = if self.rng.next_f64() < 0.5 {
                        [-d[1], d[0]]
                    } else {
                        [d[1], -d[0]]
                    };
                    mv = d;
                } else {
                    let sd = if self.rng.next_f64() < 0.5 { 1 } else { -1 };
                    let p = [-d[1] * sd, d[0] * sd];
                    mv = [d[0] + p[0], d[1] + p[1]];
                    if !(self.is_free(ci + mv[0], cj + mv[1])
                        && self.is_free(ci + mv[0], cj)
                        && self.is_free(ci, cj + mv[1]))
                    {
                        break;
                    }
                }
                let (ni, nj) = (ci + mv[0], cj + mv[1]);
                if !self.is_free(ni, nj) {
                    break;
                }
                ci = ni;
                cj = nj;
                cells.push((ci, cj));
                self.set(ci, cj, 2);
            }
            if cells.len() < 4 {
                for c in &cells {
                    self.set(c.0, c.1, 1);
                }
                continue;
            }
            used += cells.len() as f64;
            let lr = self.rng.next_f64();
            let layer = if lr < 0.45 {
                0
            } else if lr < 0.85 {
                1
            } else {
                2
            };
            self.add_trace(&cells, layer, false, None);
        }
    }
}

fn sign(x: f64) -> f64 {
    if x > 0.0 {
        1.0
    } else if x < 0.0 {
        -1.0
    } else {
        0.0
    }
}

/// Dog-leg route between two inter-part link ends (`interRoute`).
pub fn inter_route(ax: f64, ay: f64, bx: f64, by: f64) -> Vec<f64> {
    let (dx, dy) = (bx - ax, by - ay);
    let (adx, ady) = (dx.abs(), dy.abs());
    if adx >= ady {
        let h = (adx - ady) / 2.0 * sign(dx);
        vec![ax, ay, ax + h, ay, ax + h + ady * sign(dx), by, bx, by]
    } else {
        let h = (ady - adx) / 2.0 * sign(dy);
        vec![ax, ay, ax, ay + h, bx, ay + h + adx * sign(dy), bx, by]
    }
}

struct Via {
    x: f64,
    y: f64,
    tr: usize,
}

pub fn build(parts: &[PartGeom; 3], seed: u32) -> Circuits {
    let mut rng = Mulberry32::new(seed);
    let mut pc: [PartCircuit; 3] = Default::default();

    for pi in 0..2 {
        let part = &parts[pi];
        let mut occ = vec![0u8; (GW * GH) as usize];
        for j in 0..GH {
            for i in 0..GW {
                let (x, y) = ((i as f64 + 0.5) * P, (j as f64 + 0.5) * P);
                if !point_in_poly(&part.poly, x, y) {
                    continue;
                }
                let mut ok = true;
                for k in 0..8 {
                    let a = k as f64 * PI / 4.0;
                    if !point_in_poly(&part.poly, x + a.cos() * 1.2 * P, y + a.sin() * 1.2 * P) {
                        ok = false;
                        break;
                    }
                }
                if ok {
                    occ[(j * GW + i) as usize] = 1;
                    pc[pi].cells.push([x, y]);
                }
            }
        }
        let mut router = Router {
            rng: &mut rng,
            occ,
            traces: Vec::new(),
            arrays: Vec::new(),
        };
        router.run(5, 4, 0.8, 6000);
        let (raws, arrays) = (router.traces, router.arrays);
        for r in raws {
            let mut tr = make_trace(part, r.pts, r.layer, r.is_bus, None);
            tr.bus = r.bus;
            tr.start_via = r.sv;
            tr.end_via = r.ev;
            pc[pi].traces.push(tr);
        }
        pc[pi].arrays = arrays;
    }

    // dot core
    let dotp = &parts[2];
    let poly_circle = |r: f64, a0: f64, a1: f64| -> Vec<f64> {
        let n = 2.max(((a1 - a0).abs() / (PI * 2.0) * 72.0).ceil() as usize);
        let mut pts = Vec::new();
        for i in 0..=n {
            let a = lerp(a0, a1, i as f64 / n as f64);
            pts.push(DOT.cx + a.cos() * r);
            pts.push(DOT.cy + a.sin() * r);
        }
        pts
    };
    let radii = [6.0, 11.0, 16.0, 21.0];
    for r in radii {
        pc[2].traces.push(make_trace(
            dotp,
            poly_circle(r, 0.0, PI * 2.0),
            2,
            false,
            Some(0.35 * P),
        ));
    }
    pc[2].traces.last_mut().unwrap().light = Some(0.30);
    for s in 0..16 {
        let a = s as f64 * PI / 8.0;
        let mut tr = make_trace(
            dotp,
            vec![
                DOT.cx + a.cos() * 6.0,
                DOT.cy + a.sin() * 6.0,
                DOT.cx + a.cos() * 21.0,
                DOT.cy + a.sin() * 21.0,
            ],
            1,
            false,
            None,
        );
        tr.light = Some(0.30);
        tr.zl = Some(2);
        pc[2].traces.push(tr);
    }
    for q in 0..4 {
        for _ in 0..3 {
            let ring = (rng.next_f64() * 3.0).floor() as usize; // ri(0, 2)
            let rm = (radii[ring] + radii[ring + 1]) / 2.0;
            let len = (15.0 + rng.next_f64() * 15.0) * PI / 180.0;
            let a0 = (q as f64 * 90.0 + 5.0 + rng.next_f64() * (80.0 - 30.0)) * PI / 180.0;
            pc[2].traces.push(make_trace(
                dotp,
                poly_circle(rm, a0, a0 + len),
                0,
                false,
                None,
            ));
        }
    }

    // dot dashes between rings
    {
        let mut segs = Vec::new();
        let mut y = DOT.cy - 21.0;
        while y <= DOT.cy + 21.0 {
            let ok = |xx: f64| {
                let r = (xx - DOT.cx).hypot(y - DOT.cy);
                r > 6.5 && r < 20.5 && radii.iter().all(|q| (r - q).abs() > 0.6)
            };
            let mut x = DOT.cx - 21.0;
            while x < DOT.cx + 21.0 {
                if ok(x) && ok(x + 0.8 * P) {
                    segs.push([x, y, x + 0.8 * P, y]);
                }
                x += 1.2 * P;
            }
            y += 0.5 * P;
        }
        pc[2].arrays.push(Array {
            segs,
            rect: None,
            ymid: DOT.cy,
            cx: DOT.cx,
        });
    }

    // intra-part links
    let mut vias: [Vec<Via>; 2] = [Vec::new(), Vec::new()];
    for pi in 0..2 {
        for (ti, tr) in pc[pi].traces.iter().enumerate() {
            if tr.start_via {
                vias[pi].push(Via {
                    x: tr.pts[0],
                    y: tr.pts[1],
                    tr: ti,
                });
            }
            if tr.end_via {
                vias[pi].push(Via {
                    x: tr.pts[tr.pts.len() - 2],
                    y: tr.pts[tr.pts.len() - 1],
                    tr: ti,
                });
            }
        }
    }
    let ri = |rng: &mut Mulberry32, a: i64, b: i64| {
        a + (rng.next_f64() * (b - a + 1) as f64).floor() as i64
    };
    let mut links: Vec<Link> = Vec::new();
    let (mut n, mut tries) = (0, 0);
    while n < 70 && tries < 3000 {
        tries += 1;
        let pi = if rng.next_f64() < 0.5 { 0 } else { 1 };
        let v = &vias[pi];
        let a = &v[ri(&mut rng, 0, v.len() as i64 - 1) as usize];
        let cand: Vec<&Via> = v
            .iter()
            .filter(|b| {
                let d = (b.x - a.x).hypot(b.y - a.y);
                b.tr != a.tr && d > 3.0 && d <= 30.0
            })
            .collect();
        if cand.is_empty() {
            continue;
        }
        let b = cand[ri(&mut rng, 0, cand.len() as i64 - 1) as usize];
        let pts = route(&mut rng, a.x, a.y, b.x, b.y);
        let lk = make_trace(&parts[pi], pts, 2, false, None);
        let ls = 2.0 + rng.next_f64() * 0.8;
        let lg = 0.12 + rng.next_f64() * 0.13;
        links.push(Link {
            trace: lk,
            ls,
            lg,
            ex: b.x,
            ey: b.y,
            part: pi,
        });
        n += 1;
    }

    // inter-part links (endpoints stay attached to their parts)
    let mut ilinks = Vec::new();
    {
        let cen = |p: usize| disp_point(&parts[p], parts[p].cx, parts[p].cy, &OFFS[p]);
        let sorted_vias = |pi: usize, other: usize| -> Vec<[f64; 2]> {
            let oc = cen(other);
            let mut v: Vec<([f64; 2], f64)> = vias[pi]
                .iter()
                .map(|v| {
                    let q = disp_point(&parts[pi], v.x, v.y, &OFFS[pi]);
                    ([v.x, v.y], (q[0] - oc[0]).hypot(q[1] - oc[1]))
                })
                .collect();
            v.sort_by(|p, q| p.1.partial_cmp(&q.1).unwrap());
            v.into_iter().map(|x| x.0).collect()
        };
        let ring_pts = |other: usize| -> Vec<[f64; 2]> {
            let dc = disp_point(&parts[2], DOT.cx, DOT.cy, &OFFS[2]);
            let oc = cen(other);
            let base = (oc[1] - dc[1]).atan2(oc[0] - dc[0]);
            [-0.35, 0.35]
                .iter()
                .map(|da| {
                    [
                        DOT.cx + (base + da).cos() * 21.0,
                        DOT.cy + (base + da).sin() * 21.0,
                    ]
                })
                .collect()
        };
        let spec: [(usize, usize, usize); 6] = [
            (2, 0, 0),
            (2, 0, 1),
            (2, 1, 0),
            (2, 1, 1),
            (0, 1, 0),
            (0, 1, 1),
        ];
        let starts = [2.5, 2.55, 2.6, 2.65, 2.7, 2.75];
        for (n, (pa, pb, k)) in spec.into_iter().enumerate() {
            let ea = if pa == 2 {
                ring_pts(pb)
            } else {
                sorted_vias(pa, pb)
            };
            let eb = if pb == 2 {
                ring_pts(pa)
            } else {
                sorted_vias(pb, pa)
            };
            let (a, b) = (ea[k], eb[k]);
            ilinks.push(InterLink {
                pa,
                pb,
                ax: a[0],
                ay: a[1],
                bx: b[0],
                by: b[1],
                start: starts[n],
                grow: 0.3,
                base: base_at(&parts[pa], a[1]),
            });
        }
    }

    // pulses (2.0-3.8) on layer-2 traces, intra links and inter links
    struct Cand {
        target: PulseTarget,
        ready: f64,
    }
    let mut l2: Vec<Cand> = Vec::new();
    for (pi, p) in pc.iter().enumerate() {
        for (ti, tr) in p.traces.iter().enumerate() {
            if tr.layer == 2 {
                l2.push(Cand {
                    target: PulseTarget::Trace(pi, ti),
                    ready: 0.0,
                });
            }
        }
    }
    for (li, lk) in links.iter().enumerate() {
        l2.push(Cand {
            target: PulseTarget::Link(li),
            ready: lk.ls + lk.lg,
        });
    }
    let mut pulses = Vec::new();
    for _ in 0..48 {
        let mut st = 2.0 + rng.next_f64() * 1.2;
        let el: Vec<&Cand> = l2.iter().filter(|o| o.ready <= st).collect();
        let pick = if el.is_empty() {
            // reduce((a, b) => a.ready < b.ready ? a : b): ties go to b
            let p = l2
                .iter()
                .reduce(|a, b| if a.ready < b.ready { a } else { b })
                .unwrap();
            st = p.ready;
            p
        } else {
            el[(rng.next_f64() * el.len() as f64).floor() as usize]
        };
        pulses.push(Pulse {
            target: pick.target,
            start: st,
            dur: 0.6,
        });
    }
    for (li, lk) in ilinks.iter().enumerate() {
        for n in 0..2 {
            pulses.push(Pulse {
                target: PulseTarget::Inter(li),
                start: lk.start + lk.grow + n as f64 * 0.2,
                dur: 0.4,
            });
        }
    }

    // camera start: centroid of the displaced left half
    let cam0 = {
        let (mut sx, mut sy) = (0.0, 0.0);
        for c in &pc[0].cells {
            let q = disp_point(&parts[0], c[0], c[1], &OFFS[0]);
            sx += q[0];
            sy += q[1];
        }
        let n = pc[0].cells.len() as f64;
        [sx / n, sy / n, 0.0]
    };

    Circuits {
        seed,
        parts: pc,
        links,
        ilinks,
        pulses,
        cam0,
    }
}

fn route(rng: &mut Mulberry32, ax: f64, ay: f64, bx: f64, by: f64) -> Vec<f64> {
    let (dx, dy) = (bx - ax, by - ay);
    let (adx, ady) = (dx.abs(), dy.abs());
    if adx.min(ady) > 4.0 && adx.min(ady) / adx.max(ady) > 0.4 {
        if adx >= ady {
            return vec![ax, ay, ax + sign(dx) * (adx - ady), ay, bx, by];
        }
        return vec![ax, ay, ax, ay + sign(dy) * (ady - adx), bx, by];
    }
    if rng.next_f64() < 0.5 {
        vec![ax, ay, bx, ay, bx, by]
    } else {
        vec![ax, ay, ax, by, bx, by]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::studio::splash::geom::parts;

    fn within(got: usize, want: usize, what: &str) {
        let tol = (want as f64 * 0.03).ceil().max(1.0);
        assert!(
            (got as f64 - want as f64).abs() <= tol,
            "{what}: got {got}, prototype {want}"
        );
    }

    fn vias(p: &PartCircuit) -> usize {
        p.traces
            .iter()
            .map(|t| usize::from(t.start_via) + usize::from(t.end_via))
            .sum()
    }

    /// Counts for seed 12345 taken from the prototype page in the browser.
    #[test]
    fn counts_match_prototype() {
        let g = parts();
        let c = build(&g, DEFAULT_SEED);
        let (l, r, d) = (&c.parts[0], &c.parts[1], &c.parts[2]);
        println!(
            "left tr {} bus {} arr {} via {} cells {} | right tr {} bus {} arr {} via {} cells {} | dot tr {} arr {} | links {} pulses {}",
            l.traces.len(), l.traces.iter().filter(|t| t.is_bus).count(), l.arrays.len(), vias(l), l.cells.len(),
            r.traces.len(), r.traces.iter().filter(|t| t.is_bus).count(), r.arrays.len(), vias(r), r.cells.len(),
            d.traces.len(), d.arrays.len(), c.links.len(), c.pulses.len()
        );
        within(l.traces.len(), 260, "left traces");
        within(r.traces.len(), 265, "right traces");
        within(
            l.traces.iter().filter(|t| t.is_bus).count(),
            25,
            "left bus traces",
        );
        within(
            r.traces.iter().filter(|t| t.is_bus).count(),
            22,
            "right bus traces",
        );
        assert_eq!(l.arrays.len(), 5);
        assert_eq!(r.arrays.len(), 5);
        within(vias(l), 245, "left vias");
        within(vias(r), 266, "right vias");
        within(l.cells.len(), 3791, "left cells");
        within(r.cells.len(), 3724, "right cells");
        assert_eq!(d.traces.len(), 32);
        assert_eq!(d.arrays.len(), 1);
        within(c.links.len(), 70, "links");
        assert_eq!(c.ilinks.len(), 6);
        within(c.pulses.len(), 60, "pulses");
    }
}
