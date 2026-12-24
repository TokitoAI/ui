//! A keyboard group of version rows.
use super::day::history_day;
use super::row::{history_row, HistoryRowResponse, HistoryRowView};
use crate::studio::roving::TabStop;
use crate::tokens::Tokens;
use egui::Ui;

use super::day::day_height;
use crate::keyboard::Axis;
use egui::{pos2, vec2, Context, Id, Key, Modifiers, Rect, UiBuilder};
use std::fmt::Debug;
use std::hash::{Hash, Hasher};

/// The rows of a [`history_list`], handed to its closure so each row joins the
/// list's keyboard group.
pub struct HistoryList<'u> {
    ui: &'u mut Ui,
    t: &'u Tokens,
    id: egui::Id,
    /// The place in the whole list of the first row added this frame (0 for
    /// `history_list`; the first drawn row for `history_list_window`).
    base: usize,
    /// (row id, title, enabled, selected, action id, rect) in the order added.
    rows: Vec<(egui::Id, String, bool, bool, Option<egui::Id>, Rect)>,
    added: bool,
}

impl HistoryList<'_> {
    /// Add the next row. Rows are numbered in the order added, which is the
    /// order Up and Down move through. The list sets the row's `tab_stop`.
    ///
    /// The row's id is its place in the list. A list that changes under the
    /// keyboard (versions added or removed) should use [`HistoryList::row_keyed`].
    pub fn row(&mut self, view: HistoryRowView<'_>) -> HistoryRowResponse {
        let id = self.id.with(self.base + self.rows.len());
        self.row_with_id(id, view)
    }

    /// Like [`HistoryList::row`], but the row's id comes from `key` (a version
    /// id), so focus stays on the same version when rows are added before it.
    pub fn row_keyed(&mut self, key: impl Hash, view: HistoryRowView<'_>) -> HistoryRowResponse {
        // egui's id salt needs `Debug`; the ruling wants `impl Hash` only.
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        key.hash(&mut hasher);
        let id = self.id.with(("key", hasher.finish()));
        self.row_with_id(id, view)
    }

    fn row_with_id(&mut self, id: Id, view: HistoryRowView<'_>) -> HistoryRowResponse {
        let widget = self.ui.make_persistent_id(id);
        let mut view = view;
        view.tab_stop = TabStop::new(self.id).is_stop(self.ui.ctx(), widget);
        let out = history_row(self.ui, self.t, id, &view);
        // A click takes the keyboard too, so keys after it stay in the list.
        if out.row.clicked() && view.enabled {
            out.row.request_focus();
        }
        self.rows.push((
            out.row.id,
            view.title.to_owned(),
            view.enabled,
            view.selected,
            out.action_id,
            out.row.rect,
        ));
        self.added = true;
        out
    }

    /// Add a day heading. It has space above unless it is the first thing in
    /// the list, is not a Tab stop and is not counted in the set.
    pub fn day(&mut self, text: &str) {
        if self.added {
            self.ui.add_space(self.t.spacing.s2);
        }
        history_day(self.ui, self.t, text);
        self.added = true;
    }

    /// The list's `Ui`, for a divider or a label between rows.
    pub fn ui(&mut self) -> &mut Ui {
        self.ui
    }
}

