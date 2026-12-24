//! The chat kit: everything a conversation screen is made of.
//!
//! Reach for this module when you build the Chat tab. From the foot up:
//!
//! - **Transcript.** [`MessageScroller`] holds the rows and keeps the end in
//!   view. Each row is a [`message`] (avatar, header, body, footer), with
//!   [`bubble`] for the surface or the simpler [`chat_bubble`] and
//!   [`chat_user_message`]. [`bubble_group`] and [`message_group`] join
//!   consecutive turns.
//! - **Between messages.** [`marker`] for status lines and separators,
//!   [`chat_event`], [`chat_event_action`] and [`chat_live_event`] for one-line tool notes,
//!   [`trace`] for expandable steps, [`chat_activity`] while the assistant is
//!   working, and [`Questionnaire`] when it needs answers.
//! - **Input.** [`chat_composer`] with [`attachment`] cards for the draft.
//! - **Around the chat.** [`conversation_sidebar`] with [`thread_list`],
//!   [`ai_helper_rail`] and [`floating_help_button`].
//!
//! Every word the kit invents comes from
//! [`StudioLabels`](crate::studio::StudioLabels). Text you pass in is shown as
//! given.

mod bubble;
pub use bubble::*;
mod bubble_kit;
pub use bubble_kit::*;
mod message;
pub use message::*;
mod event;
pub use event::*;
mod attachment;
mod shimmer;
pub use attachment::*;
mod scroller;
pub use scroller::*;
mod questionnaire;
pub use questionnaire::*;
mod marker;
pub use marker::*;
mod trace;
pub use trace::*;
mod activity;
pub use activity::*;
mod composer;
pub use composer::*;
mod help;
pub use help::*;
mod rail;
pub use rail::*;
mod thread;
pub use thread::*;
mod sidebar;
pub use sidebar::*;
