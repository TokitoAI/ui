use crate::components::*;
use crate::tokens::Tokens;
use crate::{icons, lerp_color};
use egui::{
    pos2, vec2, Align, Color32, Layout, Rect, Response, RichText, Sense, Stroke, TextStyle, Ui,
    UiBuilder, Vec2,
};
use std::hash::Hash;

// ---------------------------------------------------------------------------
// table
// ---------------------------------------------------------------------------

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
        .color(if active { t.text } else { t.text_2 });

    let resp = ui.add(egui::Label::new(text).sense(Sense::click()));
    crate::a11y::describe(&resp, egui::Role::ColumnHeader, label);
    crate::focus::ring(ui, t, &resp);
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
            header_height: 38.0,
            selected: None,
            tones: &[],
            reveal_selected: false,
            framed: true,
            scroll: true,
            cell_padding: 10.0,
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
    child.spacing_mut().item_spacing.x = 6.0;
    add_contents(&mut child);
}

/// Resolve column widths for a table `width` wide. `header_min[i]` is the
/// width column `i`'s header caption needs (text + cell padding): a column
/// is never narrower than that, whatever its [`ColumnWidth`] says, so a
/// header never clips ("PRICED" drawn as "RICED").
fn column_widths(columns: &[DataColumn<'_>], header_min: &[f32], width: f32) -> Vec<f32> {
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
fn header_min_widths(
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
                ui.fonts_mut(|f| f.layout_job(caption_job(&text, t.text_2)))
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

/// Upper-case caption text with a little tracking — table headers and card
/// section labels ("OFFERS · INDIA ₹").
pub(crate) fn caption_job(text: &str, color: Color32) -> egui::text::LayoutJob {
    let mut job = egui::text::LayoutJob::default();
    job.append(
        &text.to_uppercase(),
        0.0,
        egui::text::TextFormat {
            font_id: egui::FontId::proportional(11.0),
            color,
            extra_letter_spacing: 0.5,
            ..Default::default()
        },
    );
    job
}

/// An upper-case, tracked, muted caption — a card's section label
/// ("PRICE BREAKS · DIGIKEY", "ON THIS BOARD"). Matches [`data_table`]'s
/// header captions.
pub fn caption_label(ui: &mut Ui, t: &Tokens, text: &str) -> Response {
    ui.label(caption_job(text, t.text_2))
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
    let radius = if framed { t.radius_md as u8 } else { 0 };
    let painter = ui.painter().clone();
    if framed {
        painter.rect_filled(outer, t.rounding_md(), t.bg_chrome);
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
            t.card,
        );
    }
    if !framed {
        painter.hline(
            header.x_range(),
            header.top() + 0.5,
            Stroke::new(t.stroke, t.border_soft),
        );
    }
    painter.hline(
        header.x_range(),
        header.bottom() - 0.5,
        Stroke::new(t.stroke, t.border_soft),
    );
    for (col, ((rect, numeric), c)) in col_rects(header).into_iter().zip(columns).enumerate() {
        if c.label.is_empty() {
            continue;
        }
        let active = c.sortable && sort.column == col && sort.dir != SortDir::None;
        let label = format!("{}{}", c.label, if active { sort.dir.arrow() } else { "" });
        let ink = if active { t.text } else { t.text_2 };
        let galley = ui.fonts_mut(|f| f.layout_job(caption_job(&label, ink)));
        let x = if numeric {
            rect.right() - galley.size().x
        } else {
            rect.left()
        };
        let pos = pos2(x, rect.center().y - galley.size().y / 2.0);
        if c.sortable {
            let hit = Rect::from_min_size(pos, galley.size()).expand(t.space_1);
            let resp = ui.interact(hit, id.with(("header", col)), Sense::click());
            crate::a11y::describe(&resp, egui::Role::ColumnHeader, c.label);
            crate::focus::ring(ui, t, &resp);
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
            crate::focus::ring(ui, t, &resp);
            if !ui.is_rect_visible(rect) {
                continue;
            }
            let is_selected = selected == Some(i);
            crate::a11y::describe(&resp, egui::Role::Row, &format!("Row {}", i + 1));
            crate::a11y::selected(&resp, is_selected);
            // `contains_pointer`, not `hovered`: a link or input inside the
            // row takes the hover, and the row must stay lit under it.
            let hv = hover_t(ui, resp.id, resp.contains_pointer());
            let tone = tones.get(i).copied().unwrap_or_default();
            let p = ui.painter();
            if tone == RowTone::Attention {
                p.rect_filled(rect, egui::CornerRadius::ZERO, t.warning_soft);
            }
            if is_selected {
                p.rect_filled(
                    rect,
                    egui::CornerRadius::ZERO,
                    t.accent_soft.gamma_multiply(0.75),
                );
                p.rect_filled(
                    Rect::from_min_size(rect.min, vec2(t.space_half, rect.height())),
                    egui::CornerRadius::ZERO,
                    t.accent,
                );
            } else if hv > 0.001 {
                p.rect_filled(
                    rect,
                    egui::CornerRadius::ZERO,
                    t.card_hover.gamma_multiply(hv * 0.7),
                );
            }
            if i + 1 < row_count || !framed || footer_h > 0.0 {
                p.hline(
                    rect.x_range(),
                    rect.bottom() - 0.5,
                    Stroke::new(t.stroke, t.border_soft),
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
                t.card,
            );
        }
        painter.hline(
            rect.x_range(),
            rect.top() + 0.5,
            Stroke::new(t.stroke, t.border_soft),
        );
        let inner = rect.shrink2(vec2(cell_padding * 2.0, 0.0));
        let mut child = ui.new_child(
            UiBuilder::new()
                .id_salt(id.with("footer"))
                .max_rect(inner)
                .layout(Layout::left_to_right(Align::Center)),
        );
        child.set_clip_rect(rect.intersect(ui.clip_rect()));
        child.spacing_mut().item_spacing.x = t.space_5;
        add_footer(&mut child);
    }

    if framed {
        ui.painter().rect_stroke(
            outer,
            t.rounding_md(),
            Stroke::new(t.stroke, t.border_soft),
            egui::StrokeKind::Inside,
        );
    }
    DataTableResponse { clicked }
}

/// One line of a [`cell_text`] stack.
#[derive(Clone, Copy)]
#[non_exhaustive]
#[must_use]
pub struct CellText<'a> {
    text: &'a str,
    size: f32,
    color: Color32,
    mono: bool,
    badge: Option<(&'a str, PillColors)>,
}

impl<'a> CellText<'a> {
    /// A 13 px proportional line in `color`.
    pub fn new(text: &'a str, color: Color32) -> Self {
        Self {
            text,
            size: 13.0,
            color,
            mono: false,
            badge: None,
        }
    }

    /// A pill after the text on this line ("Best", "USD only"). The pill is
    /// never elided — the text gives way first — and it sits on this line
    /// only, so it can't squeeze a neighbouring line (a SKU under a
    /// distributor name) into `…`.
    pub fn badge(mut self, t: &Tokens, text: &'a str, style: PillStyle) -> Self {
        self.badge = Some((text, PillColors::of(t, style)));
        self
    }

    /// Set the point size (the secondary line of a two-line cell is ~11.5).
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// Render in the monospace family (part numbers, designators).
    pub fn mono(mut self) -> Self {
        self.mono = true;
        self
    }
}

/// One or more stacked lines of text as a single block, vertically centred
/// in the cell / row it is placed in and elided with `…` at the available
/// width — a table cell's "MPN over manufacturer". Senses hover so callers
/// can attach a tooltip.
pub fn cell_text(ui: &mut Ui, lines: &[CellText<'_>]) -> Response {
    let max_w = ui.available_width();
    let laid: Vec<CellLine> = lines
        .iter()
        .map(|l| {
            let font = if l.mono {
                egui::FontId::monospace(l.size)
            } else {
                egui::FontId::proportional(l.size)
            };
            let pill = l
                .badge
                .map(|(text, colors)| (pill_galley(ui, text), colors));
            let pill_w = pill
                .as_ref()
                .map_or(0.0, |(g, _)| pill_size(g).x + PILL_GAP);
            let text = elided(ui, l.text, font, l.color, (max_w - pill_w).max(0.0));
            CellLine { text, pill }
        })
        .collect();
    let gap = 2.0;
    let w = laid
        .iter()
        .map(|l| l.size().x)
        .fold(0.0_f32, f32::max)
        .min(max_w);
    let h =
        laid.iter().map(|l| l.size().y).sum::<f32>() + gap * laid.len().saturating_sub(1) as f32;
    let (rect, response) = ui.allocate_exact_size(vec2(w, h), Sense::hover());
    let right_aligned = ui.layout().horizontal_placement() == Align::Max;
    let mut y = rect.top();
    for (line, l) in laid.into_iter().zip(lines) {
        let size = line.size();
        let x = if right_aligned {
            rect.right() - size.x
        } else {
            rect.left()
        };
        let cy = y + size.y / 2.0;
        let text_w = line.text.size().x;
        let text_h = line.text.size().y;
        ui.painter()
            .galley(pos2(x, cy - text_h / 2.0), line.text, l.color);
        if let Some((g, colors)) = line.pill {
            let s = pill_size(&g);
            let r = Rect::from_min_size(pos2(x + text_w + PILL_GAP, cy - s.y / 2.0), s);
            paint_pill(ui, r, g, colors);
        }
        y += size.y + gap;
    }
    response
}

/// One laid-out [`cell_text`] line: its text and optional trailing pill.
struct CellLine {
    text: std::sync::Arc<egui::Galley>,
    pill: Option<(std::sync::Arc<egui::Galley>, PillColors)>,
}

impl CellLine {
    fn size(&self) -> Vec2 {
        match &self.pill {
            Some((g, _)) => {
                let s = pill_size(g);
                vec2(
                    self.text.size().x + PILL_GAP + s.x,
                    self.text.size().y.max(s.y),
                )
            }
            None => self.text.size(),
        }
    }
}

/// A small caption-over-value tile (`caption` muted, `value` in primary
/// ink), `width` wide — one tier in a row of price breaks, one figure in a
/// stat strip. `highlighted` marks the one in use with an accent wash and
/// border.
///
/// `clickable` makes it a button (a price-break tier that jumps to that
/// quantity): it senses clicks, eases a hover wash and border in, darkens
/// while pressed and shows a pointing-hand cursor. A plain figure passes
/// `false` and stays inert — no hover state that promises an action.
pub fn stat_tile(
    ui: &mut Ui,
    t: &Tokens,
    caption: &str,
    value: &str,
    highlighted: bool,
    width: f32,
    clickable: bool,
) -> Response {
    let cap = elided(
        ui,
        caption,
        egui::FontId::proportional(t.typography.detail),
        t.text_2,
        width - t.space_4_5,
    );
    let val = elided(
        ui,
        value,
        egui::FontId::proportional(t.typography.label),
        t.text,
        width - t.space_4_5,
    );
    let h = t.space_2_5 + cap.size().y + t.space_half + val.size().y + t.space_2_5;
    let sense = if clickable {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(crate::focus::target(t, vec2(width, h)), sense);
    crate::focus::ring(ui, t, &response);
    crate::a11y::describe(
        &response,
        if clickable {
            egui::Role::Button
        } else {
            egui::Role::Label
        },
        &format!("{caption} {value}"),
    );
    let (hv, pressed) = if clickable {
        if response.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        (
            hover_t(ui, response.id, response.hovered()),
            response.is_pointer_button_down_on(),
        )
    } else {
        (0.0, false)
    };
    let (mut fill, border) = if highlighted {
        (
            lerp_color(t.accent_soft.gamma_multiply(0.75), t.accent_soft, hv),
            Some(t.accent.gamma_multiply(0.45 + 0.35 * hv)),
        )
    } else if hv > 0.001 {
        (
            lerp_color(t.card, t.card_hover, hv),
            Some(t.border.gamma_multiply(hv)),
        )
    } else {
        (t.card, None)
    };
    if pressed {
        fill = lerp_color(fill, t.bg, 0.35);
    }
    ui.painter().rect_filled(rect, t.rounding_sm(), fill);
    if let Some(b) = border {
        ui.painter().rect_stroke(
            rect.shrink(t.stroke * 0.5),
            t.rounding_sm(),
            Stroke::new(t.stroke, b),
            egui::StrokeKind::Inside,
        );
    }
    let cap_h = cap.size().y;
    ui.painter().galley(
        pos2(rect.left() + t.space_2_5, rect.top() + t.space_2_5),
        cap,
        t.text_2,
    );
    ui.painter().galley(
        pos2(
            rect.left() + t.space_2_5,
            rect.top() + t.space_2_5 + cap_h + t.space_half,
        ),
        val,
        t.text,
    );
    response
}

/// Lay `text` out on one line, eliding with `…` past `max_width`.
pub(crate) fn elided(
    ui: &Ui,
    text: &str,
    font: egui::FontId,
    color: Color32,
    max_width: f32,
) -> std::sync::Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::single_section(
        text.to_owned(),
        egui::text::TextFormat {
            font_id: font,
            color,
            ..Default::default()
        },
    );
    job.wrap = egui::text::TextWrapping {
        max_width: max_width.max(0.0),
        max_rows: 1,
        break_anywhere: true,
        overflow_character: Some('…'),
    };
    ui.fonts_mut(|f| f.layout_job(job))
}

/// Height of every [`result_row`] (and [`result_row_skeleton`]).
pub const RESULT_ROW_HEIGHT: f32 = 56.0;

/// What one [`result_row`] shows. Build with [`ResultRow::new`] and the
/// chained setters; everything but the title is optional.
///
/// ```text
/// TITLE  aside  [badge] [badge]                    meta
/// subtitle                                       [chip]
/// ```
#[derive(Clone, Default)]
#[non_exhaustive]
#[must_use]
pub struct ResultRow<'a> {
    title: &'a str,
    mono: bool,
    aside: &'a str,
    badges: Vec<(&'a str, PillStyle)>,
    subtitle: &'a str,
    meta: &'a str,
    chip: &'a str,
    selected: bool,
}

impl<'a> ResultRow<'a> {
    /// A row headed by `title` (13.5 px, primary ink).
    pub fn new(title: &'a str) -> Self {
        Self {
            title,
            ..Default::default()
        }
    }

    /// Render the title in the monospace family (a part number).
    pub fn mono(mut self) -> Self {
        self.mono = true;
        self
    }

    /// Muted text right after the title on the first line (a manufacturer).
    /// Elides before the title does.
    pub fn aside(mut self, text: &'a str) -> Self {
        self.aside = text;
        self
    }

    /// A pill after the title (and aside) on the first line — "Exact",
    /// "Obsolete". Pills are never elided; the text gives way.
    pub fn badge(mut self, text: &'a str, style: PillStyle) -> Self {
        self.badges.push((text, style));
        self
    }

    /// The muted second line (a description).
    pub fn subtitle(mut self, text: &'a str) -> Self {
        self.subtitle = text;
        self
    }

    /// Right-aligned text on the first line ("₹787.33 · 7,606 in stock").
    pub fn meta(mut self, text: &'a str) -> Self {
        self.meta = text;
        self
    }

    /// A neutral pill right-aligned on the second line (a package, "0603").
    pub fn chip(mut self, text: &'a str) -> Self {
        self.chip = text;
        self
    }

    /// Paint the row with the accent wash (the picked / in-progress row).
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }
}

/// A full-width, two-line, hover-highlighted clickable row for search
/// results and pickers — see [`ResultRow`] for what it can show. Every text
/// run elides with `…` rather than wrapping, so rows keep a fixed
/// [`RESULT_ROW_HEIGHT`] rhythm; pills never elide.
///
/// `id_source` must be stable per row (results reorder between queries).
pub fn result_row(
    ui: &mut Ui,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    row: &ResultRow<'_>,
) -> Response {
    let width = ui.available_width();
    let rect = ui.allocate_space(vec2(width, RESULT_ROW_HEIGHT)).1;
    let response = ui.interact(rect, egui::Id::unique(id_source), Sense::click());
    crate::a11y::describe(&response, egui::Role::ListBoxOption, row.title);
    crate::a11y::selected(&response, row.selected);
    crate::focus::ring(ui, t, &response);
    let hv = hover_t(ui, response.id, response.hovered());
    let bg = if row.selected {
        t.accent_soft
    } else {
        t.card_hover.gamma_multiply(hv)
    };
    if bg.a() > 0 {
        ui.painter().rect_filled(rect, t.rounding_sm(), bg);
    }
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let pad = t.space_3;
    let gap = t.space_2;
    let small = TextStyle::Small.resolve(ui.style());

    // Right column: meta over chip.
    let meta_g = (!row.meta.is_empty()).then(|| {
        elided(
            ui,
            row.meta,
            egui::FontId::proportional(t.typography.compact),
            t.text_2,
            width * 0.4,
        )
    });
    let chip = (!row.chip.is_empty()).then(|| {
        (
            pill_galley(ui, row.chip),
            PillColors::of(t, PillStyle::Tone(BannerKind::Info)),
        )
    });
    let right_w = meta_g
        .as_ref()
        .map_or(0.0, |g| g.size().x)
        .max(chip.as_ref().map_or(0.0, |(g, _)| pill_size(g).x));
    let text_w = (width
        - pad * 2.0
        - if right_w > 0.0 {
            right_w + t.space_4
        } else {
            0.0
        })
    .max(0.0);

    // First line: title, aside, then the pills.
    let pills: Vec<_> = row
        .badges
        .iter()
        .map(|(text, style)| (pill_galley(ui, text), PillColors::of(t, *style)))
        .collect();
    let pills_w: f32 = pills.iter().map(|(g, _)| pill_size(g).x + gap).sum();
    let title_font = if row.mono {
        egui::FontId::monospace(t.typography.button)
    } else {
        egui::FontId::proportional(t.typography.button)
    };
    let title_g = elided(
        ui,
        row.title,
        title_font,
        t.text,
        (text_w - pills_w).max(0.0),
    );
    let aside_room = text_w - pills_w - title_g.size().x - gap;
    let aside_g = (!row.aside.is_empty() && aside_room >= t.space_5).then(|| {
        elided(
            ui,
            row.aside,
            egui::FontId::proportional(t.typography.compact),
            t.text_2,
            aside_room,
        )
    });
    let sub_g = elided(ui, row.subtitle, small, t.text_3, text_w);

    let pill_h = pills
        .iter()
        .map(|(g, _)| pill_size(g).y)
        .chain(chip.as_ref().map(|(g, _)| pill_size(g).y))
        .fold(0.0_f32, f32::max);
    let line1_h = title_g.size().y.max(pill_h);
    let line2_h = if row.subtitle.is_empty() && chip.is_none() {
        0.0
    } else {
        sub_g
            .size()
            .y
            .max(chip.as_ref().map_or(0.0, |(g, _)| pill_size(g).y))
    };
    let line_gap = if line2_h > 0.0 { t.space_1 } else { 0.0 };
    let top = rect.center().y - (line1_h + line_gap + line2_h) / 2.0;
    let y1 = top + line1_h / 2.0;
    let y2 = top + line1_h + line_gap + line2_h / 2.0;

    let painter = ui.painter();
    let mut x = rect.left() + pad;
    let title_size = title_g.size();
    painter.galley(pos2(x, y1 - title_size.y / 2.0), title_g, t.text);
    x += title_size.x + gap;
    if let Some(g) = aside_g {
        let s = g.size();
        painter.galley(pos2(x, y1 - s.y / 2.0), g, t.text_2);
        x += s.x + gap;
    }
    for (g, colors) in pills {
        let s = pill_size(&g);
        paint_pill(
            ui,
            Rect::from_min_size(pos2(x, y1 - s.y / 2.0), s),
            g,
            colors,
        );
        x += s.x + gap;
    }
    if line2_h > 0.0 {
        let s = sub_g.size();
        ui.painter()
            .galley(pos2(rect.left() + pad, y2 - s.y / 2.0), sub_g, t.text_3);
    }
    let right = rect.right() - pad;
    if let Some(g) = meta_g {
        let s = g.size();
        ui.painter()
            .galley(pos2(right - s.x, y1 - s.y / 2.0), g, t.text_2);
    }
    if let Some((g, colors)) = chip {
        let s = pill_size(&g);
        paint_pill(
            ui,
            Rect::from_min_size(pos2(right - s.x, y2 - s.y / 2.0), s),
            g,
            colors,
        );
    }
    response
}

/// A [`result_row`]-sized loading placeholder: pulsing bars where the title,
/// subtitle and meta will be. Show a few while a search is in flight.
pub fn result_row_skeleton(ui: &mut Ui, t: &Tokens, index: usize) -> Response {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(vec2(width, RESULT_ROW_HEIGHT), Sense::hover());
    let time = crate::motion::time(ui);
    // Stagger rows so the list shimmers rather than blinking in unison.
    let pulse = 0.5 + 0.5 * (time * 3.2 - index as f32 * 0.6).sin();
    let base = if t.dark { t.card_hover } else { t.border_soft };
    let fill = lerp_color(base, t.border_strong, pulse * 0.45);
    let pad = t.space_3;
    // Vary the bar lengths a little per row.
    let vary = [1.0, 0.8, 0.9, 0.7][index % 4];
    let bars = [
        Rect::from_min_size(
            pos2(rect.left() + pad, rect.center().y - t.space_3_5),
            vec2(150.0 * vary, t.space_3),
        ),
        Rect::from_min_size(
            pos2(rect.left() + pad, rect.center().y + t.space_1),
            vec2((width * 0.5 * vary).min(320.0), t.space_2_5),
        ),
        Rect::from_min_size(
            pos2(rect.right() - pad - 110.0, rect.center().y - t.space_3_5),
            vec2(110.0, t.space_3),
        ),
    ];
    for bar in bars {
        ui.painter().rect_filled(bar, t.rounding_xs(), fill);
    }

    response
}

#[cfg(all(test, feature = "testing"))]
mod data_table_tests {
    use super::*;
    use egui::Pos2;

    #[test]
    fn flex_columns_take_the_remainder_but_never_drop_below_their_minimum() {
        crate::testing::both(|| {
            let cols = [
                DataColumn::new("a", ColumnWidth::Fixed(100.0)),
                DataColumn::new("b", ColumnWidth::Flex(50.0)),
                DataColumn::new("c", ColumnWidth::Flex(150.0)),
            ];
            let w = column_widths(&cols, &[], 500.0);
            assert_eq!(w, vec![100.0, 100.0, 300.0]);
            // Narrower than the fixed + minimums: minimums hold (content clips).
            let w = column_widths(&cols, &[], 200.0);
            assert_eq!(w, vec![100.0, 50.0, 150.0]);
            crate::testing::picture(
                "data/flex_columns_take_the_remainder_but_never_drop_below_their_minimum",
                [470.0, 150.0],
                |ui, t| {
                    let columns = [
                        DataColumn::new("Part", ColumnWidth::Flex(100.0)),
                        DataColumn::new("Priced", ColumnWidth::Fixed(96.0)),
                    ];
                    let _ = data_table(
                        ui,
                        t,
                        "table",
                        &columns,
                        &mut SortState::default(),
                        DataTable::new(2, 36.0),
                        |row, i| {
                            row.col(|ui| {
                                ui.label(["AP2112", "SOT-23"][i]);
                            });
                            row.col(|ui| {
                                ui.label("$0.40");
                            });
                        },
                    );
                },
            );
        });
    }

    #[test]
    fn toolbar_controls_share_one_centre_line_and_the_left_field_shrinks() {
        crate::testing::both(|| {
            let ctx = egui::Context::default();
            let t = crate::testing::test_tokens();
            ctx.set_fonts(crate::testing::fonts());
            let _ = crate::testing::measure(&ctx, egui::RawInput::default(), |_| {});
            let mut widths = Vec::new();
            for width in [900.0_f32, 520.0] {
                let (mut chip, mut field, mut field_w) = (Rect::NOTHING, Rect::NOTHING, 0.0);
                let (mut add, mut more, mut boards) = (Rect::NOTHING, Rect::NOTHING, Rect::NOTHING);
                let input = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(width, 200.0))),
                    ..Default::default()
                };
                let _ = crate::testing::measure(&ctx, input, |ui| {
                    let mut q = String::new();
                    toolbar(
                        ui,
                        &t,
                        34.0,
                        |ui| {
                            chip = filter_chip(ui, &t, "All", Some(7), true, None, 34.0).rect;
                            field_w = ui.available_width().min(280.0);
                            field = search_field(ui, &t, "tb_q", &mut q, "Filter", field_w).rect;
                        },
                        |ui| {
                            add = text_button(ui, &t, ButtonKind::Primary, "Add part", 34.0).rect;
                            more =
                                icon_text_button(ui, &t, ButtonKind::Secondary, "x", "", 34.0).rect;
                            // The inner text edit's rect: centred in the 34 px field.
                            boards = number_input(
                                ui,
                                &t,
                                "tb_n",
                                1,
                                1,
                                9,
                                64.0,
                                NumberInputStyle::Field,
                            )
                            .response
                            .rect;
                        },
                    );
                });
                let cy = chip.center().y;
                for r in [chip, field, add, more, boards] {
                    assert!((r.center().y - cy).abs() < 0.5, "{r:?} off the centre line");
                }
                // (`search_field` / `number_input` report their inner text
                // edit, centred in a 34 px frame; the rest are the control.)
                for r in [chip, add, more] {
                    assert!((r.height() - 34.0).abs() < 0.5, "{r:?} not 34 tall");
                }
                // The "⋯" is a square button.
                assert!((more.width() - 34.0).abs() < 0.5);
                // The field (chip, gap, then `field_w` wide) never runs under
                // the right-hand group, and is what gives way when narrow.
                let right_start = [add, more, boards]
                    .iter()
                    .map(|r| r.left())
                    .fold(f32::MAX, f32::min);
                let field_right = chip.right() + t.space_2 + field_w;
                assert!(
                    field_right <= right_start - t.space_4 + 0.5,
                    "field ends at {field_right}, right group starts at {right_start}"
                );
                widths.push(field_w);
            }
            assert_eq!(widths[0], 280.0);
            assert!(widths[1] < 280.0, "the field shrinks first: {widths:?}");
            crate::testing::picture(
                "data/toolbar_controls_share_one_centre_line_and_the_left_field_shrinks",
                [470.0, 150.0],
                |ui, t| {
                    toolbar(
                        ui,
                        t,
                        t.header_height,
                        |ui| {
                            ui.label("Results");
                        },
                        |ui| {
                            ui.button("Export").clicked();
                        },
                    );
                },
            );
        });
    }

    #[test]
    fn a_column_is_never_narrower_than_its_header_needs() {
        crate::testing::both(|| {
            let cols = [
                DataColumn::new("a", ColumnWidth::Fixed(60.0)),
                DataColumn::new("b", ColumnWidth::Flex(50.0)),
                DataColumn::new("c", ColumnWidth::Fixed(100.0)),
            ];
            // A 60 px fixed column whose caption needs 72 grows to 72; the flex
            // column's minimum rises to its caption too and it absorbs the rest.
            let w = column_widths(&cols, &[72.0, 90.0, 40.0], 400.0);
            assert_eq!(w, vec![72.0, 228.0, 100.0]);
            let w = column_widths(&cols, &[72.0, 90.0, 40.0], 100.0);
            assert_eq!(w, vec![72.0, 90.0, 100.0]);
            crate::testing::picture(
                "data/a_column_is_never_narrower_than_its_header_needs",
                [470.0, 150.0],
                |ui, t| {
                    let columns = [
                        DataColumn::new("Part", ColumnWidth::Flex(100.0)),
                        DataColumn::new("Priced", ColumnWidth::Fixed(96.0)),
                    ];
                    let _ = data_table(
                        ui,
                        t,
                        "table",
                        &columns,
                        &mut SortState::default(),
                        DataTable::new(2, 36.0),
                        |row, i| {
                            row.col(|ui| {
                                ui.label(["AP2112", "SOT-23"][i]);
                            });
                            row.col(|ui| {
                                ui.label("$0.40");
                            });
                        },
                    );
                },
            );
        });
    }

    #[test]
    fn headers_fit_their_columns_in_a_rendered_table() {
        crate::testing::both(|| {
            // "Priced" in a 60 px column with 14 px cell padding used to render
            // as "RICED": the caption was clipped to the 32 px inner rect.
            let ctx = egui::Context::default();
            let t = crate::testing::test_tokens();
            let mut checked = false;
            let _ = crate::testing::measure(&ctx, egui::RawInput::default(), |ui| {
                let cols = [
                    DataColumn::new("Distributor", ColumnWidth::Flex(110.0)).unsorted(),
                    DataColumn::numeric("Unit @2500", ColumnWidth::Fixed(60.0)).unsorted(),
                    DataColumn::numeric("Priced", ColumnWidth::Fixed(60.0)).unsorted(),
                ];
                let need = header_min_widths(ui, &t, &cols, 14.0);
                let widths = column_widths(&cols, &need, 420.0);
                for (col, (w, n)) in cols.iter().zip(widths.iter().zip(&need)) {
                    // The caption's own width fits inside the padded cell.
                    let g = ui.fonts_mut(|f| f.layout_job(caption_job(col.label, t.text_2)));
                    assert!(*w - 28.0 + 0.5 >= g.size().x, "{} clips", col.label);
                    assert!(*w >= *n);
                }
                assert!(widths[2] > 60.0, "\"Priced\" needed more than 60 px");
                checked = true;
            });
            assert!(checked);
            crate::testing::picture(
                "data/headers_fit_their_columns_in_a_rendered_table",
                [470.0, 150.0],
                |ui, t| {
                    let columns = [
                        DataColumn::new("Part", ColumnWidth::Flex(100.0)),
                        DataColumn::new("Priced", ColumnWidth::Fixed(96.0)),
                    ];
                    let _ = data_table(
                        ui,
                        t,
                        "table",
                        &columns,
                        &mut SortState::default(),
                        DataTable::new(2, 36.0),
                        |row, i| {
                            row.col(|ui| {
                                ui.label(["AP2112", "SOT-23"][i]);
                            });
                            row.col(|ui| {
                                ui.label("$0.40");
                            });
                        },
                    );
                },
            );
        });
    }

    #[test]
    fn a_fit_column_widens_to_its_widest_value() {
        crate::testing::both(|| {
            let ctx = egui::Context::default();
            let t = crate::testing::test_tokens();
            let mut checked = false;
            let _ = crate::testing::measure(&ctx, egui::RawInput::default(), |ui| {
                let totals = vec!["₹4,840.00".to_string(), "₹9,50,681.25".to_string()];
                let cols = [
                    DataColumn::new("Distributor", ColumnWidth::Flex(110.0)).unsorted(),
                    DataColumn::numeric("Total", ColumnWidth::Fixed(60.0))
                        .unsorted()
                        .fit_values(&totals),
                ];
                let need = header_min_widths(ui, &t, &cols, 10.0);
                let widths = column_widths(&cols, &need, 420.0);
                let widest = ui
                    .painter()
                    .layout_no_wrap(
                        totals[1].clone(),
                        egui::FontId::proportional(13.0),
                        Color32::WHITE,
                    )
                    .size()
                    .x;
                assert!(widths[1] - 20.0 + 0.5 >= widest, "{widths:?} < {widest}");
                // The flex column gives way.
                assert!((widths[0] + widths[1] - 420.0).abs() < 0.5);
                checked = true;
            });
            assert!(checked);
            crate::testing::picture(
                "data/a_fit_column_widens_to_its_widest_value",
                [470.0, 150.0],
                |ui, t| {
                    let columns = [
                        DataColumn::new("Part", ColumnWidth::Flex(100.0)),
                        DataColumn::new("Priced", ColumnWidth::Fixed(96.0)),
                    ];
                    let _ = data_table(
                        ui,
                        t,
                        "table",
                        &columns,
                        &mut SortState::default(),
                        DataTable::new(2, 36.0),
                        |row, i| {
                            row.col(|ui| {
                                ui.label(["AP2112", "SOT-23"][i]);
                            });
                            row.col(|ui| {
                                ui.label("$0.40");
                            });
                        },
                    );
                },
            );
        });
    }

    /// Paint `lines` in a `width`-wide left-to-right cell; return what the
    /// cell allocated.
    fn cell_rect(width: f32, lines: impl Fn(&Tokens) -> Vec<CellText<'static>>) -> Rect {
        let ctx = egui::Context::default();
        let t = crate::testing::test_tokens();
        let mut out = Rect::NOTHING;
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(width, 200.0))),
            ..Default::default()
        };
        let _ = crate::testing::measure(&ctx, input, |ui| {
            out = cell_text(ui, &lines(&t)).rect;
        });
        out
    }

    #[test]
    fn a_line_badge_sits_on_its_own_line_and_never_elides_the_others() {
        crate::testing::both(|| {
            let sku = |t: &Tokens| CellText::new("497-6063-1-ND", t.text_3).size(11.0).mono();
            // Without a badge: the SKU line's width.
            let plain = cell_rect(400.0, |t| vec![CellText::new("DigiKey", t.text), sku(t)]);
            // With a badge on the first line only: the block widens to the
            // badged line, but no wider than needed — the SKU keeps its width.
            let badged = cell_rect(400.0, |t| {
                vec![
                    CellText::new("DigiKey", t.text).badge(t, "Best", PillStyle::Solid),
                    sku(t),
                ]
            });
            assert!(badged.width() >= plain.width());
            let ctx = egui::Context::default();
            let _ = crate::testing::measure(&ctx, egui::RawInput::default(), |ui| {
                let sku_w = ui
                    .painter()
                    .layout_no_wrap(
                        "497-6063-1-ND".into(),
                        egui::FontId::monospace(11.0),
                        Color32::WHITE,
                    )
                    .size()
                    .x;
                assert!(badged.width() >= sku_w - 0.5, "SKU line was squeezed");
            });
            // The pill is taller than a 13 px line, so the badged line grows
            // the block a little rather than overlapping the SKU below.
            assert!(badged.height() >= plain.height());
            crate::testing::picture(
                "data/a_line_badge_sits_on_its_own_line_and_never_elides_the_others",
                [470.0, 150.0],
                |ui, t| {
                    cell_text(ui, &[sku(t), CellText::new("In stock", t.text_2)]);
                },
            );
        });
    }

    #[test]
    fn result_rows_keep_one_height_with_or_without_extras() {
        crate::testing::both(|| {
            let ctx = egui::Context::default();
            let t = crate::testing::test_tokens();
            let mut heights = Vec::new();
            let _ = crate::testing::measure(&ctx, egui::RawInput::default(), |ui| {
                let plain = result_row(ui, &t, "a", &ResultRow::new("LM358"));
                let rich = result_row(
                    ui,
                    &t,
                    "b",
                    &ResultRow::new("STM32F103C8T6")
                        .mono()
                        .aside("STMicroelectronics")
                        .badge("Exact", PillStyle::Tone(BannerKind::Accent))
                        .badge("Obsolete", PillStyle::Tone(BannerKind::Warning))
                        .subtitle("ARM Cortex-M3 MCU")
                        .meta("₹787.33 · 7,606 in stock")
                        .chip("LQFP-48"),
                );
                let skeleton = result_row_skeleton(ui, &t, 0);
                heights = vec![
                    plain.rect.height(),
                    rich.rect.height(),
                    skeleton.rect.height(),
                ];
            });
            assert_eq!(heights, vec![RESULT_ROW_HEIGHT; 3]);
            crate::testing::picture(
                "data/result_rows_keep_one_height_with_or_without_extras",
                [470.0, 150.0],
                |ui, t| {
                    result_row(ui, t, "one", &ResultRow::new("AP2112"));
                    result_row(
                        ui,
                        t,
                        "two",
                        &ResultRow::new("AP2112")
                            .subtitle("Regulator")
                            .chip("In stock"),
                    );
                },
            );
        });
    }
}