/// A list of version rows: a named `Role::ListBox` that is one Tab stop, with
/// Up, Down, Home and End moving focus between rows. Each row reports its
/// place in the set. The selected row is the stop the list is entered on; an
/// action link joins the Tab order only on the stop row.
///
/// ```
/// # use tokito_ui::studio::*;
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// let clicked = history_list(ui, &t, "versions", "Versions", |list| {
///     list.day("Today");
///     let a = list.row(HistoryRowView::new(HistoryMark::Current, "Current version").selected(true));
///     let b = list.row(HistoryRowView::new(HistoryMark::Named, "Sent to fab v1"));
///     a.row.clicked() || b.row.clicked()
/// });
/// assert!(!clicked);
/// # });
/// ```
pub fn history_list<R>(
    ui: &mut Ui,
    t: &Tokens,
    id_salt: impl std::hash::Hash + std::fmt::Debug,
    label: &str,
    add: impl FnOnce(&mut HistoryList<'_>) -> R,
) -> R {
    let id = ui.make_persistent_id(id_salt);
    let mut out = None;
    crate::a11y::group(ui, id, egui::Role::ListBox, label, |ui| {
        let mut list = HistoryList {
            ui,
            t,
            id,
            base: 0,
            rows: Vec::new(),
            added: false,
        };
        out = Some(add(&mut list));
        let rows = std::mem::take(&mut list.rows);
        let items: Vec<(egui::Id, &str, bool)> = rows
            .iter()
            .map(|(i, l, e, ..)| (*i, l.as_str(), *e))
            .collect();
        let owned: Vec<Option<egui::Id>> = rows.iter().map(|r| r.4).collect();
        let selected = rows.iter().position(|r| r.3).unwrap_or(0);
        TabStop::new(id).finish_owned(
            ui.ctx(),
            &items,
            &owned,
            selected,
            crate::keyboard::Axis::Vertical,
            false,
        );
        let total = rows.len();
        for (n, (row_id, ..)) in rows.iter().enumerate() {
            crate::a11y::node_by_id(ui.ctx(), *row_id, |nd| {
                nd.set_position_in_set(n + 1);
                nd.set_size_of_set(total);
            });
        }
    });
    out.expect("the list closure always runs")
}

/// What one entry of a [`history_list_window`] is, so the window can place it
/// without drawing it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum HistoryItem {
    /// A day heading, added with [`HistoryList::day`].
    Day,
    /// A row with a title only, added with [`HistoryList::row`].
    Row,
    /// A row with a second line or an action, added with [`HistoryList::row`].
    RowTwoLines,
}

/// What a [`history_list_window`] drew this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[must_use]
#[non_exhaustive]
pub struct HistoryWindow {
    /// The first item drawn.
    pub start: usize,
    /// One past the last item drawn.
    pub end: usize,
    /// A row or its action holds keyboard focus, or a key is taking focus to a
    /// row that is not drawn yet.
    pub focused: bool,
}

type Drawn = (Id, String, bool, bool, Option<Id>, Rect);

/// Where the drawn items sit in the whole list.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Span {
    first: usize,
    end: usize,
    top: f32,
    total: f32,
    first_row: usize,
    rows: usize,
}

fn row_height(t: &Tokens, kind: HistoryItem) -> f32 {
    match kind {
        HistoryItem::RowTwoLines => t.studio.history.row_two_line,
        _ => t.studio.history.row_one_line,
    }
}

/// The vertical room item `i` takes in the list, its gap included.
fn step(t: &Tokens, gap: f32, i: usize, kind: HistoryItem) -> f32 {
    match kind {
        HistoryItem::Day => {
            let above = if i > 0 { t.spacing.s2 } else { 0.0 };
            above + day_height(t) + gap + t.spacing.s1
        }
        _ => row_height(t, kind) + gap,
    }
}

/// The items whose room meets `lo..hi` (content y) and the rows before them.
/// One pass, no allocation.
fn span(t: &Tokens, gap: f32, items: &[HistoryItem], lo: f32, hi: f32) -> Span {
    let n = items.len();
    let mut s = Span {
        first: n,
        end: n,
        top: 0.0,
        total: 0.0,
        first_row: 0,
        rows: 0,
    };
    let mut y = 0.0;
    for (i, &kind) in items.iter().enumerate() {
        let h = step(t, gap, i, kind);
        if s.first == n && y + h > lo {
            s.first = i;
            s.top = y;
            s.first_row = s.rows;
        }
        if s.first != n && s.end == n && y >= hi {
            s.end = i;
        }
        if kind != HistoryItem::Day {
            s.rows += 1;
        }
        y += h;
    }
    s.total = y;
    if s.first == n {
        s.top = y;
        s.first_row = s.rows;
    }
    s
}

/// The content y and height of row `ordinal`, counting rows only.
fn row_y(t: &Tokens, gap: f32, items: &[HistoryItem], ordinal: usize) -> Option<(f32, f32)> {
    let mut y = 0.0;
    let mut n = 0;
    for (i, &kind) in items.iter().enumerate() {
        if kind != HistoryItem::Day {
            if n == ordinal {
                return Some((y, row_height(t, kind)));
            }
            n += 1;
        }
        y += step(t, gap, i, kind);
    }
    None
}

