use super::super::*;
impl Gallery {
    pub(crate) fn layout(&mut self, ui: &mut egui::Ui, t: &Tokens) {
        c::app_header(
            ui,
            t,
            "demo-header",
            |ui| {
                ui.label("Workspace");
            },
            |ui| {
                ui.strong("Library");
            },
            |ui| {
                let _ = ui.button("Share");
            },
        );
        c::breadcrumb(ui, t, "gallery_crumbs", &["Projects", "Hardware", "Power"]);
        // ---- cards ----
        c::section_header(ui, t, "Cards", None);
        ui.add_space(t.space_2_5);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(t.space_3_5, t.space_3_5);
            for (icon, name, meta) in [
                (icons::ph::FOLDER, "Bench instruments", "4 designs"),
                (icons::ph::TREE_STRUCTURE, "Buck converter", "2 h ago"),
            ] {
                c::card(ui, t, egui::vec2(210.0, 120.0), |ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    ui.label(icons::icon(icon, 22.0, t.accent));
                    ui.add_space(t.space_3);
                    ui.label(egui::RichText::new(name).size(14.5).strong().color(t.text));
                    ui.add_space(t.space_2);
                    ui.label(icons::icon_text(
                        icons::ph::CLOCK,
                        13.0,
                        meta,
                        t.space_3,
                        t.text_3,
                    ));
                });
            }
            c::new_tile(ui, t, "New project", None, egui::vec2(210.0, 120.0));
        });
        ui.add_space(t.space_5 + t.space_half);

        // ---- list ----
        c::section_header(ui, t, "List rows", None);
        ui.add_space(t.space_2_5);
        for (i, (icon, label)) in [
            (icons::ph::FOLDER, "Default"),
            (icons::ph::FOLDER, "Personal RF"),
            (icons::ph::TREE_STRUCTURE, "Sensor node rev B"),
        ]
        .into_iter()
        .enumerate()
        {
            let job = icons::icon_text(icon, t.space_3_5, label, 13.0, t.text);
            c::list_row(ui, t, job, i == 0);
        }
        ui.add_space(t.control_sm);
        ui.add_space(t.space_2_5);
    }
}
