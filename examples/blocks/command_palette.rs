//! A command palette: Ctrl+K or a button opens a searchable list of actions.
use tokito_ui::components::*;
use tokito_ui::icons::ph;
use tokito_ui::Tokens;

#[derive(Default)]
pub struct State {
    pub open: bool,
    pub query: String,
    /// The label of the command that ran last.
    pub last: Option<String>,
}

struct Command {
    key: &'static str,
    label: &'static str,
    shortcut: &'static str,
}

const fn command(key: &'static str, label: &'static str, shortcut: &'static str) -> Command {
    Command {
        key,
        label,
        shortcut,
    }
}

const GROUPS: [(&str, &[Command]); 3] = [
    (
        "Go to",
        &[
            command("go-schematic", "Schematic", ""),
            command("go-pcb", "PCB layout", ""),
            command("go-bom", "Bill of materials", ""),
        ],
    ),
    (
        "Actions",
        &[
            command("erc", "Run electrical rules check", "Ctrl+E"),
            command("gerbers", "Export Gerbers", ""),
            command("bom-csv", "Export BOM as CSV", ""),
        ],
    ),
    (
        "Help",
        &[
            command("shortcuts", "Keyboard shortcuts", "?"),
            command("issue", "Report an issue", ""),
        ],
    ),
];

pub fn show(ui: &mut egui::Ui, t: &Tokens, s: &mut State) {
    if command_shortcut_pressed(ui.ctx()) {
        s.open = true;
    }
    egui::Frame::new()
        .fill(t.colors.background)
        .inner_margin(t.spacing.s4)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            let _ = app_header(
                ui,
                t,
                "palette_header",
                "Editor header",
                |ui| {
                    ui.strong("Buck converter rev C");
                },
                |_| {},
                |ui| {
                    if Button::new("Search commands")
                        .variant(ActionVariant::Outline)
                        .leading_icon(ph::MAGNIFYING_GLASS)
                        .show(ui, t)
                        .clicked()
                    {
                        s.open = true;
                    }
                    let _ = kbd_row(ui, t, &["Ctrl", "K"]);
                },
            );
            ui.add_space(t.spacing.s4);
            match &s.last {
                Some(label) => ui.label(format!("Last command: {label}")),
                None => ui.label("No command run yet"),
            };
        });
    let response = CommandDialog::new("palette", &mut s.open, &mut s.query)
        .title("Command palette")
        .placeholder("Type a command or search")
        .show(ui.ctx(), t, |c| {
            for (heading, commands) in GROUPS {
                c.group(heading, |c| {
                    for command in commands {
                        let mut item = CommandItem::new(command.key, command.label);
                        if !command.shortcut.is_empty() {
                            item = item.shortcut(command.shortcut);
                        }
                        c.item(item);
                    }
                });
            }
        });
    if let Some(key) = response.selected {
        s.last = GROUPS
            .iter()
            .flat_map(|(_, commands)| commands.iter())
            .find(|command| command.key == key)
            .map(|command| command.label.to_owned());
    }
}
