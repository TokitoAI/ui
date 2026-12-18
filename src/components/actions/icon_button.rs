//! Frameless square icon buttons for toolbars and title bars.
use super::Button;
use crate::tokens::Tokens;
use egui::{Color32, Response, Ui};

/// A square, frameless icon button. `glyph` is a [`crate::icons::ph`] constant.
///
/// `side` is the button's width and height; `ink` is the glyph's rest colour
/// (pass `t.colors.subtle_foreground` for a muted button, `t.colors.foreground` or `t.colors.primary` for a
/// prominent one). Hover eases a soft background in and brightens the glyph.
///
/// The glyph is half of `side` in points, but never smaller than `icon_sm`. The button is a tab stop: Enter and
/// Space click it. It reports a button named by [`crate::icons::accessible_name`]
/// for the glyph. For another name, build it with [`Button::icon`] and
/// [`Button::name`].
///
/// ```
/// # use tokito_ui::{components::icon_button, icons::ph, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// if icon_button(ui, &t, ph::PLUS, t.sizes.control_md, t.colors.subtle_foreground).clicked() {
///     // add a row
/// }
/// # });
/// ```
pub fn icon_button(ui: &mut Ui, t: &Tokens, glyph: &str, side: f32, ink: Color32) -> Response {
    Button::icon(glyph)
        .frame(super::ButtonFrame::OnHover)
        .height(side)
        .ink(ink)
        .glyph_size((side * 0.5).max(t.sizes.icon_sm))
        .show(ui, t)
}

/// A square, frameless icon button with a *ghost* hover: a `row_hover` fill,
/// no border, and the glyph brightening from `ink` to `text`. For headers and
/// dialog title bars (the settings gear, a modal's close button), where
/// [`icon_button`]'s bordered card reads as too heavy. The glyph is 16 pt.
///
/// Keyboard and accessibility behave as for [`icon_button`].
///
/// ```
/// # use tokito_ui::{components::ghost_icon_button, icons::ph, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// let close = ghost_icon_button(ui, &t, ph::X, t.sizes.control_md, t.colors.subtle_foreground);
/// let _closed = close.clicked();
/// # });
/// ```
pub fn ghost_icon_button(
    ui: &mut Ui,
    t: &Tokens,
    glyph: &str,
    side: f32,
    ink: Color32,
) -> Response {
    Button::icon(glyph)
        .frame(super::ButtonFrame::GhostHover)
        .height(side)
        .ink(ink)
        .glyph_size(t.sizes.icon_md)
        .show(ui, t)
}