/// Height of one [`tree_row`].
pub const TREE_ROW_HEIGHT: f32 = 30.0;
/// Indent per nesting level of a [`tree_row`].
pub const TREE_INDENT: f32 = 14.0;
/// Deepest level a [`tree_row`] still indents; deeper rows line up with it,
/// so a deep tree never pushes its labels out of a narrow sidebar.
const MAX_INDENT_LEVELS: usize = 8;

/// What one [`tree_row`] shows.
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
#[must_use]
pub struct TreeRowView<'a> {
    /// 0 for a top-level row.
    pub depth: usize,
    pub glyph: &'a str,
    pub label: &'a str,
    /// `Some(open)` draws a disclosure caret; `None` (a leaf) leaves its
    /// space empty so labels stay aligned.
    pub expanded: Option<bool>,
    pub selected: bool,
}

impl<'a> TreeRowView<'a> {
    /// Start with an unselected leaf at the root of the tree.
    pub fn new(glyph: &'a str, label: &'a str) -> Self {
        Self {
            depth: 0,
            glyph,
            label,
            expanded: None,
            selected: false,
        }
    }
}

/// A [`tree_row`]'s clicks: the row itself, and the caret apart from it.
#[must_use]
pub struct TreeRowResponse {
    pub response: Response,
    /// The caret was clicked: open or close the row, don't select it.
    pub toggled: bool,
}

