//! The Tokito brand mark and the plan icons derived from it.
//!
//! The mark ships as a pre-rendered PNG (`assets/tokito-mark.png`), decoded
//! once per [`egui::Context`] via `ctx.data_mut` and cached as an
//! [`egui::TextureHandle`].
//!
//! The plan icons (Free, Pro, Team) ship as SVG and are rasterised at runtime
//! with `resvg`, at the size they are drawn times `pixels_per_point`, one
//! texture per (icon, pixel height). The same path renders an icon the app
//! fetched for a plan this build doesn't bundle, but only after its bytes
//! hash to the sha256 the catalog named ([`PlanIcon::Svg`]).

use egui::{
    pos2, vec2, Color32, ColorImage, Context, Id, Rect, Response, Sense, TextureHandle,
    TextureOptions, Ui,
};
use sha2::{Digest, Sha256};

use crate::Tokens;

const MARK_PNG: &[u8] = include_bytes!("assets/tokito-mark.png");
const MARK_ASPECT: f32 = 178.0 / 190.0; // viewBox width / height

#[derive(Clone)]
struct CachedMark(TextureHandle);

fn texture(ctx: &Context) -> TextureHandle {
    let id = Id::new("tokito_ui::brand_mark");
    if let Some(cached) = ctx.data(|d| d.get_temp::<CachedMark>(id).map(|c| c.0)) {
        return cached;
    }
    let image = image::load_from_memory(MARK_PNG)
        .expect("tokito_ui: tokito-mark.png is invalid PNG")
        .to_rgba8();
    let size = [image.width() as usize, image.height() as usize];
    let color = ColorImage::from_rgba_unmultiplied(size, image.as_raw());
    let handle = ctx.load_texture("tokito_mark", color, TextureOptions::LINEAR);
    ctx.data_mut(|d| d.insert_temp(id, CachedMark(handle.clone())));
    handle
}

const FULL_UV: Rect = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));

/// Paint the bare Tokito brand mark at the given side length (height in
/// points; width is derived from the mark's native aspect ratio).
///
/// Use this when the mark sits directly on the page (e.g. inside a marketing
/// card). For chrome — sidebars, headers, dock rails — prefer
/// [`brand_tile`], which wraps the mark in the brand's "App icon" lockup.
pub fn brand_mark(ui: &mut Ui, side: f32) -> Response {
    let handle = texture(ui.ctx());
    let w = side * MARK_ASPECT;
    let (rect, response) = ui.allocate_exact_size(egui::vec2(w, side), Sense::hover());
    ui.painter()
        .image(handle.id(), rect, FULL_UV, Color32::WHITE);
    response
}

/// Brand "App icon" tile — a dark rounded square with the mark inset.
///
/// Matches the App-icon card in the Tokito logo sheet (`#07101E` navy
/// tile, ~24 % corner radius, mark filling ~70 % of the tile's width).
/// This is the lockup to use anywhere the mark sits in chrome (header
/// brand block, sidebar rail, dock icon) — it gives the mark a
/// container the eye can rest on instead of floating it on the page.
pub fn brand_tile(ui: &mut Ui, side: f32) -> Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(side, side), Sense::hover());
    let painter = ui.painter();
    let tile_fill = Color32::from_rgb(0x07, 0x10, 0x1e);
    let radius = side * 0.235; // matches the Figma's 36 / 150 corner ratio.
    painter.rect_filled(rect, egui::CornerRadius::same(radius as u8), tile_fill);

    // Inset the mark to ~70 % of the tile, centred. The mark's native
    // aspect is slightly taller than square, so derive the rect from
    // a uniform height target and centre horizontally.
    let mark_h = side * 0.7;
    let mark_w = mark_h * MARK_ASPECT;
    let mark_rect = egui::Rect::from_center_size(rect.center(), egui::vec2(mark_w, mark_h));
    let handle = texture(ui.ctx());
    painter.image(handle.id(), mark_rect, FULL_UV, Color32::WHITE);
    response
}

// ---------------------------------------------------------------------------
// plan icons
// ---------------------------------------------------------------------------

const FREE_SVG: &[u8] = include_bytes!("assets/plan-icons/free.svg");
const PRO_SVG: &[u8] = include_bytes!("assets/plan-icons/pro.svg");
const TEAM_SVG: &[u8] = include_bytes!("assets/plan-icons/team.svg");

/// The plan icons' shared box, `viewBox="0 -32 178 222"`: width / height.
/// The mark body (178 × 190) sits at the bottom; only Team draws in the
/// 32-unit headroom, so the body is the same size and place in all three.
pub const PLAN_ICON_ASPECT: f32 = 178.0 / 222.0;
/// The mark body's share of the icon box's height (190 of 222).
const PLAN_BODY_SHARE: f32 = 190.0 / 222.0;

