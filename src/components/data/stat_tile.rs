use super::*;
use crate::lerp_color;
use crate::tokens::Tokens;
use egui::{pos2, vec2, Response, Sense, Stroke, Ui};

/// A small caption-over-value tile (`caption` muted, `value` in primary
/// ink), `width` wide — one tier in a row of price breaks, one figure in a
/// stat strip. `highlighted` marks the one in use with an accent wash and
/// border.
///
/// `clickable` makes it a button (a price-break tier that jumps to that
/// quantity): it senses clicks, eases a hover wash and border in, darkens
/// while pressed and shows a pointing-hand cursor. A plain figure passes
/// `false` and stays inert — no hover state that promises an action.
pub fn stat_tile(
    ui: &mut Ui,
    t: &Tokens,
    caption: &str,
    value: &str,
    highlighted: bool,
    width: f32,
    clickable: bool,
) -> Response {
    let cap = elided(
        ui,
        caption,
        egui::FontId::proportional(t.typography.detail),
        t.colors.subtle_foreground,
        width - t.spacing.s4_5,
    );
    let val = elided(
        ui,
        value,
        egui::FontId::proportional(t.typography.label),
        t.colors.foreground,
        width - t.spacing.s4_5,
    );
    let h = t.spacing.s2_5 + cap.size().y + t.spacing.half + val.size().y + t.spacing.s2_5;
    let sense = if clickable {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(crate::focus::target(t, vec2(width, h)), sense);
    crate::focus::ring(ui, &response);
    crate::a11y::describe(
        &response,
        if clickable {
            egui::Role::Button
        } else {
            egui::Role::Label
        },
        &format!("{caption} {value}"),
    );
    let (hv, pressed) = if clickable {
        if response.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        (
            crate::motion::hover(ui, response.id, response.hovered()),
            response.is_pointer_button_down_on(),
        )
    } else {
        (0.0, false)
    };
    let (mut fill, border) = if highlighted {
        (
            lerp_color(
                t.colors.primary_soft.gamma_multiply(t.opacity.selection),
                t.colors.primary_soft,
                hv,
            ),
            Some(t.colors.primary.gamma_multiply(egui::lerp(
                t.opacity.stat_border..=t.opacity.stat_border_hover,
                hv,
            ))),
        )
    } else if hv > 0.001 {
        (
            lerp_color(t.colors.card, t.colors.card_hover, hv),
            Some(t.colors.border.gamma_multiply(hv)),
        )
    } else {
        (t.colors.card, None)
    };
    if pressed {
        fill = lerp_color(fill, t.colors.background, t.opacity.stat_dim);
    }
    ui.painter().rect_filled(rect, t.radius.rounding_sm(), fill);
    if let Some(b) = border {
        ui.painter().rect_stroke(
            rect.shrink(t.sizes.stroke * 0.5),
            t.radius.rounding_sm(),
            Stroke::new(t.sizes.stroke, b),
            egui::StrokeKind::Inside,
        );
    }
    let cap_h = cap.size().y;
    ui.painter().galley(
        pos2(rect.left() + t.spacing.s2_5, rect.top() + t.spacing.s2_5),
        cap,
        t.colors.subtle_foreground,
    );
    ui.painter().galley(
        pos2(
            rect.left() + t.spacing.s2_5,
            rect.top() + t.spacing.s2_5 + cap_h + t.spacing.half,
        ),
        val,
        t.colors.foreground,
    );
    response
}
