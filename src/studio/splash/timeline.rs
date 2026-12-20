//! Timing constants, easings, `stateAt` and the lockup geometry, in the
//! prototype's 1600x900 stage units.

use super::circuits::{clamp01, lerp, PartXf};
use std::f64::consts::PI;

pub const SW: f64 = 1600.0;
pub const SH: f64 = 900.0;
/// Start of the 2D phase (end of the 3D flight).
pub const T3D: f64 = 2.0;
#[allow(dead_code)] // kept for parity with the prototype
pub const TOTAL: f64 = 7.4;
/// End of the print reveal; the splash holds (or fades) from here.
pub const PRINT_END: f64 = 4.95;
/// The i's tittle starts to lift off.
pub const TITTLE_START: f64 = PRINT_END + 0.10;
/// Seconds of the flight from the i to the dot.
pub const TITTLE_FLY: f64 = 0.95;
/// Seconds of the landing settle.
pub const TITTLE_SETTLE: f64 = 0.20;
/// The white ring is in place; the lockup is complete from here.
pub const RING_END: f64 = TITTLE_START + TITTLE_FLY + TITTLE_SETTLE;
/// Share of the flight progress `u` spent lifting off the i.
pub const TITTLE_LIFT_FRAC: f64 = 0.15;
/// Lift height in stage units, and the scale reached at the top of the lift.
pub const TITTLE_LIFT_Y: f64 = 6.0;
pub const TITTLE_LIFT_SCALE: f64 = 1.15;
/// Radius of the white disc behind the dot, in mark units.
pub const RING_R: f64 = 50.568;
/// The i's tittle in Kode Mono Bold: `[left, top, width, height]` in em,
/// relative to the glyph origin (left edge of its advance cell) and the
/// baseline (negative is above). Measured once by rasterising "i" at 400 px
/// through egui's font atlas (`glyph_bitmap` in `tests.rs`) and taking the
/// bounding box of the covered (> 0.5) pixels above the stem.
pub const TITTLE_EM: [f32; 4] = [0.23, -0.82, 0.14, 0.14];

/// `Z1`: zoom of the 2D phase, 320 stage units for the 190-unit mark.
pub const Z1: f64 = 320.0 / 190.0;

// stateAt
pub const ZOOM_START: f64 = 2.0;
pub const ZOOM_DUR: f64 = 1.4;
pub const ZOOM_FROM: f64 = 0.85;
pub const LOCK_ZOOM_START: f64 = 3.8;
pub const LOCK_ZOOM_DUR: f64 = 0.5;
pub const JOIN_START: f64 = 3.0;
pub const JOIN_DUR: f64 = 0.6;
pub const DOT_POP_START: f64 = 3.1;
pub const DOT_POP_DUR: f64 = 0.4;
pub const DOT_S0: f64 = 0.85;
// fuse
pub const FILL_START: f64 = 3.35;
pub const FILL_DUR: f64 = 0.45;
pub const ETCH_ALPHA: f64 = 0.14;
// impact wave: bright circuitry inside an expanding band around (89, 100)
pub const WAVE_START: f64 = 3.4;
pub const WAVE_END: f64 = 3.8;
pub const WAVE_OUTER_START: f64 = 3.4;
pub const WAVE_INNER_START: f64 = 3.7;
pub const WAVE_DUR: f64 = 0.25;
pub const WAVE_R: f64 = 190.0;
pub const WAVE_CX: f64 = 89.0;
pub const WAVE_CY: f64 = 100.0;
// inter-part links
pub const ILINK_START: f64 = 2.5;
pub const ILINK_END: f64 = 3.6;
pub const ILINK_FADE_START: f64 = 3.4;
pub const ILINK_FADE_DUR: f64 = 0.2;
// intra links
pub const LINK_FLASH_DUR: f64 = 0.2;
// pulses
pub const PULSE_START: f64 = 2.0;
pub const PULSE_END: f64 = 3.9;
// connector and print
pub const CONN_START: f64 = 4.05;
pub const CONN_END: f64 = 4.5;
pub const CONN_DRAW_DUR: f64 = 0.2;
pub const CONN_FADE_START: f64 = 4.3;
pub const CONN_FADE_DUR: f64 = 0.2;
pub const PRINT_START: f64 = 4.15;
pub const PRINT_DUR: f64 = 0.8;
pub const PRINT_ROWS_BAND: f64 = 36.0;
pub const HEAD_FADE_DUR: f64 = 0.15;

