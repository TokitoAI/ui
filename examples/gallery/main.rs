//! TokitoUI component gallery.
//!
//! `cargo run --example gallery` browses every component in a window.
//! `cargo run --example gallery -- <block>` opens the Blocks page on that block.

use eframe::egui;
use tokito_ui::components as c;
use tokito_ui::components::ScrollAreaExt as _;
use tokito_ui::{icons, Tokens};

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        renderer: eframe::Renderer::Glow,
        viewport: egui::ViewportBuilder::default()
            .with_title("TokitoUI gallery")
            .with_inner_size([960.0, 760.0]),
        ..Default::default()
    };
    eframe::run_native(
        "TokitoUI gallery",
        options,
        Box::new(move |cc| {
            let mut fonts = egui::FontDefinitions::default();
            tokito_ui::theme::add_phosphor(&mut fonts);
            cc.egui_ctx.set_fonts(fonts);
            Ok(Box::new(Gallery::new()))
        }),
    )
}

#[path = "../blocks/mod.rs"]
mod catalog;

mod pages {
    pub mod actions;
    pub mod blocks;
    pub mod data;
    pub mod feedback;
    pub mod forms;
    pub mod layout;
    pub mod overlays;
    #[cfg(feature = "studio")]
    pub mod studio;
}
/// The index of the Blocks page in the family picker.
const BLOCKS_PAGE: usize = 6;

struct Gallery {
    page: usize,
    blocks: pages::blocks::BlocksPage,
    preset: usize,
    format: usize,
    dialog: bool,
    search: String,
    project_name: String,
    notify: bool,
    // Chat-surface preview state.
    #[cfg(feature = "studio")]
    header_project_name: String,
    #[cfg(feature = "studio")]
    header_editing: bool,
    #[cfg(feature = "studio")]
    save_state: usize,
    #[cfg(feature = "studio")]
    top_tab_selected: usize,
    #[cfg(feature = "studio")]
    composer: tokito_ui::studio::ChatComposerState,
    #[cfg(feature = "studio")]
    rail_composer: tokito_ui::studio::ChatComposerState,
    #[cfg(feature = "studio")]
    rail_state: tokito_ui::studio::AiHelperRailState,
    #[cfg(feature = "splash")]
    splash: pages::studio::SplashDemo,
    /// The theme's type scale is in place (it applies a frame late).
    styled: bool,
}

impl Gallery {
    fn new() -> Self {
        let start = std::env::args()
            .nth(1)
            .and_then(|slug| catalog::BlockId::from_slug(&slug));
        Self {
            page: if start.is_some() { BLOCKS_PAGE } else { 0 },
            blocks: pages::blocks::BlocksPage::starting_at(start),
            preset: 0,
            format: 0,
            dialog: false,
            search: String::new(),
            project_name: "Arduino Shield".to_string(),
            notify: true,
            #[cfg(feature = "studio")]
            header_project_name: "USB-C PD Breakout".to_string(),
            #[cfg(feature = "studio")]
            header_editing: false,
            #[cfg(feature = "studio")]
            save_state: 0,
            #[cfg(feature = "studio")]
            top_tab_selected: 0,
            #[cfg(feature = "studio")]
            composer: tokito_ui::studio::ChatComposerState::default(),
            #[cfg(feature = "studio")]
            rail_composer: tokito_ui::studio::ChatComposerState::default(),
            #[cfg(feature = "studio")]
            rail_state: tokito_ui::studio::AiHelperRailState::Expanded,
            #[cfg(feature = "splash")]
            splash: pages::studio::SplashDemo::default(),
            styled: false,
        }
    }
}

impl eframe::App for Gallery {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let presets = [
            "Dark",
            "Light",
            "High-contrast dark",
            "High-contrast light",
            "System",
            "Quiet dark",
            "Quiet light",
        ];
        let pages = [
            "Actions",
            "Forms",
            "Overlays",
            "Layout",
            "Data",
            "Feedback",
            "Blocks",
            #[cfg(feature = "studio")]
            "Studio",
        ];
        if self.preset == 4 {
            tokito_ui::theme::follow_system(&ctx, &Tokens::dark(), &Tokens::light());
        } else {
            let chosen = match presets[self.preset] {
                "Quiet dark" => Tokens::dark().with_quiet_surfaces(),
                "Quiet light" => Tokens::light().with_quiet_surfaces(),
                name => Tokens::from_name(&name.replace(' ', "-")),
            };
            tokito_ui::theme::apply(&ctx, &chosen);
        }
        let t = tokito_ui::theme::tokens(&ctx);
        // The type scale applies from the next frame on.
        if !std::mem::replace(&mut self.styled, true) {
            ctx.request_repaint();
            return;
        }

        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(t.colors.background)
                    .inner_margin(egui::Margin::same(t.spacing.s5 as i8)),
            )
            .show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show_themed(ui, &t, |ui| {
                        ui.horizontal(|ui| {
                            ui.heading("TokitoUI");
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    c::select(
                                        ui,
                                        &t,
                                        "theme",
                                        presets[self.preset],
                                        t.spacing.s5 * 9.0,
                                        |ui| {
                                            for (i, name) in presets.iter().enumerate() {
                                                if c::select_option(ui, &t, name, i == self.preset)
                                                {
                                                    self.preset = i;
                                                }
                                            }
                                        },
                                    );
                                },
                            );
                        });
                        c::segmented(
                            ui,
                            &t,
                            "Component families",
                            &pages,
                            &mut self.page,
                            ui.available_width(),
                        );
                        ui.add_space(t.spacing.s4);
                        ui.push_id(self.page, |ui| match self.page {
                            0 => self.actions(ui, &t),
                            1 => self.forms(ui, &t),
                            2 => self.overlays(ui, &t),
                            3 => self.layout(ui, &t),
                            4 => self.data(ui, &t),
                            5 => self.feedback(ui, &t),
                            BLOCKS_PAGE => self.blocks_page(ui, &t),
                            #[cfg(feature = "studio")]
                            7 => self.studio(ui, &t),
                            _ => unreachable!(),
                        });
                    });
            });
    }
}
