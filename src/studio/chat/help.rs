//! The floating help button.

use crate::lerp_color;
use crate::tokens::Tokens;
use egui::{Response, Sense, Stroke, Ui, Vec2};

/// Draw the circular `?` button that opens a help overlay, and return its
/// [`Response`]. Test `clicked()` on it to open your overlay.
///
/// Render this in an [`egui::Area`] anchored to a corner of the surface, or
/// use [`floating_help_button_anchored`] to do that for you; the function
/// itself only paints the button.
///
/// # Keyboard
///
/// The button takes Tab focus, shows a focus ring, and Enter or Space clicks
/// it.
///
/// # Accessibility
///
/// A `Role::Button` named by [`StudioLabels::help`](crate::studio::StudioLabels)
/// ("Help"); the same text is its hover tooltip.
///
/// ```
/// # use tokito_ui::{studio::floating_help_button, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// let mut open = false;
/// if floating_help_button(ui, &t).clicked() {
///     open = true;
/// }
/// assert!(!open);
/// # });
/// ```
pub fn floating_help_button(ui: &mut Ui, t: &Tokens) -> Response {
    let side = t.spacing.s6;
    let (rect, response) =
        ui.allocate_exact_size(crate::focus::target(t, Vec2::splat(side)), Sense::click());
    crate::focus::ring_circle(ui, &response, rect.center(), side * 0.5);
    let help = crate::studio::labels::StudioLabels::get(ui.ctx())
        .help
        .clone();
    crate::a11y::describe(&response, egui::Role::Button, &help);
    let hv = crate::motion::hover(ui, response.id, response.hovered());
    let fill = lerp_color(t.colors.card, t.colors.card_hover, hv);
    let border = lerp_color(t.colors.border, t.colors.border_strong, hv);
    ui.painter().circle_filled(rect.center(), side * 0.5, fill);
    ui.painter().circle_stroke(
        rect.center(),
        side * 0.5 - 0.5,
        Stroke::new(t.sizes.stroke, border),
    );
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        crate::icons::ph::QUESTION,
        crate::icons::font(t.typography.body),
        t.colors.subtle_foreground,
    );
    response.on_hover_text(&help)
}

/// Show the help button anchored to the bottom end corner of the screen (the
/// bottom right, mirrored under right-to-left), in its own foreground layer.
/// It is page chrome, so it stays below modals and a dialog leaves it inert.
///
/// ```
/// # let t = tokito_ui::Tokens::dark();
/// egui::__run_test_ctx(|ctx| {
///     let help = tokito_ui::studio::floating_help_button_anchored(ctx, &t, "help");
///     assert!(!help.clicked());
/// });
/// ```
pub fn floating_help_button_anchored(
    ctx: &egui::Context,
    t: &Tokens,
    id_salt: impl std::hash::Hash + std::fmt::Debug,
) -> Response {
    let offset = t.studio.kit.help_offset;
    let (anchor, sign) = if crate::theme::is_rtl(ctx) {
        (egui::Align2::LEFT_BOTTOM, 1.0)
    } else {
        (egui::Align2::RIGHT_BOTTOM, -1.0)
    };
    egui::Area::new(egui::Id::NULL.with(id_salt))
        .order(crate::tokens::Layers::OVERLAY)
        .anchor(anchor, egui::vec2(sign * offset, -offset))
        .show(ctx, |ui| floating_help_button(ui, t))
        .inner
}