pub fn ease_in_out_sine(x: f64) -> f64 {
    -((PI * x).cos() - 1.0) / 2.0
}
pub fn ease_in_out_cubic(x: f64) -> f64 {
    if x < 0.5 {
        4.0 * x * x * x
    } else {
        1.0 - (-2.0 * x + 2.0).powi(3) / 2.0
    }
}
pub fn ease_out_back(x: f64) -> f64 {
    let c1 = 1.3;
    let c3 = c1 + 1.0;
    1.0 + c3 * (x - 1.0).powi(3) + c1 * (x - 1.0).powi(2)
}

/// Flight progress `u` of the tittle at `t` (0 before it starts, 1 once landed).
pub fn flight_u(t: f64) -> f64 {
    clamp01((t - TITTLE_START) / TITTLE_FLY)
}

/// The settle phase `v` in 0..=1 while the disc is landing, else `None`.
pub fn settle_v(t: f64) -> Option<f64> {
    let t0 = TITTLE_START + TITTLE_FLY;
    (t >= t0 && t < RING_END).then(|| (t - t0) / TITTLE_SETTLE)
}

/// Scale of the white disc in the mark at `t`; `None` while it has not landed.
pub fn disc_scale(t: f64) -> Option<f64> {
    if t < TITTLE_START + TITTLE_FLY {
        return None;
    }
    Some(match settle_v(t) {
        Some(v) => 1.0 + 0.06 * (PI * v).sin(),
        None => 1.0,
    })
}

/// The flying piece: a rounded rect, in screen points.
#[derive(Clone, Copy, Debug)]
pub struct Piece {
    pub centre: egui::Pos2,
    pub w: f32,
    pub h: f32,
    pub radius: f32,
}

fn smoothstep(a: f64, b: f64, x: f64) -> f64 {
    let t = clamp01((x - a) / (b - a));
    t * t * (3.0 - 2.0 * t)
}

/// Height of the flight's apex above the mark's top, in mark heights.
pub const FLIGHT_APEX: f32 = 0.55;

/// The piece at flight progress `u`. `tit`: the i's tittle rect; `dot`: the dot
/// centre; `r`: the disc radius; `lift`: the lift height in points; `mark`:
/// `(top, height)` of the mark's on-screen rect. The path is a cubic Bezier that
/// leaves P0 upward, crosses over both halves and drops straight into the dot.
pub fn piece_at(
    u: f64,
    tit: egui::Rect,
    dot: egui::Pos2,
    r: f32,
    lift: f32,
    mark: (f32, f32),
) -> Piece {
    let uu = clamp01(u);
    let lf = TITTLE_LIFT_FRAC;
    let l = 1.0 - (1.0 - clamp01(uu / lf)).powi(3);
    let s = 1.0 + (TITTLE_LIFT_SCALE - 1.0) * l;
    let (w0, h0) = (tit.width() * s as f32, tit.height() * s as f32);
    let p0 = egui::pos2(tit.center().x, tit.center().y - lift * l as f32);
    let e2 = ease_in_out_cubic(clamp01((uu - lf) / (1.0 - lf)));
    let apex_y = mark.0 - FLIGHT_APEX * mark.1;
    let (p1, p2) = (egui::pos2(p0.x, apex_y), egui::pos2(dot.x, apex_y));
    let t = e2 as f32;
    let m = 1.0 - t;
    let (b0, b1, b2, b3) = (m * m * m, 3.0 * m * m * t, 3.0 * m * t * t, t * t * t);
    // grow into the disc only while dropping in between the legs
    let g = smoothstep(0.62, 1.0, e2) as f32;
    Piece {
        centre: egui::pos2(
            b0 * p0.x + b1 * p1.x + b2 * p2.x + b3 * dot.x,
            b0 * p0.y + b1 * p1.y + b2 * p2.y + b3 * dot.y,
        ),
        w: w0 + (2.0 * r - w0) * g,
        h: h0 + (2.0 * r - h0) * g,
        radius: {
            let r0 = 0.15 * w0.min(h0);
            r0 + (r - r0) * g
        },
    }
}

/// Kode Mono Bold metrics of "tokito" at the lockup size (124 stage units),
/// exactly as the prototype's canvas `measureText` returned them (f32): the
/// advance (6 x 0.6 em), the ascent of the tallest glyph, the descent, and the
/// cap height of "H".
pub const WORD_W: f64 = 446.39996337890625;
pub const WORD_ASC: f64 = 101.68000030517578;
pub const WORD_DESC: f64 = 0.0;
pub const CAP: f64 = 86.79999542236328;
pub const WORD: &str = "tokito";

