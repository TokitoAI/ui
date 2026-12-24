//! Sortable tables: [`data_table`] with sortable headers, row tones and selection, and the read-only [`table`].
//!
//! Reach for [`table`] to show values, [`data_table`] when the user sorts or
//! clicks rows, and [`data_grid`](super::data_grid) when the table also needs
//! a keyboard cursor, filtering and paging (it is built on this module).
use super::*;
use crate::components::ScrollAreaExt as _;
use crate::tokens::Tokens;
use crate::{a11y, theme};
use egui::{
    pos2, vec2, Align, Color32, Layout, Rect, RichText, Sense, Stroke, Ui, UiBuilder, Vec2,
};
use egui::{Id, Response, Role};
use std::hash::Hash;

/// Sort direction for a [`SortState`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum SortDir {
    /// Unsorted, the natural row order.
    #[default]
    None,
    /// Ascending, `A..Z`, `0..9`, oldest-first.
    Asc,
    /// Descending, `Z..A`, `9..0`, newest-first.
    Desc,
}

impl SortDir {
    fn arrow(self) -> &'static str {
        match self {
            SortDir::None => "",
            SortDir::Asc => " ▲",
            SortDir::Desc => " ▼",
        }
    }
}

/// Which column is currently the sort key and in what direction.
///
/// Stored by the consumer (e.g. one [`SortState`] per visible table). Drive
/// from [`sortable_header`] click responses, then read in your row-building
/// loop to decide order.
#[derive(Debug, Clone, Copy, Default)]
#[non_exhaustive]
#[must_use]
pub struct SortState {
    /// The index of the sort key in the columns slice given to [`data_table`].
    pub column: usize,
    /// The direction of the sort. [`SortDir::None`] means the rows are not sorted.
    pub dir: SortDir,
}

impl SortState {
    /// Click handler for header column `col`. Cycles
    /// `None → Asc → Desc → None`, or resets to `Asc` when switching columns.
    pub fn toggle(&mut self, col: usize) {
        if self.column == col {
            self.dir = match self.dir {
                SortDir::None => SortDir::Asc,
                SortDir::Asc => SortDir::Desc,
                SortDir::Desc => SortDir::None,
            };
        } else {
            self.column = col;
            self.dir = SortDir::Asc;
        }
    }
}

/// A clickable column-header label that updates a [`SortState`].
///
/// Shows an arrow suffix when this column is the active sort key. Returns
/// `true` on the frame the label is clicked (caller uses this only if it
/// wants side-effects beyond `state.toggle(col)`).
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// # use tokito_ui::{components::*, icons::ph};
/// let t = tokito_ui::theme::tokens(ui.ctx());
/// let mut sort = SortState::default();
/// sortable_header(ui,&t,"Price",0,&mut sort);
/// # });
/// ```
pub fn sortable_header(
    ui: &mut Ui,
    t: &Tokens,
    label: &str,
    col: usize,
    state: &mut SortState,
) -> bool {
    let active = state.column == col && state.dir != SortDir::None;
    let arrow = if active { state.dir.arrow() } else { "" };
    let text = RichText::new(format!("{label}{arrow}"))
        .strong()
        .color(if active {
            t.colors.foreground
        } else {
            t.colors.subtle_foreground
        });

    let resp = ui.add_sized(
        crate::focus::target(t, Vec2::ZERO),
        egui::Label::new(text).extend().sense(Sense::click()),
    );
    describe_sort(&resp, active, state.dir);
    crate::a11y::describe(&resp, egui::Role::ColumnHeader, label);
    crate::focus::ring(ui, &resp);
    let clicked = resp.clicked();
    if clicked {
        state.toggle(col);
    }
    clicked
}

/// How a [`DataColumn`] claims horizontal space in a [`data_table`].
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum ColumnWidth {
    /// Exactly this many points, whatever the table width.
    Fixed(f32),
    /// Shares whatever the fixed columns leave, never narrower than the
    /// given minimum (flex columns split the remainder in proportion to
    /// their minimums).
    Flex(f32),
}

/// One column of a [`data_table`]: header label, width policy, alignment,
/// and whether clicking the header sorts by it.
#[derive(Clone, Copy)]
#[non_exhaustive]
#[must_use]
pub struct DataColumn<'a> {
    /// Header text. Empty for an unlabeled column (a status dot, a row menu).
    pub label: &'a str,
    /// Width policy, see [`ColumnWidth`].
    pub width: ColumnWidth,
    /// Right-align the header *and* the cells (price, quantity, age). Cells
    /// in a numeric column are laid out right-to-left automatically.
    pub numeric: bool,
    /// Clicking the header drives the table's [`SortState`].
    pub sortable: bool,
    /// Cell values the column must fit without eliding (13 pt text, the
    /// cell font), see [`DataColumn::fit_values`].
    pub fit: &'a [String],
}

