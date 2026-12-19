//! Timing constants, easings, `stateAt` and the lockup geometry, in the
//! prototype's 1600x900 stage units.

use super::circuits::{clamp01, lerp, PartXf};
use std::f64::consts::PI;

pub const SW: f64 = 1600.0;
pub const SH: f64 = 900.0;
/// Start of the 2D phase (end of the 3D flight).
pub const T3D: f64 = 2.0;
pub const TOTAL: f64 = 7.4;
/// End of the print reveal; the splash holds (or fades) from here.
pub const PRINT_END: f64 = 4.95;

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
