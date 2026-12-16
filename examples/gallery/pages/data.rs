use super::super::*;
impl Gallery {
    pub(crate) fn data(&mut self, ui: &mut egui::Ui, t: &Tokens) {
        c::section_header(ui, t, "Project files", None);
        ui.add_space(t.space_2);
        ui.allocate_ui(egui::vec2(240.0, 0.0), |ui| {
            for (depth, label, expanded, selected) in [
                (0, "Hardware", Some(true), false),
                (1, "Power", Some(false), true),
                (1, "Sensors", None, false),
            ] {
                let view = c::TreeRowView {
                    depth,
                    glyph: icons::ph::FOLDER_SIMPLE,
                    label,
                    expanded,
                    selected,
                };
                let _ = c::tree_row(ui, t, ("gallery_tree", label), &view);
            }
        });

        c::stat_tile(ui, t, "Projects", "12", true, t.space_8 * 4.0, false);
        c::result_row(ui, t, "result", &c::ResultRow::new("USB-C PD controller"));
    }
}
