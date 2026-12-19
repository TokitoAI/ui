use crate::control_frames::check_frames;
use egui::accesskit::Role;
use tokito_ui::components::*;

#[test]
fn menu_controls_only_the_rendered_surface() {
    check_frames(
        |ui, t, mut open| {
            let trigger = ui.button("Menu");
            let _ = DropdownMenu::new("popup")
                .open(&mut open)
                .show(&trigger, t, |menu| {
                    menu.item(MenuItem::new("Action"));
                });
        },
        Role::Menu,
    );
}
