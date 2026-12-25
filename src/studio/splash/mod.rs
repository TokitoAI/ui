//! The Tokito intro: a circuit fly-out that ends in the lockup (mark plus
//! wordmark). Port of the approved prototype (`tokito-logo-anim/web/chip`).
//!
//! The 2D phase (t >= 2.0) is drawn with `egui::Painter`; the 3D flight
//! (t < 2.0) is a glow ground plane (the die shot) under projected circuit
//! meshes. A worker thread decodes the textures and builds the logo mask, and
//! the clock only starts once that data has arrived.
//!
//! # Usage
//!
//! Create one [`SplashIntro`] when the window opens and call
//! [`SplashIntro::ui`] every frame in place of your own UI until it reports
//! [`SplashStatus::Done`]. Pass `ready` as `true` once your app has finished
//! starting: the intro then finishes its print and docks into the brand tile.
//! While the status is [`SplashStatus::Docking`], draw your own UI first, with
//! [`brand_tile`](crate::brand_tile) in place, so the lockup has a target to
//! land on and something to reveal. For screenshots and tests,
//! [`SplashIntro::set_frozen_time`] pins the intro to one moment, in seconds.
//!
//! It draws the 3D opening with `egui_glow`, so run the host on the glow
//! renderer. On a painter that never runs the GL callback the plane is
//! skipped and the rest plays as normal.
//!
//! ```no_run
//! use tokito_ui::studio::{SplashIntro, SplashStatus};
//!
//! struct Host {
//!     splash: Option<SplashIntro>,
//!     app_ready: bool,
//! }
//!
//! impl Host {
//!     fn ui(&mut self, ui: &mut egui::Ui) {
//!         let status = match self.splash.as_mut() {
//!             Some(splash) => splash.ui(ui, self.app_ready),
//!             None => SplashStatus::Done,
//!         };
//!         match status {
//!             SplashStatus::Showing => {}
//!             // Draw the app under the docking lockup.
//!             SplashStatus::Docking => self.app_ui(ui),
//!             SplashStatus::Done => {
//!                 self.splash = None;
//!                 self.app_ui(ui);
//!             }
//!         }
//!     }
//!
//!     fn app_ui(&mut self, ui: &mut egui::Ui) {
//!         tokito_ui::brand_tile(ui, 36.0);
//!     }
//! }
//!
//! // A screenshot of the hold, with the ring: freeze the clock at 6.5 s.
//! # fn frozen(ctx: &egui::Context) {
//! let mut intro = SplashIntro::new(ctx);
//! intro.set_frozen_time(Some(6.5));
//! # }
//! ```

pub(crate) mod camera;
pub(crate) mod circuits;
pub(crate) mod dock;
pub(crate) mod geom;
pub(crate) mod gl;
mod paint2d;
pub(crate) mod prep;
pub(crate) mod rng;
pub(crate) mod timeline;

use egui::emath::TSTransform;
use egui::{Color32, Context, FontData, FontFamily, Id, LayerId, Order, Rect, Sense, Ui};
use paint2d::{Paint2d, Stage};
use std::sync::mpsc::{channel, Receiver};
use std::sync::{Arc, Mutex};
use timeline::{Lockup, RING_END, T3D};

const KODE_MONO: &[u8] = include_bytes!("../../assets/fonts/KodeMono-Bold.ttf");

/// What a [`SplashIntro`] needs from the host this frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SplashStatus {
    /// The intro is playing; the host draws nothing of its own.
    Showing,
    /// The lockup is docking into the app's brand tile: the host must draw
    /// the app underneath this frame.
    Docking,
    /// The intro has finished; the host draws its UI alone.
    Done,
}

/// State of a running dock (live mode).
#[derive(Clone, Copy)]
struct Dock {
    /// `ctx` time the dock was requested.
    req: f64,
    /// `ctx` time the move began (re-based while waiting for the anchor).
    start: f64,
    /// Splash time when the dock was requested (for the scan line phase).
    t0: f64,
}

