//! The 3D phase ground plane (t < 2.0) on glow: the die shot as a lit
//! plane, dissolving away outside the logo, plus the additive metal overlay.
//! Port of the prototype's WebGL pass (`VS_SRC` / `FS_SRC` / `glMatrix`).

use super::camera::{set_cam, smooth01, Cam, FOC};
use super::prep::{Gray, Prep, MASK_N};
use super::timeline::{SH, SW};
use egui::{PaintCallback, Rect};
use egui_glow::CallbackFn;
use glow::HasContext;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

/// `DIE_Y0`, `DIE_Y1`, `DIE_OX`, `DIE_OY`
const DIE_Y0: f64 = -150.0;
const DIE_Y1: f64 = 370.0;
const DIE_OX: f32 = -136.0;
const DIE_OY: f32 = -32.0;

const VS_SRC: &str = r"
in vec2 aPos; uniform mat4 uM; uniform float uZ; out vec2 vW;
void main(){ vW = aPos; gl_Position = uM * vec4(aPos, uZ, 1.0); }";

const FS_SRC: &str = r"
in vec2 vW; out vec4 fragColor;
uniform sampler2D uDie, uDetail, uMetal, uMask;
uniform float uT, uCamD, uPass, uAsp;
uniform vec2 uDieSize, uOff;
const vec3 BG = vec3(7.0, 9.0, 13.0) / 255.0;
vec3 c8(float r, float g, float b) { return vec3(r, g, b) / 255.0; }
vec2 dieUV(vec2 p) { p += uOff; return vec2((p.x - 89.0) / uAsp + 0.5, (p.y + 150.0) / 520.0); }
vec3 ramp3(vec3 a, vec3 b, vec3 c, float l) { return l < 0.8 ? mix(a, b, clamp((l - 0.45) / 0.35, 0.0, 1.0)) : mix(b, c, (l - 0.8) / 0.2); }
vec3 tintCol(float lum, float side) {
  vec3 t = ramp3(c8(7.,9.,13.), c8(8.,201.,170.), c8(221.,255.,246.), lum);
  vec3 p = ramp3(c8(7.,9.,13.), c8(110.,103.,255.), c8(228.,230.,255.), lum);
  return mix(t, p, side) * 0.9;
}
float hash(vec2 p) { p = fract(p * vec2(123.34, 456.21)); p += dot(p, p + 45.32); return fract(p.x * p.y); }
float vnoise(vec2 p) {
  vec2 i = floor(p), f = fract(p); f = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), f.x), mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), f.x), f.y);
}
void main() {
  float dep = 1.0 / gl_FragCoord.w;
  vec2 duv = dieUV(vW);
  float fog = clamp(1.0 - (dep - 1.5 * uCamD) / (2.5 * uCamD), 0.0, 1.0) * clamp((dep - 2.0) / 6.0, 0.0, 1.0);
  float side = smoothstep(70.0, 108.0, vW.x);
  // dissolve field and logo mask: R = inside any part, G = distance / 300
  vec2 muv = (vW - vec2(-150.0, -120.0)) / 480.0;
  vec4 mk = texture(uMask, muv);
  float inside = mk.r;
  float dist = mk.g * 300.0;
  float p = clamp((uT - 0.9) / 0.8, 0.0, 1.0);
  float k = clamp(dist / 250.0, 0.0, 1.0) * 0.75 + vnoise(vW / 6.0) * 0.25;
  float vis = max(smoothstep(0.0, 0.08, 1.08 * (1.0 - p) - k), inside);
  if (uPass > 0.5) { // metal overlay: additive
    float lm = texture(uMetal, duv * 6.0).r;
    fragColor = vec4(tintCol(lm, side) * (0.10 * lm) * fog * vis, 1.0);
    return;
  }
  float lum = pow(texture(uDie, duv).r, 1.6);
  vec2 g = fwidth(duv * uDieSize);
  float tpp = max(length(g), 1e-6);
  float m = clamp((1.0 / tpp - 1.5) / 2.0, 0.0, 1.0);
  float dtl = texture(uDetail, duv * 9.0).r;
  lum = max(lum, dtl * 0.85 * (0.35 + 0.65 * m));
  vec3 col = tintCol(lum, side) * 0.8;
  col += 0.22 * lum * exp(-pow((dot(vW, normalize(vec2(0.8, -0.6))) - mix(-200.0, 320.0, clamp(uT / 2.0, 0.0, 1.0))) / 28.0, 2.0));
  col = clamp(col, 0.0, 1.0);
  // the photo fades out inside the parts; egui draws the circuits on top
  float c = smoothstep(1.0, 1.7, uT);
  col = mix(col, BG, c * inside);
  col = mix(BG, col, fog);
  fragColor = vec4(mix(BG, col, vis), 1.0);
}";

