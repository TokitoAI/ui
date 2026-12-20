//! The 3D phase camera (`setCam` / `projPt` of the prototype) on the CPU.
//!
//! World units are mark units; the output is in stage units (1600x900).

use super::circuits::{clamp01, lerp};
use super::timeline::{ease_in_out_cubic, ease_in_out_sine, SH, SW, Z1, ZOOM_FROM};
use egui::{pos2, Pos2};

const D2R: f64 = std::f64::consts::PI / 180.0;
/// `ZEND`: the zoom the flight ends at (the 2D phase starts with it).
pub const ZEND: f64 = ZOOM_FROM * Z1;
pub const HEND: f64 = 400.0;
/// `FOC`
pub const FOC: f64 = ZEND * HEND;
/// `CAM0`: the camera target at t = 0 (x, y, z).
const CAM0: [f64; 3] = [89.0, 95.0, 0.0];

/// The camera basis at one instant: position, forward, right, up, and the
/// distance to the target.
#[derive(Clone, Copy, Debug)]
pub struct Cam {
    pub p: [f64; 3],
    pub f: [f64; 3],
    pub r: [f64; 3],
    pub u: [f64; 3],
    pub d: f64,
}

fn norm(v: [f64; 3]) -> [f64; 3] {
    let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    [v[0] / l, v[1] / l, v[2] / l]
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// `setCam(t)`
pub fn set_cam(t: f64) -> Cam {
    let u = clamp01(t / 2.0);
    let e = ease_in_out_cubic(u);
    let s = ease_in_out_sine(u);
    let tx = lerp(CAM0[0], 89.0, e);
    let ty = lerp(CAM0[1], 95.0, e);
    let tz = 0.0;
    let d = lerp(70f64.ln(), 400f64.ln(), e).exp();
    let el = lerp(26.0, 90.0, s) * D2R;
    let yaw = lerp(-28.0, 0.0, s) * D2R;
    let px = tx + d * yaw.sin() * el.cos();
    let py = ty + d * yaw.cos() * el.cos();
    let pz = tz + d * el.sin();
    let f = norm([tx - px, ty - py, tz - pz]);
    let h = norm([0.0, -el.sin(), el.cos()]);
    // right = U x f, true up = f x right
    let r = norm(cross(h, f));
    let up = cross(f, r);
    Cam {
        p: [px, py, pz],
        f,
        r,
        u: up,
        d,
    }
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// `projPt`: stage position and depth of a world point, in f64.
#[allow(dead_code)] // kept for parity with the prototype
pub fn project_f64(t: f64, x: f64, y: f64, z: f64) -> [f64; 3] {
    project_with(&set_cam(t), x, y, z)
}

pub fn project_with(cam: &Cam, x: f64, y: f64, z: f64) -> [f64; 3] {
    let d = [x - cam.p[0], y - cam.p[1], z - cam.p[2]];
    let dep = dot(d, cam.f);
    [
        SW / 2.0 + FOC * dot(d, cam.r) / dep,
        SH / 2.0 - FOC * dot(d, cam.u) / dep,
        dep,
    ]
}

/// Stage position (stage units, not screen points) of a world point at time
/// `t`; `None` when the point is behind the camera.
#[allow(dead_code)] // kept for parity with the prototype
pub fn project(t: f64, x: f64, y: f64, z: f64) -> Option<Pos2> {
    project_cam(&set_cam(t), x, y, z)
}

#[allow(dead_code)] // kept for parity with the prototype
pub fn project_cam(cam: &Cam, x: f64, y: f64, z: f64) -> Option<Pos2> {
    let q = project_with(cam, x, y, z);
    (q[2] > 1e-6).then(|| pos2(q[0] as f32, q[1] as f32))
}

/// `smooth01` / GLSL `smoothstep`.
pub fn smooth01(a: f64, b: f64, x: f64) -> f64 {
    let u = clamp01((x - a) / (b - a));
    u * u * (3.0 - 2.0 * u)
}
