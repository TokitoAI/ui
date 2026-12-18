//! The code the page shows. `tests/content.rs` checks each snippet against the README.

use crate::config::{DEFAULT_BRANCH, LIB_REF, REPO};

/// The Cargo dependency line. The default branch needs no `tag`; any other library revision is a tag.
pub fn install_line() -> String {
    if LIB_REF == DEFAULT_BRANCH {
        format!(r#"tokito_ui = {{ git = "{REPO}" }}"#)
    } else {
        format!(r#"tokito_ui = {{ git = "{REPO}", tag = "{LIB_REF}" }}"#)
    }
}

/// The Cargo dependency block, as the README gives it.
pub fn install_toml() -> String {
    format!("[dependencies]\n{}", install_line())
}

/// The README's Quick start program.
pub const QUICK_START: &str = r#"use eframe::egui;
use tokito_ui::{components as c, icons::ph, theme, Tokens};

fn main() -> eframe::Result<()> {
    eframe::run_native(
        "Hello TokitoUI",
        eframe::NativeOptions::default(),
        Box::new(|cc| {
            let mut fonts = egui::FontDefinitions::default();
            theme::add_phosphor(&mut fonts);
            cc.egui_ctx.set_fonts(fonts);
            theme::apply(&cc.egui_ctx, &Tokens::dark());
            Ok(Box::new(Hello::default()))
        }),
    )
}

#[derive(Default)]
struct Hello {
    name: String,
    notify: bool,
}

impl eframe::App for Hello {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let t = theme::tokens(ui.ctx());
        egui::CentralPanel::default().show(ui, |ui| {
            c::page_header(ui, &t, "New project", "You can rename it later.");
            let name = c::Control::new(ui.scope_id().with("name"), "Project name");
            c::field(ui, &t, c::FieldOptions::new(name), |ui, control| {
                c::input(ui, &t, c::InputOptions::new(control), &mut self.name)
            });
            let _ = c::toggle(ui, &t, &mut self.notify, "Email me when a build finishes");
            if c::Button::new("Create project").leading_icon(ph::PLUS).show(ui, &t).clicked() {
                println!("Creating {}", self.name);
            }
        });
    }
}"#;

/// The README's commands that run the gallery and the blocks.
pub const RUN_EXAMPLES: &str = "cargo run --example gallery\ncargo run --example blocks";

/// The README's Theming example.
pub const THEMING: &str = r#"use tokito_ui::{theme, Tokens};

let ctx = egui::Context::default();
let mut tokens = Tokens::light();
tokens.colors.primary = egui::Color32::from_rgb(0xd9, 0x48, 0x1c);
tokens.radius.md = 10.0;
theme::apply(&ctx, &tokens);
assert_eq!(theme::tokens(&ctx).colors.primary, tokens.colors.primary);"#;

/// The README's screenshot test example.
pub const TESTING: &str = r#"use tokito_ui::{components as c, testing};

testing::steps(|case| {
    let t = case.tokens;
    let mut h = testing::builder(t)
        .with_size([240.0, 80.0])
        .build_ui(move |ui| {
            let _ = c::Button::new("Save").show(ui, &t);
        });
    h.run_steps(3);
    case.snapshot(&mut h, "my-app/save");
    h.key_press(egui::Key::Tab);
    h.run_steps(3);
    case.snapshot(&mut h, "my-app/save-focused");
});"#;

/// The command that builds the API docs.
pub const DOC_COMMAND: &str = "cargo doc --open --all-features -p tokito_ui";
