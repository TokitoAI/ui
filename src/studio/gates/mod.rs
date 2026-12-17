//! Gates and tool buttons: a card that asks for something before an action
//! goes ahead, and the buttons of a CAD tool rail.
//!
//! Reach for [`inline_gate`] when an action needs a plan, credits or a
//! sign-in first: it docks above the composer and leaves the person's input
//! visible. Use [`inline_gate_with`] for a link instead of, or beside, the
//! button. [`cad_tool_rail`] groups [`cad_tool_button_with`] tools into one
//! Tab stop for a schematic or PCB editor; [`cad_tool_button`] is the plain
//! single button.
mod tool_button;
pub use tool_button::*;
mod inline_gate;
pub use inline_gate::*;
