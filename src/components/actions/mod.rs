//! Buttons and the small controls that sit beside them.
//!
//! Everything a user presses or reads at a glance lives here:
//!
//! - Buttons: [`Button`] (the builder), the older [`text_button`] and
//!   [`icon_text_button`] families, the frameless [`icon_button`], and
//!   [`ButtonGroup`] to join them into one bar.
//! - Pressed state: [`ToggleButton`] and [`ToggleGroup`] (radio or toolbar
//!   keyboard). The on/off switch is [`toggle`](crate::components::toggle), in the forms family.
//! - Text controls: [`link`] and [`Link`], [`chip`] and [`filter_chip`], and
//!   the pills [`badge`], [`accent_badge`], [`status_badge`] and [`Badge`].
//! - Display atoms: avatars, [`status_dot`], [`LoadingSpinner`], skeletons,
//!   [`Progress`], [`Kbd`] keycaps, [`Separator`], the [`TypeText`] scale and
//!   [`AspectRatio`].
//! - The shared enums ([`ActionVariant`], [`ActionSize`], [`Orientation`] and
//!   friends) that choose their chrome.
//!
//! Every item is re-exported from [`crate::components`], so call sites write
//! `components::Button`, not `components::actions::Button`. Reach for this
//! module when you need a control that triggers something or marks a state;
//! use the forms family for inputs that hold a value.

pub mod avatar;
pub use avatar::*;
mod icon_button;
pub use icon_button::*;
mod button;
pub use button::*;
mod link;
pub use link::*;
mod badge;
pub use badge::*;
mod glyph;
pub use glyph::*;
mod pill;
pub use pill::*;
mod status_dot;
pub use status_dot::*;
mod chip;
pub use chip::*;
mod status_badge;
pub use status_badge::*;
mod skeleton;
pub use skeleton::*;
mod spinner;
pub use spinner::*;
mod icon_avatar;
pub use icon_avatar::*;
mod kinds;
pub use kinds::*;
mod group;
pub use group::*;
mod button_builder;
pub use button_builder::*;
mod toggle;
pub use toggle::*;
mod toggle_group;
pub use toggle_group::*;
mod kbd;
pub use kbd::*;
mod separator;
pub use separator::*;
mod typography;
pub use typography::*;
mod progress;
pub use progress::*;
mod aspect;
pub use aspect::*;
