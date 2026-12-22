//! The frames every overlay draws in, and the arrow that joins a floating
//! surface to its anchor.
use super::placement::{arrow_points, Arrow, Placed};
use crate::Tokens;
use egui::{epaint::PathShape, Frame, Margin, Painter, Stroke};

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
/// it reads as part of the surface. The base edge stays open.
pub fn paint_arrow(painter: &Painter, frame: &Frame, placed: &Placed, arrow: &Arrow) {
    let Some([a, b, tip]) = arrow_points(placed, arrow) else {
        return;
    };
    painter.add(PathShape::convex_polygon(
        vec![a, b, tip],
        frame.fill,
        Stroke::NONE,
    ));
    if frame.stroke.width > 0.0 {
        painter.line_segment([a, tip], frame.stroke);
        painter.line_segment([tip, b], frame.stroke);
    }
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
