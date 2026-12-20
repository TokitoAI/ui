//! A keyboard group of version rows.
use super::day::history_day;
use super::row::{history_row, HistoryRowResponse, HistoryRowView};
use crate::studio::roving::TabStop;
use crate::tokens::Tokens;
use egui::Ui;

/// The rows of a [`history_list`], handed to its closure so each row joins the
/// list's keyboard group.
pub struct HistoryList<'u> {
    ui: &'u mut Ui,
    t: &'u Tokens,
    id: egui::Id,
    /// (row id, title, enabled, selected, action id) in the order added.
    rows: Vec<(egui::Id, String, bool, bool, Option<egui::Id>)>,
    added: bool,
}

impl HistoryList<'_> {
    /// Add the next row. Rows are numbered in the order added, which is the
    /// order Up and Down move through. The list sets the row's `tab_stop`.
    pub fn row(&mut self, view: HistoryRowView<'_>) -> HistoryRowResponse {
        let id = self.id.with(self.rows.len());
        let widget = self.ui.make_persistent_id(id);
        let mut view = view;
        view.tab_stop = TabStop::new(self.id).is_stop(self.ui.ctx(), widget);
        let out = history_row(self.ui, self.t, id, &view);
        self.rows.push((
            out.row.id,
            view.title.to_owned(),
            view.enabled,
            view.selected,
            out.action_id,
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
