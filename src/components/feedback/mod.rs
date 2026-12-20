//! Feedback components: messages that tell people what the app is doing.
//!
//! - Toasts: [`ToastStack`], drawn by [`toaster`] or [`toast_overlay`], for
//!   transient events such as "Saved" or "Sync failed".
//! - Alerts: [`alert`] for an inline callout inside the page.
//! - Banners: [`banner`], [`action_banner`] and [`action_banner_with`] for a
//!   full-width state of the whole page.
//! - Notices: [`inline_notice`] for one calm line about something that did not
//!   happen.
//! - Gates: [`gate_overlay`] and [`gate_overlay_with`] for a region that is locked
//!   until the user acts.
//! - Status cards: [`status_card`] (or [`status_card_with_id`]) and [`status_overlay`] for a dismissible card
//!   about persistent workspace state, in the layout or floating above it.
//!   [`status_card_title`] (or [`status_card_title_with_id`]) draws one with a title and no body.

mod alert;
pub use alert::*;
mod banner;
pub use banner::*;
mod status;
pub use status::*;
mod toast;
pub use toast::*;
mod gate;
pub use gate::*;
mod notice;
mod regions;
pub use notice::*;