/// The shader header for the context: desktop GL 3.3 core (macOS), GLES 3.0,
/// with older desktop profiles falling back to what they speak.
fn shader_prefix(gl: &glow::Context) -> Result<&'static str, String> {
    let v = gl.version();
    if v.major < 3 {
        return Err(format!("OpenGL {}.{} is too old", v.major, v.minor));
    }
    Ok(if v.is_embedded {
        "#version 300 es\nprecision highp float;\nprecision highp sampler2D;\n"
    } else if (v.major, v.minor) >= (3, 3) {
        "#version 330 core\n"
    } else if v.minor >= 2 {
        "#version 150 core\n"
    } else {
        "#version 130\n"
    })
}

/// Port of `glMatrix`: clip = M * (x, y, z, 1), built so that a world point
/// lands on the same pixel as `projPt`. The viewport is the stage rect, so
/// stage units map to `cw` x `ch` pixels (`dpr * fit` and the offsets of the
/// prototype fold into those).
pub fn gl_matrix(cam: &Cam, cw: f64, ch: f64) -> [f32; 16] {
    let (sx, sy) = (cw / SW, ch / SH);
    let (a, a2) = (SW / 2.0 * sx, SH / 2.0 * sy);
    let (bx_px, by_px) = (sx * FOC, sy * FOC);
    let kx = 2.0 * a / cw - 1.0;
    let bx = 2.0 * bx_px / cw;
    let ky = 1.0 - 2.0 * a2 / ch;
    let by = 2.0 * by_px / ch;
    let [px, py, pz] = cam.p;
    let [fx, fy, fz] = cam.f;
    let [rx, ry, rz] = cam.r;
    let [ux, uy, uz] = cam.u;
    let dr = [fx, fy, fz, -(fx * px + fy * py + fz * pz)];
    let rr = [rx, ry, rz, -(rx * px + ry * py + rz * pz)];
    let ur = [ux, uy, uz, -(ux * px + uy * py + uz * pz)];
    let mut rows = [[0.0f64; 4]; 4];
    for j in 0..4 {
        rows[0][j] = kx * dr[j] + bx * rr[j];
        rows[1][j] = ky * dr[j] + by * ur[j];
        rows[2][j] = dr[j] - if j == 3 { 1.0 } else { 0.0 };
        rows[3][j] = dr[j];
    }
    let mut m = [0.0f32; 16];
    for r in 0..4 {
        for c in 0..4 {
            m[c * 4 + r] = rows[r][c] as f32;
        }
    }
    m
}

struct Uniforms {
    m: Option<glow::UniformLocation>,
    z: Option<glow::UniformLocation>,
    t: Option<glow::UniformLocation>,
    cam_d: Option<glow::UniformLocation>,
    pass: Option<glow::UniformLocation>,
}

pub struct GlPlane {
    program: glow::Program,
    vao: glow::VertexArray,
    vbo: glow::Buffer,
    tex: [glow::Texture; 4],
    u: Uniforms,
}

