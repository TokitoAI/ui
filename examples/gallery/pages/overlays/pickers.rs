//! The picker family: Select, Combobox, Command and CommandDialog.
use super::super::super::*;
use c::{
    ComboItem, ComboTrigger, Combobox, Command, CommandDialog, CommandItem, CommandUi, PickerSize,
    Select, SelectOption, SelectPosition, SelectUi,
};

#[derive(Clone, Default)]
struct State {
    fruit: Option<&'static str>,
    zone: Option<usize>,
    state: Option<&'static str>,
    small: Option<&'static str>,
    invalid: Option<&'static str>,
    language: Option<&'static str>,
    language_query: String,
    languages: Vec<&'static str>,
    tags: Vec<String>,
    tag_items: Vec<(String, String)>,
    remote: Option<&'static str>,
    remote_query: String,
    palette_query: String,
    dialog_query: String,
    dialog_open: bool,
    last_command: String,
}

const LANGUAGES: [(&str, &str); 6] = [
    ("rust", "Rust"),
    ("go", "Go"),
    ("zig", "Zig"),
    ("swift", "Swift"),
    ("ruby", "Ruby"),
    ("python", "Python"),
];

const STATES: [&str; 37] = [
    "Jammu and Kashmir",
    "Himachal Pradesh",
    "Punjab",
    "Chandigarh",
    "Uttarakhand",
    "Haryana",
    "Delhi",
    "Rajasthan",
    "Uttar Pradesh",
    "Bihar",
    "Sikkim",
    "Arunachal Pradesh",
    "Nagaland",
    "Manipur",
    "Mizoram",
    "Tripura",
    "Meghalaya",
    "Assam",
    "West Bengal",
    "Jharkhand",
    "Odisha",
    "Chhattisgarh",
    "Madhya Pradesh",
    "Gujarat",
    "Dadra and Nagar Haveli and Daman and Diu",
    "Maharashtra",
    "Karnataka",
    "Goa",
    "Lakshadweep",
    "Kerala",
    "Tamil Nadu",
    "Puducherry",
    "Andaman and Nicobar",
    "Telangana",
    "Andhra Pradesh",
    "Ladakh",
    "Other Territory",
];

fn fruits(s: &mut SelectUi<'_, &'static str>) {
    s.group("Fruits", |s| {
        s.option("apple", "Apple");
        s.option("banana", "Banana");
        s.option("blueberry", "Blueberry");
        s.option_with("cherry", SelectOption::new("Cherry").disabled(true));
    });
    s.separator();
    s.group("Vegetables", |s| {
        s.option("carrot", "Carrot");
        s.option("potato", "Potato");
    });
}

fn commands(c: &mut CommandUi) {
    c.group("File", |c| {
        c.item(
            CommandItem::new("new", "New file")
                .icon(tokito_ui::icons::ph::FILE_PLUS)
                .shortcut("Ctrl+N"),
        );
        c.item(CommandItem::new("open", "Open folder").shortcut("Ctrl+O"));
        c.item(CommandItem::new("save", "Save").shortcut("Ctrl+S"));
    });
    c.separator();
    c.group("Edit", |c| {
        c.item(CommandItem::new("find", "Find in files").keywords(&["search"]));
        c.item(CommandItem::new("format", "Format document").disabled(true));
        c.item(CommandItem::new("undo", "Undo").shortcut("Ctrl+Z"));
    });
}

