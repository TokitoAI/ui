//! Data display components: tables, grids, trees, charts, stat tiles and code blocks.
//!
//! Reach for [`data_table`] when rows are data the user sorts, filters and
//! selects, [`table`] for a plain styled table, [`data_grid`] for a grid of
//! cells with a keyboard cursor, and [`tree_view`] for a hierarchy. [`chart`]
//! draws area, bar, line, pie, donut, radar and radial charts from
//! [`ChartDatum`] and [`ChartSeries`] values. [`stat_tile`] shows one headline
//! number and [`code_block`] shows source text with a copy button. The shared
//! [`DataDensity`], [`DataSelection`] and [`DataStatus`] enums set row height,
//! how many rows can be selected, and the loading, empty and error states.

// Generates a consuming builder method per `name: type` pair. Each method
// assigns `self.name = value` and returns `self`. Write a `///` line (or any
// other attribute) before a pair and it lands on the generated method, so the
// setter shows up in rustdoc with its own description.
macro_rules! setters {
    ($($(#[$m:meta])* $name:ident: $ty:ty),* $(,)?) => {
        $(
            $(#[$m])*
            pub fn $name(mut self, value: $ty) -> Self {
                self.$name = value;
                self
            }
        )*
    };
}
mod common;
pub use common::*;
mod grid;
pub use grid::*;
mod code;
pub use code::*;
mod chart;
pub use chart::*;
pub(crate) mod table;
pub use table::{
    data_table, sortable_header, table, ColumnWidth, DataColumn, DataRow, DataTable,
    DataTableResponse, RowTone, SortDir, SortState, Table,
};
pub(crate) mod caption;
pub(crate) use caption::caption_job;
pub use caption::caption_label;
mod cell;
pub use cell::*;
mod stat_tile;
pub use stat_tile::*;
mod text;
pub(crate) use text::*;
mod result_row;
pub use result_row::*;
mod tree;
pub use tree::*;
