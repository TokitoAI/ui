use super::*;
use crate::lerp_color;
use crate::tokens::Tokens;
use egui::{pos2, vec2, Response, Sense, Stroke, Ui};

/// A metric with an optional supporting line and action.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// # use tokito_ui::components::*;
/// let t = tokito_ui::theme::tokens(ui.ctx());
/// stat_tile_with(ui, &t, "stock", StatTile::new("Stock", "82").description("Available"));
/// # });
/// ```
#[must_use]
#[non_exhaustive]
pub struct StatTile<'a> {
    caption: &'a str,
    value: &'a str,
    highlighted: bool,
    clickable: bool,
    width: f32,
    density: DataDensity,
    description: &'a str,
}
impl<'a> StatTile<'a> {
    pub fn new(caption: &'a str, value: &'a str) -> Self {
        Self {
            caption,
            value,
            highlighted: false,
            clickable: false,
            width: f32::INFINITY,
            density: DataDensity::Default,
            description: "",
        }
    }
    setters!(
        highlighted: bool,
        clickable: bool,
        width: f32,
        density: DataDensity,
        description: &'a str,
    );
}

/// A small caption-over-value tile (`caption` muted, `value` in primary
/// ink), `width` wide — one tier in a row of price breaks, one figure in a
/// stat strip. `highlighted` marks the one in use with an accent wash and
/// border.
///
/// `clickable` makes it a button (a price-break tier that jumps to that
/// quantity): it senses clicks, eases a hover wash and border in, darkens
/// while pressed and shows a pointing-hand cursor. A plain figure passes
/// `false` and stays inert — no hover state that promises an action.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// # use tokito_ui::{components::*, icons::ph};
/// let t = tokito_ui::theme::tokens(ui.ctx());
/// stat_tile(ui,&t,"Orders","42",true,t.sizes.panel_width,false);
/// # });
/// ```
pub fn stat_tile(
    ui: &mut Ui,
    t: &Tokens,
    caption: &str,
    value: &str,
    highlighted: bool,
    width: f32,
    clickable: bool,
) -> Response {
    stat_tile_with(
        ui,
        t,
        ui.next_auto_id(),
        StatTile::new(caption, value)
            .width(width)
            .highlighted(highlighted)
            .clickable(clickable),
    )
}
/// Render a keyed metric. See [`StatTile`] for an example.
pub fn stat_tile_with(
    ui: &mut Ui,
    t: &Tokens,
    id: impl std::hash::Hash + std::fmt::Debug,
    opts: StatTile<'_>,
) -> Response {
    let StatTile {
        caption,
        value,
        highlighted,
        clickable,
        width,
        density,
        description,
    } = opts;
    let width = width.min(ui.available_width()).max(t.sizes.target_size);
    let pad = density.pad(t);
    let cap = elided(
        ui,
        caption,
        egui::FontId::proportional(t.typography.detail),
        t.colors.subtle_foreground,
        width - pad * 2.0,
    );
    let val = elided(
        ui,
        value,
        egui::FontId::proportional(t.typography.label),
        t.colors.foreground,
        width - pad * 2.0,
    );
    let detail = (!description.is_empty()).then(|| {
        elided(
            ui,
            description,
            egui::FontId::proportional(t.typography.small),
            t.colors.muted_foreground,
            width - pad * 2.0,
        )
    });
    let h = pad * 2.0
        + cap.size().y
        + t.spacing.half
        + val.size().y
        + detail.as_ref().map_or(0., |d| d.size().y + t.spacing.half);
    let sense = if clickable {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, _) = ui.allocate_exact_size(crate::focus::target(t, vec2(width, h)), Sense::hover());
    let response = ui.interact(rect, ui.make_persistent_id(id), sense);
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
    let truncated = cap.elided || val.elided || detail.as_ref().is_some_and(|d| d.elided);
    let mut y = rect.top() + pad;
    for galley in [Some(cap), Some(val), detail].into_iter().flatten() {
        let x = if crate::theme::is_rtl(ui.ctx()) {
            rect.right() - pad - galley.size().x
        } else {
            rect.left() + pad
        };
        let step = galley.size().y + t.spacing.half;
        ui.painter_at(rect)
            .galley(pos2(x, y), galley, t.colors.foreground);
        y += step;
    }
    crate::a11y::node(&response, |n| {
        if !description.is_empty() {
            n.set_description(description);
        }
    });
    if truncated {
        response.on_hover_text(format!("{caption} {value} {description}"))
    } else {
        response
    }
}
