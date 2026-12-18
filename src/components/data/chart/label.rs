//! Where a value label goes so that it does not sit on the line it describes.
use egui::{vec2, Pos2, Rect, Vec2};

/// What a label has to stay clear of: the drawn line segments, and other labels' boxes.
pub(super) struct Obstacles<'a> {
    pub segments: &'a [(Pos2, Pos2)],
    pub rects: &'a [Rect],
}
impl Obstacles<'_> {
    fn hit(&self, label: Rect) -> bool {
        self.rects.iter().any(|r| r.intersects(label))
            || self.segments.iter().any(|&(a, b)| crosses(a, b, label))
    }
}
/// Whether the segment from `a` to `b` passes through `rect` (Liang-Barsky clipping).
fn crosses(a: Pos2, b: Pos2, rect: Rect) -> bool {
    let (mut near, mut far) = (0_f32, 1_f32);
    let delta = b - a;
    for (p, q) in [
        (-delta.x, a.x - rect.min.x),
        (delta.x, rect.max.x - a.x),
        (-delta.y, a.y - rect.min.y),
        (delta.y, rect.max.y - a.y),
    ] {
        if p == 0. {
            if q < 0. {
                return false;
            }
        } else {
            let t = q / p;
            if p < 0. {
                near = near.max(t);
            } else {
                far = far.min(t);
            }
        }
    }
    near <= far
}
/// How far a box of `size` reaches along the unit direction `dir` from its centre.
fn reach(size: Vec2, dir: Vec2) -> f32 {
    dir.x.abs() * size.x * 0.5 + dir.y.abs() * size.y * 0.5
}
/// The centre for a box of `size` next to the point `at`: the nearest spot along the first of
/// the unit directions `prefer` where the box, grown by `gap`, touches no obstacle. The box
/// moves away from `at` in steps of `gap`. When no direction is clear, the first one at its
/// nearest spot. The centre is kept inside `bounds`.
pub(super) fn clear_spot(
    at: Pos2,
    size: Vec2,
    prefer: &[Vec2],
    gap: f32,
    bounds: Rect,
    obstacles: &Obstacles<'_>,
) -> Pos2 {
    const STEPS: usize = 3;
    let place = |dir: Vec2, step: usize| {
        let centre = at + dir * (reach(size, dir) + gap * (1 + step) as f32);
        bounds.clamp(centre)
    };
    for &dir in prefer {
        for step in 0..STEPS {
            let centre = place(dir, step);
            if !obstacles.hit(Rect::from_center_size(centre, size + vec2(gap, gap) * 2.)) {
                return centre;
            }
        }
    }
    place(prefer[0], 0)
}

/// The WCAG relative luminance of an opaque colour.
fn luminance(c: egui::Color32) -> f32 {
    let linear = |v: u8| {
        let v = f32::from(v) / 255.;
        if v <= 0.040_45 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * linear(c.r()) + 0.7152 * linear(c.g()) + 0.0722 * linear(c.b())
}
fn contrast(a: egui::Color32, b: egui::Color32) -> f32 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}
/// The text colour that reads best on `fill`: the theme's `foreground` or `background`, whichever
/// contrasts more, when that reaches 4.5:1; else whichever of black and white does better.
pub(super) fn ink_on(t: &crate::Tokens, fill: egui::Color32) -> egui::Color32 {
    const READABLE: f32 = 4.5;
    let best = |inks: [egui::Color32; 2]| {
        inks.into_iter()
            .max_by(|a, b| contrast(*a, fill).total_cmp(&contrast(*b, fill)))
            .unwrap_or(t.colors.foreground)
    };
    let themed = best([t.colors.foreground, t.colors.background]);
    if contrast(themed, fill) >= READABLE {
        themed
    } else {
        best([egui::Color32::BLACK, egui::Color32::WHITE])
    }
}
