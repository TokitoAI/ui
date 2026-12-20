//! Version history parts: a row, a day heading and the Compare-with-now key.
//!
//! Reach for [`history_row`] to list one version (who made it, when, what it
//! is), [`history_day`] to head a day of rows, and [`compare_legend`] to explain
//! the three outlines of Compare with now on a canvas bar. They are pure views:
//! the host owns the list, its data and the focus movement between rows (for
//! example with [`RovingFocus`](crate::keyboard::RovingFocus)). Sizes and
//! colours come from `t.studio.history` ([`History`](crate::studio::History)),
//! words from [`StudioLabels`](crate::studio::StudioLabels).
//!
//! | Item | Reach for it to |
//! | --- | --- |
//! | [`history_row`] | show one version: a mark, a title, a time, a second line and an action |
//! | [`history_day`] | head the rows of one day |
//! | [`compare_legend`] | name the added, changed and removed outlines of Compare with now |
mod day;
mod legend;
mod row;
pub use day::*;
pub use legend::*;
pub use row::*;
