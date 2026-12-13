#![allow(unknown_lints)]
// egui's geometry APIs determine these literals as f32 unambiguously. Newer
// Rust releases warn on that established fallback under `-D warnings`, while
// Tokito still supports compilers from before the lint existed.
#![allow(float_literal_f32_fallback)]

//! # tokito_ui
//!
//! A small, opinionated component library for [`egui`] 0.35 — the shared
//! design layer for the Tokito desktop app.
//!
//! It is deliberately not a full framework. It provides:
//!
//! - [`Tokens`] — a flat colour + metrics palette (light / dark).
//! - [`theme`] — apply the tokens to an egui [`Context`](egui::Context):
//!   visuals, a named type scale, spacing, and the Phosphor icon font.
//! - [`icons`] — render Phosphor icons without the Private-Use-Area glyph
//!   collisions that plague a naive icon-font setup.
//! - [`components`] — the building blocks: an animated [`card`](components::card),
//!   [`icon_button`](components::icon_button), [`new_tile`](components::new_tile),
//!   [`list_row`](components::list_row), headers, a search field and buttons.
//!
//! Everything is built for an immediate-mode toolkit: solid fills, 1 px
//! borders, rounded rects, painted glyphs. Hover states animate through
//! [`egui::Context::animate_bool`], so they are smooth without a retained
//! scene graph.

pub mod account;
pub mod brand;
pub mod browser;
pub mod components;
pub mod icons;
pub mod menu;
pub mod settings;
#[cfg(test)]
mod tests_redesign;
pub mod theme;
pub mod tokens;

pub use brand::{brand_mark, brand_tile};

/// The licence notices for the third-party work `tokito_ui` bundles (the
/// Phosphor icon font), as Markdown. Show it in an "Open-source licenses"
/// view.
pub const THIRD_PARTY_NOTICES: &str = include_str!("../THIRD_PARTY_NOTICES.md");
pub use tokens::Tokens;

/// Linear-interpolate between two colours (channel-wise, non-premultiplied).
pub fn lerp_color(a: egui::Color32, b: egui::Color32, t: f32) -> egui::Color32 {
    let t = t.clamp(0.0, 1.0);
    let mix = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    egui::Color32::from_rgba_unmultiplied(
        mix(a.r(), b.r()),
        mix(a.g(), b.g()),
        mix(a.b(), b.b()),
        mix(a.a(), b.a()),
    )
}
