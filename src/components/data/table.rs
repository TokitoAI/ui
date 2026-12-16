use super::*;
use crate::tokens::Tokens;
use egui::{
    pos2, vec2, Align, Color32, Layout, Rect, RichText, Sense, Stroke, Ui, UiBuilder, Vec2,
};
use std::hash::Hash;

/// Sort direction for a [`SortState`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum SortDir {
    /// Unsorted — the natural row order.
    #[default]
    None,
    /// Ascending — `A..Z`, `0..9`, oldest-first.
    Asc,
    /// Descending — `Z..A`, `9..0`, newest-first.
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
    pub column: usize,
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

    let resp = ui.add(egui::Label::new(text).sense(Sense::click()));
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
    /// Width policy — see [`ColumnWidth`].
    pub width: ColumnWidth,
    /// Right-align the header *and* the cells (price, quantity, age). Cells
    /// in a numeric column are laid out right-to-left automatically.
    pub numeric: bool,
    /// Clicking the header drives the table's [`SortState`].
    pub sortable: bool,
    /// Cell values the column must fit without eliding (13 px text, the
    /// cell font) — see [`DataColumn::fit_values`].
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

    /// Never narrower than the widest of `values` (laid out as 13 px cell
    /// text) plus the cell padding — for a column of amounts whose width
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
    /// A faint warning wash — the row needs the user's attention (no price,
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
    /// Height of the header row.
    pub header_height: f32,
    /// The selected row, painted with an accent wash and a 2 px accent bar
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
            header_height: crate::tokens::Sizes::default().table_header_height,
            selected: None,
            tones: &[],
            reveal_selected: false,
            framed: true,
            scroll: true,
            cell_padding: crate::tokens::Spacing::default().s2_5,
            footer: None,
        }
    }

    /// See [`Self::header_height`](field@Self::header_height).
    pub fn header_height(mut self, h: f32) -> Self {
        self.header_height = h;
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
    /// The row whose background was clicked (not a link / input inside it —
    /// those win the click and report through their own responses).
    pub clicked: Option<usize>,
}

/// One body row of a [`data_table`], handed to the row builder. Call
/// [`DataRow::col`] once per column, left to right.
pub struct DataRow<'u> {
    ui: &'u mut Ui,
    cells: &'u [(Rect, bool)],
    next: usize,
}

impl DataRow<'_> {
    /// Paint the next cell. The cell is a clipped child ui, vertically
    /// centred, laid out left-to-right (right-to-left in a numeric column);
    /// text that overflows truncates with `…`.
    pub fn col(&mut self, add_contents: impl FnOnce(&mut Ui)) {
        let Some(&(rect, numeric)) = self.cells.get(self.next) else {
            debug_assert!(false, "data_table row: more cells than columns");
            return;
        };
        self.next += 1;
        cell_ui(self.ui, rect, numeric, add_contents);
    }
}

/// Run `add_contents` in a clipped child of `ui` covering `rect`.
fn cell_ui(ui: &mut Ui, rect: Rect, numeric: bool, add_contents: impl FnOnce(&mut Ui)) {
    let layout = if numeric {
        Layout::right_to_left(Align::Center)
    } else {
        Layout::left_to_right(Align::Center)
    };
    let clip = rect.intersect(ui.clip_rect());
    let mut child = ui.new_child(UiBuilder::new().max_rect(rect).layout(layout));
    child.set_clip_rect(clip);
    child.style_mut().wrap_mode = Some(egui::TextWrapMode::Truncate);
    child.spacing_mut().item_spacing.x = crate::theme::tokens(ui.ctx()).spacing.s1_5;
    add_contents(&mut child);
}

