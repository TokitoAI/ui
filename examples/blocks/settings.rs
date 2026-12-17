//! A settings page: a section list on one side, cards of controls on the other.
use egui::Id;
use tokito_ui::components::*;
use tokito_ui::icons::ph;
use tokito_ui::Tokens;

use super::{row, side_and_main, start_aligned, Column};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Section {
    General,
    Appearance,
    Notifications,
}

impl Section {
    const ALL: [(Section, &'static str, &'static str); 3] = [
        (Section::General, "General", ph::SLIDERS),
        (Section::Appearance, "Appearance", ph::PALETTE),
        (Section::Notifications, "Notifications", ph::BELL),
    ];
}

/// The theme the person picked. `System` follows the host's setting.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Theme {
    System,
    Light,
    Dark,
}

impl Theme {
    const ALL: [(Theme, &'static str); 3] = [
        (Theme::System, "System"),
        (Theme::Light, "Light"),
        (Theme::Dark, "Dark"),
    ];
}

/// What the page tells its host.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// The theme changed; the host switches its tokens at once.
    Theme(Theme),
    Save,
    Reset,
}

#[derive(Clone)]
pub struct State {
    pub section: Section,
    pub workspace: String,
    pub theme: Theme,
    pub reduce_motion: bool,
    pub density: Option<u8>,
    pub mentions: bool,
    pub builds: bool,
    pub weekly: bool,
    pub saved: bool,
}

impl Default for State {
    fn default() -> Self {
        Self {
            section: Section::Appearance,
            workspace: "Acme Hardware".to_owned(),
            theme: Theme::System,
            reduce_motion: false,
            density: Some(1),
            mentions: true,
            builds: true,
            weekly: false,
            saved: false,
        }
    }
}

pub fn show(ui: &mut egui::Ui, t: &Tokens, s: &mut State) -> Option<Action> {
    let mut action = None;
    let before = (
        s.workspace.clone(),
        s.theme,
        s.reduce_motion,
        s.density,
        s.mentions,
        s.builds,
        s.weekly,
    );
    egui::Frame::new()
        .fill(t.colors.background)
        .inner_margin(t.spacing.s4)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.x = t.spacing.s5;
            side_and_main(ui, t.sizes.sidebar_width, |ui, column| {
                if column == Column::Side {
                    for (section, label, glyph) in Section::ALL {
                        if nav_item_icon(ui, t, glyph, label, s.section == section).clicked() {
                            s.section = section;
                        }
                    }
                } else {
                    page_header(
                        ui,
                        t,
                        "Settings",
                        "Choose how the workbench looks and when it gets your attention.",
                    );
                    ui.add_space(t.spacing.s3);
                    action = section(ui, t, s);
                    ui.add_space(t.spacing.s3);
                    row(ui, |ui| {
                        if Button::new("Save changes").show(ui, t).clicked() {
                            s.saved = true;
                            action = Some(Action::Save);
                        }
                        if Button::new("Reset")
                            .variant(ActionVariant::Outline)
                            .show(ui, t)
                            .clicked()
                        {
                            *s = State {
                                section: s.section,
                                ..State::default()
                            };
                            action = Some(Action::Reset);
                        }
                        if s.saved {
                            ui.label("All changes saved");
                        }
                    });
                }
            });
        });
    let after = (
        s.workspace.clone(),
        s.theme,
        s.reduce_motion,
        s.density,
        s.mentions,
        s.builds,
        s.weekly,
    );
    if before != after {
        s.saved = false;
    }
    action
}

fn section(ui: &mut egui::Ui, t: &Tokens, s: &mut State) -> Option<Action> {
    let mut action = None;
    let title = Section::ALL
        .iter()
        .find(|(section, _, _)| *section == s.section)
        .map_or("", |(_, label, _)| label);
    let _ = Card::new().id(ui, title).show(ui, t, |ui, slots| {
        slots.header_simple(ui, title, None, |_| {});
        slots.content(ui, |ui| {
            let width = ui.available_width();
            let layout = start_aligned(ui.ctx());
            ui.allocate_ui_with_layout(egui::vec2(width, 0.0), layout, |ui| {
                section_body(ui, t, s, &mut action)
            });
        });
    });
    action
}

fn section_body(ui: &mut egui::Ui, t: &Tokens, s: &mut State, action: &mut Option<Action>) {
    ui.spacing_mut().item_spacing.y = t.spacing.s3;
    match s.section {
        Section::General => {
            let name = Control::new(Id::unique("settings_workspace"), "Workspace name");
            let _ = field(ui, t, FieldOptions::new(name), |ui, control| {
                input(ui, t, InputOptions::new(control), &mut s.workspace)
            });
            row(ui, |ui| {
                ui.label("Command palette");
                let _ = kbd_row(ui, t, &["Ctrl", "K"]);
            });
        }
        Section::Appearance => {
            let theme = Control::new(Id::unique("settings_theme"), "Theme");
            let _ = field(ui, t, FieldOptions::new(theme), |ui, _| {
                let width = ui.available_width();
                let labels = Theme::ALL.map(|(_, label)| label);
                let mut index = Theme::ALL
                    .iter()
                    .position(|(theme, _)| *theme == s.theme)
                    .unwrap_or_default();
                let response = segmented(ui, t, "Theme", &labels, &mut index, width);
                if Theme::ALL[index].0 != s.theme {
                    s.theme = Theme::ALL[index].0;
                    *action = Some(Action::Theme(s.theme));
                }
                response
            });
            let _ = toggle(ui, t, &mut s.reduce_motion, "Reduce motion");
            let density = Control::new(Id::unique("settings_density"), "Density");
            let choices = [
                Choice::new(0u8, "Compact"),
                Choice::new(1, "Default"),
                Choice::new(2, "Comfortable"),
            ];
            let _ = field(ui, t, FieldOptions::new(density), |ui, control| {
                native_select(
                    ui,
                    t,
                    NativeSelectOptions::new(control),
                    &choices,
                    &mut s.density,
                )
            });
        }
        Section::Notifications => {
            let _ = checkbox(
                ui,
                t,
                &mut s.mentions,
                "Mentions",
                Some("When someone mentions you in a review."),
            );
            let _ = checkbox(ui, t, &mut s.builds, "Build results", None);
            let _ = checkbox(ui, t, &mut s.weekly, "Weekly summary", None);
        }
    }
}
