//! Version history parts: a row in each mark and state, a day heading and the Compare-with-now key.
use super::super::super::c;
use eframe::egui;
use tokito_ui::studio::*;
use tokito_ui::Tokens;

pub(super) fn show(ui: &mut egui::Ui, t: &Tokens) {
    c::section_header(ui, t, "Version history", None);
    ui.add_space(t.spacing.s2_5);
    let s = t.studio.presence.slots;
    ui.label("A day heading, then a row for every mark");
    history_day(ui, t, "Today");
    rows(ui, t, s[2], "history_gallery");
    ui.add_space(t.spacing.s2);
    ui.label("The same rows, right to left");
    let original = tokito_ui::theme::direction(ui.ctx());
    tokito_ui::theme::set_direction(ui.ctx(), tokito_ui::theme::Direction::Rtl);
    history_day(ui, t, "Tuesday 9 Dec");
    rows(ui, t, s[2], "history_gallery_rtl");
    tokito_ui::theme::set_direction(ui.ctx(), original);
    ui.add_space(t.spacing.s2);
    ui.label("The Compare-with-now key, for a canvas bar");
    let _ = compare_legend(ui, t);
}

fn rows(ui: &mut egui::Ui, t: &Tokens, colour: egui::Color32, id: &str) {
    let views = [
        HistoryRowView::new(HistoryMark::Current, "Current version").selected(true),
        HistoryRowView::new(
            HistoryMark::Person {
                name: "Grace Hopper",
                colour,
            },
            "Grace Hopper",
        )
        .line(Some("Moved R4 and 2 other parts"))
        .meta(Some("2:10\u{2013}2:45 PM")),
        HistoryRowView::new(HistoryMark::Ai, "Tokito AI \u{b7} started by you")
            .line(Some("Placed decoupling caps"))
            .meta(Some("1:05 PM")),
        HistoryRowView::new(HistoryMark::Safety, "Before reconnecting"),
        HistoryRowView::new(HistoryMark::Named, "Sent to fab v1").strong(true),
        HistoryRowView::new(HistoryMark::Restore, "Joel restored Tuesday"),
        HistoryRowView::new(HistoryMark::NotAdded, "Your move of R4")
            .line(Some("Not added because Afnan removed R4"))
            .action(Some("Put it back")),
        HistoryRowView::new(HistoryMark::Named, "Too old to open")
            .enabled(false)
            .tooltip(Some("This version is too old to open.")),
    ];
    for (i, v) in views.iter().enumerate() {
        let _ = history_row(ui, t, (id, i), v);
    }
}