const EXT_ANISO: &str = "GL_EXT_texture_filter_anisotropic";
const TEXTURE_MAX_ANISOTROPY_EXT: u32 = 0x84FE;
const MAX_TEXTURE_MAX_ANISOTROPY_EXT: u32 = 0x84FF;

impl GlPlane {
    /// # Safety
    /// `gl` must be the current context.
    unsafe fn new(gl: &glow::Context, prep: &Prep) -> Result<Self, String> {
        unsafe {
            let prefix = shader_prefix(gl)?;
            let program = link(gl, prefix)?;
            let aniso = gl.supported_extensions().contains(EXT_ANISO).then(|| {
                gl.get_parameter_f32(MAX_TEXTURE_MAX_ANISOTROPY_EXT)
                    .min(8.0)
            });

            let prev_align = gl.get_parameter_i32(glow::UNPACK_ALIGNMENT);
            gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 1);
            let prev_active = gl.get_parameter_i32(glow::ACTIVE_TEXTURE) as u32;
            let die = gray_tex(gl, 0, &prep.die, aniso)?;
            let detail = gray_tex(gl, 1, &prep.detail, aniso)?;
            let metal = gray_tex(gl, 2, &prep.metal, aniso)?;
            let mask = gl.create_texture()?;
            gl.active_texture(glow::TEXTURE3);
            gl.bind_texture(glow::TEXTURE_2D, Some(mask));
            gl.tex_image_2d(
                glow::TEXTURE_2D,
                0,
                glow::RGBA8 as i32,
                MASK_N as i32,
                MASK_N as i32,
                0,
                glow::RGBA,
                glow::UNSIGNED_BYTE,
                glow::PixelUnpackData::Slice(Some(&prep.mask)),
            );
            for (k, v) in [
                (glow::TEXTURE_MIN_FILTER, glow::LINEAR),
                (glow::TEXTURE_MAG_FILTER, glow::LINEAR),
                (glow::TEXTURE_WRAP_S, glow::CLAMP_TO_EDGE),
                (glow::TEXTURE_WRAP_T, glow::CLAMP_TO_EDGE),
            ] {
                gl.tex_parameter_i32(glow::TEXTURE_2D, k, v as i32);
            }
            gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, prev_align);
            gl.active_texture(prev_active);

