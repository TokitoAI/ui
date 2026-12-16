use crate::theme::weighted_galley;
use crate::Tokens;
use egui::{vec2, CornerRadius, Response, Sense, Stroke, StrokeKind, Ui};

/// A neutral, round pill (22 tall): `row_hover` fill, 1 px `border`, 12 / 500
/// in `text_2`. For a plan or a status ("Free plan"); [`badge`](crate::components::badge)
/// stays for counts.
pub fn pill(ui: &mut Ui, t: &Tokens, text: &str) -> Response {
    let g = weighted_galley(
        ui,
        text,
        t.typography.small,
        t.typography.weight_medium,
        t.colors.subtle_foreground,
    );
    let (rect, response) = ui.allocate_exact_size(
        vec2(
            g.size().x + t.sizes.icon_button,
            t.spacing.s5 - t.spacing.half,
        ),
        Sense::hover(),
    );
    response.widget_info(|| crate::a11y::labelled(egui::Role::Label, true, text));
    ui.painter().rect_filled(
        rect,
        CornerRadius::same((t.radius.md - t.sizes.stroke) as u8),
        t.colors.row_hover,
    );
    ui.painter().rect_stroke(
        rect.shrink(t.sizes.stroke * 0.5),
        CornerRadius::same((t.radius.md - t.sizes.stroke) as u8),
        Stroke::new(t.sizes.stroke, t.colors.border),
        StrokeKind::Outside,
    );
    ui.painter().galley(
        rect.center() - g.size() / 2.0,
        g,
        t.colors.subtle_foreground,
    );
    response
}
