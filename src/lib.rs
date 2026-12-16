#![allow(unknown_lints)]
// egui's geometry APIs determine these literals as f32 unambiguously. Newer
// Rust releases warn on that established fallback under `-D warnings`, while
// Tokito still supports compilers from before the lint existed.
#![allow(float_literal_f32_fallback)]

//! # tokito_ui
//!
//! Generic immediate-mode components for [`egui`] 0.38. Enable `studio`
//! for the desktop-specific header, chat, account, billing and settings UI.
//! The `serde` feature enables theme persistence. The `testing` feature
//! adds the software-renderable screenshot harness.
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

pub mod a11y;
pub mod brand;
pub mod components;
pub mod focus;
pub mod icons;
pub mod keyboard;
pub mod motion;
#[cfg(feature = "studio")]
pub mod studio;
#[cfg(any(test, feature = "testing"))]
pub mod testing;
pub mod theme;
pub mod tokens;

pub use brand::{brand_mark, brand_tile};
/// Generic avatar primitives, also available from [`components`].
pub use components::actions::avatar as account;
pub use components::overlays::menu;
/// Generic tree, navigation and notice primitives.
pub mod browser {
    pub use crate::components::{
        breadcrumb, inline_notice, tree_row, TreeRowResponse, TreeRowView, TREE_INDENT,
        TREE_ROW_HEIGHT,
    };
}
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
