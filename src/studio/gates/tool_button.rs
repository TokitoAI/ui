use crate::lerp_color;
use crate::tokens::Tokens;
use egui::{Color32, Rect, Response, Sense, Stroke, Ui, Vec2};

/// A square, toggleable CAD-tool-rail button.
///
/// Used for the left-side tool rail in a schematic / PCB editor (select,
/// wire, label, bus, etc.). `side` is the width and height; `selected` paints
/// the active state (accent border + soft accent fill); `tooltip` shows on
/// hover.
///
/// `paint_icon` is invoked with the button's `Painter`, the inner `Rect`, and
/// the current ink colour — the caller decides what symbol to draw (Phosphor
/// glyph, hand-drawn schematic strokes, an image, whatever). For the common
/// Phosphor case, use [`paint_phosphor_glyph`](crate::components::paint_phosphor_glyph) as the closure.
///
/// Hover eases an underlay fill in; the ink is `primary` when selected,
/// `text` otherwise (interpolated with `text_2` on hover).
pub fn cad_tool_button<F>(
    ui: &mut Ui,
    t: &Tokens,
    side: f32,
    selected: bool,
    tooltip: &str,
    paint_icon: F,
) -> Response
where
    F: FnOnce(&egui::Painter, Rect, Color32),
{
    let (rect, mut response) =
        ui.allocate_exact_size(crate::focus::target(t, Vec2::splat(side)), Sense::click());
    crate::focus::ring(ui, &response);
    crate::a11y::describe(
        &response,
        egui::Role::Button,
        if tooltip.is_empty() { "Tool" } else { tooltip },
    );
    crate::a11y::checked(&response, selected);

    let factor = crate::motion::hover(ui, response.id, response.hovered());
    let painter = ui.painter();

    let (fill, stroke) = if selected {
        let stroke = Stroke::new(t.sizes.stroke_active, t.colors.primary);
        let fill = lerp_color(t.colors.primary_soft, t.colors.row_selected, factor);
        (fill, stroke)
    } else {
        let fill = lerp_color(t.colors.card, t.colors.card_hover, factor);
        let stroke_color = lerp_color(t.colors.border, t.colors.border_strong, factor);
        let stroke = Stroke::new(t.sizes.stroke, stroke_color);
        (fill, stroke)
    };

    painter.rect_filled(rect, t.radius.rounding_sm(), fill);
    painter.rect_stroke(
        rect,
        t.radius.rounding_sm(),
        stroke,
        egui::StrokeKind::Outside,
    );

    let ink = if selected {
        t.colors.primary
    } else {
        lerp_color(t.colors.subtle_foreground, t.colors.foreground, factor)
    };
    paint_icon(painter, rect, ink);

    if !tooltip.is_empty() {
        response = response.on_hover_text(tooltip);
    }
    response
}
