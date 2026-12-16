use crate::tokens::Tokens;
use egui::{Align, Layout, Response, Ui};
use std::hash::Hash;

/// Product-neutral header. Draw leading content, the centre contents and
/// finally the trailing slot against the opposite edge. Each slot receives
/// the remaining space so applications can budget for their own controls.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::theme::tokens(ui.ctx());
/// tokito_ui::components::app_header(ui, &t, "header", "Project controls",
///     |ui| { ui.label("Files"); },
///     |ui| { ui.heading("Projects"); },
///     |ui| { let _ = ui.button("Share"); });
/// # });
/// ```
pub fn app_header(
    ui: &mut Ui,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    label: &str,
    leading: impl FnOnce(&mut Ui),
    centre: impl FnOnce(&mut Ui),
    trailing: impl FnOnce(&mut Ui),
) -> Response {
    let id = ui.make_persistent_id(id_source);
    crate::a11y::group(ui, id, egui::Role::Banner, label, |ui| {
        egui::Frame::new()
            .fill(t.colors.popover)
            .inner_margin(egui::Margin::symmetric(t.spacing.s3 as i8, 0))
            .show(ui, |ui| {
                ui.set_height(t.sizes.header_height);
                ui.with_layout(crate::theme::horizontal(ui.ctx(), Align::Center), |ui| {
                    leading(ui);
                    centre(ui);
                    let trailing_layout = if crate::theme::is_rtl(ui.ctx()) {
                        Layout::left_to_right(Align::Center)
                    } else {
                        Layout::right_to_left(Align::Center)
                    };
                    ui.with_layout(trailing_layout, trailing);
                });
            });
    })
    .response
}