/// `buildLockup`
#[derive(Clone, Copy, Debug)]
#[allow(dead_code)] // kept for parity with the prototype
pub struct Lockup {
    pub fs: f64,
    pub z2: f64,
    pub tx: f64,
    pub w: f64,
    pub asc: f64,
    pub desc: f64,
    pub base: f64,
    pub cap: f64,
    pub mark_cx: f64,
    pub mark_right_final: f64,
    pub c2x: f64,
    pub pad: f64,
    /// Stage y of the top of the text box (`ty0`).
    pub ty0: f64,
}

impl Lockup {
    pub fn new() -> Self {
        let h = 200.0;
        let (fs, gap) = (0.62 * h, 0.24 * h);
        let mark_w = 178.0 * h / 190.0;
        let (w, asc, desc) = (WORD_W, WORD_ASC, WORD_DESC);
        let total = mark_w + gap + w;
        let left = SW / 2.0 - total / 2.0;
        let mark_cx = left + mark_w / 2.0;
        let tx = left + mark_w + gap;
        let base = SH / 2.0 + (asc - desc) / 2.0;
        let z2 = h / 190.0;
        let pad = 4.0;
        Self {
            fs,
            z2,
            tx,
            w,
            asc,
            desc,
            base,
            cap: CAP,
            mark_cx,
            mark_right_final: left + mark_w,
            c2x: 89.0 - (mark_cx - SW / 2.0) / z2,
            pad,
            ty0: base - asc - pad,
        }
    }
}

impl Default for Lockup {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone, Copy, Debug)]
pub struct StageState {
    pub z: f64,
    pub cx: f64,
    pub cy: f64,
    /// left, right, dot
    pub off: [PartXf; 3],
}

