//! The signed-in person: the header's account slot, its chip and menu, and the
//! sign-in pieces.
//!
//! Reach for [`account_slot`] to fill the top-right of a header: it shows a
//! gear, a "Sign in" button or the avatar chip with its menu, and reports one
//! [`AccountAction`] per frame. Use [`account_chip`] and [`account_menu`] to
//! build the signed-in half yourself, [`nav_account_item`] for the account
//! entry at the top of a settings sidebar, and [`provider_button`],
//! [`or_divider`] and [`code_input`] for a sign-in dialog. [`AccountInfo`] and
//! [`AccountOrg`] carry what is known about the person.
mod identity;
pub use identity::*;
mod slot;
pub use slot::*;
mod chip;
pub use chip::*;
mod nav;
pub use nav::*;
mod menu;
pub use menu::*;
mod provider;
pub use provider::*;
mod divider;
pub use divider::*;
mod code_input;
pub use code_input::*;
