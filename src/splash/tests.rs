use super::*;
use egui_kittest::Harness;
use std::time::Instant;

/// Drives `SplashIntro` through a bare `egui::Context`: `n` frozen frames
/// from t = 2.0 to 7.0. Returns (ui() ms per frame, ui() + tessellation ms
/// per frame), both averaged.
fn time_frames(n: usize) -> (f64, f64, f64) {
    let ctx = Context::default();
    let mut intro = SplashIntro::new(&ctx);
    let mut raw = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(1600.0, 900.0),
        )),
        ..Default::default()
    };
    let (mut ui_total, mut all_total, mut worst) = (0.0, 0.0, 0.0f64);
    // two warm-up frames: font registration and mesh caches
    for k in 0..n + 2 {
        let t = 2.0 + 5.0 * (k.saturating_sub(2) as f64) / n as f64;
        intro.set_frozen_time(Some(t));
        raw.time = Some(k as f64 / 60.0);
        let mut ui_ms = 0.0;
        let begin = Instant::now();
        let out = ctx.run_ui(raw.clone(), |ui| {
            let s = Instant::now();
            intro.ui(ui, false);
            ui_ms = s.elapsed().as_secs_f64() * 1000.0;
        });
        let _ = ctx.tessellate(out.shapes, out.pixels_per_point);
        let all_ms = begin.elapsed().as_secs_f64() * 1000.0;
        if k >= 2 {
            ui_total += ui_ms;
            all_total += all_ms;
            worst = worst.max(ui_ms);
        }
    }
    (ui_total / n as f64, all_total / n as f64, worst)
}

#[test]
fn frame_cost_2d_phase() {
    let (ui_ms, all_ms, worst) = time_frames(200);
    println!("splash 2D phase: ui() avg {ui_ms:.2} ms, worst {worst:.2} ms; ui()+tessellate avg {all_ms:.2} ms");
    if !cfg!(debug_assertions) {
        assert!(ui_ms < 4.0, "ui() avg {ui_ms:.2} ms over the 4 ms budget");
    }
}

#[test]
fn hold_then_fade_when_ready() {
    let ctx = Context::default();
    let mut intro = SplashIntro::new(&ctx);
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 450.0));
    let mut statuses = Vec::new();
    for (k, ready) in [(0, false), (1, false), (2, true), (3, true)] {
        let raw = egui::RawInput {
            screen_rect: Some(screen),
            time: Some(if k == 0 { 0.0 } else { 6.0 + k as f64 }),
            ..Default::default()
        };
        let mut st = SplashStatus::Showing;
        let _ = ctx.run_ui(raw, |ui| st = intro.ui(ui, ready));
        statuses.push(st);
    }
    // start = 0; t >= PRINT_END on every later frame. Not ready: holds.
    assert_eq!(statuses[1], SplashStatus::Showing);
    // ready: fade starts at k = 2 (time 8), done 0.35 s later
    assert_eq!(statuses[2], SplashStatus::Showing);
    assert_eq!(statuses[3], SplashStatus::Done);
}

/// Renders frozen frames to PNGs (needs a GPU adapter):
///
/// ```text
/// TOKITO_RENDER_DIR=/some/dir cargo test --lib splash_visual -- --ignored
/// ```
#[test]
#[ignore = "needs a GPU adapter; run with TOKITO_RENDER_DIR set"]
fn splash_visual() {
    let Some(dir) = std::env::var_os("TOKITO_RENDER_DIR").map(std::path::PathBuf::from) else {
        return;
    };
    std::fs::create_dir_all(&dir).unwrap();
    for t in [2.6, 3.4, 4.6, 6.0] {
        let mut intro: Option<SplashIntro> = None;
        let mut h = Harness::builder()
            .with_size(egui::vec2(1600.0, 900.0))
            .with_pixels_per_point(1.0)
            .wgpu()
            .build_ui(move |ui| {
                let intro = intro.get_or_insert_with(|| {
                    let mut i = SplashIntro::new(ui.ctx());
                    i.set_frozen_time(Some(t));
                    i
                });
                intro.ui(ui, false);
            });
        for _ in 0..6 {
            h.step();
            std::thread::sleep(std::time::Duration::from_millis(30));
        }
        let img = h.render().expect("render");
        img.save(dir.join(format!("splash_{t}.png")))
            .expect("save png");
    }
}
