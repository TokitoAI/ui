//! TokitoUI blocks: whole screens built from the library's components.
//!
//! `cargo run --example blocks` opens a picker. `cargo run --example blocks -- <slug>`
//! opens one block directly.

use eframe::egui;
use tokito_ui::components as c;
use tokito_ui::components::ScrollAreaExt as _;
use tokito_ui::{theme, Tokens};

#[path = "mod.rs"]
mod catalog;
use catalog::{settings, BlockAction, BlockId, States};

fn main() -> eframe::Result<()> {
    let chosen = match std::env::args().nth(1) {
        None => None,
        Some(slug) => match BlockId::from_slug(&slug) {
            Some(id) => Some(id),
            None => {
                let valid: Vec<_> = BlockId::ALL.iter().map(|id| id.slug()).collect();
                eprintln!(
                    "unknown block `{slug}`; choose one of: {}",
                    valid.join(", ")
                );
                std::process::exit(2);
            }
        },
    };
    let start = chosen.unwrap_or(BlockId::ALL[0]);
    let [width, height] = start.size();
    let chrome = Tokens::dark().sizes.control_lg + Tokens::dark().spacing.s4;
    let options = eframe::NativeOptions {
        renderer: eframe::Renderer::Glow,
        viewport: egui::ViewportBuilder::default()
            .with_title("TokitoUI blocks")
            .with_inner_size([width, height + chrome]),
        ..Default::default()
    };
    eframe::run_native(
        "TokitoUI blocks",
        options,
        Box::new(move |cc| {
            let mut fonts = egui::FontDefinitions::default();
            theme::add_phosphor(&mut fonts);
            cc.egui_ctx.set_fonts(fonts);
            Ok(Box::new(Blocks {
                block: Some(start),
                picker: chosen.is_none(),
                dark: 0,
                states: States::default(),
                toasts: c::ToastStack::default(),
            }))
        }),
    )
}

struct Blocks {
    block: Option<BlockId>,
    /// Show the block and theme pickers; a block named on the command line hides the block picker.
    picker: bool,
    dark: usize,
    states: States,
    /// The host app's reaction to a block's action: it says what the block asked for.
    toasts: c::ToastStack,
}

impl eframe::App for Blocks {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let t = if self.dark == 0 {
            Tokens::dark()
        } else {
            Tokens::light()
        };
        theme::apply(&ctx, &t);
        let t = theme::tokens(&ctx);
        egui::Panel::top("blocks_top")
            .frame(
                egui::Frame::new()
                    .fill(t.colors.background)
                    .inner_margin(t.spacing.s2),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    if self.picker {
                        let choices: Vec<_> = BlockId::ALL
                            .iter()
                            .map(|id| c::Choice::new(*id, id.title()))
                            .collect();
                        let control = c::Control::new(ui.scope_id().with("block"), "Block")
                            .width(t.sizes.sidebar_width);
                        let _ = c::native_select(
                            ui,
                            &t,
                            c::NativeSelectOptions::new(control),
                            &choices,
                            &mut self.block,
                        );
                    } else if let Some(id) = self.block {
                        ui.strong(id.title());
                    }
                    let _ = c::segmented(
                        ui,
                        &t,
                        "Theme",
                        &["Dark", "Light"],
                        &mut self.dark,
                        t.sizes.sidebar_width,
                    );
                });
            });
        self.toasts.set_durations(&t);
        let mut action = None;
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(t.colors.background))
            .show(ui, |ui| {
                if let Some(id) = self.block {
                    // A window smaller than the block scrolls instead of clipping it.
                    egui::ScrollArea::both()
                        .auto_shrink(false)
                        .show_themed(ui, &t, |ui| {
                            action = catalog::show(id, ui, &t, &mut self.states);
                        });
                }
            });
        if let Some(action) = action {
            if let BlockAction::Settings(settings::Action::Theme(theme)) = &action {
                self.dark = match theme {
                    settings::Theme::Light => 1,
                    settings::Theme::Dark => 0,
                    settings::Theme::System => {
                        usize::from(ctx.input(|i| i.raw.system_theme) == Some(egui::Theme::Light))
                    }
                };
            }
            self.toasts.push_info(action.describe());
        }
        let _ = c::toaster(
            &ctx,
            &t,
            "blocks-toaster",
            &mut self.toasts,
            c::Toaster::new("Block actions"),
        );
    }
}