impl<'a> DataColumn<'a> {
    /// A sortable, left-aligned column.
    pub fn new(label: &'a str, width: ColumnWidth) -> Self {
        Self {
            label,
            width,
            numeric: false,
            sortable: true,
            fit: &[],
        }
    }

    /// A sortable, right-aligned (numeric) column.
    pub fn numeric(label: &'a str, width: ColumnWidth) -> Self {
        Self {
            numeric: true,
            ..Self::new(label, width)
        }
    }

    /// Mark this column as not sortable (header renders as a plain caption).
    pub fn unsorted(mut self) -> Self {
        self.sortable = false;
        self
    }

    /// Never narrower than the widest of `values` (laid out as 13 pt cell
    /// text) plus the cell padding, for a column of amounts whose width
    /// varies by orders of magnitude ("₹9,50,681.25"), so a large value
    /// widens its column instead of eliding. Like the header caption, this
    /// raises a [`ColumnWidth::Fixed`] width or a [`ColumnWidth::Flex`]
    /// minimum; flex columns give way first.
    pub fn fit_values(mut self, values: &'a [String]) -> Self {
        self.fit = values;
        self
    }
}

/// Background tone of one [`data_table`] row.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum RowTone {
    /// The table's own surface.
    #[default]
    Normal,
    /// A faint warning wash, the row needs the user's attention (no price,
    /// no part chosen).
    Attention,
}

/// Options for one [`data_table`] frame. Build with [`DataTable::new`] and
/// the chained setters.
#[non_exhaustive]
#[must_use]
pub struct DataTable<'a> {
    /// Number of body rows.
    pub row_count: usize,
    /// Height of every body row (~48 for two-line cells).
    pub row_height: f32,
    /// Height of the header row. `None` (the default) reads
    /// `sizes.table_header_height` from the tokens passed to [`data_table`]
    /// when the table is drawn, so a custom theme resizes every table.
    pub header_height: Option<f32>,
    /// The selected row, painted with an accent wash and a 2 pt accent bar
    /// on its leading edge.
    pub selected: Option<usize>,
    /// Per-row tones, indexed like the rows. Shorter than `row_count` (or
    /// empty) means [`RowTone::Normal`] for the rest.
    pub tones: &'a [RowTone],
    /// Scroll the selected row into view this frame (after keyboard
    /// navigation moved the selection).
    pub reveal_selected: bool,
    /// Draw the table as a rounded, bordered card with a tinted header and
    /// footer strip. Unframed tables (a table nested inside a card) draw
    /// only the header caption row and the row separators.
    pub framed: bool,
    /// Fill the available height and scroll the body. When `false` the
    /// table is exactly as tall as its rows (for a short table in a panel).
    pub scroll: bool,
    /// Horizontal padding inside every cell.
    pub cell_padding: f32,
    name: &'a str,
    row_id: Option<&'a dyn Fn(usize) -> Id>,
    pub(super) view: Option<GridView<'a>>,
    striped: bool,
    plain: bool,
    footer: Option<(f32, FooterFn<'a>)>,
}

/// A [`DataTable`] footer's content closure.
type FooterFn<'a> = Box<dyn FnOnce(&mut Ui) + 'a>;

impl<'a> DataTable<'a> {
    /// A framed, scrolling table of `row_count` rows of `row_height`.
    pub fn new(row_count: usize, row_height: f32) -> Self {
        Self {
            row_count,
            row_height,
            header_height: None,
            selected: None,
            tones: &[],
            reveal_selected: false,
            framed: true,
            scroll: true,
            cell_padding: crate::tokens::Spacing::default().s2_5,
            footer: None,
            name: "Data",
            row_id: None,
            view: None,
            striped: false,
            plain: false,
        }
    }

    setters!(
        /// Set the accessible name of the table. Default: `"Data"`.
        name: &'a str,
        /// Set whether every second body row gets a card-coloured band. Default: `false`.
        striped: bool,
    );
    /// Set a function that gives body row `i` a stable id, so a row keeps its widget
    /// state when the order changes. By default the id comes from the row index.
    pub fn row_id(mut self, key: &'a dyn Fn(usize) -> Id) -> Self {
        self.row_id = Some(key);
        self
    }

    /// See [`Self::header_height`](field@Self::header_height).
    pub fn header_height(mut self, h: f32) -> Self {
        self.header_height = Some(h);
        self
    }

    /// See [`Self::selected`](field@Self::selected).
    pub fn selected(mut self, row: Option<usize>) -> Self {
        self.selected = row;
        self
    }

    /// See [`Self::tones`](field@Self::tones).
    pub fn tones(mut self, tones: &'a [RowTone]) -> Self {
        self.tones = tones;
        self
    }

    /// See [`Self::reveal_selected`](field@Self::reveal_selected).
    pub fn reveal_selected(mut self, reveal: bool) -> Self {
        self.reveal_selected = reveal;
        self
    }

    /// See [`Self::framed`](field@Self::framed).
    pub fn framed(mut self, framed: bool) -> Self {
        self.framed = framed;
        self
    }

