//! The settings dialog's building blocks: the sidebar-and-content shell, pages
//! and sections, cards of rows, and the small values, pills and fields that
//! sit in a row.
//!
//! A settings dialog is [`settings_shell`] around a sidebar (use
//! [`nav_group_label`] and [`nav_account_item`](crate::studio::nav_account_item))
//! and a content area holding a [`settings_page`]. A page is made of
//! [`settings_section`]s (or [`settings_section_info`] / [`settings_section_info_first`] for a heading with an info tooltip), each over a [`settings_card`] of [`settings_row`]s
//! and [`settings_facts`]. Fill a row's control slot with a
//! [`settings_value`], [`pill`], [`row_badge`] or [`inline_text_field`], and
//! show third-party licences with [`notices_view`].
mod page;
pub use page::*;
pub(crate) mod card;
pub(crate) use card::next_card_row;
pub use card::settings_card;
mod facts;
pub use facts::*;
mod row;
pub use row::*;
mod badge;
pub use badge::*;
mod value;
pub use value::*;
mod pill;
pub use pill::*;
mod field;
pub use field::*;
mod shell;
pub use shell::*;
pub(crate) mod notices;
pub use notices::{notices_laid_out, notices_view};
