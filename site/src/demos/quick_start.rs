//! The hero's quick start card: the README's first program, running.
use egui::Ui;
use tokito_ui::{components as c, icons::ph, Tokens};

/// What the card remembers.
#[derive(Default)]
pub struct State {
    name: String,
    notify: bool,
    created: Option<String>,
}

/// Draws the card's body.
pub fn show(ui: &mut Ui, t: &Tokens, s: &mut State) {
    // snippet:start
    c::page_header(ui, t, "New project", "You can rename it later.");
    let name = c::Control::new(ui.scope_id().with("name"), "Project name");
    c::field(ui, t, c::FieldOptions::new(name), |ui, control| {
        c::input(ui, t, c::InputOptions::new(control), &mut s.name)
    });
    let _ = c::toggle(ui, t, &mut s.notify, "Email me when a build finishes");
    if c::Button::new("Create project")
        .leading_icon(ph::PLUS)
        .show(ui, t)
        .clicked()
    {
        s.created = Some(s.name.clone());
    }
    // snippet:end
    if let Some(name) = &s.created {
        let text = if name.trim().is_empty() {
            "Created a project.".to_owned()
        } else {
            format!("Created {}.", name.trim())
        };
        ui.label(egui::RichText::new(text).color(t.colors.success));
    }
}
