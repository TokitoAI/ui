//! A dashed "create new" tile.
//!
//! [`new_tile`] draws a clickable tile with a plus mark and a label, for the
//! slot that starts a new item in a grid of cards, such as "New project" next to
//! the existing ones.

use crate::tokens::Tokens;
use crate::{icons, lerp_color};
use egui::{pos2, Color32, Pos2, Rect, Response, Sense, Stroke, TextStyle, Ui, Vec2};

/// A dashed "create new …" tile of fixed `size`.
///
/// Centred: a circular `+` mark over `label` (and optional `sublabel`). On
/// hover the dashed border eases toward the primary accent while the tile body
/// stays transparent.
///
/// # Keyboard
///
/// An enabled tile is a Tab stop with a focus ring, and Enter or Space counts as a
/// click on the returned response.
///
/// # Accessibility
///
/// The tile is a `Role::Button` named "label, sublabel" (or the label alone). A
/// disabled tile is reported disabled.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// let resp = tokito_ui::components::new_tile(
///     ui,
///     &t,
///     "New project",
///     Some("Blank schematic"),
///     egui::vec2(200.0, 120.0),
/// );
/// let _ = resp.clicked();
/// # });
/// ```
pub fn new_tile(
    ui: &mut Ui,
    t: &Tokens,
    label: &str,
    sublabel: Option<&str>,
    size: Vec2,
) -> Response {
    let enabled = ui.is_enabled();
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(crate::focus::target(t, size), sense);
    crate::focus::ring(ui, &response);
    let accessible = match sublabel {
        Some(sub) if !sub.is_empty() => format!("{label}, {sub}"),
        _ => label.to_owned(),
    };
    crate::a11y::describe(&response, egui::Role::Button, &accessible);
    if !enabled {
        crate::a11y::disabled(&response);
    }
    let hv = if enabled {
        crate::motion::hover(ui, response.id, response.hovered())
    } else {
        0.0
    };
    if enabled && response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }

    let border = if enabled {
        lerp_color(t.colors.border_strong, t.colors.primary, hv)
    } else {
        t.colors.border.gamma_multiply(t.opacity.disabled)
    };
    paint_dashed_rect(
        ui.painter(),
        rect.shrink(t.sizes.stroke),
        border,
        t.sizes.stroke_medium,
        t.spacing.s1_5,
        t.spacing.s1,
    );

    let circle_fill = if enabled {
        t.colors.primary_soft
    } else {
        t.colors.muted.gamma_multiply(t.opacity.disabled)
    };
    let glyph_ink = if enabled {
        t.colors.primary
    } else {
        t.colors.disabled_foreground
    };
    let label_ink = if enabled {
        t.colors.foreground
    } else {
        t.colors.disabled_foreground
    };
    let sub_ink = if enabled {
        t.colors.muted_foreground
    } else {
        t.colors.disabled_foreground
    };

    let label_galley = ui.painter().layout_no_wrap(
        label.to_owned(),
        TextStyle::Body.resolve(ui.style()),
        label_ink,
    );
    let sub_galley = sublabel.map(|sub| {
        ui.painter().layout_no_wrap(
            sub.to_owned(),
            TextStyle::Small.resolve(ui.style()),
            sub_ink,
        )
    });

    let circle_r = t.spacing.s4_5;
    let total_h = circle_r * 2.0
        + t.spacing.s2_5
        + label_galley.size().y
        + sub_galley
            .as_ref()
            .map_or(0.0, |g| t.spacing.s1 + g.size().y);
    let mut y = rect.center().y - total_h * 0.5;
    let circle_c = pos2(rect.center().x, y + circle_r);
    ui.painter().circle_filled(circle_c, circle_r, circle_fill);
    ui.painter().text(
        circle_c,
        egui::Align2::CENTER_CENTER,
        icons::ph::PLUS,
        icons::font(t.sizes.icon_lg),
        glyph_ink,
    );
    y += circle_r * 2.0 + t.spacing.s2_5;
    ui.painter().galley(
        pos2(rect.center().x - label_galley.size().x * 0.5, y),
        label_galley.clone(),
        label_ink,
    );
    if let Some(sub_g) = sub_galley {
        y += label_galley.size().y + t.spacing.s1;
        ui.painter().galley(
            pos2(rect.center().x - sub_g.size().x * 0.5, y),
            sub_g,
            sub_ink,
        );
    }
    response
}

/// Paint a dashed rectangle outline (sharp corners).
pub(super) fn paint_dashed_rect(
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
