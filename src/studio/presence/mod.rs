//! Who else is in a design: presence avatars and the notes that name them.
//!
//! Reach for [`presence_avatar`] to show one person, or the AI, as an avatar
//! with a colour ring and the state they are in (idle, away, following you,
//! mid-edit). [`presence_note`] says the same beside a field ("Afnan is
//! editing this too"). Every part is a pure view of a [`PresenceMember`] the
//! host builds each frame from its own presence model. Colours and sizes come
//! from `t.studio.presence` ([`Presence`](crate::studio::Presence)), words from
//! [`StudioLabels`](crate::studio::StudioLabels).
//!
//! | Item | Reach for it to |
//! | --- | --- |
//! | [`presence_avatar`] | draw one member as a clickable avatar |
//! | [`presence_stack`] | show everyone else as overlapping avatars, a "+N" disc and the people list |
//! | [`presence_note`] | name a teammate beside a field |
//! | [`presence_ink`] | pick the text colour that reads on a presence colour |
mod avatar;
mod note;
mod stack;
pub use avatar::*;
pub use note::*;
pub use stack::*;