/// One row of a nested tree (a sidebar of folders): indent, caret, glyph and
/// an elided label. Hover eases in `card_hover`; selected uses
/// `accent_soft`, like [`crate::components::list_row`].
pub fn tree_row(
    ui: &mut Ui,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    view: &TreeRowView<'_>,
) -> TreeRowResponse {
    let id = ui.make_persistent_id(id_source);
    let (rect, _) =
        ui.allocate_exact_size(vec2(ui.available_width(), TREE_ROW_HEIGHT), Sense::hover());
    let response = ui.interact(rect, id, Sense::click());
    crate::a11y::describe(&response, egui::Role::TreeItem, view.label);
    crate::a11y::selected(&response, view.selected);
    crate::focus::ring(ui, t, &response);
    let indent = t.space_2 + TREE_INDENT * view.depth.min(MAX_INDENT_LEVELS) as f32;
    let caret_rect = Rect::from_min_size(
        pos2(rect.left() + indent, rect.top()),
        crate::focus::target(t, vec2(t.icon_md, rect.height())),
    );
    // Registered after the row, so it wins the click where they overlap.
    let caret = view
        .expanded
        .map(|_| ui.interact(caret_rect, id.with("caret"), Sense::click()));
    let hv = hover_t(ui, id, response.hovered());
    let bg = if view.selected {
        t.accent_soft
    } else {
        t.card_hover.gamma_multiply(hv)
    };
    let painter = ui.painter_at(rect);
    if bg.a() > 0 {
        painter.rect_filled(rect, t.rounding_sm(), bg);
    }
    if let (Some(open), Some(caret)) = (view.expanded, &caret) {
        crate::a11y::expanded(&response, open);
        crate::a11y::describe(caret, egui::Role::DisclosureTriangle, view.label);
        crate::a11y::expanded(caret, open);
        crate::focus::ring(ui, t, caret);
        let ink = lerp_color(t.text_3, t.text, hover_t(ui, caret.id, caret.hovered()));
        painter.text(
            caret_rect.center(),
            egui::Align2::CENTER_CENTER,
            if open {
                icons::ph::CARET_DOWN
            } else {
                icons::ph::CARET_RIGHT
            },
            icons::font(t.typography.caption),
            ink,
        );
    }
    let ink = if view.selected {
        t.text
    } else {
        lerp_color(t.text_2, t.text, hv)
    };
    let glyph_x = caret_rect.right() + t.space_half;
    painter.text(
        pos2(glyph_x + (t.space_2 - t.stroke), rect.center().y),
        egui::Align2::CENTER_CENTER,
        view.glyph,
        icons::font(t.icon_base),
        ink,
    );
    let label_x = glyph_x + t.space_3_5 + t.space_2;
    let galley = crate::components::elided(
        ui,
        view.label,
        TextStyle::Body.resolve(ui.style()),
        ink,
        rect.right() - t.space_2 - label_x,
    );
    painter.galley(
        pos2(label_x, rect.center().y - galley.size().y / 2.0),
        galley,
        ink,
    );
    let toggled = caret.as_ref().is_some_and(Response::clicked)
        || (response.has_focus()
            && view.expanded.is_some_and(|open| {
                let left = open != crate::theme::is_rtl(ui.ctx());
                ui.input_mut(|i| {
                    i.consume_key(
                        egui::Modifiers::NONE,
                        if left {
                            egui::Key::ArrowLeft
                        } else {
                            egui::Key::ArrowRight
                        },
                    )
                })
            }));
    if toggled || response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    TreeRowResponse {
        response: response.on_hover_text(view.label),
        toggled,
    }
}
