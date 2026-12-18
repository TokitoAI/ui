//! A project file tree with keyboard navigation and a details card for the opened file.
use egui::Id;
use tokito_ui::components::*;
use tokito_ui::icons::ph;
use tokito_ui::Tokens;

use super::{side_and_main, Column};

/// What the block tells its host.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// A file was activated; `file` is its id in the list.
    Open { file: &'static str },
}

#[derive(Default)]
pub struct State {
    pub tree: TreeState,
    pub open: Option<Id>,
}

struct File {
    id: &'static str,
    path: &'static [&'static str],
    kind: &'static str,
    size: &'static str,
}

const FILES: [File; 7] = [
    File {
        id: "buck",
        path: &["power", "buck.kicad_sch"],
        kind: "KiCad schematic",
        size: "184 KB",
    },
    File {
        id: "ldo",
        path: &["power", "ldo.kicad_sch"],
        kind: "KiCad schematic",
        size: "96 KB",
    },
    File {
        id: "main",
        path: &["firmware", "src", "main.rs"],
        kind: "Rust source",
        size: "4.2 KB",
    },
    File {
        id: "pd",
        path: &["firmware", "src", "pd.rs"],
        kind: "Rust source",
        size: "9.8 KB",
    },
    File {
        id: "cargo",
        path: &["firmware", "Cargo.toml"],
        kind: "TOML manifest",
        size: "612 B",
    },
    File {
        id: "gerbers",
        path: &["fabrication", "gerbers.zip"],
        kind: "ZIP archive",
        size: "1.3 MB",
    },
    File {
        id: "readme",
        path: &["README.md"],
        kind: "Markdown",
        size: "2.1 KB",
    },
];

/// The tree id of the file with this list id.
pub fn file_id(id: &str) -> Id {
    Id::unique(("file_tree_file", id))
}

fn folder_id(name: &str) -> Id {
    Id::unique(("file_tree_folder", name))
}

pub fn show(ui: &mut egui::Ui, t: &Tokens, s: &mut State) -> Option<Action> {
    let mut action = None;
    let leaf = |id: &'static str| {
        let file = FILES
            .iter()
            .find(|f| f.id == id)
            .expect("a file in the list");
        TreeNode::new(file_id(id), file.path[file.path.len() - 1]).glyph(ph::FILE)
    };
    let src = [leaf("main"), leaf("pd")];
    let power = [leaf("buck"), leaf("ldo")];
    let firmware = [
        TreeNode::new(folder_id("src"), "src")
            .glyph(ph::FOLDER)
            .children(&src),
        leaf("cargo"),
    ];
    let fabrication = [leaf("gerbers")];
    let roots = [
        TreeNode::new(folder_id("power"), "power")
            .glyph(ph::FOLDER)
            .children(&power),
        TreeNode::new(folder_id("firmware"), "firmware")
            .glyph(ph::FOLDER)
            .children(&firmware),
        TreeNode::new(folder_id("fabrication"), "fabrication")
            .glyph(ph::FOLDER)
            .children(&fabrication)
            .disabled(true),
        leaf("readme"),
    ];
    egui::Frame::new()
        .fill(t.colors.background)
        .inner_margin(t.spacing.s4)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.x = t.spacing.s5;
            side_and_main(ui, t.sizes.sidebar_width, |ui, column| {
                if column == Column::Side {
                    let response = tree_view(
                        ui,
                        t,
                        "files",
                        &roots,
                        &mut s.tree,
                        TreeOptions::new("Project files"),
                    );
                    if let Some(id) = response.activated {
                        if let Some(file) = FILES.iter().find(|f| file_id(f.id) == id) {
                            s.open = Some(id);
                            action = Some(Action::Open { file: file.id });
                        }
                    }
                } else {
                    let file = s
                        .open
                        .and_then(|id| FILES.iter().find(|f| file_id(f.id) == id));
                    let Some(file) = file else {
                        empty_state(ui, t, "Choose a file to see its details");
                        return;
                    };
                    let items: Vec<_> = file
                        .path
                        .iter()
                        .map(|part| BreadcrumbItem::new(part))
                        .collect();
                    let _ = Breadcrumb::new(ui, "file_path").show(ui, t, &items);
                    ui.add_space(t.spacing.s3);
                    let name = file.path[file.path.len() - 1];
                    let _ = Card::new().id(ui, "file_details").show(ui, t, |ui, slots| {
                        slots.header_simple(ui, name, None, |_| {});
                        slots.content(ui, |ui| {
                            inspector_row(ui, t, "Type", file.kind);
                            // Keep the row gap between properties only. inspector_row advances
                            // the cursor after its columns, including the current item spacing.
                            ui.spacing_mut().item_spacing.y = 0.0;
                            inspector_row(ui, t, "Size", file.size);
                        });
                    });
                }
            });
        });
    action
}
