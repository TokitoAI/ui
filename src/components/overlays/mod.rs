//! Overlays: everything that floats above the page, from a tooltip to a
//! modal dialog.
//!
//! Reach for the builders first. They share one engine ([`engine`]) that
//! decides where a surface goes, which one is on top, what closes it and
//! where focus lands, so they nest correctly: a select inside a popover
//! inside a dialog keeps each parent open.
//!
//! - Anchored to a trigger: [`Popover`], [`Tooltip`], [`HoverCard`],
//!   [`NavigationMenu`], [`DropdownMenu`], [`ContextMenu`], [`Menubar`],
//!   [`Select`], [`Combobox`], [`Command`] and [`DatePicker`].
//! - Over the whole window, with a dimmed backdrop and inert background:
//!   [`Dialog`], [`AlertDialog`], [`Sheet`] and [`Drawer`].
//! - Building blocks: [`Calendar`] and [`MenuRow`] with the free functions in
//!   [`menu`].
//! - Metrics: [`OverlayTokens`], read with [`overlay_tokens`].
//!
//! The pre-1.0 functions remain: [`modal`], [`popup_menu`] and
//! [`popover()`]. They are thin wrappers kept for existing callers.
//! The builders are the recommended API.
//!
//! Escape closes an overlay, and only the topmost one reacts. A press outside
//! closes one that is not modal. An overlay that took keyboard focus hands it
//! back to its trigger when it closes, except after a press or focus move
//! outside. The builders report why they closed as a [`DismissReason`].
//! Dialogs, alert dialogs, sheets and drawers also keep Tab inside and make
//! the page inert. Each component documents its own keys.
pub mod engine;
pub use engine::{
    any_modal_open, any_open, close_all, is_open, set_open, surface_frame, Dismiss, DismissReason,
    InitialFocus, Open, Placement, Side, Surface,
};
mod tokens;
pub use tokens::*;
pub mod menu;
pub use menu::*;
mod popup;
pub use popup::*;
mod popover;
pub use popover::*;
mod modal;
pub use modal::*;
mod select;
pub use select::*;
mod side_sheet;
pub use side_sheet::*;
mod dialog;
pub use dialog::*;
mod alert_dialog;
pub use alert_dialog::*;
mod sheet;
pub use sheet::*;
mod drawer;
pub use drawer::*;
mod tooltip;
pub use tooltip::*;
mod hover_card;
pub use hover_card::*;
mod navigation_menu;
pub use navigation_menu::*;
mod menu_item;
mod menu_nav;
pub use menu_item::*;
mod menu_surface;
pub use menu_surface::{MenuResponse, MenuWidth};
mod menu_ui;
pub use menu_ui::*;
mod dropdown_menu;
pub use dropdown_menu::*;
mod context_menu;
pub use context_menu::*;
mod menubar;
pub use menubar::*;
mod combobox;
mod listbox;
pub use combobox::*;
mod command;
pub use command::*;
mod date;
pub use date::*;
mod calendar;
pub use calendar::*;
mod date_picker;
pub use date_picker::*;
