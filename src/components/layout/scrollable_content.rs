use crate::tokens::Tokens;
use egui::Ui;
use std::hash::Hash;

/// A vertically scrollable body bounded by its allocated viewport. Compose
/// after [`docked_footer`](crate::components::docked_footer) so content cannot push persistent actions off-screen.
pub fn scrollable_content<R>(
    ui: &mut Ui,
    _t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> R {
    egui::ScrollArea::vertical()
        .id_salt(id_source)
        .auto_shrink([false, false])
        .max_height(ui.available_height().max(0.0))
        .show(ui, add_contents)
        .inner
}
