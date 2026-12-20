//! The key to the three outlines of Compare with now.
use crate::studio::labels::StudioLabels;
use crate::studio::presence::set_bounds;
use crate::tokens::Tokens;
use crate::{a11y, theme};
use egui::accesskit::Role;
use egui::{Painter, Rect, Response, RichText, Sense, Shape, Stroke, StrokeKind, Ui};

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
        // Pairs are spaced apart; a swatch sits close to its own word.
        ui.spacing_mut().item_spacing.x = t.spacing.s4;
        let radius = t.radius.rounding_xs();
        let stroke = |colour| Stroke::new(h.swatch_stroke, colour);
        let pair = |ui: &mut Ui, text: &str, paint: &dyn Fn(&Painter, Rect)| {
            theme::row(ui, |ui| {
                ui.spacing_mut().item_spacing.x = t.spacing.s1_5;
                let (r, _) = ui.allocate_exact_size(h.swatch, Sense::hover());
                paint(ui.painter(), r);
                ui.label(
                    RichText::new(text)
                        .size(t.typography.caption)
                        .color(t.colors.muted_foreground),
                );
            });
        };
        pair(ui, &labels.compare_added, &|p, r| {
            dashed_swatch(p, r, stroke(h.added), h.swatch_dash, h.swatch_gap);
        });
        pair(ui, &labels.compare_changed, &|p, r| {
            p.rect_stroke(r, radius, stroke(h.changed), StrokeKind::Inside);
        });
        pair(ui, &labels.compare_removed, &|p, r| {
            p.rect_filled(r, radius, h.removed);
        });
    })
    .response;
    a11y::describe(&response, Role::Group, &labels.compare_legend);
    set_bounds(ui.ctx(), response.id, response.rect);
    response
}

/// A dashed outline just inside `rect`, in `stroke`.
fn dashed_swatch(painter: &Painter, rect: Rect, stroke: Stroke, dash: f32, gap: f32) {
    let r = rect.shrink(stroke.width / 2.0);
    let path = [
        r.left_top(),
        r.right_top(),
        r.right_bottom(),
        r.left_bottom(),
        r.left_top(),
    ];
    painter.extend(Shape::dashed_line(&path, stroke, dash, gap));
}
