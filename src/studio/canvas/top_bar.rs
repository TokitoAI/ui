//! A slim bar across the top of a canvas for a mode the canvas is in.
use crate::components::toolbar_labeled;
use crate::tokens::Tokens;
use egui::{pos2, Frame, Margin, Response, Stroke, Ui};
use std::hash::Hash;

/// A slim full-width bar across the top of a canvas, for a mode the canvas is
/// in: viewing an old version, or showing changes since you were away. A mode
/// bar, not a callout: problems use `banner`. It is
/// `studio.canvas_top_bar_height` (36 pt) tall on the `card` fill with a
/// `border` line along its bottom edge, inside the bar, and lays out like
/// [`toolbar_labeled`]: `leading` from the start edge, Tab first, `trailing`
/// against the end edge. It is a `Toolbar` named `accessible_label`.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// let _ = tokito_ui::studio::canvas_top_bar(
///     ui,
///     &t,
///     "version_bar",
///     "Version preview",
///     |ui| {
///         ui.label("Viewing Tuesday, 2:14 PM");
///     },
///     |ui| {
///         let _ = ui.button("Restore");
///     },
/// );
/// # });
/// ```
pub fn canvas_top_bar(
    ui: &mut Ui,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    accessible_label: &str,
    leading: impl FnOnce(&mut Ui),
    trailing: impl FnOnce(&mut Ui),
) -> Response {
    ui.push_id(id_source, |ui| {
        let inner = Frame::new()
            .fill(t.colors.card)
            .inner_margin(Margin::symmetric(t.spacing.s3 as i8, 0))
            .show(ui, |ui| {
                toolbar_labeled(
                    ui,
                    t,
                    Some(accessible_label),
                    t.studio.canvas_top_bar_height,
                    leading,
                    trailing,
                )
            });
        let r = inner.response.rect;
        let bar = inner.inner;
        // Inside the bar: the line's centre sits half a stroke above the edge.
        let y = r.bottom() - t.sizes.stroke / 2.0;
        ui.painter().line_segment(
            [pos2(r.left(), y), pos2(r.right(), y)],
            Stroke::new(t.sizes.stroke, t.colors.border),
        );
        bar
    })
    .inner
}

/// The words in a [`canvas_top_bar`]'s leading slot ("Viewing today, 3:40 PM",
/// "“Bench supply” is in the trash"): `typography.label` in `colors.foreground`
/// at `weight_medium`, on one line, cut with "…" to the room the bar leaves.
/// Screen readers read it as a label.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// let _ = tokito_ui::studio::canvas_top_bar(ui, &t, "bar", "Version preview",
///     |ui| { let _ = tokito_ui::studio::canvas_top_bar_text(ui, &t, "Viewing today, 3:40 PM"); },
///     |_| {});
/// # });
/// ```
pub fn canvas_top_bar_text(ui: &mut Ui, t: &Tokens, text: &str) -> Response {
    let mut format = crate::theme::text_format(
        t.typography.label,
        t.colors.foreground,
        t.typography.weight_medium,
    );
    format.valign = ui.text_valign();
    let job = egui::text::LayoutJob::single_section(text.to_owned(), format);
    ui.add(egui::Label::new(job).truncate().selectable(false))
}
