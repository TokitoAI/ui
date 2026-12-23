//! The frames every overlay draws in, and the arrow that joins a floating
//! surface to its anchor.
use super::placement::{arrow_points, Arrow, Placed};
use crate::Tokens;
use egui::{epaint::PathShape, Frame, Margin, Painter, Pos2, Stroke};

/// The kinds of overlay surface.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Surface {
    /// A popover, hover card, date picker or combobox list.
    Popover,
    /// A menu or select list: tighter padding, rows run to the edge.
    Menu,
    /// A tooltip: popover fill with a raised edge, compact and lightly raised.
    Tooltip,
    /// A centred dialog.
    Dialog,
    /// A sheet or drawer flush with a screen edge.
    Sheet,
}

/// The frame for `surface`: fill, hairline, radius, shadow and padding from tokens.
pub fn surface_frame(t: &Tokens, surface: Surface) -> Frame {
    let base = Frame::new()
        .fill(t.colors.popover)
        .stroke(Stroke::new(t.sizes.stroke, t.colors.surface_edge()));
    match surface {
        Surface::Popover => base
            .corner_radius(t.radius.rounding_md())
            .inner_margin(Margin::same(t.spacing.s4 as i8))
            .shadow(t.elevation.md),
        Surface::Menu => base
            .corner_radius(t.radius.rounding_md())
            .inner_margin(Margin::same(t.spacing.s1 as i8))
            .shadow(t.elevation.md),
        Surface::Tooltip => Frame::new()
            .fill(t.colors.popover)
            .stroke(Stroke::new(t.sizes.stroke, t.colors.raised_edge()))
            .corner_radius(t.radius.rounding_sm())
            .inner_margin(Margin::symmetric(t.spacing.s3 as i8, t.spacing.s1_5 as i8))
            .shadow(t.elevation.sm),
        Surface::Dialog => base
            .stroke(Stroke::new(t.sizes.stroke, t.colors.raised_edge()))
            .corner_radius(t.radius.rounding_lg())
            .inner_margin(Margin::same(t.spacing.s5 as i8))
            .shadow(t.elevation.lg),
        Surface::Sheet => base
            .fill(t.colors.background)
            .inner_margin(Margin::same(t.spacing.s5 as i8))
            .shadow(t.elevation.lg),
    }
}

/// Paint the arrow of a placed surface in the frame's fill and hairline, so
/// it reads as part of the surface. Its fill runs over the surface's hairline
/// at the base, so surface and arrow read as one outline.
pub fn paint_arrow(painter: &Painter, frame: &Frame, placed: &Placed, arrow: &Arrow) {
    let Some([a, b, tip]) = arrow_points(placed, arrow) else {
        return;
    };
    let depth = frame.stroke.width + 1.0;
    painter.add(PathShape::convex_polygon(
        arrow_fill_points(a, b, tip, depth).to_vec(),
        frame.fill,
        Stroke::NONE,
    ));
    if frame.stroke.width > 0.0 {
        painter.line_segment([a, tip], frame.stroke);
        painter.line_segment([tip, b], frame.stroke);
    }
}

/// The arrow's fill: the triangle plus a strip that reaches `depth` into the surface, over the
/// surface's hairline, so the base edge never shows.
fn arrow_fill_points(a: Pos2, b: Pos2, tip: Pos2, depth: f32) -> [Pos2; 5] {
    let inward = (a + (b - a) * 0.5 - tip).normalized();
    [a + inward * depth, a, tip, b, b + inward * depth]
}

/// Horizontal space a frame takes around its content.
#[must_use]
pub fn frame_inset(frame: &Frame) -> egui::Vec2 {
    frame.total_margin().sum()
}

/// Give the accessibility node `node` the screen rect `rect`. Egui creates
/// a node for each container `Ui` with a role but no bounds, so a screen
/// reader and a test could not locate the surface without this.
pub(crate) fn set_node_bounds(ctx: &egui::Context, node: egui::Id, rect: egui::Rect) {
    crate::a11y::node_by_id(ctx, node, |n| {
        n.set_bounds(egui::accesskit::Rect {
            x0: rect.min.x.into(),
            y0: rect.min.y.into(),
            x1: rect.max.x.into(),
            y1: rect.max.y.into(),
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::pos2;

    fn assert_points(got: [Pos2; 5], want: [(f32, f32); 5]) {
        for (g, w) in got.iter().zip(want) {
            assert!(g.x.is_finite() && g.y.is_finite(), "{got:?}");
            assert!(
                (g.x - w.0).abs() < 1e-4 && (g.y - w.1).abs() < 1e-4,
                "{got:?}"
            );
        }
    }

    #[test]
    fn the_arrow_fill_covers_the_base_hairline() {
        let down = arrow_fill_points(pos2(10.0, 20.0), pos2(26.0, 20.0), pos2(18.0, 28.0), 2.0);
        assert_points(
            down,
            [
                (10.0, 18.0),
                (10.0, 20.0),
                (18.0, 28.0),
                (26.0, 20.0),
                (26.0, 18.0),
            ],
        );
        let left = arrow_fill_points(pos2(20.0, 10.0), pos2(20.0, 26.0), pos2(12.0, 18.0), 2.0);
        assert_points(
            left,
            [
                (22.0, 10.0),
                (20.0, 10.0),
                (12.0, 18.0),
                (20.0, 26.0),
                (22.0, 26.0),
            ],
        );
        // egui's normalized() keeps a zero vector zero, so a zero-height arrow is just the triangle.
        let flat = arrow_fill_points(pos2(10.0, 20.0), pos2(26.0, 20.0), pos2(18.0, 20.0), 2.0);
        assert_points(
            flat,
            [
                (10.0, 20.0),
                (10.0, 20.0),
                (18.0, 20.0),
                (26.0, 20.0),
                (26.0, 20.0),
            ],
        );
    }
}
