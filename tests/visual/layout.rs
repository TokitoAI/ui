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
                "Library controls",
                |ui| {
                    ui.label("Workspace");
                },
                |ui| {
                    ui.strong("Library");
                },
                |ui| {
                    text_button(ui, t, ButtonKind::Secondary, "Share", t.sizes.control_sm);
                },
            );
            breadcrumb(ui, t, "crumbs", &["Projects", "Hardware", "Power"]);
        },
        |h, _| {
            h.get_by_label("Library controls");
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

#[path = "layout/card_hit_target.rs"]
mod card_hit_target;

#[path = "layout/docked_footer.rs"]
mod docked_footer;

#[path = "layout/polish_d.rs"]
mod polish_d;

#[path = "layout/tab_bar.rs"]
mod tab_bar;

#[path = "layout/inspector_row.rs"]
mod inspector_row;

#[path = "layout/card_and_disclosure.rs"]
mod card_and_disclosure;

#[path = "layout/tabs_and_nav.rs"]
mod tabs_and_nav;

#[path = "layout/sidebar_and_shell.rs"]
mod sidebar_and_shell;

#[path = "layout/containers_and_chrome.rs"]
mod containers_and_chrome;

#[path = "layout/sidebar_engine.rs"]
mod sidebar_engine;

#[path = "layout/oddities.rs"]
mod oddities;

#[path = "layout/direction.rs"]
mod direction;

mod control_frames;
#[path = "layout/controls.rs"]
mod controls;
