//! The Tokito brand mark and the plan icons derived from it.
//!
//! The mark ships as a pre-rendered PNG (`assets/tokito-mark.png`), decoded
//! once per [`egui::Context`] via `ctx.data_mut` and cached as an
//! [`egui::TextureHandle`].
//!
//! The plan icons (Free, Pro, Team) ship the same way: one PNG per pixel
//! height in use (the sizes below at 1x and 2x), pre-rendered offline from the
//! SVGs beside them with `resvg` 0.45 (a one-tone SVG as a white mask). A size
//! not rendered uses the next larger one. There is no runtime rasteriser, so a
//! plan whose icon key has no bundled icon, or that names no icon, draws the
//! Tokito mark (`PlanIcon::Mark`).

use egui::{
    pos2, Color32, ColorImage, Context, Id, Rect, Response, Sense, TextureHandle, TextureOptions,
    Ui,
};

#[cfg(feature = "studio")]
use crate::Tokens;

const MARK_PNG: &[u8] = include_bytes!("assets/tokito-mark.png");
const MARK_ASPECT: f32 = 178.0 / 190.0; // viewBox width / height

#[derive(Clone)]
struct CachedMark(TextureHandle);

fn texture(ctx: &Context) -> TextureHandle {
    let id = Id::unique("tokito_ui::brand_mark");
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
    crate::a11y::describe(&response, egui::Role::Image, "Tokito");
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
    crate::a11y::describe(&response, egui::Role::Image, "Tokito");
    let painter = ui.painter();
    let tile_fill = crate::theme::tokens(ui.ctx()).brand_tile;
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

#[cfg(feature = "studio")]
pub use plans::*;
#[cfg(feature = "studio")]
mod plans {
    use super::*;
    use egui::vec2;
    // ---------------------------------------------------------------------------
    // plan icons
    // ---------------------------------------------------------------------------

    /// The pixel heights each plan icon is rendered at: 14, 16, 24 and 28 pt at
    /// 1x and 2x.
    const PLAN_PX: [u32; 7] = [14, 16, 24, 28, 32, 48, 56];

    macro_rules! plan_pngs {
        ($name:literal) => {
            [
                include_bytes!(concat!("assets/plan-icons/", $name, "-14.png")).as_slice(),
                include_bytes!(concat!("assets/plan-icons/", $name, "-16.png")),
                include_bytes!(concat!("assets/plan-icons/", $name, "-24.png")),
                include_bytes!(concat!("assets/plan-icons/", $name, "-28.png")),
                include_bytes!(concat!("assets/plan-icons/", $name, "-32.png")),
                include_bytes!(concat!("assets/plan-icons/", $name, "-48.png")),
                include_bytes!(concat!("assets/plan-icons/", $name, "-56.png")),
            ]
        };
    }

    const FREE_PNG: [&[u8]; 7] = plan_pngs!("free");
    const PRO_PNG: [&[u8]; 7] = plan_pngs!("pro");
    const TEAM_PNG: [&[u8]; 7] = plan_pngs!("team");

    /// The plan icons' shared box, `viewBox="0 -32 178 222"`: width / height.
    /// The mark body (178 × 190) sits at the bottom; only Team draws in the
    /// 32-unit headroom, so the body is the same size and place in all three.
    pub const PLAN_ICON_ASPECT: f32 = 178.0 / 222.0;
    /// The mark body's share of the icon box's height (190 of 222).
    const PLAN_BODY_SHARE: f32 = 190.0 / 222.0;

    /// A plan icon this build bundles: the launch set.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
    #[non_exhaustive]
    pub enum Plan {
        /// The mark in one tone, tinted `text_2` at paint time.
        Free,
        /// The full-colour mark.
        Pro,
        /// The Pro mark with an echo of its side shapes stacked behind it.
        Team,
    }

    impl Plan {
        /// The bundled icon under an icon key (a catalog plan's `icon.key`), if
        /// this build has one.
        pub fn from_key(key: &str) -> Option<Plan> {
            match key {
                "free" => Some(Plan::Free),
                "pro" => Some(Plan::Pro),
                "team" => Some(Plan::Team),
                _ => None,
            }
        }

        /// One tone: a white coverage mask, tinted at paint time.
        fn mono(self) -> bool {
            self == Plan::Free
        }

        /// The smallest rendering at least `px_h` tall (the largest if none is),
        /// with its height.
        fn png(self, px_h: u32) -> (u32, &'static [u8]) {
            let set = match self {
                Plan::Free => &FREE_PNG,
                Plan::Pro => &PRO_PNG,
                Plan::Team => &TEAM_PNG,
            };
            let i = PLAN_PX
                .iter()
                .position(|&p| p >= px_h)
                .unwrap_or(PLAN_PX.len() - 1);
            (PLAN_PX[i], set[i])
        }
    }

    /// What a plan icon draws.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    #[non_exhaustive]
    pub enum PlanIcon {
        /// A bundled icon.
        Bundled(Plan),
        /// The neutral Tokito mark: no icon, or one this build doesn't bundle.
        Mark,
    }

    impl PlanIcon {
        /// The icon for an icon key (a catalog plan's `icon.key`, not its
        /// `plan_key`): its bundled icon, or the mark.
        pub fn for_key(key: &str) -> PlanIcon {
            Plan::from_key(key).map_or(PlanIcon::Mark, PlanIcon::Bundled)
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
    pub fn plan_icon(ui: &mut Ui, t: &Tokens, icon: PlanIcon, size: f32) -> Response {
        let (rect, response) =
            ui.allocate_exact_size(vec2(plan_icon_width(size), size), Sense::hover());
        crate::a11y::describe(
            &response,
            egui::Role::Image,
            match icon {
                PlanIcon::Bundled(Plan::Free) => "Free",
                PlanIcon::Bundled(Plan::Pro) => "Pro",
                PlanIcon::Bundled(Plan::Team) => "Team",
                PlanIcon::Mark => "Tokito",
            },
        );
        paint_plan_icon(ui, t, icon, rect);
        response
    }

    /// Paint a plan icon into `rect` (its height is the icon's size; the icon is
    /// centred horizontally in it).
    pub(crate) fn paint_plan_icon(ui: &Ui, t: &Tokens, icon: PlanIcon, rect: Rect) {
        let size = rect.height();
        let box_rect = Rect::from_center_size(rect.center(), vec2(plan_icon_width(size), size));
        match icon {
            PlanIcon::Bundled(plan) => {
                let tint = if plan.mono() {
                    t.text_2
                } else {
                    Color32::WHITE
                };
                let tex = plan_texture(ui.ctx(), plan, size);
                ui.painter().image(tex.id(), box_rect, FULL_UV, tint);
            }
            PlanIcon::Mark => {
                // The mark body's place in the icon box: bottom-aligned, the same
                // size as the plan icons' body, so it lines up with them.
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
    struct CachedPlan(TextureHandle);

    /// The texture of `plan` for drawing `size` points tall, from the
    /// per-context cache (one per plan and rendering).
    fn plan_texture(ctx: &Context, plan: Plan, size: f32) -> TextureHandle {
        let want = (size * ctx.pixels_per_point()).round().max(1.0) as u32;
        let (px_h, png) = plan.png(want);
        let id = Id::unique(("tokito_ui::plan_icon", plan, px_h));
        if let Some(cached) = ctx.data(|d| d.get_temp::<CachedPlan>(id).map(|c| c.0)) {
            return cached;
        }
        let handle = ctx.load_texture(
            format!("plan_icon_{plan:?}_{px_h}"),
            decode(png),
            TextureOptions::LINEAR,
        );
        ctx.data_mut(|d| d.insert_temp(id, CachedPlan(handle.clone())));
        handle
    }

    fn decode(png: &[u8]) -> ColorImage {
        let image = image::load_from_memory(png)
            .expect("tokito_ui: a bundled plan icon is invalid PNG")
            .to_rgba8();
        ColorImage::from_rgba_unmultiplied(
            [image.width() as usize, image.height() as usize],
            image.as_raw(),
        )
    }

    #[cfg(all(test, feature = "testing"))]
    mod plan_icon_tests {
        use super::*;

        const ALL: [Plan; 3] = [Plan::Free, Plan::Pro, Plan::Team];

        #[test]
        fn only_the_launch_keys_have_a_bundled_icon() {
            crate::testing::both(|| {
                assert_eq!(PlanIcon::for_key("free"), PlanIcon::Bundled(Plan::Free));
                assert_eq!(PlanIcon::for_key("pro"), PlanIcon::Bundled(Plan::Pro));
                assert_eq!(PlanIcon::for_key("team"), PlanIcon::Bundled(Plan::Team));
                assert_eq!(PlanIcon::for_key("enterprise"), PlanIcon::Mark);
                crate::testing::picture(
                    "studio/only_the_launch_keys_have_a_bundled_icon",
                    [360.0, 100.0],
                    |ui, t| {
                        ui.horizontal(|ui| {
                            for key in ["free", "pro", "team", "unknown"] {
                                super::plan_icon(ui, t, PlanIcon::for_key(key), 32.0);
                            }
                        });
                    },
                );
            });
        }

        #[test]
        fn every_rendering_decodes_at_its_height_and_the_box_aspect() {
            crate::testing::both(|| {
                for plan in ALL {
                    let set = match plan {
                        Plan::Free => &FREE_PNG,
                        Plan::Pro => &PRO_PNG,
                        Plan::Team => &TEAM_PNG,
                    };
                    for (i, px_h) in PLAN_PX.into_iter().enumerate() {
                        let (h, png) = plan.png(px_h);
                        assert_eq!(h, px_h);
                        assert_eq!(png, set[i], "{plan:?} @ {px_h}");
                        let img = decode(png);
                        assert_eq!(img.resolution()[1], px_h as usize, "{plan:?} #{i}");
                        let w = (px_h as f32 * PLAN_ICON_ASPECT).round() as usize;
                        assert_eq!(img.resolution()[0], w, "{plan:?} @ {px_h}");
                        assert!(img.pixels().iter().any(|p| p.a() > 0), "{plan:?} @ {px_h}");
                        // Free is a white mask, tinted at paint; the others carry colour.
                        let coloured = img
                            .pixels()
                            .iter()
                            .any(|p| p.a() > 0 && (p.r() != p.g() || p.g() != p.b()));
                        assert_eq!(coloured, !plan.mono(), "{plan:?} @ {px_h}");
                        if plan.mono() {
                            // White, alpha = coverage: premultiplied, every channel
                            // equals alpha.
                            assert!(
                                img.pixels().iter().all(|p| p.r() == p.a()),
                                "{plan:?} @ {px_h}"
                            );
                        }
                    }
                }
                crate::testing::picture(
                    "studio/every_rendering_decodes_at_its_height_and_the_box_aspect",
                    [360.0, 100.0],
                    |ui, t| {
                        ui.horizontal(|ui| {
                            for key in ["free", "pro", "team", "unknown"] {
                                super::plan_icon(ui, t, PlanIcon::for_key(key), 32.0);
                            }
                        });
                    },
                );
            });
        }

        #[test]
        fn a_size_between_renderings_uses_the_next_larger_one() {
            crate::testing::both(|| {
                assert_eq!(Plan::Pro.png(20).0, 24);
                assert_eq!(Plan::Pro.png(1).0, 14);
                assert_eq!(Plan::Pro.png(200).0, 56);
                crate::testing::picture(
                    "studio/a_size_between_renderings_uses_the_next_larger_one",
                    [360.0, 100.0],
                    |ui, t| {
                        ui.horizontal(|ui| {
                            for key in ["free", "pro", "team", "unknown"] {
                                super::plan_icon(ui, t, PlanIcon::for_key(key), 32.0);
                            }
                        });
                    },
                );
            });
        }
    }
}