/// A plan icon this build bundles: the launch set.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Plan {
    /// The mark in one tone, tinted `text_2` at paint time.
    Free,
    /// The full-colour mark.
    Pro,
    /// The Pro mark with an echo of its side shapes stacked behind it.
    Team,
}

impl Plan {
    /// The bundled icon for a catalog `plan_key`. An unknown key draws Free:
    /// a plan this build doesn't know is shown in the neutral tone.
    pub fn from_key(key: &str) -> Plan {
        match key {
            "pro" => Plan::Pro,
            "team" => Plan::Team,
            _ => Plan::Free,
        }
    }

    /// The bundled icon whose SVG bytes hash to `sha256` (lowercase hex), if
    /// any: a catalog icon that matches needs no fetch.
    pub fn from_sha256(sha256: &str) -> Option<Plan> {
        [Plan::Free, Plan::Pro, Plan::Team]
            .into_iter()
            .find(|p| p.sha256().eq_ignore_ascii_case(sha256))
    }

    /// The sha256 of the bundled SVG, as the server pins it.
    pub fn sha256(self) -> &'static str {
        match self {
            Plan::Free => "95ee172f77f141e1426a50c7404fdb055d5acee14bca122232c8f889d6dc2fb5",
            Plan::Pro => "10511264530ec11971d821b6286d9bbcfcb5325636fe21dd642c35b2a08400ec",
            Plan::Team => "3b083e0efb43d632eab92f622be560666132b947c0db9557ef6484df73d283fc",
        }
    }

    fn svg(self) -> &'static [u8] {
        match self {
            Plan::Free => FREE_SVG,
            Plan::Pro => PRO_SVG,
            Plan::Team => TEAM_SVG,
        }
    }
}

/// What a plan icon draws.
#[derive(Clone, Copy, Debug)]
pub enum PlanIcon<'a> {
    /// A bundled icon.
    Bundled(Plan),
    /// An icon the app fetched for a plan this build doesn't bundle. It is
    /// drawn only when `svg` hashes to `sha256`; otherwise, or when it doesn't
    /// parse, the Tokito mark is drawn instead.
    Svg { sha256: &'a str, svg: &'a [u8] },
    /// The neutral Tokito mark: a plan with no icon, or one that failed.
    Mark,
}

impl PlanIcon<'_> {
    /// The bundled icon for a catalog `plan_key` (see [`Plan::from_key`]).
    pub fn for_key(key: &str) -> PlanIcon<'static> {
        PlanIcon::Bundled(Plan::from_key(key))
    }
}

/// The width of a plan icon drawn `size` tall.
pub fn plan_icon_width(size: f32) -> f32 {
    size * PLAN_ICON_ASPECT
}

/// A plan icon, `size` pt tall and [`plan_icon_width`] wide. No tile behind
/// it, never recoloured for a state, and never shown without the plan's name
/// beside it. Sizes in use: 28 in a plan row, 24 in a plan option and the Team
/// row, 16 in a menu line, 14 in a pill.
pub fn plan_icon(ui: &mut Ui, t: &Tokens, icon: PlanIcon<'_>, size: f32) -> Response {
    let (rect, response) =
        ui.allocate_exact_size(vec2(plan_icon_width(size), size), Sense::hover());
    paint_plan_icon(ui, t, icon, rect);
    response
}

/// Paint a plan icon into `rect` (its height is the icon's size; the icon is
/// centred horizontally in it).
pub(crate) fn paint_plan_icon(ui: &Ui, t: &Tokens, icon: PlanIcon<'_>, rect: Rect) {
    let size = rect.height();
    let box_rect = Rect::from_center_size(rect.center(), vec2(plan_icon_width(size), size));
    let raster = match icon {
        PlanIcon::Bundled(plan) => raster(ui.ctx(), plan.sha256(), plan.svg(), size, false),
        PlanIcon::Svg { sha256, svg } => raster(ui.ctx(), sha256, svg, size, true),
        PlanIcon::Mark => None,
    };
    match raster {
        Some(r) => {
            let tint = if r.mono { t.text_2 } else { Color32::WHITE };
            ui.painter().image(r.texture.id(), box_rect, FULL_UV, tint);
        }
        None => {
            // The mark body's place in the icon box: bottom-aligned, the same
            // size as the plan icons' body, so a fallback lines up with them.
            let h = size * PLAN_BODY_SHARE;
            let body = Rect::from_min_size(
                pos2(
                    box_rect.center().x - h * MARK_ASPECT / 2.0,
                    box_rect.bottom() - h,
                ),
                vec2(h * MARK_ASPECT, h),
            );
            ui.painter()
                .image(texture(ui.ctx()).id(), body, FULL_UV, Color32::WHITE);
        }
    }
}

