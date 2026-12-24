#![allow(unknown_lints)]
// egui's geometry APIs fix these literals as f32. Rust 1.96 warns on that fallback; the crate's MSRV (1.95) predates the lint.
#![allow(float_literal_f32_fallback)]
#![deny(missing_docs)]

//! # TokitoUI
//!
//! TokitoUI is an accessible, themeable component library for [`egui`] 0.38.
//! It is the interface library behind Tokito, and it works on its own in any
//! egui app. Components are plain immediate-mode calls: some are free
//! functions, some are builders, and none needs a framework around it.
//!
//! - **Theme.** Pick a preset ([`Tokens::dark`], [`Tokens::light`] and the two
//!   high-contrast presets), install it with [`theme::apply`], and read it
//!   back with [`theme::tokens`]. Every colour, size, radius and duration a
//!   component draws comes from [`Tokens`].
//! - **Components.** The families in [`components`] cover actions, forms,
//!   layout, data, feedback and overlays. Interactive components report an
//!   AccessKit role, name and state, follow the WAI-ARIA keyboard pattern for
//!   their widget, and draw a shared focus ring.
//! - **Behaviour helpers.** [`a11y`], [`focus`], [`keyboard`] and [`motion`]
//!   hold the shared accessibility, focus, key-handling and animation code the
//!   components are built on, for use in your own widgets.
//!
//! # Features
//!
//! | Feature | Adds |
//! | --- | --- |
//! | `studio` | The `studio` module: Tokito's desktop product widgets (header, account, billing, settings, chat, presence and canvas parts). |
//! | `serde` | Saving and loading a theme as JSON. |
//! | `chrono`, `jiff` | Conversions between the crate's `CivilDate` and that crate's date types. |
//! | `testing` | The `testing` module: an `egui_kittest` screenshot harness. |
//!
//! None is on by default.
//!
//! # Example
//!
//! ```
//! use tokito_ui::{components, theme, Tokens};
//!
//! # egui::__run_test_ui(|ui| {
//! let tokens = Tokens::dark();
//! theme::apply(ui.ctx(), &tokens);
//! components::badge(ui, &tokens, "TokitoUI");
//! # });
//! ```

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

// Compiles and runs the Rust blocks in README.md as doctests, so they cannot go stale.
#[cfg(all(doctest, feature = "testing", feature = "serde"))]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
