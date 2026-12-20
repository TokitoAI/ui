//! The key to the three outlines of Compare with now.
use crate::studio::labels::StudioLabels;
use crate::studio::presence::set_bounds;
use crate::tokens::Tokens;
use crate::{a11y, theme};
use egui::accesskit::Role;
use egui::{vec2, Painter, Rect, Response, RichText, Sense, Shape, Stroke, StrokeKind, Ui};

/// Width of a swatch in the key.
const SWATCH_W: f32 = 14.0;
/// Height of a swatch in the key.
const SWATCH_H: f32 = 8.0;
/// Corner radius of a swatch.
const SWATCH_RADIUS: u8 = 2;
/// Width of a swatch's outline.
const SWATCH_STROKE: f32 = 1.5;

/// The one-line Compare-with-now key for a canvas bar: three swatches (dashed
/// `added`, outlined `changed`, ghost `removed`) with their words. It reports
/// a group named `labels.compare_legend`.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// let _ = tokito_ui::studio::compare_legend(ui, &t);
/// # });
/// ```
pub fn compare_legend(ui: &mut Ui, t: &Tokens) -> Response {
    let labels = StudioLabels::get(ui.ctx());
    let h = &t.studio.history;
    let response = theme::row(ui, |ui| {
        ui.spacing_mut().item_spacing.x = t.spacing.s3;
        let word = |ui: &mut Ui, s: &str| {
            ui.label(
                RichText::new(s)
                    .size(t.typography.caption)
                    .color(t.colors.muted_foreground),
            );
        };
        let (r, _) = ui.allocate_exact_size(vec2(SWATCH_W, SWATCH_H), Sense::hover());
        dashed_swatch(ui.painter(), r, Stroke::new(SWATCH_STROKE, h.added));
        word(ui, &labels.compare_added);
        let (r, _) = ui.allocate_exact_size(vec2(SWATCH_W, SWATCH_H), Sense::hover());
        ui.painter().rect_stroke(
            r,
            SWATCH_RADIUS,
            Stroke::new(SWATCH_STROKE, h.changed),
            StrokeKind::Inside,
        );
        word(ui, &labels.compare_changed);
        let (r, _) = ui.allocate_exact_size(vec2(SWATCH_W, SWATCH_H), Sense::hover());
        ui.painter().rect_filled(r, SWATCH_RADIUS, h.removed);
        word(ui, &labels.compare_removed);
    })
    .response;
    a11y::describe(&response, Role::Group, &labels.compare_legend);
    set_bounds(ui.ctx(), response.id, response.rect);
    response
}

/// A dashed outline just inside `rect`, in `stroke`.
fn dashed_swatch(painter: &Painter, rect: Rect, stroke: Stroke) {
    let r = rect.shrink(stroke.width / 2.0);
    let path = [
        r.left_top(),
        r.right_top(),
        r.right_bottom(),
        r.left_bottom(),
        r.left_top(),
    ];
    painter.extend(Shape::dashed_line(&path, stroke, 3.0, 2.0));
}
