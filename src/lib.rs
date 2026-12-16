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
//! Choose a [preset](Tokens), install it with [`theme::apply`], and draw
//! widgets from [`components`], including the actions builders. Use [`theme::tokens`] to read the active
//! palette. The family modules re-export their controls through [`components`].
//! The optional `studio` module contains the desktop product widgets.

pub mod a11y;
pub mod brand;
pub mod components;
pub mod focus;
pub mod icons;
pub mod keyboard;
pub mod motion;
#[cfg(feature = "studio")]
pub mod studio;
#[cfg(feature = "testing")]
pub mod testing;
pub mod theme;
pub mod tokens;

pub use brand::{brand_mark, brand_tile};
pub use components::overlays::menu;
pub use tokens::{lerp_color, Tokens};
