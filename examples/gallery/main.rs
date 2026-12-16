//! `tokito_ui` component gallery.
//!
//! `cargo run --example gallery` — browse every component in a window.
//!
//! With `TOKITO_UI_SHOT=<path>` set, the example renders a few frames, saves
//! a PNG screenshot to that path, and exits — this is how the screenshots in
//! the README are produced.

use eframe::egui;
use tokito_ui::components as c;
use tokito_ui::{icons, Tokens};

fn main() -> eframe::Result<()> {
    let shot_path = std::env::var("TOKITO_UI_SHOT").ok();
    let options = eframe::NativeOptions {
        renderer: eframe::Renderer::Glow,
        viewport: egui::ViewportBuilder::default()
            .with_title("tokito_ui — gallery")
            .with_inner_size([960.0, 760.0]),
        ..Default::default()
    };
    eframe::run_native(
        "tokito_ui gallery",
        options,
        Box::new(move |cc| {
            let mut fonts = egui::FontDefinitions::default();
            tokito_ui::theme::add_phosphor(&mut fonts);
            cc.egui_ctx.set_fonts(fonts);
            Ok(Box::new(Gallery::new(shot_path)))
        }),
    )
}

mod pages {
    pub mod actions;
    pub mod data;
    pub mod feedback;
    pub mod forms;
    pub mod layout;
    pub mod overlays;
    #[cfg(feature = "studio")]
    pub mod studio;
}
struct Gallery {
    page: usize,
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
    /// When set, screenshot to this path and quit.
    shot_path: Option<String>,
    /// The theme's type scale is in place (it applies a frame late).
    styled: bool,
    frame: u32,
}

impl Gallery {
    fn new(shot_path: Option<String>) -> Self {
        Self {
            page: 0,
            preset: usize::from(std::env::var("TOKITO_UI_THEME").as_deref() == Ok("light")),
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
            shot_path,
            styled: false,
            frame: 0,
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
        ];
        let pages = [
            "Actions",
            "Forms",
            "Overlays",
            "Layout",
            "Data",
            "Feedback",
            #[cfg(feature = "studio")]
            "Studio",
        ];
        if self.preset == 4 {
            tokito_ui::theme::follow_system(&ctx, &Tokens::dark(), &Tokens::light());
        } else {
            let chosen = Tokens::from_name(&presets[self.preset].replace(' ', "-"));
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
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.heading("tokito_ui");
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
                            #[cfg(feature = "studio")]
                            6 => self.studio(ui, &t),
                            _ => unreachable!(),
                        });
                    });
            });

        // Screenshot mode: render a few frames so fonts/layout settle, grab
        // the framebuffer, write the PNG, and quit.
        if let Some(path) = self.shot_path.clone() {
            self.frame += 1;
            ctx.request_repaint();
            if self.frame == 4 {
                let close = ctx.clone();
                ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(
                    egui::ScreenshotCallback::new(move |image| {
                        let pixels: Vec<u8> =
                            image.pixels().iter().flat_map(|p| p.to_array()).collect();
                        if let Err(e) = image::save_buffer(
                            &path,
                            &pixels,
                            image.width() as u32,
                            image.height() as u32,
                            image::ColorType::Rgba8,
                        ) {
                            eprintln!("screenshot save failed: {e}");
                        } else {
                            eprintln!("wrote {path}");
                        }
                        close.send_viewport_cmd(egui::ViewportCommand::Close);
                    }),
                ));
            }
        }
    }
}
