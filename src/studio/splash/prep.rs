//! Background preparation for the 3D phase: decoded die-shot textures and the
//! logo mask / distance field. Runs on a worker thread (`SplashIntro::new`).

use super::circuits::{disp_point, OFFS};
use super::geom::PartGeom;

const DIE_JPG: &[u8] = include_bytes!("../../assets/splash/die.jpg");
const DETAIL_JPG: &[u8] = include_bytes!("../../assets/splash/detail.jpg");
const METAL_JPG: &[u8] = include_bytes!("../../assets/splash/metal.jpg");

/// `MASK`
pub const MASK_N: usize = 1024;
pub const MASK_X0: f64 = -150.0;
pub const MASK_Y0: f64 = -120.0;
pub const MASK_SZ: f64 = 480.0;
/// World units the distance field is normalised by (G = dist / 300).
pub const DIST_SCALE: f64 = 300.0;

/// An 8-bit gray image.
pub struct Gray {
    pub w: u32,
    pub h: u32,
    pub data: Vec<u8>,
}

/// Everything the GL side uploads.
pub struct Prep {
    pub die: Gray,
    pub detail: Gray,
    pub metal: Gray,
    /// RGBA8, `MASK_N` squared: R = inside any displaced part (AA coverage),
    /// G = distance field / 300 clamped to 0..1, B = 0, A = 255.
    pub mask: Vec<u8>,
}

fn decode(bytes: &[u8]) -> Gray {
    let img = image::load_from_memory_with_format(bytes, image::ImageFormat::Jpeg)
        .expect("embedded splash texture")
        .into_luma8();
    Gray {
        w: img.width(),
        h: img.height(),
        data: img.into_raw(),
    }
}

pub fn prepare(parts: &[PartGeom; 3]) -> Prep {
    Prep {
        die: decode(DIE_JPG),
        detail: decode(DETAIL_JPG),
        metal: decode(METAL_JPG),
        mask: build_mask(parts),
    }
}

/// Adds the 4x4 supersampled non-zero coverage of `poly` (world space) to
/// `cov` (`n * n * 16` sub-sample counts are folded into 0..=255 later).
fn add_coverage(cov: &mut [u16], poly: &[[f64; 2]]) {
    const SS: usize = 4;
    let n = MASK_N;
    let k = n as f64 / MASK_SZ;
    let sub = k * SS as f64;
    let m = poly.len();
    let mut xs: Vec<(f64, i32)> = Vec::new();
    for sy in 0..n * SS {
        let y = MASK_Y0 + (sy as f64 + 0.5) / sub;
        xs.clear();
        for i in 0..m {
            let (a, c) = (poly[i], poly[(i + 1) % m]);
            if (a[1] <= y) != (c[1] <= y) {
                let x = a[0] + (y - a[1]) / (c[1] - a[1]) * (c[0] - a[0]);
                xs.push((x, if c[1] > a[1] { 1 } else { -1 }));
            }
        }
        xs.sort_by(|p, q| p.0.total_cmp(&q.0));
        let mut wn = 0;
        for j in 0..xs.len().saturating_sub(1) {
            wn += xs[j].1;
            if wn == 0 {
                continue;
            }
            let ia = (((xs[j].0 - MASK_X0) * sub - 0.5).ceil().max(0.0)) as usize;
            let ib = ((((xs[j + 1].0 - MASK_X0) * sub - 0.5).ceil()).max(0.0) as usize).min(n * SS);
            for sx in ia..ib {
                cov[(sy / SS) * n + sx / SS] += 1;
            }
        }
    }
}

/// Port of `buildMaskData`: coverage of the displaced parts plus a chamfer
/// distance field (world units / 300, 8 bit).
pub fn build_mask(parts: &[PartGeom; 3]) -> Vec<u8> {
    let n = MASK_N;
    let mut cov = vec![0u16; n * n];
    for (i, part) in parts.iter().enumerate() {
        let poly: Vec<[f64; 2]> = part
            .fine
            .iter()
            .map(|p| disp_point(part, p[0], p[1], &OFFS[i]))
            .collect();
        add_coverage(&mut cov, &poly);
    }
    let cover: Vec<u8> = cov
        .iter()
        .map(|&c| (f64::from(c.min(16)) / 16.0 * 255.0).round() as u8)
        .collect();

    // chamfer distance transform, in texels
    const INF: f32 = 1e9;
    let r2 = std::f32::consts::SQRT_2;
    let mut d: Vec<f32> = cover
        .iter()
        .map(|&c| if c > 127 { 0.0 } else { INF })
        .collect();
    for y in 0..n {
        for x in 0..n {
            let i = y * n + x;
            let mut v = d[i];
            if x > 0 && d[i - 1] + 1.0 < v {
                v = d[i - 1] + 1.0;
            }
            if y > 0 {
                if d[i - n] + 1.0 < v {
                    v = d[i - n] + 1.0;
                }
                if x > 0 && d[i - n - 1] + r2 < v {
                    v = d[i - n - 1] + r2;
                }
                if x < n - 1 && d[i - n + 1] + r2 < v {
                    v = d[i - n + 1] + r2;
                }
            }
            d[i] = v;
        }
    }
    for y in (0..n).rev() {
        for x in (0..n).rev() {
            let i = y * n + x;
            let mut v = d[i];
            if x < n - 1 && d[i + 1] + 1.0 < v {
                v = d[i + 1] + 1.0;
            }
            if y < n - 1 {
                if d[i + n] + 1.0 < v {
                    v = d[i + n] + 1.0;
                }
                if x < n - 1 && d[i + n + 1] + r2 < v {
                    v = d[i + n + 1] + r2;
                }
                if x > 0 && d[i + n - 1] + r2 < v {
                    v = d[i + n - 1] + r2;
                }
            }
            d[i] = v;
        }
    }
    let k = (n as f64 / MASK_SZ) as f32;
    let mut out = vec![0u8; n * n * 4];
    for i in 0..n * n {
        let world = d[i] / k;
        let g = (f64::from(world) / DIST_SCALE).clamp(0.0, 1.0);
        out[i * 4] = cover[i];
        out[i * 4 + 1] = (g * 255.0).round() as u8;
        out[i * 4 + 3] = 255;
    }
    out
}

impl Prep {
    /// Decodes the textures and builds the mask for the real parts (the macOS
    /// offscreen GL test).
    #[cfg(all(test, target_os = "macos"))]
    pub fn load_for_test() -> Self {
        prepare(&super::geom::parts())
    }
}
