//! Empty and onboarding screens: a setup checklist, no projects, no search results and offline.
use egui::Id;
use tokito_ui::components::*;
use tokito_ui::icons::ph;
use tokito_ui::Tokens;

use super::row;

/// What the screens tell their host.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    NewProject,
    ImportProject,
    ClearSearch,
    TryAgain,
}

pub struct State {
    pub screen: usize,
    pub steps: [bool; 4],
    pub query: String,
}

impl Default for State {
    fn default() -> Self {
        Self {
            screen: 0,
            steps: [true, true, false, false],
            query: String::new(),
        }
    }
}

const SCREENS: [&str; 4] = ["Welcome", "No projects", "No results", "Offline"];
const STEPS: [&str; 4] = [
    "Create a workspace",
    "Import a part library",
    "Draw your first schematic",
    "Invite a teammate",
];
const PARTS: [(&str, &str); 6] = [
    ("Buck regulator", "TPS54331 · SOIC-8"),
    ("Shielded inductor", "10 µH · 6 × 6 mm"),
    ("Ceramic capacitor", "22 µF · 0805"),
    ("Feedback resistor", "100 kΩ · 0402"),
    ("USB-C receptacle", "16 pin · mid mount"),
    ("Flash memory", "W25Q32 · SOIC-8"),
];

pub fn show(ui: &mut egui::Ui, t: &Tokens, s: &mut State) -> Option<Action> {
    let mut action = None;
    egui::Frame::new()
        .fill(t.colors.background)
        .inner_margin(t.spacing.s4)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            let width = ui.available_width();
            let _ = segmented(ui, t, "Screen", &SCREENS, &mut s.screen, width);
            ui.add_space(t.spacing.s4);
            match s.screen {
                0 => welcome(ui, t, s),
                1 => action = no_projects(ui, t),
                2 => action = no_results(ui, t, s),
                _ => action = offline(ui, t),
            }
        });
    action
}

fn welcome(ui: &mut egui::Ui, t: &Tokens, s: &mut State) {
    page_header(
        ui,
        t,
        "Welcome to Workbench",
        "Four steps to your first board.",
    );
    ui.add_space(t.spacing.s3);
    let done = s.steps.iter().filter(|&&step| step).count();
    let _ = Progress::determinate(done as f32 / STEPS.len() as f32)
        .label("Setup progress")
        .show(ui, t);
    ui.label(format!("{done} of {} done", STEPS.len()));
    ui.add_space(t.spacing.s3);
    for (step, label) in s.steps.iter_mut().zip(STEPS) {
        let _ = checkbox(ui, t, step, label, None);
    }
}

fn no_projects(ui: &mut egui::Ui, t: &Tokens) -> Option<Action> {
    let mut action = None;
    let _ = Empty::new(ui, "no_projects", "No projects yet")
        .variant(EmptyVariant::Dashed)
        .media_icon(ph::FOLDER_SIMPLE_PLUS, EmptyMediaVariant::Icon)
        .description("Start from a blank schematic or import a KiCad project.")
        .show_with_content(ui, t, |ui| {
            row(ui, |ui| {
                if Button::new("New project").show(ui, t).clicked() {
                    action = Some(Action::NewProject);
                }
                if Button::new("Import")
                    .variant(ActionVariant::Outline)
                    .show(ui, t)
                    .clicked()
                {
                    action = Some(Action::ImportProject);
                }
            });
        });
    action
}

fn no_results(ui: &mut egui::Ui, t: &Tokens, s: &mut State) -> Option<Action> {
    let mut action = None;
    let control = Control::new(Id::unique("empty_states_search"), "Search parts");
    let _ = input(
        ui,
        t,
        InputOptions::new(control).kind(InputKind::Search),
        &mut s.query,
    );
    ui.add_space(t.spacing.s3);
    let query = s.query.trim().to_lowercase();
    let matches: Vec<_> = PARTS
        .iter()
        .filter(|(name, detail)| {
            query.is_empty()
                || name.to_lowercase().contains(&query)
                || detail.to_lowercase().contains(&query)
        })
        .collect();
    if matches.is_empty() {
        let heading = format!("No parts match \"{}\"", s.query.trim());
        let mut clear = false;
        let _ = Empty::new(ui, "no_results", &heading)
            .media_icon(ph::MAGNIFYING_GLASS, EmptyMediaVariant::Icon)
            .description("Check the spelling or clear the search.")
            .show_with_content(ui, t, |ui| {
                clear = link(ui, t, "Clear search").clicked();
            });
        if clear {
            s.query.clear();
            action = Some(Action::ClearSearch);
        }
    } else {
        item_group(ui, t, "empty_states_parts", Some("Parts"), |ui| {
            for (i, (name, detail)) in matches.into_iter().enumerate() {
                let _ = Item::new(name)
                    .id(ui, ("empty_states_part", i))
                    .description(detail)
                    .show(ui, t);
            }
        });
    }
    action
}

fn offline(ui: &mut egui::Ui, t: &Tokens) -> Option<Action> {
    let mut action = None;
    let _ = Empty::new(ui, "offline", "You're offline")
        .media_icon(ph::WIFI_SLASH, EmptyMediaVariant::Icon)
        .description("Changes stay on this computer and sync when you reconnect.")
        .show_with_content(ui, t, |ui| {
            if Button::new("Try again").show(ui, t).clicked() {
                action = Some(Action::TryAgain);
            }
        });
    action
}