            // ground quad (also the metal overlay): two triangles
            let quad: [f32; 12] = [
                -900.0, -900.0, 1100.0, -900.0, -900.0, 1100.0, 1100.0, -900.0, 1100.0, 1100.0,
                -900.0, 1100.0,
            ];
            let bytes: Vec<u8> = quad.iter().flat_map(|f| f.to_ne_bytes()).collect();
            let vao = gl.create_vertex_array()?;
            let vbo = gl.create_buffer()?;
            gl.bind_vertex_array(Some(vao));
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(vbo));
            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, &bytes, glow::STATIC_DRAW);
            let loc = gl.get_attrib_location(program, "aPos").unwrap_or(0);
            gl.enable_vertex_attrib_array(loc);
            gl.vertex_attrib_pointer_f32(loc, 2, glow::FLOAT, false, 0, 0);

            // constants
            let aspect = f64::from(prep.die.w) / f64::from(prep.die.h);
            let die_wu = ((DIE_Y1 - DIE_Y0) * aspect) as f32;
            gl.use_program(Some(program));
            let loc = |n: &str| gl.get_uniform_location(program, n);
            for (n, unit) in [("uDie", 0), ("uDetail", 1), ("uMetal", 2), ("uMask", 3)] {
                gl.uniform_1_i32(loc(n).as_ref(), unit);
            }
            gl.uniform_1_f32(loc("uAsp").as_ref(), die_wu);
            gl.uniform_2_f32(loc("uOff").as_ref(), DIE_OX, DIE_OY);
            gl.uniform_2_f32(
                loc("uDieSize").as_ref(),
                prep.die.w as f32,
                prep.die.h as f32,
            );
            let u = Uniforms {
                m: loc("uM"),
                z: loc("uZ"),
                t: loc("uT"),
                cam_d: loc("uCamD"),
                pass: loc("uPass"),
            };
            Ok(Self {
                program,
                vao,
                vbo,
                tex: [die, detail, metal, mask],
                u,
            })
        }
    }

    /// # Safety
    /// `gl` must be the current context. The viewport is already the stage
    /// rect (egui_glow set it for the callback).
    unsafe fn draw(&self, gl: &glow::Context, t: f64, vp_w: i32, vp_h: i32) {
        unsafe {
            let cam = set_cam(t);
            let m = gl_matrix(&cam, f64::from(vp_w), f64::from(vp_h));
            gl.use_program(Some(self.program));
            gl.bind_vertex_array(Some(self.vao));
            for (i, tex) in self.tex.iter().enumerate() {
                gl.active_texture(glow::TEXTURE0 + i as u32);
                gl.bind_texture(glow::TEXTURE_2D, Some(*tex));
            }
            gl.uniform_matrix_4_f32_slice(self.u.m.as_ref(), false, &m);
            gl.uniform_1_f32(self.u.t.as_ref(), t as f32);
            gl.uniform_1_f32(self.u.cam_d.as_ref(), cam.d as f32);
            gl.disable(glow::DEPTH_TEST);
            gl.disable(glow::CULL_FACE);
            gl.disable(glow::BLEND);
            gl.uniform_1_f32(self.u.pass.as_ref(), 0.0);
            gl.uniform_1_f32(self.u.z.as_ref(), 0.0);
            gl.draw_arrays(glow::TRIANGLES, 0, 6);
            gl.enable(glow::BLEND);
            gl.blend_func(glow::ONE, glow::ONE);
            gl.uniform_1_f32(self.u.pass.as_ref(), 1.0);
            let s = smooth01(0.8, 1.6, t);
            gl.uniform_1_f32(self.u.z.as_ref(), (1.6 * (1.0 - s)) as f32);
            gl.draw_arrays(glow::TRIANGLES, 0, 6);
            // egui_glow resets blend, program and VAO after the callback;
            // the active texture unit is ours to restore.
            gl.active_texture(glow::TEXTURE0);
        }
    }

    /// # Safety
    /// `gl` must be the current context.
    unsafe fn destroy(self, gl: &glow::Context) {
        unsafe {
            for t in self.tex {
                gl.delete_texture(t);
            }
            gl.delete_vertex_array(self.vao);
            gl.delete_buffer(self.vbo);
            gl.delete_program(self.program);
        }
    }
}

unsafe fn link(gl: &glow::Context, prefix: &str) -> Result<glow::Program, String> {
    unsafe {
        let compile = |kind, source: &str| -> Result<glow::Shader, String> {
            let shader = gl.create_shader(kind)?;
            gl.shader_source(shader, &format!("{prefix}{source}"));
            gl.compile_shader(shader);
            if !gl.get_shader_compile_status(shader) {
                let log = gl.get_shader_info_log(shader);
                gl.delete_shader(shader);
                return Err(log);
            }
            Ok(shader)
        };
        let vs = compile(glow::VERTEX_SHADER, VS_SRC)?;
        let fs = compile(glow::FRAGMENT_SHADER, FS_SRC).inspect_err(|_| gl.delete_shader(vs))?;
        let program = gl.create_program().inspect_err(|_| {
            gl.delete_shader(vs);
            gl.delete_shader(fs);
        })?;
        gl.attach_shader(program, vs);
        gl.attach_shader(program, fs);
        gl.bind_attrib_location(program, 0, "aPos");
        gl.link_program(program);
        gl.detach_shader(program, vs);
        gl.detach_shader(program, fs);
        gl.delete_shader(vs);
        gl.delete_shader(fs);
        if !gl.get_program_link_status(program) {
            let log = gl.get_program_info_log(program);
            gl.delete_program(program);
            return Err(log);
        }
        Ok(program)
    }
}

