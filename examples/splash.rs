//! `SplashIntro` full-window on glow.
//!
//! `cargo run --release --example splash [-- --t <secs>]`
//!
//! `--shot <path>` saves a PNG of the framebuffer and exits.
//! `--t` freezes the intro at that time (screenshots). Otherwise it plays in
//! real time, and logs the CPU frame time over the first 2.0 s (the 3D phase).

use eframe::egui;
use std::time::Instant;
use tokito_ui::splash::SplashIntro;

fn main() -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let frozen = args
        .iter()
        .position(|a| a == "--t")
        .and_then(|i| args.get(i + 1))
        .and_then(|s| s.parse::<f64>().ok());
    let shot = args
        .iter()
        .position(|a| a == "--shot")
        .and_then(|i| args.get(i + 1))
        .cloned();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("tokito_ui splash")
            .with_inner_size([1600.0, 900.0]),
        ..Default::default()
    };
    eframe::run_native(
        "tokito_ui splash",
        options,
        Box::new(move |cc| {
            let mut intro = SplashIntro::new(&cc.egui_ctx);
            intro.set_frozen_time(frozen);
            Ok(Box::new(App {
                intro,
                shot,
                shot_frames: 0,
                t0: None,
                last: None,
                cpu_ms: Vec::new(),
                gap_ms: Vec::new(),
                reported: false,
            }))
        }),
    )
}

struct App {
    intro: SplashIntro,
    shot: Option<String>,
    shot_frames: u32,
    t0: Option<Instant>,
    last: Option<Instant>,
    cpu_ms: Vec<f64>,
    gap_ms: Vec<f64>,
    reported: bool,
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let begin = Instant::now();
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ui, |ui| {
                self.intro.ui(ui, false);
            });
        let ctx = ui.ctx().clone();
        if let Some(path) = self.shot.clone() {
            if self.intro.started() {
                self.shot_frames += 1;
                if self.shot_frames == 8 {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(
                        egui::UserData::default(),
                    ));
                }
            }
            let img = ctx.input(|i| {
                i.raw.events.iter().find_map(|e| match e {
                    egui::Event::Screenshot { image, .. } => Some(image.clone()),
                    _ => None,
                })
            });
            if let Some(image) = img {
                let px: Vec<u8> = image.pixels.iter().flat_map(|p| p.to_array()).collect();
                match image::save_buffer(
                    &path,
                    &px,
                    image.width() as u32,
                    image.height() as u32,
                    image::ColorType::Rgba8,
                ) {
                    Ok(()) => eprintln!("wrote {path}"),
                    Err(e) => eprintln!("screenshot save failed: {e}"),
                }
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
        let cpu = begin.elapsed().as_secs_f64() * 1000.0;
        if self.intro.started() && !self.reported {
            let t0 = *self.t0.get_or_insert(begin);
            if let Some(l) = self.last {
                self.gap_ms.push((begin - l).as_secs_f64() * 1000.0);
            }
            self.last = Some(begin);
            self.cpu_ms.push(cpu);
            if (begin - t0).as_secs_f64() >= 2.0 {
                self.reported = true;
                let stat = |v: &[f64]| {
                    (
                        v.iter().sum::<f64>() / v.len().max(1) as f64,
                        v.iter().cloned().fold(0.0, f64::max),
                    )
                };
                let (ca, cm) = stat(&self.cpu_ms);
                let (ga, gm) = stat(&self.gap_ms);
                eprintln!(
                    "splash 0-2.0 s: {} frames; CPU ui() avg {ca:.2} ms max {cm:.2} ms; frame interval avg {ga:.2} ms max {gm:.2} ms",
                    self.cpu_ms.len()
                );
            }
        }
    }
}
