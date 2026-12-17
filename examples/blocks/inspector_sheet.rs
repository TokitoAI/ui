//! A parts list whose rows open a side sheet with that part's details.
use egui::Id;
use tokito_ui::components::*;
use tokito_ui::Tokens;

use super::row;

/// What a person can change about one part.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Details {
    pub notes: String,
    pub exclude: bool,
}

/// What the block tells its host.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    /// Apply was pressed: the draft is now the part's saved details.
    Apply { part: usize, details: Details },
    /// Cancel or Escape: the draft is dropped.
    Cancel { part: usize },
}

#[derive(Default)]
pub struct State {
    pub open: bool,
    pub selected: usize,
    /// The details each part has saved.
    pub saved: [Details; PARTS.len()],
    /// The edits in the open sheet. They reach `saved` only through Apply.
    pub draft: Details,
}

struct Part {
    title: &'static str,
    description: &'static str,
    value: &'static str,
    footprint: &'static str,
    manufacturer: &'static str,
    stock: &'static str,
}

const PARTS: [Part; 4] = [
    Part {
        title: "U1 · TPS54331",
        description: "Buck converter, SOIC-8",
        value: "TPS54331",
        footprint: "SOIC-8",
        manufacturer: "Texas Instruments",
        stock: "2,140",
    },
    Part {
        title: "L1 · 10 µH",
        description: "Shielded inductor, 6 × 6 mm",
        value: "10 µH",
        footprint: "6 × 6 mm",
        manufacturer: "Würth Elektronik",
        stock: "280",
    },
    Part {
        title: "C3 · 22 µF",
        description: "X5R ceramic, 0805",
        value: "22 µF",
        footprint: "0805",
        manufacturer: "Murata",
        stock: "410",
    },
    Part {
        title: "R1 · 100 kΩ",
        description: "Feedback divider, 0402",
        value: "100 kΩ",
        footprint: "0402",
        manufacturer: "Yageo",
        stock: "2,750",
    },
];

pub fn show(ui: &mut egui::Ui, t: &Tokens, s: &mut State) -> Option<Action> {
    egui::Frame::new()
        .fill(t.colors.background)
        .inner_margin(t.spacing.s4)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            section_header(ui, t, "Parts", None);
            item_group(ui, t, "inspector_parts", Some("Parts"), |ui| {
                for (i, part) in PARTS.iter().enumerate() {
                    let response = Item::new(part.title)
                        .id(ui, ("inspector_part", i))
                        .interactive(true)
                        .description(part.description)
                        .show(ui, t);
                    if response.clicked() {
                        s.selected = i;
                        s.draft = s.saved[i].clone();
                        s.open = true;
                    }
                }
            });
        });
    let part = &PARTS[s.selected];
    let State {
        open,
        selected,
        saved,
        draft,
    } = s;
    let was_open = *open;
    let mut applied = false;
    let _ = Sheet::new("inspector", SheetSide::End)
        .title(part.title)
        .description(part.description)
        .size(SheetSize::Md)
        .open(open)
        .footer(|ui| {
            row(ui, |ui| {
                if Button::new("Cancel")
                    .variant(ActionVariant::Outline)
                    .show(ui, t)
                    .clicked()
                {
                    ui.close();
                }
                if Button::new("Apply").show(ui, t).clicked() {
                    applied = true;
                    ui.close();
                }
            });
        })
        .show(ui.ctx(), t, |ui| {
            ui.spacing_mut().item_spacing.y = t.spacing.s3;
            inspector_row(ui, t, "Value", part.value);
            inspector_row(ui, t, "Footprint", part.footprint);
            inspector_row(ui, t, "Manufacturer", part.manufacturer);
            inspector_row(ui, t, "In stock", part.stock);
            let control = Control::new(Id::unique("inspector_notes"), "Notes");
            let _ = field(ui, t, FieldOptions::new(control), |ui, control| {
                textarea(ui, t, TextareaOptions::new(control), &mut draft.notes)
            });
            let _ = toggle(ui, t, &mut draft.exclude, "Exclude from BOM");
        });
    if applied {
        saved[*selected] = draft.clone();
        return Some(Action::Apply {
            part: *selected,
            details: draft.clone(),
        });
    }
    // Cancel, Escape and a click outside all drop the draft.
    (was_open && !*open).then_some(Action::Cancel { part: *selected })
}
