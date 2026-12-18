//! An interactive data grid: sorting, filtering, paging, column visibility and selection on top of [`data_table`].
//!
//! Reach for [`data_grid`] when users work with many rows of data and need a
//! keyboard cursor across cells. It owns the view (order, page, hidden columns,
//! selection) in a [`GridState`] and asks you only for the data: row keys, a
//! comparison, a search test and a closure that draws one cell.
use super::*;
use crate::components::{
    engine::Align as PopupAlign, CheckState, DropdownMenu, MenuItem, Placement, Select,
    SelectPosition,
};
use crate::{
    a11y,
    components::{checkbox, search_field, text_button, ButtonKind},
    keyboard, theme, Tokens,
};
use egui::{Align, Id, Key, Response, Ui};
use std::{cmp::Ordering, collections::HashSet, num::NonZeroUsize, ops::Range};

/// The part of a grid that outlives one frame. Keep one per [`data_grid`].
#[derive(Default, Clone)]
#[non_exhaustive]
pub struct GridState {
    /// The sort key and direction. The column is an index into the `columns` slice.
    pub sort: SortState,
    /// The text in the filter box. Rows that [`GridOptions::search`] rejects are hidden; empty shows all.
    pub filter: String,
    /// The ids of the columns hidden through the Columns menu.
    pub hidden: HashSet<Id>,
    /// The keys of the selected rows. Keys no longer in [`GridOptions::new`]'s `keys` are dropped when the view is rebuilt.
    pub selected: HashSet<Id>,
    /// The zero-based page shown.
    pub page: usize,
    /// Rows per page, or `None` for all rows on one page.
    pub page_size: Option<NonZeroUsize>,
    /// The cell that holds the keyboard cursor, as a row key and a column id.
    pub active: Option<(Id, Id)>,
    anchor: Option<Id>,
    cache: Option<(u64, usize, String, usize, SortDir)>,
    order: Vec<usize>,
    editing: bool,
    header: bool,
}
/// A column of a [`data_grid`]: a [`DataColumn`] plus a stable id.
#[must_use]
#[non_exhaustive]
pub struct GridColumn<'a> {
    /// A stable id for the column; [`GridState`] names hidden and active columns by it.
    pub id: Id,
    /// The header label, width and alignment of the column.
    pub column: DataColumn<'a>,
    hideable: bool,
}
impl<'a> GridColumn<'a> {
    /// Create a column that the user can hide.
    pub fn new(id: Id, column: DataColumn<'a>) -> Self {
        Self {
            id,
            column,
            hideable: true,
        }
    }
    setters!(
        /// Set whether the Columns menu lets the user hide this column. Default: `true`.
        hideable: bool
    );
}
type Predicate<'a> = &'a dyn Fn(usize) -> bool;
type Search<'a> = &'a dyn Fn(usize, &str) -> bool;
type Compare<'a> = &'a dyn Fn(usize, usize, usize) -> Ordering;
type Footer<'a> = Box<dyn FnOnce(&mut Ui) + 'a>;
/// The data and behaviour of one [`data_grid`]. Start with [`GridOptions::new`].
///
/// Bump `revision` whenever data, key order, or search/sort logic changes.
#[non_exhaustive]
#[must_use]
pub struct GridOptions<'a> {
    name: &'a str,
    keys: &'a [Id],
    revision: u64,
    density: DataDensity,
    selection: DataSelection,
    status: DataStatus<'a>,
    filterable: bool,
    columns_menu: bool,
    page_sizes: &'a [NonZeroUsize],
    striped: bool,
    framed: bool,
    disabled: Predicate<'a>,
    tone: &'a dyn Fn(usize) -> RowTone,
    search: Option<Search<'a>>,
    compare: Option<Compare<'a>>,
    footer: Option<(f32, Footer<'a>)>,
    focus_target: Option<&'a dyn Fn(usize, usize) -> Option<Id>>,
}
impl<'a> GridOptions<'a> {
    /// Create options for a grid named `name` (its accessible name).
    ///
    /// `keys` holds one stable id per source row, in source order. `revision`
    /// tells the grid when to rebuild its sorted and filtered view: change it
    /// whenever the data, the key order or the search and compare logic changes.
    /// Defaults: single selection, default density, ready, a filter box (once
    /// [`GridOptions::search`] is set), a Columns menu, no paging menu, not
    /// striped, framed, no disabled rows, normal tones, no sorting and no footer.
    pub fn new(name: &'a str, keys: &'a [Id], revision: u64) -> Self {
        Self {
            name,
            keys,
            revision,
            density: DataDensity::Default,
            selection: DataSelection::Single,
            status: DataStatus::Ready,
            filterable: true,
            columns_menu: true,
            page_sizes: &[],
            striped: false,
            framed: true,
            disabled: &|_| false,
            tone: &|_| RowTone::Normal,
            search: None,
            compare: None,
            footer: None,
            focus_target: None,
        }
    }
    setters!(
        /// Set the row height and cell padding. Default: [`DataDensity::Default`].
        density: DataDensity,
        /// Set how many rows can be selected. Default: [`DataSelection::Single`].
        selection: DataSelection,
        /// Set the loading, empty or error state. Anything but `Ready` disables the toolbar and shows a message in place of the rows. Default: [`DataStatus::Ready`].
        status: DataStatus<'a>,
        /// Set whether a filter box is shown above the grid. It appears only when [`GridOptions::search`] is also set. Default: `true`.
        filterable: bool,
        /// Set whether a Columns menu lets the user hide columns. Default: `true`.
        columns_menu: bool,
        /// Set the rows-per-page choices offered in a menu, followed by "All rows". Empty shows no menu. Default: empty.
        page_sizes: &'a [NonZeroUsize],
        /// Set whether every second row gets a card-coloured band. Default: `false`.
        striped: bool,
        /// Set whether the grid is a rounded, bordered card with a tinted header. Default: `true`.
        framed: bool,
        /// Set a test that takes a source row index and returns `true` for a row that cannot be selected, activated or reached with the keyboard. Default: no row is disabled.
        disabled: Predicate<'a>,
        /// Set a function from a source row index to its [`RowTone`]. Default: [`RowTone::Normal`] for every row.
        tone: &'a dyn Fn(usize) -> RowTone,
    );
    /// Set the test that decides which rows match the filter text: it gets a
    /// source row index and the trimmed text and returns `true` to keep the row.
    /// Without it the grid has no filter box.
    pub fn search(mut self, f: Search<'a>) -> Self {
        self.search = Some(f);
        self
    }
    /// Set the comparison that sorts rows: it gets a source column index and two
    /// source row indices and returns their order. Without it no header sorts.
    pub fn compare(mut self, f: Compare<'a>) -> Self {
        self.compare = Some(f);
        self
    }
    /// Return a stable focus target for an embedded editor by source row and column.
    /// F2 otherwise uses the first auto-assigned widget id in the cell.
    pub fn focus_target(mut self, target: &'a dyn Fn(usize, usize) -> Option<Id>) -> Self {
        self.focus_target = Some(target);
        self
    }
    /// Pin a strip `height` points tall under the rows, drawn by `f`, for totals or counts.
    pub fn footer(mut self, height: f32, f: impl FnOnce(&mut Ui) + 'a) -> Self {
        self.footer = Some((height, Box::new(f)));
        self
    }
}
/// What happened in a [`data_grid`] this frame.
#[must_use]
pub struct GridResponse {
    /// The response of the whole grid.
    pub response: Response,
    /// The key of the row that was activated with Enter this frame.
    pub activated: Option<Id>,
    /// Whether [`GridState::selected`] changed this frame.
    pub selection_changed: bool,
    /// Whether the page, page size, hidden columns, sort or the rebuilt view changed this frame.
    pub view_changed: bool,
    /// How many rows match the filter, across all pages. Zero while the status is not ready.
    pub matching: usize,
    /// Absolute range in the filtered, sorted view on the current page.
    pub visible: Range<usize>,
}
fn refresh(state: &mut GridState, opts: &GridOptions<'_>) -> bool {
    let filter = if opts.filterable && opts.search.is_some() {
        state.filter.trim()
    } else {
        ""
    };
    let key = (
        opts.revision,
        opts.keys.len(),
        filter.to_owned(),
        state.sort.column,
        state.sort.dir,
    );
    if state.cache.as_ref() == Some(&key) {
        return false;
    }
    if let Some(old) = &state.cache {
        if old.2 != key.2 || old.3 != key.3 || old.4 != key.4 {
            state.page = 0
        }
    }
    let valid: HashSet<_> = opts.keys.iter().copied().collect();
    state.selected.retain(|id| valid.contains(id));
    state.order = (0..opts.keys.len())
        .filter(|i| filter.is_empty() || opts.search.is_none_or(|f| f(*i, filter)))
        .collect();
    if let Some(cmp) = opts.compare.filter(|_| state.sort.dir != SortDir::None) {
        state.order.sort_by(|a, b| {
            let ord = cmp(state.sort.column, *a, *b);
            if state.sort.dir == SortDir::Desc {
                ord.reverse()
            } else {
                ord
            }
        });
    }
    state.cache = Some(key);
    true
}
fn pager(ui: &mut Ui, t: &Tokens, state: &mut GridState, sizes: &[NonZeroUsize]) {
    let total = state.order.len();
    let pages = total
        .div_ceil(state.page_size.map_or(total.max(1), NonZeroUsize::get))
        .max(1);
    state.page = state.page.min(pages - 1);
    if total == 0 {
        return;
    }
    let layout = theme::horizontal(ui.ctx(), Align::Center).with_main_wrap(true);
    let row = egui::vec2(
        ui.available_width(),
        ui.spacing().interact_size.y.max(t.sizes.control_sm),
    );
    ui.allocate_ui_with_layout(row, layout, |ui| {
        ui.label(format!(
            "{} selected · {} results",
            state.selected.len(),
            total
        ));
        if !sizes.is_empty() {
            let label = |size: Option<NonZeroUsize>| {
                size.map_or_else(|| "All rows".to_owned(), |n| format!("{n} rows"))
            };
            let labels: Vec<String> = sizes
                .iter()
                .copied()
                .map(Some)
                .chain([None])
                .map(label)
                .collect();
            let mut picked = Some(state.page_size);
            let r = Select::new(ui.scope_id().with("page_size"), &mut picked)
                .width(crate::components::overlays::trigger_width_for(
                    ui,
                    t,
                    labels.iter().map(String::as_str),
                ))
                .position(SelectPosition::Popper)
                .show(ui, t, |s| {
                    for (size, text) in sizes.iter().copied().map(Some).chain([None]).zip(&labels) {
                        s.option(size, text);
                    }
                });
            if r.changed {
                if let Some(size) = picked {
                    state.page_size = size;
                    state.page = 0;
                }
            }
        }
        if state.page_size.is_some() {
            ui.label(format!("{} / {pages}", state.page + 1));
            for (label, page) in [
                ("First", 0),
                ("Previous", state.page.saturating_sub(1)),
                ("Next", (state.page + 1).min(pages - 1)),
                ("Last", pages - 1),
            ] {
                if ui
                    .add_enabled_ui(page != state.page, |ui| {
                        text_button(ui, t, ButtonKind::Secondary, label, t.sizes.control_sm)
                    })
                    .inner
                    .clicked()
                {
                    state.page = page
                }
            }
        }
    });
}
/// Draw a managed grid and return what the user did to it.
///
/// Callbacks receive original source indices, never positions in the sorted
/// view. `cell` draws the cell for a source row and a source column. Store
/// [`GridState`] between frames.
///
/// # Keyboard
///
/// Tab focuses the grid. Then:
///
/// - Arrow keys move the cell cursor; Up from the first row moves to the header
///   row. PageUp and PageDown move by a screenful of rows.
/// - Home and End move to the first and last column; with Ctrl or Cmd they also
///   move to the first and last row.
/// - Space selects the row. With [`DataSelection::Multiple`], Shift with a
///   movement key extends the selection.
/// - Enter activates the row, or on the header row sorts by the column when
///   [`GridOptions::compare`] is set.
/// - F2 moves focus into the controls of the current cell, and Escape returns it
///   to the grid.
///
/// # Accessibility
///
/// The grid has the `Grid` role and the name from [`GridOptions::new`]. Its row
/// count includes the header row, and it is multiselectable under
/// [`DataSelection::Multiple`]. Headers are `ColumnHeader`s that report the sort
/// direction, rows are `Row`s with a selected state and cells are `GridCell`s with
/// their column index. The grid points at the cell under the cursor as its active
/// descendant. A loading status marks the grid busy and an error status marks it
/// invalid.
///
/// ```
/// # use tokito_ui::{components::*, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// let parts = [("Resistor", 12), ("Capacitor", 31)];
/// let keys = [egui::Id::new("resistor"), egui::Id::new("capacitor")];
/// let columns = [
///     GridColumn::new(
///         egui::Id::new("name"),
///         DataColumn::new("Name", ColumnWidth::Flex(t.sizes.control_lg)),
///     ),
///     GridColumn::new(
///         egui::Id::new("stock"),
///         DataColumn::numeric("Stock", ColumnWidth::Fixed(96.)),
///     ),
/// ];
/// // Keep the state between frames, for example in your app struct.
/// let mut state = GridState::default();
/// let out = data_grid(
///     ui,
///     &t,
///     "parts",
///     &columns,
///     &mut state,
///     GridOptions::new("Parts", &keys, 1)
///         .selection(DataSelection::Multiple)
///         .search(&|row, text| parts[row].0.to_lowercase().contains(&text.to_lowercase()))
///         .compare(&|col, a, b| match col {
///             0 => parts[a].0.cmp(parts[b].0),
///             _ => parts[a].1.cmp(&parts[b].1),
///         }),
///     |ui, row, col| {
///         ui.label(match col {
///             0 => parts[row].0.to_owned(),
///             _ => parts[row].1.to_string(),
///         });
///     },
/// );
/// if out.selection_changed {
///     // `state.selected` holds the keys of the chosen rows.
/// }
/// # });
/// ```
pub fn data_grid(
    ui: &mut Ui,
    t: &Tokens,
    id: impl std::hash::Hash + std::fmt::Debug,
    columns: &[GridColumn<'_>],
    state: &mut GridState,
    mut opts: GridOptions<'_>,
    mut cell: impl FnMut(&mut Ui, usize, usize),
) -> GridResponse {
    let id = ui.make_persistent_id(id);
    let owner = id.with("owner");
    let before = state.selected.clone();
    let old_view = (
        state.page,
        state.page_size,
        state.hidden.clone(),
        state.sort.column,
        state.sort.dir,
    );
    let mut activated = None;
    let mut visible = 0..0;
    let mut refreshed = false;
    let response = ui
        .push_id(id, |ui| {
            let ready = opts.status == DataStatus::Ready;
            ui.add_enabled_ui(ready, |ui| {
                if opts.filterable && opts.search.is_some() {
                    search_field(
                        ui,
                        t,
                        "filter",
                        &mut state.filter,
                        "Filter rows",
                        ui.available_width(),
                    );
                }
                if opts.columns_menu && !columns.is_empty() {
                    let trigger =
                        text_button(ui, t, ButtonKind::Secondary, "Columns", t.sizes.control_sm);
                    let _ = DropdownMenu::new(ui.scope_id().with("columns"))
                        .placement(
                            Placement::below(t)
                                .align(PopupAlign::Start)
                                .side_offset(t.spacing.s1 + crate::focus::reach(t)),
                        )
                        .show(&trigger, t, |m| {
                            for col in columns {
                                let mut shown = !state.hidden.contains(&col.id);
                                let last = shown
                                    && columns
                                        .iter()
                                        .filter(|c| !state.hidden.contains(&c.id))
                                        .count()
                                        == 1;
                                let mut check = CheckState::from(shown);
                                let item = MenuItem::new(col.column.label)
                                    .disabled(!col.hideable || last)
                                    .keep_open(true);
                                if m.checkbox_item_with(item, &mut check).changed() {
                                    shown = check == CheckState::On;
                                    if shown {
                                        state.hidden.remove(&col.id);
                                    } else {
                                        state.hidden.insert(col.id);
                                    }
                                }
                            }
                        });
                }
            });
            if !ready || columns.is_empty() {
                opts.status.show(ui, t, true);
                return;
            }
            state
                .hidden
                .retain(|id| columns.iter().any(|c| c.id == *id && c.hideable));
            if state.hidden.len() == columns.len() {
                state.hidden.remove(&columns[0].id);
            }
            let cols: Vec<_> = columns
                .iter()
                .enumerate()
                .filter_map(|(i, c)| (!state.hidden.contains(&c.id)).then_some(i))
                .collect();
            if opts.compare.is_none()
                || !cols.contains(&state.sort.column)
                || !columns[state.sort.column].column.sortable
            {
                state.sort = SortState::default();
            }
            refreshed = refresh(state, &opts);
            pager(ui, t, state, opts.page_sizes);
            if opts.status.show(ui, t, state.order.is_empty()) {
                return;
            }
            let size = state
                .page_size
                .map_or(state.order.len(), NonZeroUsize::get)
                .min(state.order.len());
            let keys = opts.keys;
            let ctx = ui.ctx().clone();
            let focused = ui.is_enabled() && ctx.memory(|m| m.has_focus(owner));
            let mut moved = false;
            let mut col = cols
                .iter()
                .position(|i| Some(columns[*i].id) == state.active.map(|v| v.1))
                .unwrap_or(0);
            let eligible = |i: usize| !(opts.disabled)(state.order[i]);
            let start = state.page * size;
            let end = (start + size).min(state.order.len());
            let first = (start..end).find(|i| eligible(*i));
            let mut row = state
                .active
                .and_then(|(key, _)| {
                    (start..end).find(|i| keys[state.order[*i]] == key && eligible(*i))
                })
                .or(first);
            if row.is_none() {
                state.header = true;
            }
            let mut toggle = false;
            let mut activate = false;
            if state.editing && keyboard::take_escape(&ctx, owner) {
                state.editing = false;
                ctx.memory_mut(|m| m.request_focus(owner));
            }
            if focused && !keyboard::composing(&ctx) {
                state.editing = false;
                let rtl = theme::is_rtl(&ctx);
                let step = (ui.available_height() / opts.density.height(t))
                    .floor()
                    .max(1.) as usize;
                let last = state.order.len() - 1;
                ctx.input_mut(|input| {
                    let mods = input.modifiers;
                    let mut take = |k| input.consume_key(mods, k);
                    if let Some(index) = row {
                        let dest = if state.header && take(Key::ArrowDown) {
                            state.header = false;
                            moved = true;
                            None
                        } else if Some(index) == first && take(Key::ArrowUp) {
                            state.header = true;
                            moved = true;
                            None
                        } else if take(Key::ArrowUp) {
                            Some(index.saturating_sub(1))
                        } else if take(Key::ArrowDown) {
                            Some((index + 1).min(last))
                        } else if take(Key::PageUp) {
                            Some(index.saturating_sub(step))
                        } else if take(Key::PageDown) {
                            Some(index.saturating_add(step).min(last))
                        } else if take(Key::Home) {
                            col = 0;
                            moved = true;
                            mods.command.then_some(0)
                        } else if take(Key::End) {
                            col = cols.len() - 1;
                            moved = true;
                            mods.command.then_some(last)
                        } else {
                            None
                        };
                        if let Some(d) = dest {
                            let next = if d < index {
                                (0..=d).rev().find(|i| eligible(*i))
                            } else {
                                (d..=last).find(|i| eligible(*i))
                            };
                            if let Some(j) = next {
                                if mods.shift && opts.selection == DataSelection::Multiple {
                                    state.anchor.get_or_insert(keys[state.order[index]]);
                                }
                                state.header = false;
                                row = Some(j);
                                state.page = j / size;
                                moved = true;
                                toggle = mods.shift;
                            }
                        }
                    }
                    if take(if rtl { Key::ArrowRight } else { Key::ArrowLeft }) {
                        col = col.saturating_sub(1);
                        moved = true;
                    }
                    if take(if rtl { Key::ArrowLeft } else { Key::ArrowRight }) {
                        col = (col + 1).min(cols.len() - 1);
                        moved = true;
                    }
                    toggle |= take(Key::Space);
                    activate = take(Key::Enter);
                    if !state.header && take(Key::F2) {
                        state.editing = true;
                    }
                });
                if moved {
                    ctx.memory_mut(|m| m.move_focus(egui::FocusDirection::None));
                }
            }
            let start = state.page * size;
            visible = start..(start + size).min(state.order.len());
            let page = &state.order[visible.clone()];
            if opts.selection == DataSelection::Multiple {
                let eligible_keys: Vec<_> = page
                    .iter()
                    .filter(|i| !(opts.disabled)(**i))
                    .map(|i| keys[*i])
                    .collect();
                let count = eligible_keys
                    .iter()
                    .filter(|k| state.selected.contains(*k))
                    .count();
                let mut all = count > 0 && count == eligible_keys.len();
                let r = ui
                    .add_enabled_ui(!eligible_keys.is_empty(), |ui| {
                        theme::row(ui, |ui| checkbox(ui, t, &mut all, "Select page", None)).inner
                    })
                    .inner;
                if r.changed() {
                    for k in &eligible_keys {
                        if all {
                            state.selected.insert(*k);
                        } else {
                            state.selected.remove(k);
                        }
                    }
                } else if count > 0 && !all {
                    a11y::node(&r, |n| n.set_toggled(egui::accesskit::Toggled::Mixed));
                    let x = r.rect.left() + t.sizes.icon_button * 0.5;
                    ui.painter().hline(
                        x - t.spacing.s1..=x + t.spacing.s1,
                        r.rect.center().y,
                        (t.sizes.stroke_heavy, t.colors.primary),
                    );
                }
            }
            let active = row.filter(|_| !state.header).map(|i| (i - start, col));
            state.active = row.map(|i| (keys[state.order[i]], columns[cols[col]].id));
            if state.header && (activate || toggle) {
                if opts.compare.is_some() && columns[cols[col]].column.sortable {
                    state.sort.toggle(cols[col]);
                }
                toggle = false;
            } else if activate {
                if row
                    .and_then(|i| opts.focus_target.and_then(|f| f(state.order[i], cols[col])))
                    .is_some()
                {
                    state.editing = true;
                } else {
                    activated = state.active.map(|p| p.0);
                }
            }
            let mut sort = SortState {
                column: cols
                    .iter()
                    .position(|c| *c == state.sort.column)
                    .unwrap_or(0),
                dir: state.sort.dir,
            };
            let headers: Vec<_> = cols
                .iter()
                .map(|i| {
                    let mut c = columns[*i].column;
                    c.sortable &= opts.compare.is_some();
                    c
                })
                .collect();
            let mut clicked_col = None;
            let key = |i: usize| keys[page[i]];
            let selected = |i| state.selected.contains(&key(i));
            let disabled = |i: usize| (opts.disabled)(page[i]);
            let tone = |i: usize| (opts.tone)(page[i]);
            let mut config = DataTable::new(page.len(), opts.density.height(t))
                .name(opts.name)
                .row_id(&key)
                .cell_padding(opts.density.pad(t))
                .selected(active.map(|p| p.0))
                .reveal_selected(moved || refreshed || state.page != old_view.0)
                .framed(opts.framed)
                .striped(opts.striped);
            if let Some((h, f)) = opts.footer.take() {
                config = config.footer(h, f);
            }
            let column_key = |j: usize| columns[cols[j]].id;
            config.view = Some(table::GridView {
                column_key: &column_key,
                selected: &selected,
                disabled: &disabled,
                tone: &tone,
                active,
                header: state.header.then_some(col),
                focused,
                editing: state.editing,
                multiple: opts.selection == DataSelection::Multiple,
                clicked_col: &mut clicked_col,
                owner,
                start,
                matching: state.order.len(),
            });
            let result = data_table(ui, t, id, &headers, &mut sort, config, |r, i| {
                for (j, c) in cols.iter().enumerate() {
                    r.col(|ui| {
                        let target = opts
                            .focus_target
                            .and_then(|f| f(page[i], *c))
                            .unwrap_or_else(|| ui.next_auto_id());
                        cell(ui, page[i], *c);
                        if state.editing && active == Some((i, j)) {
                            if focused
                                && ui
                                    .ctx()
                                    .read_response(target)
                                    .is_some_and(|r| r.sense.is_focusable())
                            {
                                ui.memory_mut(|m| m.request_focus(target));
                            }
                            if ui.memory(|m| m.has_focus(target)) {
                                keyboard::claim_escape(ui.ctx(), owner);
                            } else {
                                state.editing = false;
                            }
                        }
                    });
                }
            });
            if sort.dir != state.sort.dir
                || sort.dir != SortDir::None && cols[sort.column] != state.sort.column
            {
                state.sort = SortState {
                    column: cols[sort.column],
                    dir: sort.dir,
                };
            }
            if let Some(i) = result.clicked {
                state.header = false;
                state.active = Some((key(i), columns[cols[clicked_col.unwrap_or(col)]].id));
                ctx.memory_mut(|m| m.request_focus(owner));
                toggle = true;
            }
            if let Some((key, _)) = state.active.filter(|_| toggle) {
                let shift = ctx.input(|i| i.modifiers.shift);
                let range: Vec<_> = if shift {
                    state
                        .order
                        .iter()
                        .filter(|i| !(opts.disabled)(**i))
                        .map(|i| keys[*i])
                        .collect()
                } else {
                    Vec::new()
                };
                common::select(
                    &range,
                    &mut state.selected,
                    &mut state.anchor,
                    opts.selection,
                    key,
                    shift,
                );
            }
        })
        .response;
    if visible.is_empty() {
        a11y::describe(&response, egui::Role::Grid, opts.name);
        a11y::node(&response, |n| {
            n.set_row_count(0);
            n.set_column_count(columns.len());
        });
    }
    opts.status.describe(&response);
    GridResponse {
        response,
        activated,
        selection_changed: before != state.selected,
        view_changed: refreshed
            || old_view
                != (
                    state.page,
                    state.page_size,
                    state.hidden.clone(),
                    state.sort.column,
                    state.sort.dir,
                ),
        matching: if opts.status == DataStatus::Ready && !columns.is_empty() {
            state.order.len()
        } else {
            0
        },
        visible,
    }
}
