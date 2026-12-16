use egui_kittest::kittest::{NodeT, Queryable};
use tokito_ui::{components::*, icons::ph, testing};

#[test]
fn button_states_and_icon_names() {
    testing::steps(
        "actions/buttons",
        egui::vec2(340.0, 140.0),
        |ui, t| {
            ui.horizontal(|ui| {
                text_button(ui, t, ButtonKind::Primary, "Save", t.control_md);
                text_button(ui, t, ButtonKind::Secondary, "Cancel", t.control_md);
                icon_button(ui, t, ph::GEAR_SIX, t.icon_md, t.text);
            });
            ui.horizontal(|ui| {
                text_button_state(
                    ui,
                    t,
                    ButtonKind::Danger,
                    ButtonSize::Sm,
                    "Delete",
                    ButtonState {
                        enabled: false,
                        ..Default::default()
                    },
                );
                text_button_state(
                    ui,
                    t,
                    ButtonKind::Primary,
                    ButtonSize::Md,
                    "Saving",
                    ButtonState {
                        busy: true,
                        ..Default::default()
                    },
                );
            });
        },
        |h, _, capture| {
            assert!(h.get_by_label("Saving").accesskit_node().is_busy());
            assert!(h.get_by_label("Delete").accesskit_node().is_disabled());
            assert!(h.get_by_label("Settings").rect().size().min_elem() >= 24.0);
            capture(h, "rest");
            h.key_press(egui::Key::Tab);
            h.run_steps(3);
            assert!(h.get_by_label("Save").is_focused());
            capture(h, "focused");
        },
    );
}