    /// See [`Self::scroll`](field@Self::scroll).
    pub fn scroll(mut self, scroll: bool) -> Self {
        self.scroll = scroll;
        self
    }

    /// See [`Self::cell_padding`](field@Self::cell_padding).
    pub fn cell_padding(mut self, padding: f32) -> Self {
        self.cell_padding = padding;
        self
    }

    /// A footer strip of `height` pinned under the rows (inside the frame
    /// when framed): totals, counts. `add_contents` runs in a left-to-right,
    /// vertically centred layout with the cell padding doubled as margin.
    pub fn footer(mut self, height: f32, add_contents: impl FnOnce(&mut Ui) + 'a) -> Self {
        self.footer = Some((height, Box::new(add_contents)));
        self
    }
}

/// What happened in a [`data_table`] this frame.
#[derive(Debug, Clone, Copy, Default)]
#[must_use]
pub struct DataTableResponse {
    /// The row whose background was clicked (not a link / input inside it:
    /// those win the click and report through their own responses).
    pub clicked: Option<usize>,
}

/// One body row of a [`data_table`], handed to the row builder. Call
/// [`DataRow::col`] once per column, left to right.
pub struct DataRow<'u> {
    ui: &'u mut Ui,
    cells: &'u [(Rect, bool)],
    next: usize,
    grid: bool,
    active: Option<usize>,
    focused: bool,
    editing: bool,
    cell_padding: f32,
    clicked_col: Option<usize>,
    owner: Option<Id>,
    names: &'u [DataColumn<'u>],
    column_key: Option<&'u dyn Fn(usize) -> Id>,
}

impl DataRow<'_> {
    /// The part of this row the table shows this frame, in screen points: the
    /// row's rect clipped to the table's visible body. Use it to anchor something
    /// to the row, such as a hint. A row that is off-screen or clipped away
    /// returns a rect with no area (negative size after the intersection), so
    /// check [`Rect::is_positive`] before you use it.
    pub fn rect(&self) -> Rect {
        self.ui.max_rect().intersect(self.ui.clip_rect())
    }

    /// Paint the next cell. The cell is a clipped child ui, vertically
    /// centred, laid out left-to-right (right-to-left in a numeric column);
    /// text that overflows truncates with `…`.
    pub fn col(&mut self, add_contents: impl FnOnce(&mut Ui)) {
        let Some(&(rect, numeric)) = self.cells.get(self.next) else {
            debug_assert!(false, "data_table row: more cells than columns");
            return;
        };
        let col = self.next;
        self.next += 1;
        let role = if self.grid {
            Role::GridCell
        } else {
            Role::Cell
        };
        let column = self.column_key.map_or_else(|| Id::unique(col), |f| f(col));
        let cell_id = self.ui.scope_id().with(("cell", column));
        if self.grid && self.ui.is_enabled() && self.ui.rect_contains_pointer(rect) {
            self.clicked_col = Some(col);
        }
        if self.focused && !self.editing && self.active == Some(col) {
            let t = crate::theme::tokens(self.ui.ctx());
            crate::focus::paint_ring_inset(
                self.ui,
                rect.expand2(vec2(self.cell_padding, 0.0))
                    .shrink(t.sizes.stroke),
                t.radius.rounding_sm(),
            );
        }
        cell_ui(self.ui, rect, numeric, cell_id, role, |ui| {
            if let Some(owner) = self.owner.filter(|_| self.active == Some(col)) {
                a11y::set_active_descendant(ui.ctx(), owner, ui.unique_id());
            }
            a11y::node_by_id(ui.ctx(), ui.unique_id(), |n| {
                n.set_column_index(col);
                n.set_description(self.names[col].label);
            });
            add_contents(ui)
        });
    }
}

/// Run `add_contents` in a clipped child of `ui` covering `rect`.
fn cell_ui(
    ui: &mut Ui,
    rect: Rect,
    numeric: bool,
    id: Id,
    role: Role,
    add_contents: impl FnOnce(&mut Ui),
) {
    let layout = if numeric != theme::is_rtl(ui.ctx()) {
        Layout::right_to_left(Align::Center)
    } else {
        Layout::left_to_right(Align::Center)
    };
    let clip = rect.intersect(ui.clip_rect());
    let mut child = ui.new_child(
        UiBuilder::new()
            .scope_id(id)
            .accessibility_role(role)
            .max_rect(rect)
            .layout(layout),
    );
    child.set_clip_rect(clip);
    child.style_mut().wrap_mode = Some(egui::TextWrapMode::Truncate);
    child.spacing_mut().item_spacing.x = crate::theme::tokens(ui.ctx()).spacing.s1_5;
    add_contents(&mut child);
}