/// A long [`history_list`]: the same list box, rows and keys, but only the
/// items that show (and a few past each edge) are drawn. `items` says what
/// each entry is; `add(list, i)` adds entry `i` with [`HistoryList::day`] for
/// a [`HistoryItem::Day`] and [`HistoryList::row`] otherwise. It scrolls
/// itself and fills the height left. Up, Down, Home, End, PageUp and PageDown
/// reach rows that are not drawn yet, and each row reports its place in the
/// whole set. Returns what was drawn and whether the list holds the keyboard.
///
/// Tab enters on the selected row when it is drawn, else on the first row that
/// shows. Scrolling the focused row out of the window with the wheel drops
/// focus (`focused` turns false). Typeahead searches drawn rows only; extras
/// added with [`HistoryList::ui`] are not placed by the window and break it;
/// PageUp and PageDown count enabled rows inside the window but all rows across
/// its edge.
///
/// ```
/// # use tokito_ui::studio::*;
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// let items = [HistoryItem::Day, HistoryItem::Row, HistoryItem::RowTwoLines];
/// let window = history_list_window(ui, &t, "versions", "Versions", &items, |list, i| {
///     match items[i] {
///         HistoryItem::Day => list.day("Today"),
///         HistoryItem::Row => {
///             let _ = list.row(HistoryRowView::new(HistoryMark::Current, "Current version"));
///         }
///         _ => {
///             let _ = list.row(HistoryRowView::new(HistoryMark::Named, "Sent to fab v1").line(Some("Joel")));
///         }
///     }
/// });
/// assert_eq!((window.start, window.end), (0, 3));
/// # });
/// ```
pub fn history_list_window(
    ui: &mut Ui,
    t: &Tokens,
    id_salt: impl Hash + Debug,
    label: &str,
    items: &[HistoryItem],
    mut add: impl FnMut(&mut HistoryList<'_>, usize),
) -> HistoryWindow {
    let id = ui.make_persistent_id(id_salt);
    let max_h = ui.available_height().max(0.0);
    let mut out = HistoryWindow::default();
    ui.scope_builder(
        UiBuilder::new()
            .id_salt(id.with("region"))
            .accessibility_role(egui::Role::ScrollView),
        |ui| {
            ui.spacing_mut().scroll.floating = true;
            let area = egui::ScrollArea::vertical()
                .id_salt(id.with("scroll"))
                .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::VisibleWhenNeeded)
                .auto_shrink([false, false])
                .max_height(max_h)
                .animated(!crate::motion::reduced(ui.ctx()));
            crate::components::layout::with_scrollbars(ui, t, |ui, style| {
                area.show_viewport(ui, |ui, viewport| {
                    ui.set_style(style);
                    out = window_body(ui, t, id, label, items, &mut add, viewport);
                })
            });
        },
    );
    out
}

