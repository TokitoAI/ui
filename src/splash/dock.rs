//! The dock: once the intro is done the lockup shrinks into the app's brand
//! tile. Pure maths (pose, alphas, fallback target); the painting lives in
//! `mod.rs`.

use egui::emath::TSTransform;
use egui::{pos2, vec2, Rect};

use super::timeline::{ease_in_out_cubic, Lockup, RING_END, SH};

/// Splash time the held lockup is drawn at (the pose is saturated by then).
pub const HOLD_T: f64 = RING_END + 1.0;
/// The dock starts this long after the ring is in place (when the app is ready).
pub const DOCK_DELAY: f64 = 0.3;
/// Seconds the dock waits for the app's brand anchor before using the fallback.
pub const ANCHOR_WAIT: f64 = 0.3;
const MOVE_DUR: f64 = 1.1;
const WORD_DUR: f64 = 0.55;
const SCAN_DUR: f64 = 0.2;
const BG_START: f64 = 0.7;
const BG_DUR: f64 = 0.7;
const MARK_START: f64 = 1.25;
const MARK_DUR: f64 = 0.2;
/// Seconds after the dock starts when it is done.
pub const DONE_AT: f64 = 1.45;
/// While the background alpha is above this, the app underneath gets no input.
pub const BLOCK_ABOVE: f64 = 0.5;

fn clamp01(x: f64) -> f64 {
    x.clamp(0.0, 1.0)
}

/// Whether the dock starts at splash time `t` (the app is ready). A skip
/// never pops the lockup: it waits for the ring to land, without the delay.
pub fn should_dock(t: f64, skip_pending: bool) -> bool {
    t >= RING_END + DOCK_DELAY || (skip_pending && t >= RING_END)
}

/// Opacity of each part of the docking splash, `d` seconds after it started.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DockAlphas {
    pub word: f64,
    pub scan: f64,
    pub bg: f64,
    pub mark: f64,
}

pub fn alphas(d: f64) -> DockAlphas {
    DockAlphas {
        word: 1.0 - ease_in_out_cubic(clamp01(d / WORD_DUR)),
        scan: 1.0 - clamp01(d / SCAN_DUR),
        bg: 1.0 - ease_in_out_cubic(clamp01((d - BG_START) / BG_DUR)),
        mark: 1.0 - clamp01((d - MARK_START) / MARK_DUR),
    }
}

/// The lockup's mark rect in the hold pose, in stage units (the mark's
/// viewBox 178 x 190 scaled by the lockup zoom, centred on `mark_cx`).
pub fn hold_mark_stage_rect(lock: &Lockup) -> Rect {
    Rect::from_center_size(
        pos2(lock.mark_cx as f32, (SH / 2.0) as f32),
        vec2((178.0 * lock.z2) as f32, (190.0 * lock.z2) as f32),
    )
}

/// The fallback target when the app draws no brand tile.
pub fn fallback_target(stage_min: egui::Pos2) -> Rect {
    Rect::from_min_size(
        pos2(stage_min.x + 20.0, stage_min.y + 14.0),
        vec2(24.0 * crate::brand::MARK_ASPECT, 24.0),
    )
}

/// The mark rect `d` seconds in (centre lerped, height interpolated
/// geometrically) and the similarity that maps `m0` onto it.
pub fn pose(m0: Rect, a: Rect, d: f64) -> (Rect, TSTransform) {
    let e = ease_in_out_cubic(clamp01(d / MOVE_DUR)) as f32;
    let centre = m0.center() + (a.center() - m0.center()) * e;
    let h = m0.height() * (a.height() / m0.height()).powf(e);
    let w = h * m0.width() / m0.height();
    let r = Rect::from_center_size(centre, vec2(w, h));
    let s = h / m0.height();
    let xf = TSTransform::new(r.center().to_vec2() - m0.center().to_vec2() * s, s);
    (r, xf)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pose_starts_at_m0_and_lands_on_the_anchor() {
        let m0 = Rect::from_min_size(pos2(300.0, 200.0), vec2(187.0, 200.0));
        let a = Rect::from_min_size(pos2(24.0, 20.0), vec2(22.0, 23.6));
        let (r0, x0) = pose(m0, a, 0.0);
        assert!((r0.min - m0.min).length() < 1e-3 && (r0.max - m0.max).length() < 1e-3);
        assert!((x0 * m0.min - m0.min).length() < 1e-3);
        for d in [1.1, 1.3, 2.0] {
            let (r, xf) = pose(m0, a, d);
            assert!((r.min - a.min).length() < 0.5, "min at d={d}");
            assert!((r.max - a.max).length() < 0.5, "max at d={d}");
            // the transform maps M0 onto the rect
            assert!((xf * m0.min - r.min).length() < 1e-3);
            assert!((xf * m0.max - r.max).length() < 1e-3);
        }
    }

    #[test]
    fn alphas_follow_the_timeline() {
        let a0 = alphas(0.0);
        assert_eq!((a0.word, a0.scan, a0.bg, a0.mark), (1.0, 1.0, 1.0, 1.0));
        assert_eq!(alphas(0.55).word, 0.0);
        assert_eq!(alphas(1.0).word, 0.0);
        assert_eq!(alphas(0.2).scan, 0.0);
        assert_eq!(alphas(0.7).bg, 1.0);
        assert!(alphas(1.4).bg.abs() < 1e-9);
        assert_eq!(alphas(1.25).mark, 1.0);
        assert!(alphas(1.45).mark.abs() < 1e-9);
    }

    #[test]
    fn an_early_skip_waits_for_the_ring_to_land() {
        assert!(!should_dock(2.0, true));
        assert!(!should_dock(RING_END - 0.01, true));
        assert!(should_dock(RING_END, true));
        assert!(!should_dock(RING_END + 0.1, false));
        assert!(should_dock(RING_END + DOCK_DELAY, false));
        // the dock never starts before the ring is in place
        for k in 0..=1000 {
            let t = f64::from(k) * 0.01;
            if t < RING_END {
                assert!(!should_dock(t, true) && !should_dock(t, false), "t = {t}");
            }
        }
    }

    #[test]
    fn hold_rect_matches_the_lockup() {
        let lock = Lockup::new();
        let r = hold_mark_stage_rect(&lock);
        assert!((r.height() - 200.0).abs() < 1e-3);
        assert!((r.center().x - lock.mark_cx as f32).abs() < 1e-3);
    }
}