/// Resolve column widths for a table `width` wide. `header_min[i]` is the
/// width column `i`'s header caption needs (text + cell padding): a column
/// is never narrower than that, whatever its [`ColumnWidth`] says, so a
/// header never clips ("PRICED" drawn as "RICED").
pub(crate) fn column_widths(
    columns: &[DataColumn<'_>],
    header_min: &[f32],
    width: f32,
) -> Vec<f32> {
    let need = |i: usize| header_min.get(i).copied().unwrap_or(0.0).max(0.0);
    let policy: Vec<ColumnWidth> = columns
        .iter()
        .enumerate()
        .map(|(i, c)| match c.width {
            ColumnWidth::Fixed(w) => ColumnWidth::Fixed(w.max(need(i))),
            ColumnWidth::Flex(m) => ColumnWidth::Flex(m.max(need(i))),
        })
        .collect();
    let fixed: f32 = policy
        .iter()
        .map(|w| match w {
            ColumnWidth::Fixed(w) => *w,
            ColumnWidth::Flex(_) => 0.0,
        })
        .sum();
    let flex_min: f32 = policy
        .iter()
        .map(|w| match w {
            ColumnWidth::Flex(m) => m.max(0.0),
            ColumnWidth::Fixed(_) => 0.0,
        })
        .sum();
    let flex_count = policy
        .iter()
        .filter(|w| matches!(w, ColumnWidth::Flex(_)))
        .count()
        .max(1) as f32;
    let spare = (width - fixed).max(0.0);
    policy
        .iter()
        .map(|w| match *w {
            ColumnWidth::Fixed(w) => w,
            ColumnWidth::Flex(min) => {
                let share = if flex_min > 0.0 {
                    spare * min.max(0.0) / flex_min
                } else {
                    spare / flex_count
                };
                share.max(min)
            }
        })
        .collect()
}

/// The width each column needs: its upper-case header caption (with the sort
/// arrow for a sortable column, so toggling a sort never makes a header clip)
/// or its widest [`DataColumn::fit_values`] value, whichever is wider, plus
/// `cell_padding` on both sides.
pub(crate) fn header_min_widths(
    ui: &Ui,
    t: &Tokens,
    columns: &[DataColumn<'_>],
    cell_padding: f32,
) -> Vec<f32> {
    columns
        .iter()
        .map(|c| {
            let values = c
                .fit
                .iter()
                .map(|v| {
                    ui.painter()
                        .layout_no_wrap(
                            v.clone(),
                            egui::FontId::proportional(t.typography.label),
                            Color32::PLACEHOLDER,
                        )
                        .size()
                        .x
                })
                .fold(0.0_f32, f32::max);
            let caption = if c.label.is_empty() {
                0.0
            } else {
                let text = if c.sortable {
                    format!("{}{}", c.label, SortDir::Desc.arrow())
                } else {
                    c.label.to_owned()
                };
                ui.fonts_mut(|f| f.layout_job(caption_job(t, &text, t.colors.subtle_foreground)))
                    .size()
                    .x
            };
            let need = caption.max(values);
            if need <= 0.0 {
                0.0
            } else {
                need.ceil() + cell_padding * 2.0
            }
        })
        .collect()
}

/// A full-width table with upper-case caption headers (click-to-sort via a
/// [`SortState`]), fixed-height rows separated by hairlines, optional row
/// tones / selection, and an optional footer strip.
///
/// Rows are clickable: [`DataTableResponse::clicked`] reports a click on a
/// row's background; interactive widgets inside cells (links, inputs) are
/// registered after the row and so take their own clicks. Cells are
/// vertically centred and clipped, numeric columns right-aligned, see
/// [`DataRow::col`]. `id_source` keys the scroll state.
///
/// Callers pre-sort their data by `sort` *before* calling this, then index
/// into the sorted vector inside `build_row`.
///
/// # Keyboard
///
/// Sortable headers and body rows are tab stops. Enter or Space on a header
/// cycles its sort direction, and on a row reports it as
/// [`DataTableResponse::clicked`]. For arrow-key navigation across cells use
/// [`data_grid`](super::data_grid).
///
/// # Accessibility
///
/// The table has the `Table` role and the name from [`DataTable::name`]; its row
/// count includes the header row. Headers are `ColumnHeader`s that report the
/// sort direction of the sorted column. Each body row is a `Row` named "Row N"
/// with its index and a selected state, and each cell is a
/// `Cell` with its column index and the column label as description.
///
/// ```
/// # use tokito_ui::{components::*, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// let columns = [
///     DataColumn::new("Part", ColumnWidth::Flex(t.sizes.control_lg)),
///     DataColumn::numeric("Price", ColumnWidth::Fixed(96.)),
/// ];
/// let mut parts: Vec<(&str, f64)> = vec![("Resistor", 0.12), ("Capacitor", 0.31)];
/// // Keep the sort and the selected row between frames.
/// let mut sort = SortState::default();
/// let mut selected = Some(0);
/// // Sort the data before drawing, as the sort state says.
/// if sort.dir != SortDir::None {
///     parts.sort_by(|a, b| match sort.column {
///         1 => a.1.total_cmp(&b.1),
///         _ => a.0.cmp(b.0),
///     });
///     if sort.dir == SortDir::Desc {
///         parts.reverse();
///     }
/// }
/// let out = data_table(
///     ui,
///     &t,
///     "parts",
///     &columns,
///     &mut sort,
///     DataTable::new(parts.len(), t.sizes.control_md)
///         .name("Parts")
///         .selected(selected),
///     |row, i| {
///         row.col(|ui| {
///             ui.label(parts[i].0);
///         });
///         row.col(|ui| {
///             ui.label(format!("${:.2}", parts[i].1));
///         });
///     },
/// );
/// if let Some(i) = out.clicked {
///     selected = Some(i);
/// }
/// # let _ = selected;
/// # });
/// ```
pub fn data_table(
    ui: &mut Ui,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    columns: &[DataColumn<'_>],
    sort: &mut SortState,
    table: DataTable<'_>,
    mut build_row: impl FnMut(&mut DataRow<'_>, usize),
) -> DataTableResponse {
    let id = ui.make_persistent_id(id_source);
    let name = table.name;
    let role = if table.view.is_some() {
        Role::Grid
    } else {
        Role::Table
    };
    let min = header_min_widths(ui, t, columns, table.cell_padding);
    let width = column_widths(columns, &min, ui.available_width())
        .iter()
        .sum::<f32>();
    let builder = if let Some(v) = &table.view {
        UiBuilder::new()
            .scope_id(v.owner)
            .sense(Sense::focusable_noninteractive())
    } else {
        UiBuilder::new().id_salt(id)
    };
    ui.scope_builder(builder.accessibility_role(role), |ui| {
        a11y::set_name(ui.ctx(), ui.unique_id(), name);
        a11y::node_by_id(ui.ctx(), ui.unique_id(), |n| {
            n.set_row_count(table.view.as_ref().map_or(table.row_count, |v| v.matching) + 1);
            n.set_column_count(columns.len());
            if table.view.as_ref().is_some_and(|v| v.multiple) {
                n.set_multiselectable();
            }
        });
        let paint = |ui: &mut Ui| {
            ui.set_min_width(width);
            paint_table(ui, t, id, columns, sort, table, &mut build_row)
        };
        if width > ui.available_width() {
            egui::ScrollArea::horizontal()
                .id_salt(id.with("horizontal"))
                .show_themed(ui, t, paint)
                .inner
        } else {
            paint(ui)
        }
    })
    .inner
}

pub(super) struct GridView<'a> {
    pub column_key: &'a dyn Fn(usize) -> Id,
    pub owner: Id,
    pub header: Option<usize>,
    pub start: usize,
    pub matching: usize,
    pub selected: &'a dyn Fn(usize) -> bool,
    pub disabled: &'a dyn Fn(usize) -> bool,
    pub tone: &'a dyn Fn(usize) -> RowTone,
    pub active: Option<(usize, usize)>,
    pub focused: bool,
    pub editing: bool,
    pub multiple: bool,
    pub clicked_col: &'a mut Option<usize>,
}
fn describe_sort(r: &Response, active: bool, dir: SortDir) {
    if active {
        a11y::node(r, |n| {
            n.set_sort_direction(if dir == SortDir::Asc {
                egui::accesskit::SortDirection::Ascending
            } else {
                egui::accesskit::SortDirection::Descending
            })
        });
    }
}
fn paint_table(
    ui: &mut Ui,
    t: &Tokens,
    id: Id,
    columns: &[DataColumn<'_>],
    sort: &mut SortState,
    table: DataTable<'_>,
    mut build_row: impl FnMut(&mut DataRow<'_>, usize),
) -> DataTableResponse {
    let DataTable {
        name: _,
        row_id,
        mut view,
        striped,
        plain,
        row_count,
        row_height,
        header_height,
        selected,
        tones,
        reveal_selected,
        framed,
        scroll,
        cell_padding,
        footer,
    } = table;
    let rtl = theme::is_rtl(ui.ctx());
    let row_height = row_height.max(t.sizes.target_size);
    let header_height = header_height
        .unwrap_or(t.sizes.table_header_height)
        .max(t.sizes.target_size);
    let footer_h = footer.as_ref().map_or(0.0, |(h, _)| *h);
    let width = ui.available_width();
    let height = if scroll {
        ui.available_height()
            .max(header_height + row_height + footer_h)
    } else {
        header_height + row_height * row_count as f32 + footer_h
    };
    let (outer, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    let radius = if framed { t.radius.md as u8 } else { 0 };
    let painter = ui.painter().clone();
    if framed {
        painter.rect_filled(outer, t.radius.rounding_md(), t.colors.popover);
    }

    let header_min = header_min_widths(ui, t, columns, cell_padding);
    let widths = column_widths(columns, &header_min, width);
    let col_rects = |row: Rect| -> Vec<(Rect, bool)> {
        let mut x = row.left();
        columns
            .iter()
            .zip(&widths)
            .map(|(c, w)| {
                let r = Rect::from_min_max(pos2(x, row.top()), pos2(x + w, row.bottom()));
                let r = if rtl {
                    r.translate(vec2(row.right() - r.right() - (x - row.left()), 0.))
                } else {
                    r
                };
                x += w;
                (r.shrink2(vec2(cell_padding, 0.0)), c.numeric)
            })
            .collect()
    };

    // ---- header -----------------------------------------------------------
    let header = Rect::from_min_size(outer.min, vec2(width, header_height));
    if framed {
        painter.rect_filled(
            header,
            egui::CornerRadius {
                nw: radius,
                ne: radius,
                sw: 0,
                se: 0,
            },
            t.colors.card,
        );
    }
    if !framed {
        painter.hline(
            header.x_range(),
            header.top() + 0.5,
            Stroke::new(t.sizes.stroke, t.colors.surface_edge()),
        );
    }
    painter.hline(
        header.x_range(),
        header.bottom() - 0.5,
        Stroke::new(t.sizes.stroke, t.colors.surface_edge()),
    );
    let header_row = ui.new_child(
        UiBuilder::new()
            .id_salt(id.with("headers"))
            .max_rect(header)
            .accessibility_role(Role::Row),
    );
    a11y::node_by_id(ui.ctx(), header_row.unique_id(), |n| n.set_row_index(0));
    for (col, ((rect, numeric), c)) in col_rects(header).into_iter().zip(columns).enumerate() {
        if c.label.is_empty() {
            continue;
        }
        let active = !plain && c.sortable && sort.column == col && sort.dir != SortDir::None;
        let label = format!("{}{}", c.label, if active { sort.dir.arrow() } else { "" });
        let ink = if active {
            t.colors.foreground
        } else {
            t.colors.subtle_foreground
        };
        let galley = ui.fonts_mut(|f| f.layout_job(caption_job(t, &label, ink)));
        let x = if numeric != rtl {
            rect.right() - galley.size().x
        } else {
            rect.left()
        };
        let pos = pos2(x, rect.center().y - galley.size().y / 2.0);
        let sortable = c.sortable && !plain;
        let hit = rect.expand2(vec2(cell_padding, 0.));
        let resp = header_row.interact(
            hit,
            id.with((
                "header",
                view.as_ref()
                    .map_or_else(|| Id::unique(col), |v| (v.column_key)(col)),
            )),
            if sortable && view.is_some() {
                Sense::CLICK
            } else if sortable {
                Sense::click()
            } else {
                Sense::hover()
            },
        );
        a11y::describe(&resp, Role::ColumnHeader, c.label);
        a11y::node(&resp, |n| n.set_column_index(col));
        describe_sort(&resp, active, sort.dir);
        if let Some(v) = view.as_ref().filter(|v| v.header == Some(col)) {
            a11y::set_active_descendant(ui.ctx(), v.owner, resp.id);
            if v.focused {
                crate::focus::paint_ring_inset(
                    ui,
                    hit.shrink(t.sizes.stroke),
                    t.radius.rounding_sm(),
                );
            }
        }
        if sortable {
            crate::focus::ring(ui, &resp);
            if resp.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            if resp.clicked() {
                sort.toggle(col);
            }
        }
        painter.with_clip_rect(rect).galley(pos, galley, ink);
    }

    // ---- body ---------------------------------------------------------------
    let body = Rect::from_min_max(
        pos2(outer.left(), header.bottom()),
        pos2(outer.right(), outer.bottom() - footer_h),
    );
    let mut clicked = None;
    let mut paint_rows = |ui: &mut Ui, range: std::ops::Range<usize>| {
        ui.spacing_mut().item_spacing = Vec2::ZERO;
        for i in range {
            let (rect, _) =
                ui.allocate_exact_size(vec2(ui.available_width(), row_height), Sense::hover());
            if !ui.is_rect_visible(rect) {
                continue;
            }
            let key = row_id.map_or_else(|| id.with(i), |f| id.with(f(i)));
            let disabled = view.as_ref().is_some_and(|v| (v.disabled)(i));
            let grid = view.is_some();
            let sense = if plain || disabled {
                Sense::hover()
            } else if grid {
                Sense::CLICK
            } else {
                Sense::click()
            };
            let resp = ui.interact(rect, key, sense);
            crate::focus::ring(ui, &resp);
            let is_selected = view
                .as_ref()
                .map_or(selected == Some(i), |v| (v.selected)(i));
            a11y::describe(&resp, Role::Row, &format!("Row {}", i + 1));
            a11y::node(&resp, |n| {
                n.set_row_index(view.as_ref().map_or(0, |v| v.start) + i + 1)
            });
            if !plain {
                a11y::selected(&resp, is_selected);
            }
            if disabled {
                a11y::disabled(&resp);
            }
            // `contains_pointer`, not `hovered`: a link or input inside the
            // row takes the hover, and the row must stay lit under it.
            let hv = crate::motion::hover(ui, resp.id, resp.contains_pointer());
            let tone = view.as_ref().map_or_else(
                || tones.get(i).copied().unwrap_or_default(),
                |v| (v.tone)(i),
            );
            let p = ui.painter();
            if striped && i % 2 == 1 {
                p.rect_filled(rect, egui::CornerRadius::ZERO, t.colors.card);
            }
            if tone == RowTone::Attention {
                p.rect_filled(rect, egui::CornerRadius::ZERO, t.colors.warning_soft);
            }
            if is_selected {
                p.rect_filled(
                    rect,
                    egui::CornerRadius::ZERO,
                    t.colors.primary_soft.gamma_multiply(t.opacity.selection),
                );
                p.rect_filled(
                    Rect::from_min_size(
                        if rtl {
                            rect.right_top() - vec2(t.spacing.half, 0.)
                        } else {
                            rect.min
                        },
                        vec2(t.spacing.half, rect.height()),
                    ),
                    egui::CornerRadius::ZERO,
                    t.colors.primary,
                );
            } else if hv > 0.001 {
                p.rect_filled(
                    rect,
                    egui::CornerRadius::ZERO,
                    t.colors.card_hover.gamma_multiply(hv * t.opacity.row_hover),
                );
            }
            let rule = rect.bottom() - 0.5;
            let clear_of_header = rule - body.top() >= crate::focus::reach(t);
            let clear_of_footer = footer_h == 0.0 || body.bottom() - rule >= crate::focus::reach(t);
            if (i + 1 < row_count || !framed || footer_h > 0.0)
                && clear_of_header
                && clear_of_footer
            {
                p.hline(
                    rect.x_range(),
                    rule,
                    Stroke::new(t.sizes.stroke, t.colors.surface_edge()),
                );
            }
            if is_selected && reveal_selected {
                ui.scroll_to_rect(rect, None);
            }
            if resp.clicked() {
                clicked = Some(i);
            }
            let cells = col_rects(rect);
            let mut row_ui = ui.new_child(a11y::parent(
                UiBuilder::new().scope_id(key.with("cells")).max_rect(rect),
                key,
            ));
            if disabled {
                row_ui.disable();
            }
            let active = view
                .as_ref()
                .and_then(|v| v.active)
                .filter(|(r, _)| *r == i)
                .map(|(_, c)| c);
            let mut row = DataRow {
                ui: &mut row_ui,
                cells: &cells,
                next: 0,
                grid,
                active,
                focused: view.as_ref().is_some_and(|v| v.focused),
                editing: view.as_ref().is_some_and(|v| v.editing),
                cell_padding,
                clicked_col: None,
                names: columns,
                column_key: view.as_ref().map(|v| v.column_key),
                owner: view.as_ref().map(|v| v.owner),
            };
            build_row(&mut row, i);
            if resp.clicked() {
                if let Some(v) = &mut view {
                    *v.clicked_col = row.clicked_col;
                }
            }
        }
    };
    let mut body_ui = ui.new_child(
        UiBuilder::new()
            .id_salt(id.with("body"))
            .max_rect(body)
            .layout(Layout::top_down(Align::Min)),
    );
    body_ui.set_clip_rect(body.intersect(ui.clip_rect()));
    body_ui.spacing_mut().item_spacing = Vec2::ZERO;
    body_ui.spacing_mut().scroll.bar_outer_margin =
        t.spacing.s1 + if framed { t.sizes.stroke } else { 0.0 };
    if scroll {
        let mut area = egui::ScrollArea::vertical()
            .id_salt(id.with("scroll"))
            .auto_shrink([false, false])
            .max_height(body.height());
        if let Some(i) = selected.filter(|_| reveal_selected) {
            area = area.vertical_scroll_offset(
                ((i as f32 + 0.5) * row_height - body.height() * 0.5)
                    .clamp(0., (row_count as f32 * row_height - body.height()).max(0.)),
            );
        }
        area.show_rows_themed(&mut body_ui, t, row_height, row_count, paint_rows);
    } else {
        let clip = body_ui.clip_rect();
        let first = ((clip.top() - body.top()) / row_height).floor() as usize;
        let last = ((clip.bottom() - body.top()) / row_height).ceil() as usize;
        body_ui.add_space(first as f32 * row_height);
        paint_rows(&mut body_ui, first..last.min(row_count));
    }

    // ---- footer ---------------------------------------------------------------
    if let Some((h, add_footer)) = footer {
        let rect = Rect::from_min_max(pos2(outer.left(), outer.bottom() - h), outer.max);
        if framed {
            painter.rect_filled(
                rect,
                egui::CornerRadius {
                    nw: 0,
                    ne: 0,
                    sw: radius,
                    se: radius,
                },
                t.colors.card,
            );
        }
        painter.hline(
            rect.x_range(),
            rect.top() + 0.5,
            Stroke::new(t.sizes.stroke, t.colors.surface_edge()),
        );
        let inner = rect.shrink2(vec2(cell_padding, 0.0));
        let mut child = ui.new_child(
            UiBuilder::new()
                .id_salt(id.with("footer"))
                .max_rect(inner)
                .layout(theme::horizontal(ui.ctx(), Align::Center)),
        );
        child.set_clip_rect(rect.intersect(ui.clip_rect()));
        child.spacing_mut().item_spacing.x = t.spacing.s5;
        add_footer(&mut child);
    }

    if framed {
        ui.painter().rect_stroke(
            outer,
            t.radius.rounding_md(),
            Stroke::new(t.sizes.stroke, t.colors.surface_edge()),
            egui::StrokeKind::Inside,
        );
    }
    DataTableResponse { clicked }
}

/// A read-only table. The header and optional totals stay outside the vertical scroller.
#[must_use]
#[non_exhaustive]
pub struct Table<'a> {
    name: &'a str,
    rows: usize,
    caption: &'a str,
    footer: &'a [&'a str],
    density: DataDensity,
    striped: bool,
    framed: bool,
    status: DataStatus<'a>,
    scroll: bool,
}
impl<'a> Table<'a> {
    /// Create a table of `rows` body rows. `name` is its accessible name.
    /// Defaults: [`DataDensity::Default`], no caption or footer, not striped,
    /// framed, [`DataStatus::Ready`] and not scrolling.
    pub fn new(name: &'a str, rows: usize) -> Self {
        Self {
            name,
            rows,
            caption: "",
            footer: &[],
            density: DataDensity::Default,
            striped: false,
            framed: true,
            status: DataStatus::Ready,
            scroll: false,
        }
    }
    setters!(
        /// Set muted text shown above the table. Empty shows nothing.
        caption: &'a str,
        /// Set a bold totals strip under the rows: one text per column, in column order. Empty shows no strip.
        footer: &'a [&'a str],
        /// Set the row height and cell padding. Default: [`DataDensity::Default`].
        density: DataDensity,
        /// Set whether every second row gets a card-coloured band. Default: `false`.
        striped: bool,
        /// Set whether the table is a rounded, bordered card with a tinted header. Default: `true`.
        framed: bool,
        /// Set the loading, empty or error state. Anything but `Ready` shows a message in place of the rows; so does a table with no rows. Default: [`DataStatus::Ready`].
        status: DataStatus<'a>,
        /// Set whether the table fills the available height and scrolls its rows, with the header and footer fixed. When `false` it is as tall as its rows. Default: `false`.
        scroll: bool,
    );
}
/// Render tabular values without sorting or row activation.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// # use tokito_ui::components::*;
/// let t = tokito_ui::theme::tokens(ui.ctx());
/// let columns = [DataColumn::new("Name", ColumnWidth::Flex(t.sizes.control_md))];
/// table(ui,&t,"parts",&columns,Table::new("Parts",1),|row,_|row.col(|ui|{ui.label("C1");}));
/// # });
/// ```
pub fn table(
    ui: &mut Ui,
    t: &Tokens,
    id: impl Hash + std::fmt::Debug,
    columns: &[DataColumn<'_>],
    opts: Table<'_>,
    row: impl FnMut(&mut DataRow<'_>, usize),
) -> Response {
    let id = ui.make_persistent_id(id);
    let response = ui
        .push_id(id, |ui| {
            if !opts.caption.is_empty() {
                ui.colored_label(t.colors.muted_foreground, opts.caption);
            }
            if opts.status.show(ui, t, opts.rows == 0) {
                return;
            }
            let pad = opts.density.pad(t);
            let height = opts.density.height(t);
            let mut config = DataTable::new(opts.rows, height)
                .name(opts.name)
                .cell_padding(pad)
                .striped(opts.striped)
                .framed(opts.framed)
                .scroll(opts.scroll);
            config.plain = true;
            if !opts.footer.is_empty() {
                let widths = column_widths(
                    columns,
                    &header_min_widths(ui, t, columns, pad),
                    ui.available_width(),
                );
                config = config.footer(height, move |ui| {
                    let mut x = ui.max_rect().left() - pad;
                    for (i, ((value, w), column)) in
                        opts.footer.iter().zip(widths).zip(columns).enumerate()
                    {
                        let left = if theme::is_rtl(ui.ctx()) {
                            ui.max_rect().center().x * 2. - x - w
                        } else {
                            x
                        };
                        let r = Rect::from_min_size(
                            pos2(left + pad, ui.max_rect().top()),
                            vec2(w - pad * 2., height),
                        );
                        cell_ui(
                            ui,
                            r,
                            column.numeric,
                            id.with(("total", i)),
                            Role::Cell,
                            |ui| {
                                ui.strong(*value);
                            },
                        );
                        x += w;
                    }
                });
            }
            let _ = data_table(ui, t, id, columns, &mut SortState::default(), config, row);
        })
        .response;
    if opts.status != DataStatus::Ready || opts.rows == 0 {
        a11y::describe(&response, Role::Table, opts.name);
    }
    opts.status.describe(&response);
    response
}
