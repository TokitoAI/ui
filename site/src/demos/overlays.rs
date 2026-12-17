//! Overlays: dialogs, sheets, menus, tooltips, pickers and the command palette.
use egui::Ui;
use tokito_ui::components::{self as c, CivilDate};
use tokito_ui::{icons::ph, Tokens};

/// What the demo remembers.
pub struct State {
    rename: bool,
    delete: bool,
    sheet: bool,
    palette: bool,
    palette_query: String,
    name: String,
    revision: Option<&'static str>,
    due: Option<CivilDate>,
    today: CivilDate,
    last: String,
}

impl State {
    /// A fresh demo; `today` is the date the picker opens on.
    pub fn new(today: CivilDate) -> Self {
        State {
            rename: false,
            delete: false,
            sheet: false,
            palette: false,
            palette_query: String::new(),
            name: "Arduino shield".to_owned(),
            revision: Some("b"),
            due: None,
            today,
            last: String::new(),
        }
    }
}

/// Draws the demo. Ctrl+K opens the palette only while this demo is showing.
pub fn show(ui: &mut Ui, t: &Tokens, s: &mut State) {
    // snippet:start
    ui.horizontal_wrapped(|ui| {
        if c::Button::new("Rename project")
            .variant(c::ActionVariant::Outline)
            .show(ui, t)
            .clicked()
        {
            s.rename = true;
        }
        if c::Button::new("Delete design")
            .variant(c::ActionVariant::Destructive)
            .show(ui, t)
            .clicked()
        {
            s.delete = true;
        }
        if c::Button::new("Part details")
            .variant(c::ActionVariant::Secondary)
            .show(ui, t)
            .clicked()
        {
            s.sheet = true;
        }
        if c::Button::new("Command palette")
            .variant(c::ActionVariant::Ghost)
            .leading_icon(ph::COMMAND)
            .show(ui, t)
            .clicked()
        {
            s.palette = true;
        }
    });
    ui.horizontal_wrapped(|ui| {
        let actions = c::Button::new("Actions")
            .variant(c::ActionVariant::Outline)
            .trailing_icon(ph::CARET_DOWN)
            .show(ui, t);
        let _ = c::DropdownMenu::new("demo-actions").show(&actions, t, |m| {
            if m.item(c::MenuItem::new("Rename")).clicked() {
                s.rename = true;
            }
            let _ = m.item(c::MenuItem::new("Duplicate"));
            m.separator();
            let _ = m.item(c::MenuItem::new("Delete"));
        });
        let help = c::Button::icon(ph::QUESTION)
            .variant(c::ActionVariant::Ghost)
            .name("Help")
            .show(ui, t);
        c::Tooltip::new("Press Ctrl+K for the command palette").show(&help, t);
        let _ = c::Select::new("demo-revision", &mut s.revision)
            .label("Revision")
            .show(ui, t, |o| {
                o.option("a", "Rev A");
                o.option("b", "Rev B");
                o.option("c", "Rev C");
            });
        let _ = c::DatePicker::new("demo-due", &mut s.due, s.today)
            .placeholder("Due date")
            .show(ui, t);
    });
    let _ = c::Dialog::new("demo-rename", "Rename project")
        .description("Choose a name your team will recognise.")
        .open(&mut s.rename)
        .footer(|ui| {
            if c::Button::new("Cancel")
                .variant(c::ActionVariant::Outline)
                .show(ui, t)
                .clicked()
            {
                ui.close();
            }
            if c::Button::new("Save").show(ui, t).clicked() {
                ui.close();
            }
        })
        .show(ui.ctx(), t, |ui| {
            let name = c::Control::new(ui.scope_id().with("name"), "Project name");
            c::field(ui, t, c::FieldOptions::new(name), |ui, control| {
                c::input(ui, t, c::InputOptions::new(control), &mut s.name)
            });
        });
    let confirmed = c::AlertDialog::new("demo-delete", "Delete this design?")
        .description("This removes the design and its history. You can't undo it.")
        .action("Delete", c::ActionTone::Destructive)
        .open(&mut s.delete)
        .show(ui.ctx(), t)
        .confirmed;
    if confirmed {
        s.last = "Deleted the design".to_owned();
    }
    let _ = c::Sheet::new("demo-sheet", c::SheetSide::End)
        .title("Part details")
        .description("USB-C power delivery controller")
        .open(&mut s.sheet)
        .show(ui.ctx(), t, |ui| {
            ui.label("Package: QFN-24");
            ui.label("Stock: 1,204");
        });
    if c::command_shortcut_pressed(ui.ctx()) {
        s.palette = !s.palette;
    }
    let picked = c::CommandDialog::new("demo-palette", &mut s.palette, &mut s.palette_query)
        .title("Command palette")
        .placeholder("Type a command or search")
        .show(ui.ctx(), t, |m| {
            m.group("Project", |m| {
                m.item(
                    c::CommandItem::new("new", "New design")
                        .icon(ph::FILE_PLUS)
                        .shortcut("Ctrl+N"),
                );
                m.item(c::CommandItem::new("open", "Open folder").shortcut("Ctrl+O"));
                m.item(c::CommandItem::new("save", "Save").shortcut("Ctrl+S"));
            });
        })
        .selected;
    if let Some(command) = picked {
        s.last = format!("Ran {command}");
    }
    // snippet:end
    if !s.last.is_empty() {
        ui.label(egui::RichText::new(&s.last).color(t.colors.muted_foreground));
    }
}