unsafe fn gray_tex(
    gl: &glow::Context,
    unit: u32,
    img: &Gray,
    aniso: Option<f32>,
) -> Result<glow::Texture, String> {
    unsafe {
        let tex = gl.create_texture()?;
        gl.active_texture(glow::TEXTURE0 + unit);
        gl.bind_texture(glow::TEXTURE_2D, Some(tex));
        gl.tex_image_2d(
            glow::TEXTURE_2D,
            0,
            glow::R8 as i32,
            img.w as i32,
            img.h as i32,
            0,
            glow::RED,
            glow::UNSIGNED_BYTE,
            glow::PixelUnpackData::Slice(Some(&img.data)),
        );
        gl.generate_mipmap(glow::TEXTURE_2D);
        for (k, v) in [
            (glow::TEXTURE_MIN_FILTER, glow::LINEAR_MIPMAP_LINEAR),
            (glow::TEXTURE_MAG_FILTER, glow::LINEAR),
            (glow::TEXTURE_WRAP_S, glow::MIRRORED_REPEAT),
            (glow::TEXTURE_WRAP_T, glow::MIRRORED_REPEAT),
        ] {
            gl.tex_parameter_i32(glow::TEXTURE_2D, k, v as i32);
        }
        if let Some(a) = aniso {
            gl.tex_parameter_f32(glow::TEXTURE_2D, TEXTURE_MAX_ANISOTROPY_EXT, a);
        }
        Ok(tex)
    }
}

/// The renderer's shared state: the lazily created GL objects, and a flag
/// that stops retrying after a failed compile.
#[derive(Clone, Default)]
pub struct GlState {
    plane: Arc<Mutex<Option<GlPlane>>>,
    failed: Arc<AtomicBool>,
}

impl GlState {
    /// A paint callback drawing the plane at time `t` into `rect` (the stage
    /// rect). Creates the GL objects on first use.
    pub fn draw_callback(&self, rect: Rect, prep: Arc<Prep>, t: f64) -> PaintCallback {
        let (plane, failed) = (self.plane.clone(), self.failed.clone());
        PaintCallback {
            rect,
            callback: Arc::new(CallbackFn::new(move |info, painter| {
                let px = info.viewport_in_pixels();
                if px.width_px <= 0 || px.height_px <= 0 || failed.load(Ordering::Relaxed) {
                    return;
                }
                let gl = painter.gl();
                let Ok(mut slot) = plane.lock() else { return };
                if slot.is_none() {
                    match unsafe { GlPlane::new(gl, &prep) } {
                        Ok(p) => *slot = Some(p),
                        Err(e) => {
                            eprintln!("splash: GL plane unavailable: {e}");
                            failed.store(true, Ordering::Relaxed);
                            return;
                        }
                    }
                }
                if let Some(p) = slot.as_ref() {
                    unsafe { p.draw(gl, t, px.width_px, px.height_px) };
                }
            })),
        }
    }

    /// A paint callback that deletes every GL object.
    pub fn cleanup_callback(&self, rect: Rect) -> PaintCallback {
        let plane = self.plane.clone();
        PaintCallback {
            rect,
            callback: Arc::new(CallbackFn::new(move |_info, painter| {
                if let Ok(mut slot) = plane.lock() {
                    if let Some(p) = slot.take() {
                        unsafe { p.destroy(painter.gl()) };
                    }
                }
            })),
        }
    }

    /// Whether GL objects currently exist (tests).
    #[allow(dead_code)] // kept for parity with the prototype
    pub fn is_live(&self) -> bool {
        self.plane.lock().map(|s| s.is_some()).unwrap_or(false)
    }
}

/// Offscreen check on macOS through a raw CGL context, since the kittest
/// renderer is wgpu and the intro's glow callbacks never run in snapshots:
/// compiles the shaders, draws the plane into an FBO, and (with
/// `TOKITO_RENDER_DIR` set) writes PNGs of the plane alone (no egui overlay).
#[cfg(all(test, target_os = "macos"))]
mod offscreen {
    use super::*;
    use std::ffi::{c_char, c_void};

