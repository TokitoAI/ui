//! Generic controls, grouped by family and re-exported here for direct use.
//! The product-specific controls live in the optional `studio` module.
//!
//! Every control takes a [`Tokens`](crate::Tokens) palette (or reads the one
//! installed with [`theme::apply`](crate::theme::apply)) and draws into an
//! egui `Ui`. Controls are split into six families, each its own module:
//!
//! - [`actions`]: buttons, toggles, links, chips, badges, avatars and other
//!   small atoms such as spinners, skeletons, keycaps and progress bars.
//! - [`forms`]: text, number, search and OTP inputs, checkboxes, switches,
//!   sliders, selects, segmented controls and the field and form wrappers.
//! - [`layout`]: structure around content, such as cards, tabs, accordions,
//!   sidebars, breadcrumbs, headers, list rows, pagination and resizable panels.
//! - [`data`]: tables, data grids, trees, charts, stat tiles and code blocks.
//! - [`feedback`]: alerts, banners, toasts and status or gate overlays.
//! - [`overlays`]: layers above the page, such as dialogs, sheets, drawers,
//!   popovers, menus, tooltips, comboboxes, selects, command palettes and
//!   date pickers.
//!
//! Each family's public items are also re-exported from this module, so
//! `components::badge` and `components::actions::badge` are the same function.
//! Use the family path when you want to see where a control belongs.
//!
//! Product widgets (the desktop header, chat, account, billing and settings UI)
//! are not here. They live in `tokito_ui::studio`, behind the `studio` feature.
//!
//! ```
//! # use tokito_ui::{components, Tokens};
//! # egui::__run_test_ui(|ui| {
//! let t = Tokens::dark();
//! components::badge(ui, &t, "New");
//! components::actions::badge(ui, &t, "Beta");
//! # });
//! ```
pub mod actions;
pub mod data;
pub mod feedback;
pub mod forms;
pub mod layout;
pub mod overlays;
pub use actions::*;
pub use data::*;
pub use feedback::*;
pub use forms::*;
pub use layout::*;
pub use overlays::*;
