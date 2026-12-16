use crate::tokens::Tokens;
use crate::{icons, lerp_color};
use egui::{pos2, Color32, Pos2, Rect, Response, Sense, Stroke, TextStyle, Ui, Vec2};

/// A dashed "create new …" tile of fixed `size`.
///
/// Centred: a circular `+` mark over `label` (and optional `sublabel`). On
/// hover the dashed border eases toward the accent while the tile body stays
/// transparent.
pub fn new_tile(
    ui: &mut Ui,
    t: &Tokens,
    label: &str,
    sublabel: Option<&str>,
    size: Vec2,
) -> Response {
    let (rect, response) = ui.allocate_exact_size(crate::focus::target(t, size), Sense::click());
    crate::focus::ring(ui, &response);
    crate::a11y::describe(&response, egui::Role::Button, label);
    let hv = crate::motion::hover(ui, response.id, response.hovered());

    let border = lerp_color(t.colors.border_strong, t.colors.primary, hv);
    paint_dashed_rect(
        ui.painter(),
        rect.shrink(t.sizes.stroke),
        border,
        t.sizes.stroke_medium,
        t.spacing.s1_5,
        t.spacing.s1,
    );

    let center = rect.center();
    let circle_c = pos2(center.x, center.y - t.spacing.s3_5);
    ui.painter()
        .circle_filled(circle_c, t.spacing.s4_5, t.colors.primary_soft);
    ui.painter().text(
        circle_c,
        egui::Align2::CENTER_CENTER,
        icons::ph::PLUS,
        icons::font(t.sizes.icon_lg),
        t.colors.primary,
    );
    ui.painter().text(
        pos2(center.x, center.y + t.spacing.s4),
        egui::Align2::CENTER_CENTER,
        label,
        TextStyle::Body.resolve(ui.style()),
        t.colors.foreground,
    );
    if let Some(sub) = sublabel {
        ui.painter().text(
            pos2(
                center.x,
                center.y + t.spacing.s4 + t.typography.subtitle + t.sizes.stroke,
            ),
            egui::Align2::CENTER_CENTER,
            sub,
            TextStyle::Small.resolve(ui.style()),
            t.colors.muted_foreground,
        );
    }
    response
}

/// Paint a dashed rectangle outline (sharp corners).
fn paint_dashed_rect(
    painter: &egui::Painter,
    rect: Rect,
    color: Color32,
    thickness: f32,
    dash: f32,
    gap: f32,
) {
    let stroke = Stroke::new(thickness.max(0.1), color);
    let dash = dash.max(0.5);
    // Guard the loop step — a non-positive (dash + gap) would never advance.
    let step = (dash + gap).max(0.5);
    let edge = |a: Pos2, b: Pos2| {
        let total = (b - a).length();
        if total <= 0.0 {
            return;
        }
        let dir = (b - a) / total;
        let mut d = 0.0;
        while d < total {
            let s = a + dir * d;
            let e = a + dir * (d + dash).min(total);
            painter.line_segment([s, e], stroke);
            d += step;
        }
    };
    edge(rect.left_top(), rect.right_top());
    edge(rect.right_top(), rect.right_bottom());
    edge(rect.right_bottom(), rect.left_bottom());
    edge(rect.left_bottom(), rect.left_top());
}
