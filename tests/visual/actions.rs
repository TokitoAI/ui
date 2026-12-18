use egui_kittest::kittest::{NodeT, Queryable};
use tokito_ui::{components::*, icons::ph, testing};

#[test]
fn button_states_and_icon_names() {
    testing::steps(|case| {
        let palette = case.tokens;
        let t = &palette;
        let mut harness = testing::builder(*t)
            .with_size(egui::vec2(340.0, 140.0))
            .build_ui(|ui| {
                ui.horizontal(|ui| {
                    text_button(ui, t, ButtonKind::Primary, "Save", t.sizes.control_md);
                    text_button(ui, t, ButtonKind::Secondary, "Cancel", t.sizes.control_md);
                    icon_button(ui, t, ph::GEAR_SIX, t.sizes.control_md, t.colors.foreground);
                });
                ui.horizontal(|ui| {
                    text_button_state(
                        ui,
                        t,
                        ButtonKind::Danger,
                        ButtonSize::Sm,
                        "Delete",
                        ButtonState::disabled(),
                    );
                    text_button_state(
                        ui,
                        t,
                        ButtonKind::Primary,
                        ButtonSize::Md,
                        "Saving",
                        ButtonState::busy(),
                    );
                });
            });
        harness.run_steps(3);
        let h = &mut harness;

        assert!(h.get_by_label("Saving").accesskit_node().is_busy());
        assert!(!h.get_by_label("Saving").accesskit_node().is_disabled());
        assert!(h.get_by_label("Delete").accesskit_node().is_disabled());
        assert!(h.get_by_label("Settings").rect().size().min_elem() >= 24.0);
        case.snapshot(h, "actions/buttons-rest");
        h.key_press(egui::Key::Tab);
        h.run_steps(3);
        assert!(h.get_by_label("Save").is_focused());
        case.snapshot(h, "actions/buttons-focused");
        let pos = h.get_by_label("Cancel").rect().center();
        h.hover_at(pos);
        h.run_steps(2);
        case.snapshot(h, "actions/buttons-hover");
        for (pressed, name) in [(true, "pressed"), (false, "released")] {
            h.event(egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            });
            h.run_steps(2);
            case.snapshot(h, &format!("actions/buttons-{}", name));
        }
    });
}

#[test]
fn action_metrics_and_accessible_groups() {
    testing::snapshot(
        "actions/roles",
        egui::vec2(460.0, 280.0),
        |ui, t| {
            assert_eq!(
                [t.sizes.control_sm, t.sizes.control_md, t.sizes.control_lg],
                [30.0, 34.0, 40.0]
            );
            assert_eq!(
                [
                    t.sizes.control_xs,
                    t.sizes.control_md,
                    t.sizes.control_lg,
                    t.sizes.target_size
                ],
                [24.0, 34.0, 40.0, 24.0]
            );
            assert_eq!(
                [
                    t.typography.display,
                    t.typography.subtitle,
                    t.typography.label,
                    t.typography.body,
                    t.typography.button,
                    t.typography.small,
                    t.typography.mono
                ],
                [27.0, 16.0, 13.0, 14.0, 13.5, 12.0, 12.0]
            );
            assert_eq!(t.motion.fast, 0.11);
            assert_eq!(tokito_ui::motion::spin(ui, 1.0), 0.0);
            section_header(ui, t, "Contributors", None);
            let members = ["Jane Lee", "Ajay Gupta", "Sam", "Rory"].map(AvatarMember::new);
            let _ = avatar_group(ui, t, "Reviewers", &members, 2, t.sizes.control_md);
            let divider = ui.separator();
            tokito_ui::a11y::separator(
                &divider,
                "Activity",
                egui::accesskit::Orientation::Horizontal,
            );
            ui.horizontal(|ui| {
                chip(ui, t, "Pinned", true);
                let _ = link(ui, t, "History");
                let status =
                    ui.add(egui::ProgressBar::new(0.75).desired_width(t.sizes.menu_min_width));
                tokito_ui::a11y::progress(&status, "Indexing", Some(0.75));
            });
            ui.horizontal(|ui| {
                for (name, fg, bg) in [
                    ("Error", t.colors.destructive, t.colors.destructive_soft),
                    ("Success", t.colors.success, t.colors.success_soft),
                    ("Info", t.colors.info, t.colors.info_soft),
                ] {
                    egui::Frame::new()
                        .fill(bg)
                        .inner_margin(t.spacing.s2 as i8)
                        .show(ui, |ui| ui.colored_label(fg, name));
                }
            });
        },
        |h, _| {
            use egui::Role;
            assert_eq!(
                h.get_by_label("Contributors")
                    .accesskit_node()
                    .data()
                    .level(),
                Some(2)
            );
            assert_eq!(
                h.get_by_label("Reviewers").accesskit_node().role(),
                Role::Group
            );
            assert_eq!(
                h.get_by_label("Jane Lee").accesskit_node().role(),
                Role::Image
            );
            assert_eq!(
                h.get_by_label("2 more").accesskit_node().role(),
                Role::Image
            );
            assert!(h.query_by_label("Sam").is_none());
            assert_eq!(
                h.get_by_label("Pinned").accesskit_node().data().toggled(),
                Some(egui::accesskit::Toggled::True)
            );
            assert_eq!(
                h.get_by_label("History").accesskit_node().role(),
                Role::Link
            );
            assert_eq!(
                h.get_by_label("Activity").accesskit_node().role(),
                Role::Splitter
            );
            assert_eq!(
                h.get_by_label("Indexing").accesskit_node().numeric_value(),
                Some(0.75)
            );
        },
    );
}

#[path = "actions/avatar.rs"]
mod avatar;

#[path = "actions/buttons.rs"]
mod buttons;

#[path = "actions/parity.rs"]
mod parity;

#[path = "actions/polish_d.rs"]
mod polish_d;

#[path = "actions/review.rs"]
mod review;

#[path = "actions/separator.rs"]
mod separator;

mod avatar_helpers;

/// V15: an icon-size button that has a label is as wide as its label, and a glyph is never
/// smaller than `icon_sm`.
#[test]
fn a_labelled_icon_size_button_fits_its_label_and_a_small_icon_button_keeps_its_glyph() {
    for t in [tokito_ui::Tokens::dark(), tokito_ui::Tokens::light()] {
        let mut h = testing::builder(t)
            .with_size(egui::vec2(300.0, 100.0))
            .build_ui(move |ui| {
                ui.horizontal(|ui| {
                    let _ = Button::new("Size")
                        .leading_icon(ph::PLUS)
                        .size(ActionSize::IconSm)
                        .show(ui, &t);
                    icon_button(ui, &t, ph::GEAR_SIX, t.sizes.icon_md, t.colors.foreground);
                });
            });
        h.run_steps(3);
        let button = h.get_by_label("Size").rect();
        let text = testing::painted_text(&h)
            .into_iter()
            .find(|(text, ..)| text == "Size")
            .map(|(.., width)| width)
            .expect("the label is painted");
        assert!(
            button.width() >= text + 2.0 * t.spacing.s3,
            "the button is {} wide, its label {text} and its padding {}",
            button.width(),
            t.spacing.s3
        );
        let ink = testing::ink_rect(&h, ph::GEAR_SIX);
        assert!(
            ink.height() >= t.sizes.icon_sm * 0.8,
            "the glyph's ink is {} tall",
            ink.height()
        );
    }
}
