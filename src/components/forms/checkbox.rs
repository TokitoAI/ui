use crate::lerp_color;
use crate::tokens::Tokens;
use egui::{pos2, vec2, Rect, Response, Sense, Stroke, TextStyle, Ui, Vec2};

/// A square checkbox with a `label` and an optional `description` line beneath.
///
/// Clicking anywhere on the row flips `*value`; the box eases an animated tick
/// in. `description` is muted helper text under the label. Returns the row's
/// [`Response`] — test `.changed()` to react to a flip. Use this (not
/// [`toggle`](crate::components::toggle)(crate::components::toggle)) when the control is one of several settings in a form; reach
/// for [`toggle`](crate::components::toggle)(crate::components::toggle) for a single prominent on/off switch.
pub fn checkbox(
    ui: &mut Ui,
    t: &Tokens,
    value: &mut bool,
    label: &str,
    description: Option<&str>,
) -> Response {
    let box_side = t.sizes.icon_button;
    let gap = t.spacing.s2_5;
    let label_galley = ui.painter().layout_no_wrap(
        label.to_owned(),
        TextStyle::Body.resolve(ui.style()),
        t.colors.foreground,
    );
    let desc_galley = description.map(|d| {
        ui.painter().layout_no_wrap(
            d.to_owned(),
            TextStyle::Small.resolve(ui.style()),
            t.colors.muted_foreground,
        )
    });
    let label_h = label_galley.size().y;
    let text_w = label_galley
        .size()
        .x
        .max(desc_galley.as_ref().map_or(0.0, |g| g.size().x));
    let text_h = label_h
        + desc_galley
            .as_ref()
            .map_or(0.0, |g| (t.spacing.s1 - t.sizes.stroke) + g.size().y);
    let row_h = box_side.max(text_h);

    let (rect, mut response) = ui.allocate_exact_size(
        crate::focus::target(t, vec2(box_side + gap + text_w, row_h)),
        Sense::click(),
    );
    crate::focus::ring(ui, &response);
    if response.clicked() {
        *value = !*value;
        response.mark_changed();
    }
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    crate::a11y::describe(&response, egui::Role::CheckBox, label);
    crate::a11y::checked(&response, *value);
    let on = crate::motion::animate(ui.ctx(), response.id, *value, t.motion.fast);
    let hv = crate::motion::hover(ui, response.id.with("hover"), response.hovered());

    let box_rect = Rect::from_min_size(
        pos2(rect.left(), rect.center().y - box_side / 2.0),
        Vec2::splat(box_side),
    );
    // A checkbox box reads as a square — `radius_sm` on an 18 px box looks
    // like a circle, so use the tighter `radius_xs`.
    ui.painter().rect_filled(
        box_rect,
        t.radius.rounding_xs(),
        lerp_color(t.colors.card, t.colors.primary, on),
    );
    let border = lerp_color(
        lerp_color(t.colors.border, t.colors.border_strong, hv),
        t.colors.primary,
        on,
    );
    ui.painter().rect_stroke(
        box_rect.shrink(t.sizes.stroke * 0.5),
        t.radius.rounding_xs(),
        Stroke::new(t.sizes.stroke, border),
        egui::StrokeKind::Outside,
    );
    if on > 0.01 {
        let c = box_rect.center();
        let stroke = Stroke::new(
            t.sizes.stroke_heavy,
            t.colors.primary_foreground.gamma_multiply(on),
        );
        ui.painter().line_segment(
            [
                pos2(c.x - box_side * 0.24, c.y + box_side * 0.02),
                pos2(c.x - box_side * 0.04, c.y + box_side * 0.20),
            ],
            stroke,
        );
        ui.painter().line_segment(
            [
                pos2(c.x - box_side * 0.04, c.y + box_side * 0.20),
                pos2(c.x + box_side * 0.26, c.y - box_side * 0.18),
            ],
            stroke,
        );
    }

    let text_x = rect.left() + box_side + gap;
    let text_top = rect.top() + (row_h - text_h) / 2.0;
    ui.painter()
        .galley(pos2(text_x, text_top), label_galley, t.colors.foreground);
    if let Some(g) = desc_galley {
        ui.painter().galley(
            pos2(text_x, text_top + label_h + (t.spacing.s1 - t.sizes.stroke)),
            g,
            t.colors.muted_foreground,
        );
    }
    response
}
