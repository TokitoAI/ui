//! Version history parts: a row in each mark and state, a day heading and the Compare-with-now key.
use super::super::super::c;
use eframe::egui;
use tokito_ui::studio::*;
use tokito_ui::Tokens;

pub(super) fn show(ui: &mut egui::Ui, t: &Tokens) {
    c::section_header(ui, t, "Version history", None);
    ui.add_space(t.spacing.s2_5);
    let s = t.studio.presence.slots;
    ui.label("A list with a day heading: one Tab stop, arrows move between rows");
    list(ui, t, s[2], "history_gallery", "Today");
    ui.add_space(t.spacing.s2);
    ui.label("The same list, right to left");
    let original = tokito_ui::theme::direction(ui.ctx());
    tokito_ui::theme::set_direction(ui.ctx(), tokito_ui::theme::Direction::Rtl);
    list(ui, t, s[2], "history_gallery_rtl", "Tuesday 9 Dec");
    tokito_ui::theme::set_direction(ui.ctx(), original);
    ui.add_space(t.spacing.s2);
    ui.label("A long list drawn as a window: only the rows that show are laid out");
    long_list(ui, t);
    ui.add_space(t.spacing.s2);
    ui.label("A single row and a day heading on their own");
    history_day(ui, t, "Yesterday");
    let _ = history_row(
        ui,
        t,
        "history_gallery_single",
        &HistoryRowView::new(HistoryMark::Named, "Sent to fab v1").strong(true),
    );
    ui.add_space(t.spacing.s2);
    ui.label("The Compare-with-now key, for a canvas bar");
    let _ = compare_legend(ui, t);
}

fn list(ui: &mut egui::Ui, t: &Tokens, colour: egui::Color32, id: &str, day: &str) {
    history_list(ui, t, id, "Versions", |list| {
        list.day(day);
        let _ =
            list.row(HistoryRowView::new(HistoryMark::Current, "Current version").selected(true));
        let _ = list.row(
            HistoryRowView::new(
                HistoryMark::Person {
                    name: "Grace Hopper",
                    colour,
                },
                "Grace Hopper",
            )
            .line(Some("Moved R4 and 2 other parts"))
            .meta(Some("2:10\u{2013}2:45 PM")),
        );
        let _ = list.row(
            HistoryRowView::new(HistoryMark::NotAdded, "Your move of R4")
                .line(Some("Not added because Afnan removed R4"))
                .action(Some("Put it back")),
        );
        let _ = list.row(
            HistoryRowView::new(HistoryMark::Named, "Too old to open")
                .enabled(false)
                .tooltip(Some("This version is too old to open.")),
        );
    });
}

fn long_list(ui: &mut egui::Ui, t: &Tokens) {
    let items: Vec<HistoryItem> = (0..2_000)
        .map(|i| {
            if i % 25 == 0 {
                HistoryItem::Day
            } else {
                HistoryItem::Row
            }
        })
        .collect();
    let width = ui.available_width().min(360.0);
    ui.allocate_ui(egui::vec2(width, 240.0), |ui| {
        let _ = history_list_window(
            ui,
            t,
            "history_gallery_window",
            "Versions",
            &items,
            |list, i| {
                if items[i] == HistoryItem::Day {
                    list.day(&format!("Day {}", i / 25 + 1));
                } else {
                    let title = format!("Version {i}");
                    let _ = list.row(HistoryRowView::new(HistoryMark::Named, &title));
                }
            },
        );
    });
}
