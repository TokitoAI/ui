use super::super::*;
impl Gallery {
    pub(crate) fn actions(&mut self, ui: &mut egui::Ui, t: &Tokens) {
        // ---- buttons ----
        c::section_header(ui, t, "Buttons", None);
        ui.add_space(t.spacing.s2_5);
        ui.horizontal(|ui| {
            c::text_button(ui, t, c::ButtonKind::Primary, "Primary", t.sizes.control_md);
            ui.add_space(t.spacing.s2);
            c::text_button(
                ui,
                t,
                c::ButtonKind::Secondary,
                "Secondary",
                t.sizes.control_md,
            );
            ui.add_space(t.spacing.s3);
            c::icon_button(
                ui,
                t,
                icons::ph::GEAR_SIX,
                t.sizes.control_md,
                t.colors.subtle_foreground,
            );
            c::icon_button(
                ui,
                t,
                icons::ph::TRASH,
                t.sizes.control_md,
                t.colors.primary,
            );
            ui.add_space(t.spacing.s3);
            c::link(ui, t, "A text link");
        });
        ui.add_space(t.spacing.s2_5);
        ui.horizontal(|ui| {
            c::badge(ui, t, "3 designs");
            ui.add_space(t.spacing.s1_5);
            c::badge(ui, t, "v0.1.0");
            ui.add_space(t.spacing.s1_5);
        });
        ui.horizontal(|ui| {
            c::text_button_sized(ui, t, c::ButtonKind::Danger, c::ButtonSize::Sm, "Remove");
            c::avatar(ui, t, "Jane Lee", t.sizes.control_md);
            c::spinner(ui, t, t.sizes.icon_lg);
            c::skeleton(ui, t, egui::vec2(t.spacing.s8 * 3.0, t.sizes.icon_md));
        });
        c::section_header(ui, t, "Avatars", None);
        let members =
            ["Jane Lee", "Avery Diaz", "Sam Park", "Flo Kapoor"].map(c::AvatarMember::new);
        let _ = c::avatar_group(ui, t, "Collaborators", &members, 3, t.sizes.control_md);
    }
}