/// The animated loading screen.
pub struct SplashIntro {
    parts: [geom::PartGeom; 3],
    circuits: circuits::Circuits,
    lock: Lockup,
    paint: Paint2d,
    /// `ctx` time of the first `ui` call.
    start: Option<f64>,
    frozen: Option<f64>,
    dock: Option<Dock>,
    /// The user skipped while ready; the dock waits for the print to end.
    skip_pending: bool,
    frozen_dock: Option<f64>,
    /// Decoded textures and mask from the worker thread.
    prep: Option<Arc<prep::Prep>>,
    prep_rx: Mutex<Receiver<prep::Prep>>,
    gl: gl::GlState,
    /// The GL objects were deleted (reset when the 3D phase draws again).
    gl_cleaned: bool,
}

/// Registers Kode Mono for the wordmark. A host's `ctx.set_fonts` replaces the
/// whole font set (the desktop app swaps in system fonts from a thread while
/// the splash runs), so `ui` calls this every frame; `add_font` does nothing
/// while the font is installed.
fn install_font(ctx: &Context) {
    ctx.add_font(egui::epaint::text::FontInsert::new(
        paint2d::FONT_NAME,
        FontData::from_static(KODE_MONO),
        vec![egui::epaint::text::InsertFontFamily {
            family: FontFamily::Name(paint2d::FONT_NAME.into()),
            priority: egui::epaint::text::FontPriority::Highest,
        }],
    ));
}

impl SplashIntro {
    /// Builds circuits (seed 12345), registers the font, and makes the fill
    /// textures.
    pub fn new(ctx: &Context) -> Self {
        let parts = geom::parts();
        let circuits = circuits::build(&parts, circuits::DEFAULT_SEED);
        install_font(ctx);
        let paint = Paint2d::new(ctx, &parts, circuits.ilinks.len());
        let (tx, rx) = channel();
        // wasm32 has no threads: the prep runs synchronously on the first frame.
        #[cfg(not(target_arch = "wasm32"))]
        {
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
        }
        #[cfg(target_arch = "wasm32")]
        drop(tx);
        Self {
            parts,
            circuits,
            lock: Lockup::new(),
            paint,
            start: None,
            frozen: None,
            dock: None,
            skip_pending: false,
            frozen_dock: None,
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

    /// Debug: with the app ready, jump straight to the docking pose `d`
    /// seconds in and stay there (never `Done`).
    pub fn set_frozen_dock(&mut self, d: Option<f64>) {
        self.frozen_dock = d;
    }

    /// Fills `ui.max_rect()` with #07090D and draws the intro at the current
    /// time. `ready`: whether the app finished starting. Once docking, it
    /// paints on its own foreground layer over the whole window and the host
    /// must draw the app first.
    pub fn ui(&mut self, ui: &mut Ui, ready: bool) -> SplashStatus {
        let ctx = ui.ctx().clone();
        install_font(&ctx);
        let rect = ui.max_rect();
        let now = ctx.input(|i| i.time);
        #[cfg(target_arch = "wasm32")]
        if self.prep.is_none() {
            self.prep = Some(Arc::new(prep::prepare(&geom::parts())));
        }
        if self.prep.is_none() {
            if let Ok(p) = self.prep_rx.lock().unwrap().try_recv() {
                self.prep = Some(Arc::new(p));
            }
        }

        if let (Some(d), true) = (self.frozen_dock, ready) {
            return self.paint_dock(&ctx, now, Some(d));
        }
        if self.dock.is_some() {
            return self.paint_dock(&ctx, now, None);
        }

        // The clock starts at the first frame after the data arrived; until
        // then only the background is drawn.
        if self.start.is_none() && self.prep.is_some() {
            self.start = Some(now);
        }
        let t = match (self.frozen, self.start) {
            (Some(f), _) => f,
            (None, Some(s)) => now - s,
            (None, None) => {
                ui.painter_at(rect).rect_filled(rect, 0.0, paint2d::BG);
                return SplashStatus::Showing;
            }
        };

        if self.frozen.is_none() && ready {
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
            self.skip_pending |= skip;
            if dock::should_dock(t, self.skip_pending) {
                self.dock = Some(Dock {
                    req: now,
                    start: now,
                    t0: t,
                });
                return self.paint_dock(&ctx, now, None);
            }
        }

        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, 0.0, paint2d::BG);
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
            if t >= RING_END + paint2d::SCAN_DELAY {
                paint2d::paint_scan_line(&stage_painter, &stage, &self.lock, t);
            }
        }

        let status = SplashStatus::Showing;
        if !self.gl_cleaned && self.prep.is_some() && self.frozen.is_none() && t >= T3D + 0.1 {
            stage_painter.add(self.gl.cleanup_callback(stage.rect()));
            self.gl_cleaned = true;
        }
        ctx.request_repaint();
        status
    }

