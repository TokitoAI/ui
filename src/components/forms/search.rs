use super::*;
use crate::icons;
use crate::tokens::Tokens;
use egui::{Response, Ui};
use std::hash::Hash;

/// A bordered search field: a magnifier glyph + a single-line text edit.
///
/// Same identity rules as [`text_input`].
///
/// ```
/// # use tokito_ui::{components::*, Tokens};
/// # fn draw(ui: &mut egui::Ui, t: &Tokens, query: &mut String) {
/// search_field(
///     ui,
///     t,
///     "search",
///     query,
///     "Search projects",
///     t.sizes.menu_min_width,
/// );
/// # }
/// ```
pub fn search_field(
    ui: &mut Ui,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    query: &mut String,
    hint: &str,
    width: f32,
) -> Response {
    bordered_input(
        ui,
        t,
        egui::Id::unique(id_source),
        query,
        hint,
        width,
        Some(icons::ph::MAGNIFYING_GLASS),
        false,
        1,
    )
}
