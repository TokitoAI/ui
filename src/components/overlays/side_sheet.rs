//! The docked side sheet: [`side_sheet`], a panel that takes layout room
//! beside the content instead of covering it.
//!
//! Reach for it for an inspector that sits next to a table. For a sheet that
//! slides over the page and blocks it, use [`Sheet`](super::Sheet).
use crate::tokens::Tokens;
use egui::Ui;
use std::hash::Hash;

/// A right-hand detail sheet that slides in beside the content that follows
/// it (which narrows to make room) — an inspector for the selected row of a
/// table. Call it **before** laying out the neighbouring content in the same
/// `ui`. `open` animates the slide; the sheet never closes itself (wire Esc
/// / a close button in `add_contents`). Returns `add_contents`' value while
/// the sheet is at least partly visible.
///
/// This is the **docked** variant: it takes layout room and leaves the page
/// live. The modal overlay that slides over the page from any edge is
/// [`Sheet`](super::Sheet).
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// tokito_ui::components::side_sheet(ui, &t, "inspector", true, 240.0, |ui| {
///     ui.label("Selected row");
/// });
/// # });
/// ```
pub fn side_sheet<R>(
    ui: &mut Ui,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    open: bool,
    width: f32,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> Option<R> {
    let mut expanded = open;
    let id = egui::Id::unique(id_source);
    let panel = if crate::theme::is_rtl(ui.ctx()) {
        egui::Panel::left(id)
    } else {
        egui::Panel::right(id)
    };
    panel
        .exact_size(width)
        .resizable(false)
        .show_separator_line(true)
        .frame(
            egui::Frame::new()
                .fill(t.colors.background)
                .inner_margin(egui::Margin {
                    left: (t.spacing.s5 + t.spacing.s1) as i8,
                    right: (t.spacing.s4 + t.spacing.s1) as i8,
                    top: t.spacing.s1 as i8,
                    bottom: t.spacing.s2 as i8,
                }),
        )
        .show_collapsible(ui, &mut expanded, add_contents)
        .map(|r| r.inner)
}
