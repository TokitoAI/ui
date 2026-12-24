//! Version history parts: a row, a day heading and the Compare-with-now key.
//!
//! Reach for [`history_list`] to show a list of versions: it is one Tab stop,
//! arrows move between rows, and each row reports its place in the set.
//! [`history_row`] is the single-row building block, [`history_day`] heads a
//! day of rows, and [`compare_legend`] explains the three outlines of Compare
//! with now on a canvas bar. They are pure views: the host owns the data and
//! what a click does. For hundreds or thousands of versions,
//! [`history_list_window`] draws only the rows that show. Sizes and
//! colours come from `t.studio.history` ([`History`](crate::studio::History)),
//! words from [`StudioLabels`](crate::studio::StudioLabels).
//!
//! | Item | Reach for it to |
//! | --- | --- |
//! | [`history_list`] | list versions as one keyboard group, with day headings
//! | [`history_list_window`] | list thousands of versions, drawing only the rows that show |
//! | [`history_row`] | show one version: a mark, a title, a time, a second line and an action |
//! | [`history_day`] | head the rows of one day |
//! | [`compare_legend`] | name the added, changed and removed outlines of Compare with now |
mod day;
mod legend;
mod list;
mod row;
pub use day::*;
pub use legend::*;
pub use list::*;
pub use row::*;
