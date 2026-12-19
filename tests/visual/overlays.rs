use egui_kittest::kittest::{NodeT, Queryable};
use tokito_ui::{components::*, testing};

#[test]
fn select_opens_and_dismisses() {
    testing::steps(|case| {
        let palette = case.tokens;
        let t = &palette;
        let mut harness = testing::builder(*t)
            .with_size(egui::vec2(350.0, 240.0))
            .build_ui(|ui| {
                select(ui, t, "formats", "Choose format", 230.0, |ui| {
                    for label in ["CSV", "PDF", "SVG"] {
                        select_option(ui, t, label, false);
                    }
                });
            });
        harness.run_steps(3);
        let h = &mut harness;

        case.snapshot(h, "overlays/select-closed");
        h.get_by_label("Choose format").click();
        h.run_steps(5);
        assert_eq!(
            h.get_by_label("Choose format")
                .accesskit_node()
                .data()
                .is_expanded(),
            Some(true)
        );
        h.get_by_label("PDF");
        case.snapshot(h, "overlays/select-open");
        h.key_press(egui::Key::Escape);
        h.run_steps(5);
        assert!(h.query_by_label("PDF").is_none());
        case.snapshot(h, "overlays/select-dismissed");
    });
}

#[path = "overlays/menu.rs"]
mod menu;

#[path = "overlays/modal.rs"]
mod modal;
#[path = "overlays/nested_dismiss.rs"]
mod nested_dismiss;

#[path = "overlays/any_modal.rs"]
mod any_modal;

#[test]
fn modal_honours_explicit_close_while_a_child_owns_escape() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size([420.0, 280.0])
            .build_ui_state(
                |ui, open| {
                    ui.label("Document");
                    modal_with(
                        ui.ctx(),
                        &t,
                        open,
                        "Changes",
                        280.0,
                        true,
                        ModalChrome::Padded,
                        |ui| {
                            tokito_ui::keyboard::claim_escape(ui.ctx(), ui.scope_id());
                            if ui.button("Apply").clicked() {
                                ui.close();
                            }
                        },
                    );
                },
                true,
            );
        h.run_steps(4);
        assert!(*h.state());
        case.snapshot(&mut h, "overlays/escape-owner-open");
        h.key_press(egui::Key::Escape);
        h.run_steps(3);
        assert!(*h.state());
        case.snapshot_same(
            &mut h,
            "overlays/escape-owner-escape",
            "the body claims Escape, so the modal ignores it and stays as it was",
        );
        h.get_by_label("Apply").click();
        h.run_steps(4);
        assert!(!*h.state());
        assert!(h.query_by_label("Apply").is_none());
        case.snapshot(&mut h, "overlays/escape-owner-closed");
    });
}

#[path = "overlays/dialog.rs"]
mod dialog;

#[path = "overlays/alert_dialog.rs"]
mod alert_dialog;

#[path = "overlays/sheet.rs"]
mod sheet;

#[path = "overlays/drawer.rs"]
mod drawer;
#[path = "overlays/popover.rs"]
mod popover;

#[path = "overlays/tooltip.rs"]
mod tooltip;

#[path = "overlays/hover_card.rs"]
mod hover_card;

#[path = "overlays/context_menu.rs"]
mod context_menu;
#[path = "overlays/dropdown_menu.rs"]
mod dropdown_menu;
#[path = "overlays/menubar.rs"]
mod menubar;
#[path = "overlays/navigation_menu.rs"]
mod navigation_menu;
#[path = "overlays/select.rs"]
mod select;

#[path = "overlays/command.rs"]
mod command;

#[path = "overlays/calendar.rs"]
mod calendar;
#[path = "overlays/combobox.rs"]
mod combobox;

#[path = "overlays/date_picker.rs"]
mod date_picker;

#[path = "overlays/reduced_motion.rs"]
mod reduced_motion;

#[path = "overlays/stack_api.rs"]
mod stack_api;

#[path = "overlays/rtl.rs"]
mod rtl;

#[path = "overlays/scroll_lock.rs"]
mod scroll_lock;

#[path = "overlays/edge_body.rs"]
mod edge_body;

#[path = "overlays/polish.rs"]
mod polish;

mod control_frames;
#[path = "overlays/controls.rs"]
mod controls;
