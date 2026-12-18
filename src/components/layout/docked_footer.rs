//! A footer pinned to the bottom of a panel.
//!
//! [`docked_footer`] reserves a fixed-height strip at the bottom edge of a panel
//! so persistent actions stay in reach while the content above scrolls. Reach for
//! it in an inspector or side panel that has a long body and a few actions
//! such as Save and Cancel.

use crate::components::ScrollAreaExt as _;
use crate::tokens::Tokens;
use egui::Ui;
use std::hash::Hash;

/// Reserve a bottom footer before laying out a neighbouring scrolling body.
/// Call this before [`scrollable_content`](crate::components::scrollable_content);
/// the footer stays reachable while long inspector content scrolls independently
/// above it.
///
/// `height` is clamped to the available height. If the contents are taller than
/// the footer they scroll inside it. The footer is on the `background` colour and
/// has no divider line.
///
/// # Accessibility
///
/// The footer is a group with `Role::ContentInfo` named "Footer".
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// tokito_ui::components::docked_footer(ui, &t, "panel_footer", 48.0, |ui| {
///     ui.label("Persistent actions");
/// });
/// # });
/// ```
pub fn docked_footer<R>(
    ui: &mut Ui,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    height: f32,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> R {
    let height = height.clamp(0.0, ui.available_height().max(0.0));
    let id = ui.make_persistent_id(id_source);
    egui::Panel::bottom(id)
        .exact_size(height)
        .resizable(false)
        .show_separator_line(false)
        .frame(
            egui::Frame::new()
                .fill(t.colors.background)
                .inner_margin(egui::Margin {
                    top: t.spacing.s2 as i8,
                    ..Default::default()
                }),
        )
        .show(ui, |ui| {
            crate::a11y::group(
                ui,
                id.with("landmark"),
                egui::Role::ContentInfo,
                "Footer",
                |ui| {
                    egui::ScrollArea::vertical()
                        .id_salt(id.with("footer_scroll"))
                        .max_height(ui.available_height().max(0.0))
                        .auto_shrink([false, false])
                        .animated(!crate::motion::reduced(ui.ctx()))
                        .show_themed(ui, t, add_contents)
                        .inner
                },
            )
            .inner
        })
        .inner
}
