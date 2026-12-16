//! The overlay engine every overlay component draws through: placement
//! against an anchor, the layer stack, dismissal, focus and motion.
//!
//! Components own their look and their content; the engine owns where a
//! surface goes, which surface is on top, what closes it and where focus
//! lands. Callers reach the engine through the public types re-exported
//! here ([`Placement`], [`Open`], [`Dismiss`], [`DismissReason`]) and the
//! global queries [`any_open`], [`is_open`], [`set_open`], [`close_all`]
//! and [`any_modal_open`].
// Component families land on top of the engine in parallel; the parent
// removes this allow once every family is merged.
#![allow(dead_code)]
pub(crate) mod floating;
pub(crate) mod modal;
mod placement;
mod stack;
mod surface;
pub(crate) mod trigger;

pub use modal::any_modal_open;
pub use placement::{
    arrow_points, place, Align, Arrow, MatchWidth, MaxHeight, PlaceInput, Placed, Placement, Side,
    Sticky,
};
pub use stack::{
    any_open, close_all, is_open, set_open, Dismiss, DismissReason, InitialFocus, Open,
};
pub(crate) use surface::frame_inset;
pub use surface::{surface_frame, Surface};
