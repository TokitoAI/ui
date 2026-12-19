//! The Tokito intro: a circuit fly-out that ends in the lockup (mark plus
//! wordmark). Port of the approved prototype (`tokito-logo-anim/web/chip`).
//!
//! This part covers the 2D phase (t >= 2.0). The 3D flight (t < 2.0) hooks in
//! at [`SplashIntro::paint_3d_phase`].

pub mod circuits;
pub mod geom;
mod paint2d;
pub mod rng;
pub mod timeline;

use egui::{Color32, Context, FontData, FontFamily, Shape, Ui};
use paint2d::{Paint2d, Stage};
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
        Self {
            parts,
            circuits,
            lock: Lockup::new(),
            paint,
            start: None,
            frozen: None,
            fade_start: None,
        }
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
        let start = *self.start.get_or_insert(now);
        let t = self.frozen.unwrap_or(now - start);

        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, 0.0, paint2d::BG);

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
        if status == SplashStatus::Showing {
            ctx.request_repaint();
        }
        status
    }

    /// Hook for the 3D flight (t < 2.0). Intentionally a no-op for now.
    fn paint_3d_phase(
        &mut self,
        _ctx: &Context,
        _painter: &egui::Painter,
        _stage: &Stage,
        _t: f64,
    ) {
    }
}

#[cfg(test)]
mod tests;
