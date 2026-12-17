//! Form controls: text editors, switches, pickers, sliders and the field
//! layout that labels them.
//!
//! There are two ways in. The quick helpers ([`text_input`], [`search_field`],
//! [`secret_input`], [`toggle`], [`switch`], [`checkbox`], [`segmented`],
//! [`number_input`], [`tier_slider`]) take an id and a value and draw one
//! control. The field controls ([`input`], [`textarea`], [`check_field`],
//! [`switch_field`], [`radio_group`], [`native_select`], [`number_field`],
//! [`slider_field`], [`range_slider`], [`input_otp`], [`input_group`]) take a
//! [`Control`], which carries the id, accessible name, size and state, and fit
//! inside [`field`], which adds a label, a description and an error message.
//!
//! Reach for the field controls in a real form: they report required,
//! read-only, disabled and invalid states to assistive technology, and wire
//! the label and error to the control. Validation is always the caller's:
//! pass [`Validation::Invalid`] with a message and the control shows it.
//!
//! Each control documents its own keys and accessibility roles. Keys that
//! several controls share (arrow-key roving, typeahead, Home and End) come
//! from [`crate::keyboard`].
mod text_input;
pub use text_input::*;
mod search;
pub use search::*;
mod switch;
pub use switch::*;
mod checkbox;
pub use checkbox::*;
mod segmented;
pub use segmented::*;
mod number_input;
pub use number_input::*;
pub(crate) mod slider;
pub use slider::{tier_slider, TierSliderResponse, TierStop};
mod field;
pub use field::*;
mod editors;
pub use editors::*;
mod choices;
pub use choices::*;
mod values;
pub use values::*;
mod otp;
pub use otp::*;
mod input_group;
pub use input_group::*;
mod native_select;
pub use native_select::*;
