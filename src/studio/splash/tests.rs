use super::*;
use egui_kittest::Harness;
use web_time::Instant;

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
        let mut out = ctx.run_ui(raw.clone(), |ui| {
            let s = Instant::now();
            intro.ui(ui, false);
            ui_ms = s.elapsed().as_secs_f64() * 1000.0;
        });
        let _ = ctx.tessellate(out.shapes, out.pixels_per_point);
        out.textures_delta.clear();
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

/// A host's `set_fonts` after the splash started must not lose the wordmark's
/// font (the desktop app swaps in system fonts from a thread at startup).
#[test]
fn font_survives_a_host_font_reset() {
    let ctx = Context::default();
    let mut intro = SplashIntro::new(&ctx);
    let fam = FontFamily::Name(paint2d::FONT_NAME.into());
    let raw = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(800.0, 450.0),
        )),
        ..Default::default()
    };
    let frame = |intro: &mut SplashIntro| {
        let mut has = false;
        let mut out = ctx.run_ui(raw.clone(), |ui| {
            intro.ui(ui, false);
            has = ui.ctx().fonts(|f| f.families().contains(&fam));
        });
        out.textures_delta.clear();
        has
    };
    frame(&mut intro);
    assert!(frame(&mut intro), "font registered at start");
    ctx.set_fonts(egui::FontDefinitions::default());
    frame(&mut intro);
    frame(&mut intro);
    assert!(frame(&mut intro), "font back after the host's set_fonts");
}

