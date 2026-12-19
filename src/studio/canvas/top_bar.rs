//! A slim bar across the top of a canvas for a mode the canvas is in.
use crate::components::toolbar_labeled;
use crate::tokens::Tokens;
use egui::{pos2, Frame, Id, Margin, Response, Stroke, Ui};
use std::cell::Cell;
use std::hash::Hash;

/// A slim full-width bar across the top of a canvas, for a mode the canvas is
/// in: viewing an old version, or showing changes since you were away. A mode
/// bar, not a callout: problems use `banner`. It is
/// `studio.canvas_top_bar_height` (36 pt) tall on the `card` fill with a
/// `border` line along its bottom edge, inside the bar, and lays out like
/// [`toolbar_labeled`]: `leading` from the start edge, Tab first, `trailing`
/// against the end edge. It is a `Toolbar` named `accessible_label`.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// let _ = tokito_ui::studio::canvas_top_bar(
///     ui,
///     &t,
///     "version_bar",
///     "Version preview",
///     |ui| {
///         ui.label("Viewing Tuesday, 2:14 PM");
///     },
///     |ui| {
///         let _ = ui.button("Restore");
///     },
/// );
/// # });
/// ```
pub fn canvas_top_bar(
    ui: &mut Ui,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    accessible_label: &str,
    leading: impl FnOnce(&mut Ui),
    trailing: impl FnOnce(&mut Ui),
) -> Response {
    ui.push_id(id_source, |ui| {
        let inner = Frame::new()
            .fill(t.colors.card)
            .inner_margin(Margin::symmetric(t.spacing.s3 as i8, 0))
            .show(ui, |ui| {
                // The toolbar's node is the parent of the Ui `leading` draws in.
                // Its response is hover-only and reports no bounds, so note the id.
                let node: Cell<Option<Id>> = Cell::new(None);
                let response = toolbar_labeled(
                    ui,
                    t,
                    Some(accessible_label),
                    t.studio.canvas_top_bar_height,
                    |ui| {
                        node.set(ui.stack().parent.as_ref().map(|p| p.unique_id));
                        leading(ui);
                    },
                    trailing,
                );
                (response, node.get())
            });
        let r = inner.response.rect;
        let (bar, node) = inner.inner;
        // A hover-only container reports no bounds of its own, so a screen
        // reader and a test could not locate the bar without them.
        if let Some(node) = node {
            crate::a11y::node_by_id(ui.ctx(), node, |n| {
                n.set_bounds(egui::accesskit::Rect {
                    x0: r.min.x.into(),
                    y0: r.min.y.into(),
                    x1: r.max.x.into(),
                    y1: r.max.y.into(),
                });
            });
        }
        // Inside the bar: the line's centre sits half a stroke above the edge.
        let y = r.bottom() - t.sizes.stroke / 2.0;
        ui.painter().line_segment(
            [pos2(r.left(), y), pos2(r.right(), y)],
            Stroke::new(t.sizes.stroke, t.colors.border),
        );
        bar
    })
    .inner
}
