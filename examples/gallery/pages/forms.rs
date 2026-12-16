use super::super::*;
impl Gallery {
    pub(crate) fn forms(&mut self, ui: &mut egui::Ui, t: &Tokens) {
        // ---- inputs ----
        c::section_header(ui, t, "Inputs", None);
        ui.add_space(t.spacing.s2_5);
        ui.horizontal(|ui| {
            c::text_input(
                ui,
                t,
                "g_name",
                &mut self.project_name,
                "Project name",
                220.0,
            );
            ui.add_space(t.spacing.s2_5);
            c::search_field(ui, t, "g_search", &mut self.search, "Search…", 220.0);
        });
        ui.add_space(t.spacing.s5 + t.spacing.half);
        c::toggle(ui, t, &mut self.notify, "Enable notifications");
        c::checkbox(
            ui,
            t,
            &mut self.notify,
            "Email updates",
            Some("Send a weekly summary"),
        );
        c::segmented(
            ui,
            t,
            "View",
            &["Overview", "Design", "Export"],
            &mut self.format,
            t.spacing.s8 * 7.0,
        );
        ui.add_enabled_ui(false, |ui| {
            c::segmented(
                ui,
                t,
                "View",
                &["Overview", "Design", "Export"],
                &mut self.format,
                t.spacing.s8 * 7.0,
            );
        });
    }
}
