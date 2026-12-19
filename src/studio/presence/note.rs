//! A teammate's state beside a field.
use crate::tokens::Tokens;
use egui::accesskit::Role;
use egui::{vec2, Color32, Response, Sense, Ui};

/// A teammate's state beside a field ("Afnan Khan is editing this too"): a
/// disc in their colour and one line of caption text, cut with "…" when it is
/// too long. Reports a `Role::Label` named `text`.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// let colour = t.studio.presence.slots[1];
/// let _ = tokito_ui::studio::presence_note(ui, &t, colour, "Afnan Khan is editing this too");
/// # });
/// ```
pub fn presence_note(ui: &mut Ui, t: &Tokens, colour: Color32, text: &str) -> Response {
    let dot = t.studio.presence.edit_dot;
    let height = t.typography.caption.max(dot) + t.spacing.s1_5 * 2.0;
    let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    crate::a11y::describe(&r, Role::Label, text);
    if ui.is_rect_visible(rect) {
        let rtl = crate::theme::is_rtl(ui.ctx());
        let rad = dot / 2.0;
        let (centre, x0, x1) = if rtl {
            let c = rect.right_center() - vec2(rad, 0.0);
            (c, rect.left(), c.x - rad - t.spacing.s1_5)
        } else {
            let c = rect.left_center() + vec2(rad, 0.0);
            (c, c.x + rad + t.spacing.s1_5, rect.right())
        };
        ui.painter().circle_filled(centre, rad, colour);
        let g = crate::theme::elided_weighted_galley(
            ui,
            text,
            t.typography.caption,
            t.typography.weight_regular,
            t.colors.muted_foreground,
            (x1 - x0).abs(),
        );
        let x = if rtl { x1 - g.size().x } else { x0 };
        let pos = egui::pos2(x, rect.center().y - g.size().y / 2.0);
        ui.painter().galley(pos, g, t.colors.muted_foreground);
    }
    r
}