#[derive(Clone)]
struct Raster {
    texture: TextureHandle,
    /// A one-tone (`currentColor`) icon, rasterised white: tint it at paint.
    mono: bool,
}

/// The texture of `svg` at `size` points, from the per-context cache. A failed
/// raster (bad hash, bad SVG) is cached as `None` too, so it isn't retried
/// every frame.
fn raster(ctx: &Context, sha256: &str, svg: &[u8], size: f32, verify: bool) -> Option<Raster> {
    let px_h = (size * ctx.pixels_per_point()).round().max(1.0) as u32;
    let id = Id::new(("tokito_ui::plan_icon", sha256, px_h));
    if let Some(cached) = ctx.data(|d| d.get_temp::<Option<Raster>>(id)) {
        return cached;
    }
    let made = (!verify || sha256_hex(svg).eq_ignore_ascii_case(sha256))
        .then(|| rasterise(svg, px_h))
        .flatten()
        .map(|(image, mono)| Raster {
            texture: ctx.load_texture(
                format!("plan_icon_{}_{px_h}", &sha256[..sha256.len().min(12)]),
                image,
                TextureOptions::LINEAR,
            ),
            mono,
        });
    ctx.data_mut(|d| d.insert_temp(id, made.clone()));
    made
}

pub(crate) fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// Rasterise `svg` `px_h` pixels tall, keeping its aspect. A `currentColor`
/// icon comes back as a white coverage mask (`mono = true`).
fn rasterise(svg: &[u8], px_h: u32) -> Option<(ColorImage, bool)> {
    use resvg::{tiny_skia, usvg};
    // No resources directory: an external `href` is never read.
    let tree = usvg::Tree::from_data(svg, &usvg::Options::default()).ok()?;
    let sz = tree.size();
    if sz.width() <= 0.0 || sz.height() <= 0.0 {
        return None;
    }
    let scale = px_h as f32 / sz.height();
    let px_w = (sz.width() * scale).round().max(1.0) as u32;
    let mut pixmap = tiny_skia::Pixmap::new(px_w, px_h)?;
    resvg::render(
        &tree,
        tiny_skia::Transform::from_scale(scale, scale),
        &mut pixmap.as_mut(),
    );
    let mono = svg.windows(12).any(|w| w == b"currentColor");
    let mut data = pixmap.take();
    if mono {
        // Premultiplied white: every channel equals the coverage.
        for px in data.chunks_exact_mut(4) {
            let a = px[3];
            px[0] = a;
            px[1] = a;
            px[2] = a;
        }
    }
    let image = ColorImage::from_rgba_premultiplied([px_w as usize, px_h as usize], &data);
    Some((image, mono))
}

#[cfg(test)]
mod plan_icon_tests {
    use super::*;

    #[test]
    fn the_bundled_icons_hash_to_the_pins_the_server_serves() {
        for plan in [Plan::Free, Plan::Pro, Plan::Team] {
            assert_eq!(sha256_hex(plan.svg()), plan.sha256(), "{plan:?}");
            assert_eq!(Plan::from_sha256(plan.sha256()), Some(plan));
        }
        assert_eq!(Plan::from_sha256(&"0".repeat(64)), None);
    }

    #[test]
    fn an_unknown_plan_key_draws_free() {
        assert_eq!(Plan::from_key("pro"), Plan::Pro);
        assert_eq!(Plan::from_key("team"), Plan::Team);
        assert_eq!(Plan::from_key("free"), Plan::Free);
        assert_eq!(Plan::from_key("enterprise"), Plan::Free);
    }

    #[test]
    fn every_bundled_icon_rasterises_at_every_size_in_use() {
        for plan in [Plan::Free, Plan::Pro, Plan::Team] {
            for px_h in [14, 16, 24, 28, 56] {
                let (img, mono) = rasterise(plan.svg(), px_h).expect("raster");
                assert_eq!(img.size[1], px_h as usize);
                assert_eq!(mono, plan == Plan::Free);
                // Something was drawn.
                assert!(img.pixels.iter().any(|p| p.a() > 0), "{plan:?} @ {px_h}");
            }
        }
    }

    #[test]
    fn a_fetched_icon_is_drawn_only_when_its_hash_matches() {
        let ctx = Context::default();
        let good = Plan::Pro.sha256();
        assert!(raster(&ctx, good, PRO_SVG, 24.0, true).is_some());
        // The same bytes under a different hash: refused, and the refusal is
        // cached under that hash.
        let wrong = Plan::Team.sha256();
        assert!(raster(&ctx, wrong, PRO_SVG, 24.0, true).is_none());
        // Not SVG at all, with its own (correct) hash: refused by the parser.
        let junk = b"<html>not an icon</html>";
        assert!(raster(&ctx, &sha256_hex(junk), junk, 24.0, true).is_none());
    }
}
