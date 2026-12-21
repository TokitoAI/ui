//! The full-width button inside a plan option.
use super::*;
use crate::components::{button_visuals, paint_button_chrome, paint_spinner, ButtonKind};

use crate::Tokens;
use egui::{pos2, vec2, Response, Sense, Ui};

/// A full-width Md (34) button with disabled and busy looks.
pub(super) fn plan_button(ui: &mut Ui, t: &Tokens, b: PlanButton<'_>, w: f32) -> Response {
    let live = b.enabled && !b.busy;
    let sense = if live { Sense::click() } else { Sense::hover() };
    let (rect, response) =
        ui.allocate_exact_size(crate::focus::target(t, vec2(w, t.sizes.control_md)), sense);
    crate::focus::ring(ui, &response);
    response.widget_info(|| crate::a11y::labelled(egui::Role::Button, live, b.label));
    let hv = crate::motion::hover(ui, response.id, live && response.hovered());
    let (fill, ink, border) = if b.enabled {
        button_visuals(t, b.kind, hv)
    } else {
        (t.colors.card_hover, t.colors.muted_foreground, None)
    };
    paint_button_chrome(ui, rect, t, fill, border);
    let wgt = if !matches!(b.kind, ButtonKind::Primary | ButtonKind::Danger) || !b.enabled {
        t.typography.weight_medium
    } else {
        t.typography.weight_semibold
    };
    let g = crate::theme::elided_weighted_galley(
        ui,
        b.label,
        t.typography.label,
        wgt,
        ink,
        w - t.spacing.s5,
    );
    let spin_w = if b.busy {
        t.spacing.s3_5 + (t.spacing.s2 - t.sizes.stroke)
    } else {
        0.0
    };
    let x = rect.center().x - (g.size().x + spin_w) / 2.0;
    if b.busy {
        paint_spinner(
            ui,
            t,
            pos2(x + (t.spacing.s2 - t.sizes.stroke), rect.center().y),
            t.spacing.s3_5,
            ink,
        );
    }
    ui.painter()
        .galley(pos2(x + spin_w, rect.center().y - g.size().y / 2.0), g, ink);
    if live && response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response
}