#[test]
fn hold_then_dock_when_ready() {
    let ctx = Context::default();
    let mut intro = SplashIntro::new(&ctx);
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 450.0));
    let mut statuses = Vec::new();
    // the clock starts at the first frame after the worker's data arrived
    // (time 0.0 here); the splash draws only the background until then
    while intro.start.is_none() {
        let raw = egui::RawInput {
            screen_rect: Some(screen),
            time: Some(0.0),
            ..Default::default()
        };
        ctx.run_ui(raw, |ui| {
            intro.ui(ui, false);
        })
        .textures_delta
        .clear();
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    for (k, ready) in [(0, false), (1, false), (2, true), (3, true), (4, true)] {
        let raw = egui::RawInput {
            screen_rect: Some(screen),
            time: Some(match k {
                0 => 0.0,
                4 => 9.6,
                _ => 6.0 + k as f64,
            }),
            ..Default::default()
        };
        let mut st = SplashStatus::Showing;
        ctx.run_ui(raw, |ui| st = intro.ui(ui, ready))
            .textures_delta
            .clear();
        statuses.push(st);
    }
    // start = 0; t >= PRINT_END on every later frame. Not ready: holds.
    assert_eq!(statuses[1], SplashStatus::Showing);
    // ready: the dock starts at k = 2 (time 8), done 1.45 s later (no anchor
    // here: after 0.3 s it falls back to the fixed target)
    assert_eq!(statuses[2], SplashStatus::Docking);
    assert_eq!(statuses[3], SplashStatus::Docking);
    assert_eq!(statuses[4], SplashStatus::Done);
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
    for t in [
        2.6, 3.4, 4.6, 5.2, 5.3, 5.45, 5.55, 5.7, 5.8, 5.9, 5.95, 6.0, 6.1, 6.5,
    ] {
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
    // docking frames over a stand-in app: a brand tile at the top left
    for d in [0.3, 0.7, 1.0] {
        let mut intro: Option<SplashIntro> = None;
        let mut h = Harness::builder()
            .with_size(egui::vec2(1600.0, 900.0))
            .with_pixels_per_point(1.0)
            .wgpu()
            .build_ui(move |ui| {
                let intro = intro.get_or_insert_with(|| {
                    let mut i = SplashIntro::new(ui.ctx());
                    i.set_frozen_dock(Some(d));
                    i
                });
                egui::Frame::new()
                    .inner_margin(16.0)
                    .show(ui, |ui| crate::brand_tile(ui, 34.0));
                intro.ui(ui, true);
            });
        for _ in 0..6 {
            h.step();
            std::thread::sleep(std::time::Duration::from_millis(30));
        }
        let img = h.render().expect("render");
        img.save(dir.join(format!("splash_dock_{d}.png")))
            .expect("save png");
    }
}

/// Reference values from the prototype's `setCam` / `projPt`, evaluated in a
/// browser: `[t, x, y, z, stage x, stage y, depth]`.
const PROJ_REF: [[f64; 7]; 15] = [
    [
        0.0,
        0.0,
        0.0,
        0.0,
        180.1024372027441,
        219.34453468632137,
        107.83657991435312,
    ],
    [0.0, 89.0, 95.0, 0.0, 800.0, 450.0, 70.00000000000004],
    [
        0.0,
        200.0,
        300.0,
        0.0,
        -1428.6786893287954,
        -740.400676863652,
        -45.84818287463739,
    ],
    [
        0.0,
        -50.0,
        150.0,
        1.6,
        2618.713052579471,
        -26.344554900549042,
        -33.0009321458133,
    ],
    [
        0.0,
        140.0,
        20.0,
        0.0,
        867.3043352327642,
        311.03316476325,
        151.0389734966588,
    ],
    [
        1.0,
        0.0,
        0.0,
        0.0,
        535.1183952622271,
        223.2856430179934,
        204.76923556600212,
    ],
    [1.0, 89.0, 95.0, 0.0, 800.0, 450.0, 167.33200530681512],
    [
        1.0,
        200.0,
        300.0,
        0.0,
        1732.4747403837775,
        1766.48759560274,
        76.15553094257793,
    ],
    [
        1.0,
        -50.0,
        150.0,
        1.6,
        160.17466683359464,
        671.8020397500243,
        119.87564536272802,
    ],
    [
        1.0,
        140.0,
        20.0,
        0.0,
        922.6044227109054,
        276.9130678571268,
        212.43353782739706,
    ],
    [
        2.0,
        0.0,
        0.0,
        0.0,
        672.5894736842105,
        314.0,
        399.9999999999999,
    ],
    [2.0, 89.0, 95.0, 0.0, 800.0, 450.0, 399.9999999999999],
    [
        2.0,
        200.0,
        300.0,
        0.0,
        958.9052631578948,
        743.4736842105264,
        399.9999999999999,
    ],
    [
        2.0,
        -50.0,
        150.0,
        1.6,
        600.2113718030014,
        529.0530543225534,
        398.39999999999986,
    ],
    [
        2.0,
        140.0,
        20.0,
        0.0,
        873.0105263157895,
        342.63157894736844,
        399.9999999999999,
    ],
];

#[test]
fn camera_matches_prototype() {
    for r in PROJ_REF {
        let q = camera::project_f64(r[0], r[1], r[2], r[3]);
        for k in 0..3 {
            assert!(
                (q[k] - r[4 + k]).abs() < 1e-6,
                "t={} p=({},{},{}) comp {k}: {} vs {}",
                r[0],
                r[1],
                r[2],
                r[3],
                q[k],
                r[4 + k]
            );
        }
    }
}

/// The 3D overlay at t = 2.0 lands on the 2D path's transform.
#[test]
fn overlay_hands_over_to_2d() {
    use crate::studio::splash::paint2d::{overlay_pos, part_xf, Stage};
    let parts = geom::parts();
    let stage = Stage::fit_to(egui::Rect::from_min_size(
        egui::pos2(13.0, 7.0),
        egui::vec2(1280.0, 720.0),
    ));
    let lock = Lockup::new();
    let st = timeline::state_at(2.0, &lock);
    let k0 = timeline::ZOOM_FROM * timeline::Z1 * f64::from(stage.fit);
    let cam = camera::set_cam(2.0);
    let mut rng = rng::Mulberry32::new(7);
    let mut worst = 0.0f32;
    for (i, part) in parts.iter().enumerate() {
        let xf = part_xf(&stage, &st, i, part, k0);
        for _ in 0..20 {
            let b = part.bbox;
            let (x, y) = (
                b[0] + rng.next_f64() * (b[2] - b[0]),
                b[1] + rng.next_f64() * (b[3] - b[1]),
            );
            let v = egui::pos2(((x - part.cx) * k0) as f32, ((y - part.cy) * k0) as f32);
            let a = xf.apply(v);
            let c = overlay_pos(&cam, &stage, part, i, k0, v).unwrap();
            worst = worst.max((a - c).length());
        }
    }
    assert!(worst < 0.01, "handover error {worst} pt");
}

fn mask_at(m: &[u8], x: f64, y: f64) -> [u8; 4] {
    let k = prep::MASK_N as f64 / prep::MASK_SZ;
    let px = ((x - prep::MASK_X0) * k).floor() as usize;
    let py = ((y - prep::MASK_Y0) * k).floor() as usize;
    let i = (py * prep::MASK_N + px) * 4;
    [m[i], m[i + 1], m[i + 2], m[i + 3]]
}

#[test]
fn mask_and_distance_field() {
    let parts = geom::parts();
    let m = prep::build_mask(&parts);
    // inside: DF is 0
    let dot = circuits::disp_point(&parts[2], geom::DOT.cx, geom::DOT.cy, &circuits::OFFS[2]);
    let c = mask_at(&m, dot[0], dot[1]);
    assert_eq!(c[0], 255, "coverage at the dot centre");
    assert_eq!(c[1], 0);
    assert_eq!(c[3], 255);
    // 50 units left of the left part's displaced leftmost point
    let left = parts[0]
        .fine
        .iter()
        .map(|p| circuits::disp_point(&parts[0], p[0], p[1], &circuits::OFFS[0]))
        .min_by(|a, b| a[0].total_cmp(&b[0]))
        .unwrap();
    let q = mask_at(&m, left[0] - 50.0, left[1]);
    let d = f64::from(q[1]) / 255.0;
    assert!((d - 50.0 / 300.0).abs() < 0.02, "df {d}");
    assert_eq!(q[0], 0);
}

#[test]
fn prep_decode_time() {
    let s = Instant::now();
    let p = prep::prepare(&geom::parts());
    let ms = s.elapsed().as_secs_f64() * 1000.0;
    println!(
        "splash prep: {ms:.0} ms ({}x{} die, {}x{} detail, {}x{} metal)",
        p.die.w, p.die.h, p.detail.w, p.detail.h, p.metal.w, p.metal.h
    );
    assert_eq!(p.mask.len(), prep::MASK_N * prep::MASK_N * 4);
}

/// Coverage bitmap of one glyph of the splash's Kode Mono Bold, rasterised
/// by egui's own font atlas at `px` (pixels_per_point 1, so 1 texel = 1 pt).
/// Returns `(coverage 0..=1 row-major, w, h, left, top)` where `left`/`top`
/// are the bitmap's top-left corner relative to the glyph origin and baseline.
fn glyph_bitmap(ch: char, px: f32) -> (Vec<f32>, usize, usize, f32, f32) {
    let ctx = Context::default();
    let _intro = SplashIntro::new(&ctx);
    let mut found = None;
    let mut atlas: Option<egui::ColorImage> = None;
    // two passes: the first registers the font, the second lays the glyph out
    for k in 0..3 {
        let raw = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1000.0, 1000.0),
            )),
            time: Some(f64::from(k)),
            ..Default::default()
        };
        let mut out = ctx.run_ui(raw, |ui| {
            let galley = ui.painter().layout_no_wrap(
                ch.to_string(),
                egui::FontId::new(px, FontFamily::Name(paint2d::FONT_NAME.into())),
                Color32::WHITE,
            );
            let g = galley.rows[0].row.glyphs[0];
            ui.painter()
                .galley(egui::Pos2::ZERO, galley, Color32::WHITE);
            found = Some(g);
        });
        for (id, deltas) in &out.textures_delta.set {
            if *id != egui::TextureId::Managed(0) {
                continue;
            }
            for d in deltas {
                let egui::ImageData::Color(img) = &d.image;
                match (d.pos, &mut atlas) {
                    (None, a) => *a = Some((**img).clone()),
                    (Some([x0, y0]), Some(a)) => {
                        let (aw, iw) = (a.width(), img.width());
                        for y in 0..img.height() {
                            for x in 0..iw {
                                a.pixels_mut()[(y0 + y) * aw + x0 + x] = img.pixels()[y * iw + x];
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
        out.textures_delta.clear();
    }
    let g = found.expect("glyph");
    let atlas = atlas.expect("font atlas");
    let uv = g.uv_rect;
    let (w, h) = (
        usize::from(uv.max[0] - uv.min[0]),
        usize::from(uv.max[1] - uv.min[1]),
    );
    let mut cov = Vec::with_capacity(w * h);
    for y in 0..h {
        for x in 0..w {
            let p = atlas.pixels()
                [(usize::from(uv.min[1]) + y) * atlas.width() + usize::from(uv.min[0]) + x];
            cov.push(f32::from(p.a()) / 255.0);
        }
    }
    (cov, w, h, uv.offset.x, uv.offset.y)
}

/// The i's tittle sits where `TITTLE_EM` says, with a dark gap to the stem.
#[test]
fn the_tittle_rect_matches_the_glyph() {
    let px = 200.0;
    let (cov, w, h, left, top) = glyph_bitmap('i', px);
    let at = |em_x: f32, em_y: f32| {
        let (x, y) = ((em_x * px - left).round(), (em_y * px - top).round());
        assert!(x >= 0.0 && y >= 0.0 && (x as usize) < w && (y as usize) < h);
        cov[y as usize * w + x as usize]
    };
    let [l, t, tw, th] = timeline::TITTLE_EM;
    assert!(
        at(l + tw / 2.0, t + th / 2.0) > 0.9,
        "tittle centre is not bright"
    );
    // the stem's top: the first row below the tittle with any coverage
    let bottom_row = ((t + th) * px - top).round() as usize;
    let stem_row = (bottom_row + 1..h)
        .find(|&y| (0..w).any(|x| cov[y * w + x] > 0.5))
        .expect("the i has a stem below the tittle");
    let stem_em = (stem_row as f32 + top) / px;
    assert!(
        stem_em > t + th + 0.02,
        "no gap between the tittle and the stem"
    );
    let mid = (t + th + stem_em) / 2.0;
    assert!(at(l + tw / 2.0, mid) < 0.1, "the gap is not dark");
}
