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
        // A quiet inline action under a stacked field, its text on the column edge.
        ui.allocate_ui(egui::vec2(260.0, 0.0), |ui| {
            let control = c::Control::new(
                ui.scope_id().with("gallery-ghost-address"),
                "Address line 1",
            )
            .width(260.0);
            c::field(ui, t, c::FieldOptions::new(control), |ui, control| {
                c::input(ui, t, c::InputOptions::new(control), &mut self.project_name)
            });
            let _ = c::Button::new("Address line 2")
                .kind(c::ButtonKind::Ghost)
                .leading_icon(icons::ph::PLUS)
                .size(c::ActionSize::Sm)
                .glyph_size(t.sizes.icon_md)
                .content_gap(t.spacing.s1_5)
                .label_font(t.typography.label, t.typography.weight_medium)
                .flush(true)
                .show(ui, t);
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
        button_helpers(ui, t);
        status(ui, t);
        avatars(ui, t);
        typography(ui, t);
        brand(ui, t);
    }
}

fn button_helpers(ui: &mut egui::Ui, t: &Tokens) {
    c::section_header(ui, t, "Button helpers", None);
    ui.horizontal(|ui| {
        let _ = c::icon_text_button(
            ui,
            t,
            c::ButtonKind::Primary,
            icons::ph::PLUS,
            "New design",
            t.sizes.control_md,
        );
        let _ = c::icon_text_button_sized(
            ui,
            t,
            c::ButtonKind::Secondary,
            c::ButtonSize::Sm,
            icons::ph::DOWNLOAD_SIMPLE,
            "Export",
        );
        let _ = c::ghost_icon_button(
            ui,
            t,
            icons::ph::GEAR_SIX,
            t.sizes.control_md,
            t.colors.subtle_foreground,
        );
        let _ = c::accent_badge(ui, t, "New");
    });
    ui.horizontal(|ui| {
        let _ = c::text_button_state(
            ui,
            t,
            c::ButtonKind::Primary,
            c::ButtonSize::Md,
            "Checking",
            c::ButtonState::busy(),
        );
        let _ = c::text_button_state(
            ui,
            t,
            c::ButtonKind::Secondary,
            c::ButtonSize::Md,
            "Unavailable",
            c::ButtonState::disabled(),
        );
    });
}

fn status(ui: &mut egui::Ui, t: &Tokens) {
    c::section_header(ui, t, "Status", None);
    ui.horizontal(|ui| {
        for (kind, text) in [
            (c::BannerKind::Success, "Passed"),
            (c::BannerKind::Danger, "Failed"),
            (c::BannerKind::Warning, "Slow"),
            (c::BannerKind::Info, "Queued"),
        ] {
            let _ = c::status_badge(ui, t, kind, None, text);
            let _ = c::status_dot(ui, t, kind, t.sizes.icon_sm);
        }
    });
    let selected_id = egui::Id::unique("gallery-actions-chip");
    let mut selected = ui.data(|d| d.get_temp::<usize>(selected_id)).unwrap_or(0);
    ui.horizontal(|ui| {
        for (i, label) in ["All", "Open", "Closed"].into_iter().enumerate() {
            let count = [Some(12), Some(7), None][i];
            if c::filter_chip(ui, t, label, count, selected == i, None, t.sizes.control_sm)
                .clicked()
            {
                selected = i;
            }
        }
    });
    ui.data_mut(|d| d.insert_temp(selected_id, selected));
}

fn avatars(ui: &mut egui::Ui, t: &Tokens) {
    c::section_header(ui, t, "Avatar variants", None);
    let picture_id = egui::Id::unique("gallery-actions-picture");
    let texture = ui
        .data(|d| d.get_temp::<egui::TextureHandle>(picture_id))
        .unwrap_or_else(|| {
            let image = egui::ColorImage::filled([32, 32], t.colors.primary);
            let handle =
                ui.ctx()
                    .load_texture("gallery-avatar", image, egui::TextureOptions::LINEAR);
            ui.data_mut(|d| d.insert_temp(picture_id, handle.clone()));
            handle
        });
    ui.horizontal(|ui| {
        let _ = c::avatar_named(ui, t, "jane@example.test", "Jane Lee", t.sizes.control_md);
        let _ = c::avatar_with_picture(
            ui,
            t,
            "sam@example.test",
            "Sam Park",
            Some(c::AvatarPicture::of(&texture)),
            t.sizes.control_md,
        );
        let _ = c::icon_avatar(ui, t, icons::ph::CIRCUITRY, t.sizes.control_md);
        let _ = c::Avatar::new("lee@example.test")
            .initials("LK")
            .diameter(t.sizes.control_lg)
            .show(ui, t);
        let _ = c::Avatar::new("sam@example.test")
            .initials("Sam Park")
            .picture(Some(c::AvatarPicture::of(&texture)))
            .square(true)
            .show(ui, t);
        let _ = c::Avatar::new("acme@example.test")
            .initials("Acme")
            .square(true)
            .show(ui, t);
    });
    let members = ["Jane Lee", "Avery Diaz", "Sam Park"].map(c::AvatarMember::new);
    let _ = c::AvatarGroup::new("Reviewers", &members)
        .max_visible(2)
        .diameter(t.sizes.control_md)
        .show(ui, t);
    let chip_id = egui::Id::unique("gallery-actions-chip");
    let mut chosen = ui.data(|d| d.get_temp::<bool>(chip_id)).unwrap_or(false);
    ui.horizontal(|ui| {
        if c::chip(ui, t, "Rev C only", chosen) {
            chosen = !chosen;
        }
        let _ = c::chip(ui, t, "All revisions", !chosen);
    });
    ui.data_mut(|d| d.insert_temp(chip_id, chosen));
}

fn typography(ui: &mut egui::Ui, t: &Tokens) {
    c::section_header(ui, t, "Typography", None);
    let _ = c::type_list(ui, t, &["Schematic", "Layout", "Fabrication"], false);
    let _ = c::type_list(ui, t, &["Draw", "Route", "Order"], true);
}

fn brand(ui: &mut egui::Ui, t: &Tokens) {
    c::section_header(ui, t, "Brand", None);
    ui.horizontal(|ui| {
        let _ = tokito_ui::brand_mark(ui, t.sizes.control_lg);
        let _ = tokito_ui::brand_tile(ui, t.sizes.control_lg);
    });
}