/// Resolve column widths for a table `width` wide. `header_min[i]` is the
/// width column `i`'s header caption needs (text + cell padding): a column
/// is never narrower than that, whatever its [`ColumnWidth`] says, so a
/// header never clips ("PRICED" drawn as "RICED").
pub fn column_widths(columns: &[DataColumn<'_>], header_min: &[f32], width: f32) -> Vec<f32> {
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

/// The width each column needs — its upper-case header caption (the sort
/// arrow included for a sortable column, so toggling a sort never makes a
/// header clip either) or its widest [`DataColumn::fit_values`] value,
/// whichever is wider, plus `cell_padding` on both sides.
pub fn header_min_widths(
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
/// vertically centred and clipped, numeric columns right-aligned — see
/// [`DataRow::col`]. `id_source` keys the scroll state.
///
/// Callers pre-sort their data by `sort` *before* calling this, then index
/// into the sorted vector inside `build_row`.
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
    let DataTable {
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
            Stroke::new(t.sizes.stroke, t.colors.border),
        );
    }
    painter.hline(
        header.x_range(),
        header.bottom() - 0.5,
        Stroke::new(t.sizes.stroke, t.colors.border),
    );
    for (col, ((rect, numeric), c)) in col_rects(header).into_iter().zip(columns).enumerate() {
        if c.label.is_empty() {
            continue;
        }
        let active = c.sortable && sort.column == col && sort.dir != SortDir::None;
        let label = format!("{}{}", c.label, if active { sort.dir.arrow() } else { "" });
        let ink = if active {
            t.colors.foreground
        } else {
            t.colors.subtle_foreground
        };
        let galley = ui.fonts_mut(|f| f.layout_job(caption_job(t, &label, ink)));
        let x = if numeric {
            rect.right() - galley.size().x
        } else {
            rect.left()
        };
        let pos = pos2(x, rect.center().y - galley.size().y / 2.0);
        if c.sortable {
            let hit = Rect::from_min_size(pos, galley.size()).expand(t.spacing.s1);
            let resp = ui.interact(hit, id.with(("header", col)), Sense::click());
            crate::a11y::describe(&resp, egui::Role::ColumnHeader, c.label);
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
    let mut paint_rows = |ui: &mut Ui| {
        ui.spacing_mut().item_spacing = Vec2::ZERO;
        for i in 0..row_count {
            let (rect, resp) = ui.allocate_exact_size(
                crate::focus::target(t, vec2(ui.available_width(), row_height)),
                Sense::click(),
            );
            crate::focus::ring(ui, &resp);
            if !ui.is_rect_visible(rect) {
                continue;
            }
            let is_selected = selected == Some(i);
            crate::a11y::describe(&resp, egui::Role::Row, &format!("Row {}", i + 1));
            crate::a11y::selected(&resp, is_selected);
            // `contains_pointer`, not `hovered`: a link or input inside the
            // row takes the hover, and the row must stay lit under it.
            let hv = crate::motion::hover(ui, resp.id, resp.contains_pointer());
            let tone = tones.get(i).copied().unwrap_or_default();
            let p = ui.painter();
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
                    Rect::from_min_size(rect.min, vec2(t.spacing.half, rect.height())),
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
            if i + 1 < row_count || !framed || footer_h > 0.0 {
                p.hline(
                    rect.x_range(),
                    rect.bottom() - 0.5,
                    Stroke::new(t.sizes.stroke, t.colors.border),
                );
            }
            if is_selected && reveal_selected {
                ui.scroll_to_rect(rect, None);
            }
            if resp.clicked() {
                clicked = Some(i);
            }
            let cells = col_rects(rect);
            let mut row = DataRow {
                ui,
                cells: &cells,
                next: 0,
            };
            build_row(&mut row, i);
        }
    };
    let mut body_ui = ui.new_child(
        UiBuilder::new()
            .id_salt(id.with("body"))
            .max_rect(body)
            .layout(Layout::top_down(Align::Min)),
    );
    body_ui.set_clip_rect(body.intersect(ui.clip_rect()));
    if scroll {
        egui::ScrollArea::vertical()
            .id_salt(id.with("scroll"))
            .auto_shrink([false, false])
            .max_height(body.height())
            .show(&mut body_ui, |ui| paint_rows(ui));
    } else {
        paint_rows(&mut body_ui);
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
            Stroke::new(t.sizes.stroke, t.colors.border),
        );
        let inner = rect.shrink2(vec2(cell_padding * 2.0, 0.0));
        let mut child = ui.new_child(
            UiBuilder::new()
                .id_salt(id.with("footer"))
                .max_rect(inner)
                .layout(Layout::left_to_right(Align::Center)),
        );
        child.set_clip_rect(rect.intersect(ui.clip_rect()));
        child.spacing_mut().item_spacing.x = t.spacing.s5;
        add_footer(&mut child);
    }

    if framed {
        ui.painter().rect_stroke(
            outer,
            t.radius.rounding_md(),
            Stroke::new(t.sizes.stroke, t.colors.border),
            egui::StrokeKind::Inside,
        );
    }
    DataTableResponse { clicked }
}
