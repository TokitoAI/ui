//! The live demos. Each family has a file; the text between its `// snippet:start` and
//! `// snippet:end` lines is both what runs and what the page shows as code.
use egui::Ui;
use tokito_ui::components::{CivilDate, ToastStack};
use tokito_ui::Tokens;

pub mod actions;
pub mod data;
pub mod feedback;
pub mod forms;
pub mod layout;
pub mod overlays;
pub mod quick_start;

/// The source of each family's demo, in the order of `content::FAMILIES`.
const SOURCES: [&str; 6] = [
    include_str!("actions.rs"),
    include_str!("forms.rs"),
    include_str!("overlays.rs"),
    include_str!("layout.rs"),
    include_str!("data.rs"),
    include_str!("feedback.rs"),
];

/// The lines between the snippet markers in `source`, without their common indent.
pub fn snippet(source: &str) -> String {
    let mut inside = false;
    let lines: Vec<&str> = source
        .lines()
        .filter(|line| {
            let mark = line.trim();
            if mark == "// snippet:start" {
                inside = true;
                return false;
            }
            if mark == "// snippet:end" {
                inside = false;
                return false;
            }
            inside
        })
        .collect();
    let indent = lines
        .iter()
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.len() - l.trim_start().len())
        .min()
        .unwrap_or(0);
    lines
        .iter()
        .map(|l| l.get(indent..).unwrap_or("").trim_end())
        .collect::<Vec<_>>()
        .join("\n")
}

/// The state of every demo, kept so a family keeps what the reader typed when they come back to it.
pub struct Demos {
    /// The quick start card in the hero.
    pub quick_start: quick_start::State,
    actions: actions::State,
    forms: forms::State,
    overlays: overlays::State,
    layout: layout::State,
    data: data::State,
    /// The snippets, one per family.
    pub snippets: [String; 6],
    /// The quick start card's snippet.
    pub quick_start_snippet: String,
}

impl Demos {
    /// Fresh demos; `today` is the date the pickers open on.
    pub fn new(today: CivilDate) -> Self {
        Demos {
            quick_start: quick_start::State::default(),
            actions: actions::State::default(),
            forms: forms::State::default(),
            overlays: overlays::State::new(today),
            layout: layout::State::default(),
            data: data::State::default(),
            snippets: SOURCES.map(snippet),
            quick_start_snippet: snippet(include_str!("quick_start.rs")),
        }
    }

    /// Draws the demo of family `index`.
    pub fn show(&mut self, index: usize, ui: &mut Ui, t: &Tokens, toasts: &mut ToastStack) {
        match index {
            0 => actions::show(ui, t, &mut self.actions),
            1 => forms::show(ui, t, &mut self.forms),
            2 => overlays::show(ui, t, &mut self.overlays),
            3 => layout::show(ui, t, &mut self.layout),
            4 => data::show(ui, t, &mut self.data),
            _ => feedback::show(ui, t, toasts),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_snippet_is_the_text_between_the_markers_without_its_indent() {
        let source = "fn a() {\n    // snippet:start\n    let x = 1;\n        let y = 2;\n\n    // snippet:end\n    other();\n}";
        assert_eq!(snippet(source), "let x = 1;\n    let y = 2;\n");
    }

    #[test]
    fn every_family_has_a_snippet() {
        for (i, source) in SOURCES.iter().enumerate() {
            assert!(!snippet(source).trim().is_empty(), "family {i}");
        }
    }
}
