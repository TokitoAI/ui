//! A small metric tile: a caption over one value, optionally with a supporting line.
//!
//! Use [`stat_tile`] for a quick figure in a strip, or [`stat_tile_with`] and
//! [`StatTile`] when the tile needs a description, a density or a stable id.
use super::*;
use crate::lerp_color;
use crate::tokens::Tokens;
use egui::{pos2, vec2, Response, Sense, Stroke, Ui};

/// The options of one metric tile: a caption, a value and an optional supporting
/// line and action. Pass it to [`stat_tile_with`].
///
/// ```
/// # use tokito_ui::{components::*, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// let tile = StatTile::new("Stock", "82")
///     .description("Available")
///     .highlighted(true);
/// stat_tile_with(ui, &t, "stock", tile);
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
    /// Create a tile with a subtle `caption` above a `value`. Defaults: not
    /// highlighted, not clickable, as wide as the space available, default
    /// density and no description.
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
        /// Set whether the tile is marked as the one in use, with an accent wash and border. Default: `false`.
        highlighted: bool,
        /// Set whether the tile is a button: it senses clicks, shows a hover wash and a pointing-hand cursor and darkens while pressed. Default: `false`.
        clickable: bool,
        /// Set the tile width in points. It is capped at the space available and never goes below the minimum target size. Default: all the space available.
        width: f32,
        /// Set the padding inside the tile. Default: [`DataDensity::Default`].
        density: DataDensity,
        /// Set a supporting line under the value, also exposed as the accessible description. Empty shows none. Default: empty.
        description: &'a str,
    );
}

/// A small caption-over-value tile (`caption` in the subtle foreground colour,
/// `value` in the foreground colour), `width` wide: one tier in a row of price
/// breaks, one figure in a stat strip. `highlighted` marks the one in use with
/// an accent wash and border.
///
/// `clickable` makes it a button (a price-break tier that jumps to that
/// quantity): it senses clicks, eases a hover wash and border in, darkens
/// while pressed and shows a pointing-hand cursor. A plain figure passes
/// `false` and stays inert, with no hover state that promises an action.
///
/// # Accessibility
///
/// A plain tile has the `Label` role and a clickable one the `Button` role, which
/// Tab can reach and Enter or Space can press. The accessible name is the caption
/// and the value joined by a space.
///
/// ```
/// # use tokito_ui::{components::*, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// let r = stat_tile(ui, &t, "Orders", "42", true, t.sizes.panel_width, false);
/// assert!(!r.clicked());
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
/// Draw a metric tile from [`StatTile`] options and return its response.
///
/// `id` keys the tile's hover animation and click state; use a stable value when
/// several tiles share a row. A tile whose text does not fit is elided and shows
/// the full caption, value and description as a hover tooltip.
///
/// ```
/// # use tokito_ui::{components::*, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// let r = stat_tile_with(
///     ui,
///     &t,
///     "revenue",
///     StatTile::new("Revenue", "$1.2M").clickable(true).description("Last 30 days"),
/// );
/// if r.clicked() {
///     // Open the revenue report.
/// }
/// # });
/// ```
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
    let pad = match density {
        DataDensity::Compact => t.spacing.s3,
        DataDensity::Default => t.spacing.s4,
        DataDensity::Comfortable => t.spacing.s5,
    };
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
        egui::FontId::proportional(t.typography.title),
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
    let (mut fill, wash, border) = if highlighted {
        (
            t.colors.card,
            Some(lerp_color(
                t.colors.primary_soft.gamma_multiply(t.opacity.selection),
                t.colors.primary_soft,
                hv,
            )),
            Some(t.colors.primary.gamma_multiply(egui::lerp(
                t.opacity.stat_border..=t.opacity.stat_border_hover,
                hv,
            ))),
        )
    } else if hv > 0.001 {
        (
            lerp_color(t.colors.card, t.colors.card_hover, hv),
            None,
            Some(t.colors.border.gamma_multiply(hv)),
        )
    } else {
        (t.colors.card, None, None)
    };
    if pressed {
        fill = lerp_color(fill, t.colors.background, t.opacity.stat_dim);
    }
    ui.painter().rect_filled(rect, t.radius.rounding_md(), fill);
    if let Some(wash) = wash {
        ui.painter().rect_filled(rect, t.radius.rounding_md(), wash);
    }
    if let Some(b) = border {
        ui.painter().rect_stroke(
            rect,
            t.radius.rounding_md(),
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
