//! A command palette: Ctrl+K or a button opens a searchable list of actions.
use tokito_ui::components::*;
use tokito_ui::icons::ph;
use tokito_ui::Tokens;

/// What the palette can run. The host decides what each command does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    GoSchematic,
    GoPcb,
    GoBom,
    RunErc,
    ExportGerbers,
    ExportBomCsv,
    Shortcuts,
    ReportIssue,
}

impl Command {
    pub fn label(self) -> &'static str {
        match self {
            Command::GoSchematic => "Schematic",
            Command::GoPcb => "PCB layout",
            Command::GoBom => "Bill of materials",
            Command::RunErc => "Run electrical rules check",
            Command::ExportGerbers => "Export Gerbers",
            Command::ExportBomCsv => "Export BOM as CSV",
            Command::Shortcuts => "Keyboard shortcuts",
            Command::ReportIssue => "Report an issue",
        }
    }

    fn shortcut(self) -> &'static str {
        match self {
            Command::RunErc => "Ctrl+E",
            Command::Shortcuts => "?",
            _ => "",
        }
    }
}

const GROUPS: [(&str, &[Command]); 3] = [
    (
        "Go to",
        &[Command::GoSchematic, Command::GoPcb, Command::GoBom],
    ),
    (
        "Actions",
        &[
            Command::RunErc,
            Command::ExportGerbers,
            Command::ExportBomCsv,
        ],
    ),
    ("Help", &[Command::Shortcuts, Command::ReportIssue]),
];

/// What the block tells its host.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Run(Command),
}

/// The palette's own state, so another block can open the same palette.
#[derive(Default)]
pub struct Palette {
    pub open: bool,
    pub query: String,
}

impl Palette {
    /// Open on Ctrl+K (Cmd+K on macOS).
    pub fn open_on_shortcut(&mut self, ctx: &egui::Context) {
        if command_shortcut_pressed(ctx) {
            self.open = true;
        }
    }

    /// Show the dialog while it is open. Returns the command the person ran.
    pub fn show(&mut self, ctx: &egui::Context, t: &Tokens) -> Option<Command> {
        let response = CommandDialog::new("palette", &mut self.open, &mut self.query)
            .title("Command palette")
            .placeholder("Type a command or search")
            .show(ctx, t, |c| {
                for (heading, commands) in GROUPS {
                    c.group(heading, |c| {
                        for command in commands {
                            let mut item = CommandItem::new(command.label(), command.label());
                            if !command.shortcut().is_empty() {
                                item = item.shortcut(command.shortcut());
                            }
                            c.item(item);
                        }
                    });
                }
            });
        let key = response.selected?;
        GROUPS
            .iter()
            .flat_map(|(_, commands)| commands.iter().copied())
            .find(|command| command.label() == key)
    }
}

#[derive(Default)]
pub struct State {
    pub palette: Palette,
    /// The command that ran last.
    pub last: Option<Command>,
}

pub fn show(ui: &mut egui::Ui, t: &Tokens, s: &mut State) -> Option<Action> {
    s.palette.open_on_shortcut(ui.ctx());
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
                        s.palette.open = true;
                    }
                    let _ = kbd_row(ui, t, &["Ctrl", "K"]);
                },
            );
            ui.add_space(t.spacing.s4);
            match s.last {
                Some(command) => ui.label(format!("Last command: {}", command.label())),
                None => ui.label("No command run yet"),
            };
        });
    let ran = s.palette.show(ui.ctx(), t)?;
    s.last = Some(ran);
    Some(Action::Run(ran))
}
