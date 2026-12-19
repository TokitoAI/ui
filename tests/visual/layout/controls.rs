use crate::control_frames::check_frames;
use egui::accesskit::Role;
use tokito_ui::components::*;

#[test]
fn disclosure_controls_its_rendered_region() {
    check_frames(
        |ui, t, mut open| {
            let _ = Collapsible::new(ui, "section").show_controlled(
                ui,
                t,
                &mut open,
                "Details",
                |ui| {
                    ui.label("Content");
                },
            );
        },
        Role::Region,
    );
}

#[test]
fn accordion_controls_its_rendered_region() {
    check_frames(
        |ui, t, open| {
            let mut state = AccordionState::single(open.then(|| "item".into()));
            let _ = Accordion::new(ui, "accordion").show_controlled(ui, t, &mut state, |acc| {
                acc.item("item", "Details", |ui| {
                    ui.label("Content");
                });
            });
        },
        Role::Region,
    );
}

#[test]
fn tabs_control_the_rendered_panel() {
    check_frames(
        |ui, t, open| {
            let mut active = if open { "a" } else { "b" }.to_owned();
            let _ = Tabs::new(ui, "tabs").show(
                ui,
                t,
                &[TabDef::new("a", "First"), TabDef::new("b", "Second")],
                &mut active,
                |ui, id| {
                    ui.label(id);
                },
            );
        },
        Role::TabPanel,
    );
}
