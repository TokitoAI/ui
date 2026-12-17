//! Actions: buttons, toggles, badges, avatars and progress.
use egui::Ui;
use tokito_ui::{components as c, icons::ph, Tokens};

/// What the demo remembers.
#[derive(Default)]
pub struct State {
    styles: [bool; 3],
    started_at: Option<f64>,
}

const UPLOAD_SECONDS: f64 = 4.0;

/// Draws the demo.
pub fn show(ui: &mut Ui, t: &Tokens, s: &mut State) {
    // snippet:start
    ui.horizontal_wrapped(|ui| {
        let _ = c::Button::new("Save").show(ui, t);
        let _ = c::Button::new("Cancel")
            .variant(c::ActionVariant::Outline)
            .show(ui, t);
        let _ = c::Button::new("Delete")
            .variant(c::ActionVariant::Destructive)
            .show(ui, t);
        let _ = c::Button::icon(ph::DOTS_THREE)
            .variant(c::ActionVariant::Ghost)
            .name("More options")
            .show(ui, t);
    });
    let styles = ["Bold", "Italic", "Underline"].map(c::ToggleGroupItem::new);
    let _ = c::ToggleGroup::new("text-styles", "Text style", &styles).show_multiple(
        ui,
        t,
        &mut s.styles,
    );
    ui.horizontal_wrapped(|ui| {
        c::badge(ui, t, "3 designs");
        let _ = c::kbd_row(ui, t, &["Ctrl", "K"]);
        let team = ["Jane Lee", "Avery Diaz", "Sam Park", "Flo Kapoor"].map(c::AvatarMember::new);
        let _ = c::avatar_group(ui, t, "Collaborators", &team, 3, t.sizes.control_md);
    });
    let now = ui.input(|i| i.time);
    let fraction = s
        .started_at
        .map_or(0.0, |start| ((now - start) / UPLOAD_SECONDS).min(1.0));
    let running = s.started_at.is_some() && fraction < 1.0;
    ui.horizontal_wrapped(|ui| {
        let start = c::Button::new("Start upload")
            .variant(c::ActionVariant::Secondary)
            .disabled(running)
            .show(ui, t);
        if start.clicked() {
            s.started_at = Some(now);
        }
        if running {
            c::spinner(ui, t, t.sizes.icon_lg);
        }
    });
    let _ = c::Progress::determinate(fraction as f32)
        .label("Upload")
        .show(ui, t);
    if running {
        ui.ctx().request_repaint();
    }
    // snippet:end
}
