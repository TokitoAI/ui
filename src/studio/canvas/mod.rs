//! Parts drawn over a host's canvas: name tags, hints, the follow frame and the canvas bar. The canvas itself stays in the host.
//!
//! Every part is a pure view. The host decides when each one shows, owns every
//! timer and says what a press means. Colours and sizes come from
//! `t.studio.presence` ([`Presence`](crate::studio::Presence)) and
//! `t.studio.canvas_top_bar_height`; words from
//! [`StudioLabels`](crate::studio::StudioLabels).
//!
//! | Item | Reach for it to |
//! | --- | --- |
//! | [`name_tag`] | label a cursor, a selection or an edit glow with a name pill |
//! | [`canvas_hint`] | explain a change next to the item that moved |
//! | [`follow_frame`] | show that you follow someone, or invite you to |
//! | [`canvas_top_bar`] | mark a mode the canvas is in, such as an old version |
//! | [`canvas_top_bar_text`] | put the words in a canvas bar's leading slot |
mod follow;
mod hint;
mod name_tag;
mod top_bar;
pub use follow::*;
pub use hint::*;
pub use name_tag::*;
pub use top_bar::*;
