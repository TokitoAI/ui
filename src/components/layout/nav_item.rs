use crate::tokens::Tokens;
use crate::{icons, lerp_color};
use egui::{pos2, vec2, Color32, Response, Sense, Ui};

/// A vertical-navigation row — a full-width clickable item, 30 pt tall.
///
/// For sidebars: a settings dialog's section list, a wizard's steps. Selection
/// is *quiet*: a `row_selected` fill and a `text` label at weight 500, not a
/// saturated accent pill. Hover is `row_hover`. Returns its [`Response`].
/// With a leading icon, use [`nav_item_icon`].
pub fn nav_item(ui: &mut Ui, t: &Tokens, label: &str, selected: bool) -> Response {
    nav_item_inner(ui, t, None, label, selected, None)
}

/// A [`nav_item`] with a leading 15 pt Phosphor glyph (`glyph`, an
/// [`icons::ph`] constant) in `text_3` (`text_2` when selected).
pub fn nav_item_icon(
    ui: &mut Ui,
    t: &Tokens,
    glyph: &str,
    label: &str,
    selected: bool,
) -> Response {
    nav_item_inner(ui, t, Some(glyph), label, selected, None)
}

/// A [`nav_item_icon`] with a 6 pt status dot at its right edge, in `dot`
/// (`danger` for a failed payment on "Plan & billing"). The dot is the whole
/// signal here; the page it opens says what is wrong.
pub fn nav_item_icon_dot(
    ui: &mut Ui,
    t: &Tokens,
    glyph: &str,
    label: &str,
    selected: bool,
    dot: Option<Color32>,
) -> Response {
    nav_item_inner(ui, t, Some(glyph), label, selected, dot)
}

fn nav_item_inner(
    ui: &mut Ui,
    t: &Tokens,
    glyph: Option<&str>,
    label: &str,
    selected: bool,
    dot: Option<Color32>,
) -> Response {
    let (rect, response) = ui.allocate_exact_size(
        crate::focus::target(t, vec2(ui.available_width(), t.sizes.control_sm)),
        Sense::click(),
    );
    crate::focus::ring(ui, &response);
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::Role::Button, ui.is_enabled(), selected, label)
    });
    let hv = crate::motion::hover(ui, response.id, response.hovered());
    let bg = if selected {
        t.colors.row_selected
    } else {
        t.colors.row_hover.gamma_multiply(hv)
    };
    if bg.a() > 0 {
        ui.painter().rect_filled(rect, t.radius.rounding_sm(), bg);
    }
    let mut x = rect.left() + t.spacing.s2;
    if let Some(glyph) = glyph {
        ui.painter().text(
            pos2(x + t.typography.lead * 0.5, rect.center().y),
            egui::Align2::CENTER_CENTER,
            glyph,
            icons::font(t.typography.lead),
            if selected {
                t.colors.subtle_foreground
            } else {
                t.colors.muted_foreground
            },
        );
        x += t.typography.lead + (t.spacing.s2 + t.sizes.stroke);
    }
    let (w, ink) = if selected {
        (t.typography.weight_medium, t.colors.foreground)
    } else {
        (
            t.typography.weight_regular,
            lerp_color(t.colors.subtle_foreground, t.colors.foreground, hv),
        )
    };
    let g = crate::theme::weighted_galley(ui, label, t.typography.label, w, ink);
    ui.painter()
        .galley(pos2(x, rect.center().y - g.size().y / 2.0), g, ink);
    if let Some(dot) = dot {
        ui.painter().circle_filled(
            pos2(
                rect.right() - t.spacing.s2 - (t.spacing.s1 - t.sizes.stroke),
                rect.center().y,
            ),
            t.spacing.s1 - t.sizes.stroke,
            dot,
        );
    }
    if response.hovered() && !selected {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response
}
