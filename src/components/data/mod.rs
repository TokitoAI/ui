macro_rules! setters {
    ($($name:ident: $ty:ty),* $(,)?) => {
        $(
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
