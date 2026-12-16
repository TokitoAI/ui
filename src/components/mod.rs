//! The component building blocks.
//!
//! Each component is a free function taking `&mut Ui` and `&Tokens`. They are
//! intentionally low-level primitives — a [`card`] container, a [`list_row`],
//! an [`icon_button`] — that a consumer composes into domain widgets (a
//! project card, a design card, …) rather than a closed set of finished
//! widgets.
//!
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

pub(crate) use crate::motion::hover as hover_t;
