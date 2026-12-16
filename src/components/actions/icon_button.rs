use super::Button;
use crate::tokens::Tokens;
use egui::{Color32, Response, Ui};

/// A square, frameless icon button. `glyph` is a [`crate::icons::ph`] constant.
///
/// `side` is the button's width and height; `ink` is the glyph's rest colour
/// (pass `t.colors.subtle_foreground` for a muted button, `t.colors.foreground` or `t.colors.primary` for a
/// prominent one). Hover eases a soft background in and brightens the glyph.
pub fn icon_button(ui: &mut Ui, t: &Tokens, glyph: &str, side: f32, ink: Color32) -> Response {
    Button::icon(glyph)
        .frame(super::ButtonFrame::OnHover)
        .height(side)
        .ink(ink)
        .glyph_size(side * 0.5)
        .show(ui, t)
}

/// A square, frameless icon button with a *ghost* hover: a `row_hover` fill,
/// no border, and the glyph brightening from `ink` to `text`. For headers and
/// dialog title bars (the settings gear, a modal's close button), where
/// [`icon_button`]'s bordered card reads as too heavy. The glyph is 16 pt.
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
