//! The browser entry point: `boot.js` creates a [`WebHandle`] and starts it on the canvas.
use eframe::wasm_bindgen::{self, prelude::*};

use crate::app::{Options, SiteApp};
use crate::host;

/// Starts and stops the app on a canvas.
#[wasm_bindgen]
pub struct WebHandle {
    runner: eframe::WebRunner,
}

#[wasm_bindgen]
impl WebHandle {
    /// A handle that has not started yet.
    #[wasm_bindgen(constructor)]
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        eframe::WebLogger::init(log::LevelFilter::Warn).ok();
        Self {
            runner: eframe::WebRunner::new(),
        }
    }

    /// Starts the app on `canvas`. `section` is the id to open at, or empty; `theme` is the saved choice's name.
    pub async fn start(
        &self,
        canvas: web_sys::HtmlCanvasElement,
        section: String,
        theme: String,
        reduced_motion: bool,
        high_contrast: bool,
    ) -> Result<(), JsValue> {
        let options = Options {
            section,
            theme: host::theme_index(&theme),
            reduced_motion,
            high_contrast,
            today: host::today(),
        };
        self.runner
            .start(
                canvas,
                eframe::WebOptions::default(),
                Box::new(move |cc| {
                    Ok(Box::new(Web {
                        site: SiteApp::new(&cc.egui_ctx, options),
                        ctx: cc.egui_ctx.clone(),
                    }))
                }),
            )
            .await
    }

    /// Only reserve the browser shortcut while a mounted demo handles it.
    pub fn has_command_shortcut(&self) -> bool {
        use crate::catalog::BlockId;

        self.runner.app_mut::<Web>().is_some_and(|app| {
            if tokito_ui::components::overlays::any_modal_open(&app.ctx) {
                return false;
            }
            let page = &app.site.page;
            matches!(page.block, BlockId::AppShell | BlockId::CommandPalette)
                || crate::content::FAMILIES[page.family].folder == "overlays"
        })
    }

    /// Stops the app and frees the canvas.
    pub fn destroy(&self) {
        self.runner.destroy();
    }

    /// Whether the app has panicked since it started.
    pub fn has_panicked(&self) -> bool {
        self.runner.has_panicked()
    }
}

struct Web {
    site: SiteApp,
    ctx: egui::Context,
}

impl eframe::App for Web {
    fn as_any_mut(&mut self) -> Option<&mut dyn std::any::Any> {
        Some(self)
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.site.show(ui);
    }
}
