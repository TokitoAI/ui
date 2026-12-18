//! The understated text link that sits beside a button.
use crate::theme::weighted_galley;
use crate::{lerp_color, Tokens};
use egui::{pos2, vec2, Color32, Response, Sense, Stroke, Ui};

/// A quiet text link: 12.5 in `subtle_foreground` with a `border_strong` underline 3 pt
/// below the baseline; `foreground` on hover. Beside a button in a row or a gate
/// ("Reopen checkout", "See usage"), where an accent [`link`](crate::components::link)
/// would compete with the button.
///
/// ```
/// # use tokito_ui::{studio::quiet_link, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// if quiet_link(ui, &t, "See usage").clicked() {
///     // Show the usage page.
/// }
/// # });
/// ```
///
/// # Keyboard
///
/// The link senses clicks: it takes Tab focus, draws the focus ring, and a
/// focused link is activated like any egui click target (Enter or Space).
///
/// # Accessibility
///
/// Reported as an [`egui::Role::Link`] named by `label`.
pub fn quiet_link(ui: &mut Ui, t: &Tokens, label: &str) -> Response {
    let g = weighted_galley(
        ui,
        label,
        t.typography.compact,
        t.typography.weight_regular,
        Color32::PLACEHOLDER,
    );
    let (rect, response) = ui.allocate_exact_size(
        crate::focus::target(t, g.size() + vec2(0.0, t.spacing.half)),
        Sense::click(),
    );
    crate::focus::ring(ui, &response);
    response.widget_info(|| crate::a11y::labelled(egui::Role::Link, true, label));
    let hv = crate::motion::hover(ui, response.id, response.hovered());
    let ink = lerp_color(t.colors.subtle_foreground, t.colors.foreground, hv);
    // The text and its underline sit in the middle of the target.
    let pos = pos2(rect.left(), rect.center().y - g.size().y / 2.0);
    let base =
        pos.y + g.rows.first().map_or(g.size().y, |r| r.row.height()) - t.typography.compact * 0.24;
    let text_w = g.size().x;
    ui.painter().galley(pos, g, ink);
    ui.painter().hline(
        rect.left()..=(rect.left() + text_w),
        (base + (t.spacing.s1 - t.sizes.stroke)).round() + 0.5,
        Stroke::new(
            t.sizes.stroke,
            lerp_color(t.colors.border_strong, t.colors.subtle_foreground, hv),
        ),
    );
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response
}
