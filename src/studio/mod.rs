//! Desktop product widgets built on the TokitoUI components. Enable the
//! `studio` feature to use them.
//!
//! Where the generic [`components`](crate::components) are product-neutral,
//! these know what a Tokito window needs: an editor header, an account menu,
//! billing and usage displays, a chat kit, settings pages and a few editor
//! controls. They read their own sizes from [`StudioTokens`] (`t.studio`) and
//! their words from [`StudioLabels`], so a host can restyle and translate
//! them without touching the code.
//!
//! Everything is re-exported here, so `tokito_ui::studio::studio_header` works
//! as well as `tokito_ui::studio::header::studio_header`.
//!
//! | Module | Reach for it to |
//! | --- | --- |
//! | [`header`] | draw the editor window header |
//! | [`save_status`](mod@crate::studio::save_status) | show sync state beside the project name |
//! | [`account`] | show the signed-in person, switch org, sign in or out |
//! | [`presence`] | show who else is in the design: avatars with their state |
//! | [`canvas`] | draw name tags, hints, the follow frame and the canvas bar over a canvas |
//! | [`history`] | list versions of a design: rows, day headings and the Compare-with-now key |
//! | [`billing`] | show plans, credits and usage |
//! | [`chat`] | build an assistant conversation: messages, composer, scroller |
//! | [`suggestion`] | let the reader approve an AI-proposed batch of edits |
//! | [`browser`] | drag cards onto targets, with a keyboard path |
//! | [`settings`] | lay out a settings page of rows, fields and facts |
//! | [`gates`] | ask before an action (inline gate) and draw CAD tool buttons |
//! | [`notices`] | list the licences of bundled third-party work |
//! | [`splash`] | play the animated loading screen (feature `splash`) |
//! | [`labels`] | replace the English words of all of the above |
//! | [`tokens`] | change the sizes, timings and colours of all of the above |
pub mod labels;
pub(crate) mod roving;
pub use labels::StudioLabels;
pub mod tokens;
pub use tokens::{History, KitMetrics, Presence, StudioTokens};
pub mod account;
pub use account::*;
pub mod billing;
pub use billing::*;
pub mod browser;
pub use browser::*;
pub mod canvas;
pub use canvas::*;
pub mod chat;
pub use chat::*;
pub mod header;
pub use header::*;
pub mod history;
pub use history::*;
pub mod mirrored;
pub use mirrored::paint_mirrored;
pub mod notices;
pub use notices::*;
pub mod presence;
pub use presence::*;
pub mod settings;
pub use settings::*;
pub mod suggestion;
pub use suggestion::*;
pub mod gates;
pub use crate::brand::{plan_icon, plan_icon_width, Plan, PlanIcon, PLAN_ICON_ASPECT};
pub use gates::*;

pub mod save_status;
pub use save_status::*;

#[cfg(feature = "splash")]
pub mod splash;
#[cfg(feature = "splash")]
pub use splash::{SplashIntro, SplashStatus};
