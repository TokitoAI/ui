//! The "or" rule between sign-in options.
use crate::Tokens;
use egui::{vec2, Align2, Sense, Stroke, Ui};

/// A thin rule with `label` ("or") centred in a fixed gap, `width` points wide.
///
/// The gap is `sizes.control_md` and the rule is `border` coloured. The row
/// is decorative: it has no sense and reports no accessible node.
///
/// ```
/// # use tokito_ui::{studio::or_divider, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// or_divider(ui, &t, "or", 280.0);
/// # });
/// ```
pub fn or_divider(ui: &mut Ui, t: &Tokens, label: &str, width: f32) {
    let gap = t.sizes.control_md;
    let (rect, _) = ui.allocate_exact_size(vec2(width, t.typography.lead), Sense::hover());
    let painter = ui.painter();
    let y = rect.center().y;
    let seg = (width - gap) / 2.0;
    painter.hline(
        rect.left()..=(rect.left() + seg),
        y,
        Stroke::new(t.sizes.stroke, t.colors.surface_edge()),
    );
    painter.hline(
        (rect.right() - seg)..=rect.right(),
        y,
        Stroke::new(t.sizes.stroke, t.colors.surface_edge()),
    );
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        egui::FontId::proportional(t.typography.caption),
        t.colors.muted_foreground,
    );
}