pub(super) fn show(ui: &mut egui::Ui, t: &Tokens) {
    let key = egui::Id::unique("gallery_pickers_state");
    let mut s: State = ui.data(|d| d.get_temp(key)).unwrap_or_else(|| State {
        zone: Some(14),
        language: Some("rust"),
        languages: vec!["rust", "go"],
        tag_items: vec![
            ("bug".into(), "Bug".into()),
            ("docs".into(), "Documentation".into()),
        ],
        tags: vec!["bug".into()],
        ..State::default()
    });
    let zones: Vec<String> = (-12_i32..=14)
        .map(|h| format!("UTC{}{:02}:00", if h < 0 { '-' } else { '+' }, h.abs()))
        .collect();

    c::section_header(ui, t, "Select", None);
    ui.horizontal_wrapped(|ui| {
        ui.vertical(|ui| {
            ui.set_width(t.spacing.s8 * 4.5);
            let _ = Select::new("pickers_fruit", &mut s.fruit)
                .label("Fruit")
                .placeholder("Select a fruit")
                .show(ui, t, fruits);
            let _ = Select::new("pickers_small", &mut s.small)
                .label("Small")
                .placeholder("Small")
                .size(PickerSize::Sm)
                .position(SelectPosition::Popper)
                .show(ui, t, fruits);
            let _ = Select::new("pickers_invalid", &mut s.invalid)
                .label("Invalid")
                .placeholder("Required")
                .invalid(true)
                .show(ui, t, fruits);
            let mut disabled = Some("apple");
            let _ = Select::new("pickers_disabled", &mut disabled)
                .label("Disabled")
                .disabled(true)
                .show(ui, t, fruits);
        });
        ui.vertical(|ui| {
            ui.set_width(t.spacing.s8 * 4.5);
            let _ = Select::new("pickers_zone", &mut s.zone)
                .label("Time zone")
                .placeholder("Time zone")
                .show(ui, t, |sel| {
                    for (i, zone) in zones.iter().enumerate() {
                        sel.option(i, zone);
                    }
                });
            let _ = Select::new("pickers_state", &mut s.state)
                .label("State")
                .placeholder("State")
                .show(ui, t, |sel| {
                    for name in STATES {
                        sel.option(name, name);
                    }
                });
        });
    });

    c::section_header(ui, t, "Combobox", None);
    let items: Vec<ComboItem<&'static str>> = LANGUAGES
        .iter()
        .map(|(v, l)| ComboItem::new(*v, *l))
        .collect();
    ui.horizontal_wrapped(|ui| {
        ui.vertical(|ui| {
            ui.set_width(t.spacing.s8 * 5.5);
            let _ = Combobox::single("pickers_language", &mut s.language)
                .items(&items)
                .query(&mut s.language_query)
                .label("Language")
                .placeholder("Select language")
                .empty_text("No language found.")
                .show(ui, t);
            let _ = Combobox::multiple("pickers_languages", &mut s.languages)
                .items(&items)
                .label("Languages")
                .placeholder("Select languages")
                .show(ui, t);
            let _ = Combobox::single("pickers_button", &mut s.language)
                .items(&items)
                .label("Language button")
                .placeholder("Select language")
                .trigger(ComboTrigger::Button)
                .show(ui, t);
        });
        ui.vertical(|ui| {
            ui.set_width(t.spacing.s8 * 5.5);
            let tag_items: Vec<ComboItem<String>> = s
                .tag_items
                .iter()
                .map(|(v, l)| ComboItem::new(v.clone(), l.clone()))
                .collect();
            let mut created = None;
            let r = Combobox::multiple("pickers_tags", &mut s.tags)
                .items(&tag_items)
                .label("Labels")
                .placeholder("Add labels")
                .creatable(&mut created)
                .show(ui, t);
            if let Some(name) = r.created {
                let value = name.to_lowercase();
                s.tag_items.push((value.clone(), name));
                s.tags.push(value);
            }
            // An async search: the list is empty and loading until the query
            // settles, then it narrows to the matches.
            let query_now = s.remote_query.clone();
            let remote_items: Vec<ComboItem<&'static str>> = LANGUAGES
                .iter()
                .filter(|_| query_now.len() > 1)
                .map(|(v, l)| ComboItem::new(*v, *l))
                .collect();
            let _ = Combobox::single("pickers_remote", &mut s.remote)
                .items(&remote_items)
                .query(&mut s.remote_query)
                .filter(c::ComboFilter::None)
                .label("Search the registry")
                .placeholder("Type two letters")
                .loading(query_now.len() == 1)
                .show(ui, t);
        });
    });

    c::section_header(ui, t, "Command", None);
    let r = Command::new("pickers_command", &mut s.palette_query)
        .placeholder("Type a command or search")
        .label("Commands")
        .width(t.spacing.s8 * 8.0)
        .show(ui, t, commands);
    if let Some(k) = r.selected {
        s.last_command = k;
    }
    ui.horizontal(|ui| {
        if c::text_button_sized(
            ui,
            t,
            c::ButtonKind::Secondary,
            c::ButtonSize::Md,
            "Open command palette (Ctrl+K)",
        )
        .clicked()
        {
            s.dialog_open = true;
        }
        if !s.last_command.is_empty() {
            ui.label(format!("Last command: {}", s.last_command));
        }
    });
    if c::command_shortcut_pressed(ui.ctx()) {
        s.dialog_open = !s.dialog_open;
    }
    let State {
        dialog_open,
        dialog_query,
        last_command,
        ..
    } = &mut s;
    let r = CommandDialog::new("pickers_dialog", dialog_open, dialog_query)
        .title("Command palette")
        .placeholder("Type a command or search")
        .show(ui.ctx(), t, commands);
    if let Some(k) = r.selected {
        *last_command = k;
    }

    ui.data_mut(|d| d.insert_temp(key, s));
}
