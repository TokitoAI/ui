use egui_kittest::kittest::{NodeT, Queryable};
use tokito_ui::{components::*, testing};
#[test]
fn header_and_breadcrumb_landmarks() {
    testing::snapshot(
        "layout/header",
        egui::vec2(560.0, 160.0),
        |ui, t| {
            app_header(
                ui,
                t,
                "header",
                |ui| {
                    ui.label("Workspace");
                },
                |ui| {
                    ui.strong("Library");
                },
                |ui| {
                    text_button(ui, t, ButtonKind::Secondary, "Share", t.control_sm);
                },
            );
            breadcrumb(ui, t, "crumbs", &["Projects", "Hardware", "Power"]);
        },
        |h, _| {
            h.get_by_role(egui::Role::Banner);
            h.get_by_role(egui::Role::Navigation);
            assert!(
                h.get_by_label("Share").rect().left() > h.get_by_label("Library").rect().right()
            );
            assert_eq!(
                h.get_by_label("Power")
                    .accesskit_node()
                    .data()
                    .aria_current(),
                Some(egui::accesskit::AriaCurrent::Page)
            );
        },
    );
}
