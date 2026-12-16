#[path = "overlays/dates.rs"]
mod overlays_dates;
#[path = "overlays/dialogs.rs"]
mod overlays_dialogs;
#[path = "overlays/floating.rs"]
mod overlays_floating;
#[path = "overlays/menus.rs"]
mod overlays_menus;
#[path = "overlays/pickers.rs"]
mod overlays_pickers;
use super::super::*;
impl Gallery {
    pub(crate) fn overlays(&mut self, ui: &mut egui::Ui, t: &Tokens) {
        c::section_header(ui, t, "Export", None);
        let formats = ["PDF", "SVG", "PNG"];
        c::select(
            ui,
            t,
            "format",
            formats[self.format],
            t.spacing.s8 * 4.0,
            |ui| {
                for (i, format) in formats.iter().enumerate() {
                    if c::select_option(ui, t, format, i == self.format) {
                        self.format = i;
                    }
                }
            },
        );
        if c::text_button_sized(
            ui,
            t,
            c::ButtonKind::Primary,
            c::ButtonSize::Md,
            "Open dialog",
        )
        .clicked()
        {
            self.dialog = true;
        }
        c::modal(
            ui.ctx(),
            t,
            &mut self.dialog,
            "Export design",
            t.spacing.s8 * 8.0,
            |ui| {
                ui.label(format!("Save as {}", formats[self.format]));
            },
        );
        overlays_dialogs::show(ui, t);
        overlays_floating::show(ui, t);
        overlays_menus::show(ui, t);
        overlays_pickers::show(ui, t);
        overlays_dates::show(ui, t);
    }
}