    #[link(name = "OpenGL", kind = "framework")]
    extern "C" {
        fn CGLChoosePixelFormat(a: *const i32, pix: *mut *mut c_void, n: *mut i32) -> i32;
        fn CGLCreateContext(pix: *mut c_void, share: *mut c_void, ctx: *mut *mut c_void) -> i32;
        fn CGLSetCurrentContext(ctx: *mut c_void) -> i32;
    }
    extern "C" {
        fn dlsym(h: *mut c_void, s: *const c_char) -> *mut c_void;
    }

    #[test]
    fn plane_compiles_and_draws() {
        const W: i32 = 1600;
        const H: i32 = 900;
        // kCGLPFAOpenGLProfile = 99, kCGLOGLPVersion_3_2_Core = 0x3200
        let attrs = [99, 0x3200, 0];
        let mut pix = std::ptr::null_mut();
        let mut n = 0;
        let mut ctx = std::ptr::null_mut();
        unsafe {
            assert_eq!(CGLChoosePixelFormat(attrs.as_ptr(), &mut pix, &mut n), 0);
            assert_eq!(CGLCreateContext(pix, std::ptr::null_mut(), &mut ctx), 0);
            assert_eq!(CGLSetCurrentContext(ctx), 0);
        }
        let gl = unsafe {
            glow::Context::from_loader_function_cstr(|s| {
                dlsym((-2isize) as *mut c_void, s.as_ptr())
            })
        };
        let prep = Prep::load_for_test();
        unsafe {
            let fbo = gl.create_framebuffer().unwrap();
            let rb = gl.create_renderbuffer().unwrap();
            gl.bind_renderbuffer(glow::RENDERBUFFER, Some(rb));
            gl.renderbuffer_storage(glow::RENDERBUFFER, glow::RGBA8, W, H);
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(fbo));
            gl.framebuffer_renderbuffer(
                glow::FRAMEBUFFER,
                glow::COLOR_ATTACHMENT0,
                glow::RENDERBUFFER,
                Some(rb),
            );
            assert_eq!(
                gl.check_framebuffer_status(glow::FRAMEBUFFER),
                glow::FRAMEBUFFER_COMPLETE
            );
            gl.viewport(0, 0, W, H);
            let plane = GlPlane::new(&gl, &prep).expect("plane compiles");
            for t in [0.0, 0.7, 1.2, 1.6, 1.99] {
                gl.clear_color(7.0 / 255.0, 9.0 / 255.0, 13.0 / 255.0, 1.0);
                gl.clear(glow::COLOR_BUFFER_BIT);
                plane.draw(&gl, t, W, H);
                let mut px = vec![0u8; (W * H * 4) as usize];
                gl.read_pixels(
                    0,
                    0,
                    W,
                    H,
                    glow::RGBA,
                    glow::UNSIGNED_BYTE,
                    glow::PixelPackData::Slice(Some(&mut px)),
                );
                assert_eq!(gl.get_error(), 0, "GL error at t={t}");
                // something was drawn over the clear colour
                if t < 1.9 {
                    assert!(px.chunks(4).any(|p| p[0] > 40), "nothing drawn at t={t}");
                }
                if let Ok(dir) = std::env::var("TOKITO_RENDER_DIR") {
                    let row = (W * 4) as usize;
                    let flipped: Vec<u8> = px.chunks(row).rev().flatten().copied().collect();
                    image::save_buffer(
                        format!("{dir}/plane_{t}.png"),
                        &flipped,
                        W as u32,
                        H as u32,
                        image::ColorType::Rgba8,
                    )
                    .unwrap();
                }
            }
            plane.destroy(&gl);
            assert_eq!(gl.get_error(), 0);
        }
    }
}