pub fn state_at(t: f64, lock: &Lockup) -> StageState {
    let mut z = lerp(
        ZOOM_FROM * Z1,
        Z1,
        ease_in_out_sine(clamp01((t - ZOOM_START) / ZOOM_DUR)),
    );
    let mut cx = 89.0;
    if t > LOCK_ZOOM_START {
        let u = ease_in_out_cubic(clamp01((t - LOCK_ZOOM_START) / LOCK_ZOOM_DUR));
        z = lerp(Z1, lock.z2, u);
        cx = lerp(89.0, lock.c2x, u);
    }
    let jo = 1.0 - ease_in_out_cubic(clamp01((t - JOIN_START) / JOIN_DUR));
    let deg = PI / 180.0;
    let ds = if t < DOT_POP_START {
        DOT_S0
    } else {
        lerp(
            DOT_S0,
            1.0,
            ease_out_back(clamp01((t - DOT_POP_START) / DOT_POP_DUR)),
        )
    };
    StageState {
        z,
        cx,
        cy: 95.0,
        off: [
            PartXf {
                x: -38.0 * jo,
                y: -8.0 * jo,
                rot: -6.0 * deg * jo,
                s: 1.0,
            },
            PartXf {
                x: 38.0 * jo,
                y: 8.0 * jo,
                rot: 6.0 * deg * jo,
                s: 1.0,
            },
            PartXf {
                x: 0.0,
                y: -62.0 * jo,
                rot: 0.0,
                s: ds,
            },
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tittle_flight_lands_as_the_disc() {
        let tit = egui::Rect::from_center_size(egui::pos2(100.0, 50.0), egui::vec2(17.0, 17.0));
        let dot = egui::pos2(300.0, 200.0);
        let (r, lift) = (60.0, 6.0);
        let mark = (120.0, 160.0);
        // before the start there is no flight and no disc
        assert_eq!(flight_u(TITTLE_START - 0.01), 0.0);
        assert_eq!(disc_scale(TITTLE_START - 0.01), None);
        assert_eq!(disc_scale(TITTLE_START + TITTLE_FLY - 0.01), None);
        // at u = 0 the piece is the tittle
        let p = piece_at(0.0, tit, dot, r, lift, mark);
        assert!((p.centre - tit.center()).length() < 1e-4 && (p.w - 17.0).abs() < 1e-4);
        // at u = 1 it is the disc
        let p = piece_at(1.0, tit, dot, r, lift, mark);
        assert!((p.centre - dot).length() < 0.5, "{:?}", p.centre);
        assert!((p.w - 2.0 * r).abs() < 0.5 && (p.h - 2.0 * r).abs() < 0.5);
        assert!((p.radius - r).abs() < 0.5);
        // it lifts first: higher and larger than the tittle at the end of the lift
        let p = piece_at(TITTLE_LIFT_FRAC, tit, dot, r, lift, mark);
        assert!((p.centre.y - (tit.center().y - lift)).abs() < 1e-3);
        assert!((p.w - 17.0 * TITTLE_LIFT_SCALE as f32).abs() < 1e-3);
        // after RING_END the disc scale is exactly 1; it lands at the settle's start
        assert_eq!(disc_scale(RING_END), Some(1.0));
        assert_eq!(disc_scale(RING_END + 3.0), Some(1.0));
        assert_eq!(disc_scale(TITTLE_START + TITTLE_FLY), Some(1.0));
        assert!(disc_scale(RING_END - TITTLE_SETTLE / 2.0).unwrap() > 1.05);
    }

    #[test]
    fn the_piece_drops_in_over_the_legs_like_a_goal() {
        let tit = egui::Rect::from_center_size(egui::pos2(360.0, 50.0), egui::vec2(17.0, 17.0));
        let dot = egui::pos2(300.0, 200.0);
        let (r, lift, mark) = (60.0, 6.0, (120.0, 160.0));
        // e2 = 0.9 happens at uu = lf + (1 - lf) * x, where ease_in_out_cubic(x) = 0.9
        let (mut lo, mut hi) = (0.0, 1.0);
        for _ in 0..60 {
            let mid = (lo + hi) / 2.0;
            if ease_in_out_cubic(mid) < 0.9 {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        let u = TITTLE_LIFT_FRAC + (1.0 - TITTLE_LIFT_FRAC) * lo;
        let p = piece_at(u, tit, dot, r, lift, mark);
        assert!((p.centre.x - dot.x).abs() < 2.0, "{:?}", p.centre);
        assert!(p.centre.y < dot.y, "{:?}", p.centre);
        let top = (0..=200)
            .map(|i| piece_at(i as f64 / 200.0, tit, dot, r, lift, mark).centre.y)
            .fold(f32::MAX, f32::min);
        assert!(top < mark.0, "apex {top} not above mark top {}", mark.0);
        // still the lifted tittle size until the drop
        let p = piece_at(0.6, tit, dot, r, lift, mark);
        assert!(p.w < 2.0 * 17.0, "{}", p.w);
    }

    #[test]
    fn lockup_matches_prototype() {
        // `lock` from the prototype page (browser, Kode Mono 700).
        let l = Lockup::new();
        let near = |a: f64, b: f64| assert!((a - b).abs() < 1e-3, "{a} vs {b}");
        near(l.mark_cx, 552.8000183105469);
        near(l.tx, 694.4842288368627);
        near(l.w, 446.39996337890625);
        near(l.base, 500.8400001525879);
        near(l.cap, 86.79999542236328);
        near(l.c2x, 323.8399826049805);
        near(l.mark_right_final, 646.4842288368627);
    }

    type Row = (f64, f64, f64, [f64; 4], [f64; 4]);

    /// stateAt values from the prototype page: t, Z, Cx, left, dot
    /// (each x, y, rot, s).
    #[test]
    fn state_matches_prototype() {
        let l = Lockup::new();
        let rows: [Row; 5] = [
            (
                2.0,
                1.4315789473684208,
                89.0,
                [-38.0, -8.0, -0.10471975511965977, 1.0],
                [0.0, -62.0, 0.0, 0.85],
            ),
            (
                3.3,
                1.6810435257492828,
                89.0,
                [
                    -19.000000000000036,
                    -4.000000000000007,
                    -0.05235987755982997,
                    1.0,
                ],
                [0.0, -31.000000000000057, 0.0, 1.005625],
            ),
            (
                3.6,
                1.6842105263157894,
                89.0,
                [0.0, 0.0, 0.0, 1.0],
                [0.0, 0.0, 0.0, 1.0],
            ),
            (
                4.5,
                1.0526315789473684,
                323.8399826049805,
                [0.0, 0.0, 0.0, 1.0],
                [0.0, 0.0, 0.0, 1.0],
            ),
            (
                6.0,
                1.0526315789473684,
                323.8399826049805,
                [0.0, 0.0, 0.0, 1.0],
                [0.0, 0.0, 0.0, 1.0],
            ),
        ];
        for (t, z, cx, left, dot) in rows {
            let s = state_at(t, &l);
            let tol = 1e-6;
            assert!((s.z - z).abs() < tol, "z at {t}");
            assert!((s.cx - cx).abs() < tol, "cx at {t}: {} vs {cx}", s.cx);
            assert_eq!(s.cy, 95.0);
            let got_l = [s.off[0].x, s.off[0].y, s.off[0].rot, s.off[0].s];
            let got_d = [s.off[2].x, s.off[2].y, s.off[2].rot, s.off[2].s];
            for k in 0..4 {
                assert!((got_l[k] - left[k]).abs() < tol, "left {k} at {t}");
                assert!((got_d[k] - dot[k]).abs() < tol, "dot {k} at {t}");
            }
            assert!((s.off[1].x + s.off[0].x).abs() < tol);
            assert!((s.off[1].rot + s.off[0].rot).abs() < tol);
        }
    }
}
