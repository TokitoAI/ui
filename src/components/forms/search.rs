//! [`search_field`]: a bordered search box with a magnifier glyph.
//!
//! Use it above a list or table to filter it. For a search box with a visible
//! label or validation, use [`input`](fn@crate::components::input) with
//! [`InputKind::Search`](crate::components::InputKind::Search).
use super::*;
use crate::tokens::Tokens;
use egui::{Response, Ui};
use std::hash::Hash;

/// A bordered search field: a magnifier glyph + a single-line text edit.
///
/// Same identity rules as [`text_input`]. `width` is in points and the height is
/// `sizes.control_md`. The glyph is decoration only: the box has no clear
/// button.
///
/// # Keyboard
///
/// Editing keys are egui's own. Enter ends editing, except during an IME
/// composition.
///
/// # Accessibility
///
/// The role is `SearchInput`, named by `hint` (or "Search" when `hint` is empty).
///
/// ```
/// # use tokito_ui::{components::*, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// let mut query = String::new();
/// search_field(
///     ui,
///     &t,
///     "search",
///     &mut query,
///     "Search projects",
///     t.sizes.menu_min_width,
/// );
/// # });
/// ```
pub fn search_field(
    ui: &mut Ui,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    query: &mut String,
    hint: &str,
    width: f32,
) -> Response {
    let name = if hint.is_empty() { "Search" } else { hint };
    input(
        ui,
        t,
        InputOptions::new(Control::new(egui::Id::unique(id_source), name).width(width))
            .kind(InputKind::Search)
            .hint(hint),
        query,
    )
}
