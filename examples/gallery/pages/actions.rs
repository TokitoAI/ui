use super::super::*;
impl Gallery {
    pub(crate) fn actions(&mut self, ui: &mut egui::Ui, t: &Tokens) {
        // ---- buttons ----
        c::section_header(ui, t, "Buttons", None);
        ui.add_space(t.space_2_5);
        ui.horizontal(|ui| {
            c::text_button(ui, t, c::ButtonKind::Primary, "Primary", t.control_md);
            ui.add_space(t.space_2);
            c::text_button(ui, t, c::ButtonKind::Secondary, "Secondary", t.control_md);
            ui.add_space(t.space_3);
            c::icon_button(ui, t, icons::ph::GEAR_SIX, t.control_md, t.text_2);
            c::icon_button(ui, t, icons::ph::TRASH, t.control_md, t.accent);
            ui.add_space(t.space_3);
            c::link(ui, t, "A text link");
        });
        ui.add_space(t.space_2_5);
        ui.horizontal(|ui| {
            c::badge(ui, t, "3 designs");
            ui.add_space(t.space_1_5);
            c::badge(ui, t, "v0.1.0");
            ui.add_space(t.space_1_5);
        });
        ui.horizontal(|ui| {
            c::text_button_sized(ui, t, c::ButtonKind::Danger, c::ButtonSize::Sm, "Remove");
            c::avatar(ui, t, "Jane Lee", t.control_md);
            c::spinner(ui, t, t.icon_lg);
            c::skeleton(ui, t, egui::vec2(t.space_8 * 3.0, t.icon_md));
        });
        c::section_header(ui, t, "Avatars", None);
        let members =
            ["Jane Lee", "Avery Diaz", "Sam Park", "Flo Kapoor"].map(c::AvatarMember::new);
        let _ = c::avatar_group(ui, t, "Collaborators", &members, 3, t.control_icon_md);
    }
}