    /// The docking frames: the lockup, drawn at the hold pose, is moved and
    /// shrunk onto the app's brand mark. `frozen_d`: debug-pinned dock time.
    fn paint_dock(&mut self, ctx: &Context, now: f64, frozen_d: Option<f64>) -> SplashStatus {
        let rect = ctx.content_rect();
        let stage = Stage::fit_to(rect);
        let layer = LayerId::new(Order::Foreground, Id::unique("tokito_splash_dock"));
        let painter = ctx.layer_painter(layer).with_clip_rect(rect);

        let anchor: Option<Rect> = ctx.data(|d| d.get_temp(crate::brand::brand_anchor_id()));
        let (d, t0) = match frozen_d {
            Some(d) => (d, dock::HOLD_T),
            None => {
                let dk = self.dock.as_mut().expect("dock state");
                if anchor.is_none() && now - dk.req < dock::ANCHOR_WAIT {
                    dk.start = now;
                }
                (now - dk.start, dk.t0)
            }
        };

        // The 3D phase's GL objects are not drawn any more.
        if !self.gl_cleaned && self.prep.is_some() {
            painter.add(self.gl.cleanup_callback(stage.rect().intersect(rect)));
            self.gl_cleaned = true;
        }
        if frozen_d.is_none() && d >= dock::DONE_AT {
            return SplashStatus::Done;
        }

        let a = dock::alphas(d);
        if a.bg > dock::BLOCK_ABOVE {
            egui::Area::new(Id::unique("tokito_splash_dock_block"))
                .order(Order::Foreground)
                .fixed_pos(rect.min)
                .show(ctx, |ui| {
                    ui.allocate_exact_size(rect.size(), Sense::click_and_drag());
                });
        }
        if a.bg > 0.0 {
            painter.rect_filled(
                rect,
                0.0,
                Color32::from_rgba_unmultiplied(0x07, 0x09, 0x0D, (a.bg * 255.0).round() as u8),
            );
        }

        let s = |p: egui::Pos2| stage.p(f64::from(p.x), f64::from(p.y));
        let m0s = dock::hold_mark_stage_rect(&self.lock);
        let m0 = Rect::from_min_max(s(m0s.min), s(m0s.max));
        let target = anchor.unwrap_or_else(|| dock::fallback_target(stage.rect().min));
        let (_, xf) = dock::pose(m0, target, d);

        let lock = self.lock;
        transformed(ctx, layer, &painter, a.mark, xf, |p| {
            self.paint
                .paint_hold_mark(ctx, p, &stage, &lock, &self.parts, &self.circuits);
        });
        transformed(ctx, layer, &painter, a.word, xf, |p| {
            self.paint.paint_hold_word(ctx, p, &stage, &lock);
        });
        transformed(ctx, layer, &painter, a.scan, xf, |p| {
            paint2d::paint_scan_line(p, &stage, &lock, t0 + d);
        });

        ctx.request_repaint();
        SplashStatus::Docking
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

/// Paints with `f` at opacity `alpha`, then maps the shapes it added on
/// `layer` through `xf`.
fn transformed(
    ctx: &Context,
    layer: LayerId,
    painter: &egui::Painter,
    alpha: f64,
    xf: TSTransform,
    f: impl FnOnce(&egui::Painter),
) {
    if alpha <= 0.0 {
        return;
    }
    let mut p = painter.clone();
    p.set_opacity(alpha as f32);
    let start = ctx.graphics_mut(|g| g.entry(layer).next_idx());
    f(&p);
    ctx.graphics_mut(|g| {
        let list = g.entry(layer);
        let end = list.next_idx();
        list.transform_range(start, end, xf);
    });
}

#[cfg(test)]
mod tests;