fn window_body(
    ui: &mut Ui,
    t: &Tokens,
    id: Id,
    label: &str,
    items: &[HistoryItem],
    add: &mut impl FnMut(&mut HistoryList<'_>, usize),
    viewport: Rect,
) -> HistoryWindow {
    let gap = ui.spacing().item_spacing.y;
    let overscan = t.studio.history.row_two_line * 4.0;
    let s = span(
        t,
        gap,
        items,
        (viewport.min.y - overscan).max(0.0),
        viewport.max.y + overscan,
    );
    let s = if s.first == items.len() && !items.is_empty() {
        // Past the end (the list shrank): draw the last screenful, where the
        // scroll area clamps to this pass.
        span(
            t,
            gap,
            items,
            (s.total - viewport.height() - overscan).max(0.0),
            s.total + 1.0,
        )
    } else {
        s
    };
    let mut out = HistoryWindow {
        start: s.first,
        end: s.end,
        focused: false,
    };
    crate::a11y::group(ui, id, egui::Role::ListBox, label, |ui| {
        let origin = ui.cursor().min;
        ui.add_space(s.top);
        let mut list = HistoryList {
            ui,
            t,
            id,
            base: s.first_row,
            rows: Vec::new(),
            added: s.first > 0,
        };
        for (i, kind) in items.iter().enumerate().take(s.end).skip(s.first) {
            let before = list.rows.len();
            add(&mut list, i);
            debug_assert_eq!(
                list.rows.len() - before,
                usize::from(*kind != HistoryItem::Day),
                "item {i} was not added as a {:?}",
                kind
            );
        }
        let HistoryList { rows, .. } = list;
        let filled = ui.cursor().min.y - origin.y;
        ui.add_space((s.total - filled).max(0.0));
        out.focused = window_keys(ui, t, id, items, &s, &rows, origin, gap);
    });
    out
}

enum Resolved {
    Focus(usize),
    /// (target row, moving down, already turned once)
    Wait(usize, bool, bool),
    Drop,
}

/// Where a pending move lands: a drawn enabled row in its direction, else
/// keep scrolling that way, else the nearest enabled row the other way.
fn resolve(target: usize, down: bool, turned: bool, rows: &[Drawn], s: &Span) -> Resolved {
    let lo = s.first_row;
    let hi = s.first_row + rows.len();
    if target < lo || target >= hi {
        return Resolved::Wait(target, down, turned);
    }
    let k = target - lo;
    let ahead = if down {
        (k..rows.len()).find(|&j| rows[j].2)
    } else {
        (0..=k).rev().find(|&j| rows[j].2)
    };
    if let Some(j) = ahead {
        return Resolved::Focus(j);
    }
    if down && hi < s.rows {
        return Resolved::Wait(hi, down, turned);
    }
    if !down && lo > 0 {
        return Resolved::Wait(lo - 1, down, turned);
    }
    let behind = if down {
        (0..k).rev().find(|&j| rows[j].2)
    } else {
        (k + 1..rows.len()).find(|&j| rows[j].2)
    };
    match behind {
        Some(j) => Resolved::Focus(j),
        // Nothing enabled from the target to this end: look back the other
        // way, once, past the drawn rows (lands on the origin at worst).
        None if !turned && down && lo > 0 => Resolved::Wait(lo - 1, false, true),
        None if !turned && !down && hi < s.rows => Resolved::Wait(hi, true, true),
        None => Resolved::Drop,
    }
}

/// A key on focused drawn row `k` whose target is past the drawn rows: consume
/// it and return (target row, moving down). Keys inside the window are left
/// for the roving group.
fn jump(ctx: &Context, k: usize, rows: &[Drawn], s: &Span) -> Option<(usize, bool)> {
    let page = crate::theme::tokens(ctx).keyboard.page_size.max(1);
    let abs = s.first_row + k;
    let drawn_end = s.first_row + rows.len();
    let above = s.first_row > 0;
    let below = drawn_end < s.rows;
    let first_on = rows.iter().position(|r| r.2);
    let last_on = rows.iter().rposition(|r| r.2);
    let take = |key| ctx.input_mut(|i| i.consume_key(Modifiers::NONE, key));
    let target = if above && first_on == Some(k) && take(Key::ArrowUp) {
        Some((abs - 1, false))
    } else if below && last_on == Some(k) && take(Key::ArrowDown) {
        Some((abs + 1, true))
    } else if above && take(Key::Home) {
        Some((0, true))
    } else if below && take(Key::End) {
        Some((s.rows - 1, false))
    } else if above && abs < s.first_row + page && take(Key::PageUp) {
        Some((abs.saturating_sub(page), false))
    } else if below && abs + page >= drawn_end && take(Key::PageDown) {
        Some(((abs + page).min(s.rows - 1), true))
    } else {
        None
    };
    if target.is_some() {
        ctx.memory_mut(|m| m.move_focus(egui::FocusDirection::None));
    }
    target
}

/// Keys past the window, the roving stop, scrolling to focus, and each row's
/// place in the whole set. Returns whether the list holds the keyboard.
#[allow(clippy::too_many_arguments)]
fn window_keys(
    ui: &mut Ui,
    t: &Tokens,
    id: Id,
    items: &[HistoryItem],
    s: &Span,
    rows: &[Drawn],
    origin: egui::Pos2,
    gap: f32,
) -> bool {
    let ctx = ui.ctx().clone();
    let pass = ctx.cumulative_pass_nr();
    let focus = ctx.memory(|m| m.focused());
    let at = focus.and_then(|f| rows.iter().position(|r| r.0 == f));
    let key = id.with("window_target");
    // (target row, moving down, pass it was last kept in, row the move began on,
    // already turned once)
    let mut pending = ctx
        .data(|d| d.get_temp::<(usize, bool, u64, Id, bool)>(key))
        .filter(|p| pass.saturating_sub(p.2) <= 1)
        .map(|p| (p.0, p.1, p.3, p.4));
    // Focus went to anything but the origin row (which may be out of the
    // window by now), or the list shrank: the move is over.
    if pending.is_some_and(|p| (focus.is_some() && focus != Some(p.2)) || p.0 >= s.rows) {
        pending = None;
    }
    if pending.is_none() && !crate::keyboard::composing(&ctx) {
        if let Some(k) = at.filter(|&k| rows[k].2) {
            pending = jump(&ctx, k, rows, s).map(|(target, down)| (target, down, rows[k].0, false));
        }
    }
    let mut reveal = None;
    if let Some((target, down, from, turned)) = pending {
        match resolve(target, down, turned, rows, s) {
            Resolved::Focus(k) => {
                ctx.memory_mut(|m| m.request_focus(rows[k].0));
                reveal = Some(rows[k].5);
                pending = None;
            }
            Resolved::Wait(next, d, turned) => pending = Some((next, d, from, turned)),
            Resolved::Drop => pending = None,
        }
    }
    let named: Vec<(Id, &str, bool)> = rows.iter().map(|r| (r.0, r.1.as_str(), r.2)).collect();
    let owned: Vec<Option<Id>> = rows.iter().map(|r| r.4).collect();
    let clip = ui.clip_rect();
    let selected = rows
        .iter()
        .position(|r| r.3)
        .or_else(|| rows.iter().position(|r| r.2 && r.5.intersects(clip)))
        .unwrap_or(0);
    // A row that just gained focus (Tab, click, AccessKit) is scrolled into view.
    if let Some(k) = at.filter(|&k| !ctx.memory(|m| m.had_focus_last_frame(rows[k].0))) {
        reveal = Some(rows[k].5);
    }
    if let Some(k) =
        TabStop::new(id).finish_owned(&ctx, &named, &owned, selected, Axis::Vertical, false)
    {
        reveal = Some(rows[k].5);
    }
    if let Some(rect) = reveal {
        ui.scroll_to_rect(rect, None);
    }
    match pending {
        Some((target, down, from, turned)) => {
            if let Some((y, h)) = row_y(t, gap, items, target) {
                let rect = Rect::from_min_size(
                    pos2(origin.x, origin.y + y),
                    vec2(ui.max_rect().width(), h),
                );
                ui.scroll_to_rect(rect, None);
            }
            ctx.data_mut(|d| d.insert_temp(key, (target, down, pass, from, turned)));
            ctx.request_repaint();
        }
        None => ctx.data_mut(|d| d.remove::<(usize, bool, u64, Id, bool)>(key)),
    }
    for (n, r) in rows.iter().enumerate() {
        crate::a11y::node_by_id(&ctx, r.0, |nd| {
            nd.set_position_in_set(s.first_row + n + 1);
            nd.set_size_of_set(s.rows);
        });
    }
    let focus = ctx.memory(|m| m.focused());
    pending.is_some() || focus.is_some_and(|f| rows.iter().any(|r| r.0 == f || r.4 == Some(f)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::studio::{HistoryMark, HistoryRowView};

    /// The window's steps put every row where `history_list` draws it.
    #[test]
    fn the_steps_match_the_drawn_list() {
        let t = Tokens::dark();
        let items: Vec<HistoryItem> = (0..30)
            .map(|i| match i % 7 {
                0 => HistoryItem::Day,
                3 => HistoryItem::RowTwoLines,
                _ => HistoryItem::Row,
            })
            .collect();
        egui::__run_test_ui(|ui| {
            let gap = ui.spacing().item_spacing.y;
            let start = ui.cursor().min.y;
            let mut tops = Vec::new();
            let mut bottom = 0.0;
            history_list(ui, &t, "steps", "Versions", |list| {
                for k in &items {
                    let view = HistoryRowView::new(HistoryMark::Named, "Row");
                    match k {
                        HistoryItem::Day => list.day("Day"),
                        HistoryItem::Row => tops.push(list.row(view).row.rect.top() - start),
                        HistoryItem::RowTwoLines => {
                            tops.push(list.row(view.line(Some("Line"))).row.rect.top() - start)
                        }
                    }
                }
                bottom = list.ui().cursor().min.y - start;
            });
            for (n, top) in tops.iter().enumerate() {
                let (y, _) = row_y(&t, gap, &items, n).expect("a row");
                assert!((y - top).abs() < 0.5, "row {n}: step {y}, drawn {top}");
            }
            let s = span(&t, gap, &items, 0.0, f32::INFINITY);
            assert!(
                (s.total - bottom).abs() < 0.5,
                "total {} vs drawn {bottom}",
                s.total
            );
            assert_eq!((s.first, s.end, s.rows), (0, items.len(), tops.len()));
        });
    }

    #[test]
    fn a_span_starts_at_the_item_that_meets_its_top() {
        let t = Tokens::dark();
        let gap = 4.0;
        let items = [HistoryItem::Row; 100];
        let h = t.studio.history.row_one_line + gap;
        let s = span(&t, gap, &items, h * 10.5, h * 20.0);
        assert_eq!((s.first, s.end, s.first_row, s.rows), (10, 20, 10, 100));
        assert!((s.top - h * 10.0).abs() < 0.01);
    }
}
