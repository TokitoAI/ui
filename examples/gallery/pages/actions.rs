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
            let _ = c::link(ui, t, "A text link");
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

        c::section_header(ui, t, "Variants", None);
        ui.horizontal(|ui| {
            for variant in [
                c::ActionVariant::Default,
                c::ActionVariant::Secondary,
                c::ActionVariant::Destructive,
                c::ActionVariant::Outline,
                c::ActionVariant::Ghost,
                c::ActionVariant::Link,
            ] {
                let _ = c::Button::new("Act").variant(variant).show(ui, t);
            }
        });
        ui.horizontal(|ui| {
            let _ = c::Button::icon(icons::ph::PLUS).show(ui, t);
            let _ = c::Button::new("Busy").busy(true).show(ui, t);
            let _ = c::Button::new("Off").disabled(true).show(ui, t);
            let _ = c::Link::new("Docs").show(ui, t);
        });
        c::ButtonGroup::new().show(ui, t, |ui| {
            let _ = c::Button::new("Left")
                .variant(c::ActionVariant::Outline)
                .show(ui, t);
            let _ = c::button_group_separator(ui, t);
            let _ = c::Button::new("Right")
                .variant(c::ActionVariant::Outline)
                .show(ui, t);
        });
        ui.horizontal(|ui| {
            let _ = c::ToggleButton::new("Bold").pressed(true).show(ui, t);
            let _ = c::ToggleButton::new("Italic")
                .variant(c::ToggleVariant::Outline)
                .show(ui, t);
        });
        let items = [
            c::ToggleGroupItem::new("Day"),
            c::ToggleGroupItem::new("Week"),
            c::ToggleGroupItem::new("Month"),
        ];
        let range_id = egui::Id::unique("gallery-actions-range");
        let mut selected = ui.data(|d| d.get_temp::<usize>(range_id)).unwrap_or(0);
        let _ =
            c::ToggleGroup::new("gallery-range", "Range", &items).show_single(ui, t, &mut selected);
        ui.data_mut(|d| d.insert_temp(range_id, selected));
        let flags_id = egui::Id::unique("gallery-actions-flags");
        let mut flags = ui
            .data(|d| d.get_temp::<[bool; 2]>(flags_id))
            .unwrap_or([true, false]);
        let flags_items = [c::ToggleGroupItem::new("A"), c::ToggleGroupItem::new("B")];
        let _ = c::ToggleGroup::new("gallery-flags", "Flags", &flags_items)
            .show_multiple(ui, t, &mut flags);
        ui.data_mut(|d| d.insert_temp(flags_id, flags));
        ui.horizontal(|ui| {
            let _ = c::Kbd::new("Ctrl").show(ui, t);
            let _ = c::kbd_row(ui, t, &["Ctrl", "K"]);
        });
        ui.horizontal(|ui| {
            for variant in [
                c::BadgeVariant::Default,
                c::BadgeVariant::Secondary,
                c::BadgeVariant::Destructive,
                c::BadgeVariant::Outline,
                c::BadgeVariant::Ghost,
                c::BadgeVariant::Link,
            ] {
                let _ = c::Badge::new("Badge").variant(variant).show(ui, t);
            }
        });
        let _ = c::Separator::new()
            .decorative(false)
            .label("Section")
            .show(ui, t);
        let _ = c::TypeText::new(c::TypeStyle::H3, "Heading").show(ui, t);
        let _ = c::TypeText::new(c::TypeStyle::Muted, "Secondary line").show(ui, t);
        let _ = c::Progress::determinate(0.4).label("Upload").show(ui, t);
        let _ = c::LoadingSpinner::new().label("Checking").show(ui, t);
        let _ = c::SkeletonView::new(egui::vec2(t.sizes.control_lg * 4.0, t.sizes.icon_md))
            .label("Loading price")
            .show(ui, t);
        let _ = c::AspectRatio::new(t.sizes.control_lg / t.sizes.control_sm).show(ui, t, |ui| {
            ui.label("Ratio");
        });
    }
}
