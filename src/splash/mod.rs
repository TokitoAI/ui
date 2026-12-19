//! The Tokito intro: a circuit fly-out that ends in the lockup (mark plus
//! wordmark). Port of the approved prototype (`tokito-logo-anim/web/chip`).
//!
//! The 2D phase (t >= 2.0) is drawn with `egui::Painter`; the 3D flight
//! (t < 2.0) is a glow ground plane (the die shot) under projected circuit
//! meshes. A worker thread decodes the textures and builds the logo mask, and
//! the clock only starts once that data has arrived.

pub mod camera;
pub mod circuits;
pub mod geom;
pub mod gl;
mod paint2d;
pub mod prep;
pub mod rng;
pub mod timeline;

use egui::{Color32, Context, FontData, FontFamily, Shape, Ui};
use paint2d::{Paint2d, Stage};
use std::sync::mpsc::{channel, Receiver};
use std::sync::{Arc, Mutex};
use timeline::{Lockup, PRINT_END, T3D};

/// Seconds to fade to the background once the app is ready.
const FADE_OUT: f64 = 0.35;

const KODE_MONO: &[u8] = include_bytes!("../assets/fonts/KodeMono-Bold.ttf");

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SplashStatus {
    Showing,
    Done,
}

pub struct SplashIntro {
    parts: [geom::PartGeom; 3],
    circuits: circuits::Circuits,
    lock: Lockup,
    paint: Paint2d,
    /// `ctx` time of the first `ui` call.
    start: Option<f64>,
    frozen: Option<f64>,
    /// `ctx` time the fade to the background began.
    fade_start: Option<f64>,
    /// Decoded textures and mask from the worker thread.
    prep: Option<Arc<prep::Prep>>,
    prep_rx: Mutex<Receiver<prep::Prep>>,
    gl: gl::GlState,
    /// The GL objects were deleted (reset when the 3D phase draws again).
    gl_cleaned: bool,
}

impl SplashIntro {
    /// Builds circuits (seed 12345), registers the font, and makes the fill
    /// textures.
    pub fn new(ctx: &Context) -> Self {
        let parts = geom::parts();
        let circuits = circuits::build(&parts, circuits::DEFAULT_SEED);
        ctx.add_font(egui::epaint::text::FontInsert::new(
            paint2d::FONT_NAME,
            FontData::from_static(KODE_MONO),
            vec![egui::epaint::text::InsertFontFamily {
                family: FontFamily::Name(paint2d::FONT_NAME.into()),
                priority: egui::epaint::text::FontPriority::Highest,
            }],
        ));
        let paint = Paint2d::new(ctx, &parts, circuits.ilinks.len());
        let (tx, rx) = channel();
        let worker_ctx = ctx.clone();
        let spawned = std::thread::Builder::new()
            .name("splash-prep".into())
            .spawn(move || {
                let p = prep::prepare(&geom::parts());
                if tx.send(p).is_ok() {
                    worker_ctx.request_repaint();
                }
            });
        if let Err(e) = spawned {
            eprintln!("splash: could not start the prep thread: {e}");
        }
        Self {
            parts,
            circuits,
            lock: Lockup::new(),
            paint,
            start: None,
            frozen: None,
            fade_start: None,
            prep: None,
            prep_rx: Mutex::new(rx),
            gl: gl::GlState::default(),
            gl_cleaned: false,
        }
    }

    /// Whether the worker's data arrived and the clock is running.
    pub fn started(&self) -> bool {
        self.start.is_some()
    }

    /// Freezes time at `t` (tests and the debug env var); `None` = wall clock.
    pub fn set_frozen_time(&mut self, t: Option<f64>) {
        self.frozen = t;
    }

    /// Fills `ui.max_rect()` with #07090D and draws the intro at the current
    /// time. `ready`: whether the app finished starting.
    pub fn ui(&mut self, ui: &mut Ui, ready: bool) -> SplashStatus {
        let ctx = ui.ctx().clone();
        let rect = ui.max_rect();
        let now = ctx.input(|i| i.time);
        if self.prep.is_none() {
            if let Ok(p) = self.prep_rx.lock().unwrap().try_recv() {
                self.prep = Some(Arc::new(p));
            }
        }

        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, 0.0, paint2d::BG);

        // The clock starts at the first frame after the data arrived; until
        // then only the background is drawn.
        if self.start.is_none() && self.prep.is_some() {
            self.start = Some(now);
        }
        let t = match (self.frozen, self.start) {
            (Some(f), _) => f,
            (None, Some(s)) => now - s,
            (None, None) => return SplashStatus::Showing,
        };

        if self.frozen.is_none() && ready && self.fade_start.is_none() {
            let skip = ctx.input(|i| {
                i.pointer.any_click()
                    || i.events.iter().any(|e| {
                        matches!(
                            e,
                            egui::Event::Key {
                                pressed: true,
                                repeat: false,
                                ..
                            }
                        )
                    })
            });
            if t >= PRINT_END || skip {
                self.fade_start = Some(now);
            }
        }

        let stage = Stage::fit_to(rect);
        let stage_painter = painter.with_clip_rect(stage.rect().intersect(rect));
        if t < T3D {
            self.paint_3d_phase(&ctx, &stage_painter, &stage, t);
        } else {
            self.paint.paint(
                &ctx,
                &stage_painter,
                &stage,
                t,
                &self.lock,
                &self.parts,
                &self.circuits,
            );
            if t >= PRINT_END + paint2d::SCAN_DELAY && self.fade_start.is_none() {
                paint2d::paint_scan_line(&stage_painter, &stage, &self.lock, t);
            }
        }

        let mut status = SplashStatus::Showing;
        if let Some(fs) = self.fade_start {
            let k = ((now - fs) / FADE_OUT).clamp(0.0, 1.0);
            painter.add(Shape::rect_filled(
                rect,
                0.0,
                Color32::from_rgba_unmultiplied(0x07, 0x09, 0x0D, (k * 255.0).round() as u8),
            ));
            if k >= 1.0 {
                status = SplashStatus::Done;
            }
        }
        if !self.gl_cleaned
            && self.prep.is_some()
            && ((self.frozen.is_none() && t >= T3D + 0.1) || status == SplashStatus::Done)
        {
            stage_painter.add(self.gl.cleanup_callback(stage.rect()));
            self.gl_cleaned = true;
        }
        if status == SplashStatus::Showing {
            ctx.request_repaint();
        }
        status
    }

    /// The 3D flight (t < 2.0): the GL ground plane, then the projected
    /// circuit overlay. Nothing but the background until the data arrived.
    fn paint_3d_phase(&mut self, ctx: &Context, painter: &egui::Painter, stage: &Stage, t: f64) {
        let Some(prep) = self.prep.clone() else {
            return;
        };
        self.gl_cleaned = false;
        painter.add(self.gl.draw_callback(stage.rect(), prep, t));
        self.paint
            .paint_overlay_3d(ctx, painter, stage, t, &self.parts, &self.circuits);
    }
}

#[cfg(test)]
mod tests;
