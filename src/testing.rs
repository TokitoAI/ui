//! Deterministic visual fixtures. Run `just snapshots` to write baselines.
//! The comparison permits zero differing pixels at zero YIQ distance.
//! Each step advances egui input time by [`STEP_SECONDS`], without sleeping.
use crate::{theme, Tokens};
use egui_kittest::{Harness, HarnessBuilder, SnapshotOptions};

pub const STEP_SECONDS: f32 = 1.0 / 60.0;

/// Inter Variable is embedded so CI never consults OS fonts.
pub fn fonts() -> egui::FontDefinitions {
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert(
        "Inter".into(),
        egui::FontData::from_static(include_bytes!("assets/InterVar.ttf")).into(),
    );
    fonts
        .families
        .entry(egui::FontFamily::Proportional)
        .or_default()
        .insert(0, "Inter".into());
    theme::add_phosphor(&mut fonts);
    fonts
}

/// Override the clock with `with_step_dt(seconds)` and advance it with
/// `Harness::run_steps`. Kittest sets the style's animation time to zero
/// after setup. Call [`enable_motion`] to sample a transition.
pub fn builder<S>(t: Tokens) -> HarnessBuilder<S> {
    Harness::builder()
        .with_theme(if t.colors.dark {
            egui::Theme::Dark
        } else {
            egui::Theme::Light
        })
        .with_step_dt(STEP_SECONDS)
        .with_render_cursor(false)
        .with_context_setup(move |ctx| {
            ctx.set_fonts(fonts());
            theme::apply(ctx, &t);
        })
}

/// Opt into transitions on a built harness. Kittest disables the host animation
/// clock after context setup, so enabling just the theme would leave it paused.
pub fn enable_motion<S>(h: &Harness<'_, S>) {
    let mut t = theme::tokens(&h.ctx);
    t.motion.reduced = false;
    theme::apply(&h.ctx, &t);
    h.ctx
        .global_style_mut(|style| style.animation_time = t.motion.base);
}

#[track_caller]
pub fn assert_snapshot<S>(h: &mut Harness<'_, S>, name: &str, t: &Tokens) {
    let variant = if t.colors.dark { "dark" } else { "light" };
    let image = h.render().unwrap_or_else(|error| panic!("{name}: {error}"));
    let image = fit_contents(
        image,
        (t.spacing.s2 * h.ctx.pixels_per_point()).ceil() as u32,
    );
    egui_kittest::try_image_snapshot_options(
        &image,
        format!("{name}-{variant}"),
        &SnapshotOptions::new().threshold(0.0).max_failed_pixels(0),
    )
    .unwrap_or_else(|error| panic!("{error}"));
}

// Harness::fit_contents recalculates layout, advances time and can dismiss a
// popup or skip the pressed frame. Fit the rendered frame instead. Preserve
// the origin so that moving a widget still fails the comparison. An empty
// viewport after dismissal and a full-bleed surface keep their original size.
fn fit_contents(image: image::RgbaImage, margin: u32) -> image::RgbaImage {
    let (width, height) = image.dimensions();
    let mut right = 0;
    let mut bottom = 0;
    for (y, mut row) in image.rows().enumerate() {
        if let Some(x) = row.rposition(|pixel| pixel[3] != 0) {
            right = right.max(x as u32 + 1);
            bottom = y as u32 + 1;
        }
    }
    let w = right.saturating_add(margin).min(width);
    let h = bottom.saturating_add(margin).min(height);
    if bottom == 0 || (w, h) == (width, height) {
        image
    } else {
        image::imageops::crop_imm(&image, 0, 0, w, h).to_image()
    }
}

/// Capture a static view in both presets with animations settled.
pub fn snapshot_both(name: &str, size: egui::Vec2, draw: impl FnMut(&mut egui::Ui, &Tokens)) {
    snapshot(name, size, draw, |_, _| {});
}

/// Render both themes and assert behavior before comparing the resulting state.
pub fn snapshot(
    name: &str,
    size: egui::Vec2,
    mut draw: impl FnMut(&mut egui::Ui, &Tokens),
    mut check: impl FnMut(&mut Harness<'_>, &Tokens),
) {
    steps(|case| {
        let t = case.tokens;
        let mut h = builder(t).with_size(size).build_ui(|ui| draw(ui, &t));
        h.run_steps(3);
        check(&mut h, &t);
        case.snapshot(&mut h, name);
    });
}

/// A sequence of frames rendered with one palette and one fixed input clock.
pub struct Steps {
    pub tokens: Tokens,
    recorded: std::collections::HashSet<String>,
}

impl Steps {
    /// Record the current frame without advancing input time. Names include the family.
    #[track_caller]
    pub fn snapshot<S>(&mut self, h: &mut Harness<'_, S>, name: &str) {
        assert!(
            self.recorded.insert(name.to_owned()),
            "duplicate snapshot {name}"
        );
        assert_snapshot(h, name, &self.tokens);
    }

    /// Render a static grid as part of this sequence.
    #[track_caller]
    pub fn render(
        &mut self,
        name: &str,
        size: [f32; 2],
        mut draw: impl FnMut(&mut egui::Ui, &Tokens),
    ) {
        let t = self.tokens;
        let mut h = builder(t).with_size(size).build_ui(|ui| draw(ui, &t));
        h.run_steps(3);
        self.snapshot(&mut h, name);
    }
}

/// Exercise a sequence in both themes. Use [builder] with the case's tokens
/// to drive a stateful UI or an eframe app. Call [Steps::snapshot] separately
/// for each interaction (hover, focus, pressed, open, invalid or a key press).
/// A grid can cover several static variants if all combinations are visible.
#[track_caller]
pub fn steps(mut run: impl FnMut(&mut Steps)) {
    for mut tokens in [Tokens::dark(), Tokens::light()] {
        tokens.motion.reduced = true;
        let mut case = Steps {
            tokens,
            recorded: Default::default(),
        };
        run(&mut case);
        assert!(!case.recorded.is_empty(), "no snapshots recorded");
    }
}

/// A geometry-only pass has no renderer to consume its texture changes.
pub fn measure(
    ctx: &egui::Context,
    input: egui::RawInput,
    draw: impl FnMut(&mut egui::Ui),
) -> egui::FullOutput {
    let mut output = ctx.run_ui(input, draw);
    output.textures_delta.clear();
    output
}

use egui::Color32;
fn luminance(c: Color32) -> f64 {
    let linear = |channel: u8| {
        let x = f64::from(channel) / 255.0;
        if x <= 0.04045 {
            x / 12.92
        } else {
            ((x + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * linear(c.r()) + 0.7152 * linear(c.g()) + 0.0722 * linear(c.b())
}

/// WCAG contrast ratio of two opaque sRGB colours.
pub fn contrast(fg: Color32, bg: Color32) -> f64 {
    let (a, b) = (luminance(fg), luminance(bg));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// Visit leaf shapes in paint order, including nested shape vectors.
pub fn visit_shapes(output: &egui::FullOutput, mut visit: impl FnMut(&egui::Shape)) {
    fn walk(shape: &egui::Shape, visit: &mut impl FnMut(&egui::Shape)) {
        if let egui::Shape::Vec(parts) = shape {
            for part in parts {
                walk(part, visit);
            }
        } else {
            visit(shape);
        }
    }
    for clipped in &output.shapes {
        walk(&clipped.shape, &mut visit);
    }
}

/// Text content, origin and laid-out width in points.
pub fn painted_text<S>(h: &Harness<'_, S>) -> Vec<(String, egui::Pos2, f32)> {
    let mut out = Vec::new();
    visit_shapes(h.output(), |shape| {
        if let egui::Shape::Text(t) = shape {
            out.push((t.galley.text().to_owned(), t.pos, t.galley.size().x));
        }
    });
    out
}

/// All rectangle stroke colours in paint order.
pub fn stroke_colours<S>(h: &Harness<'_, S>) -> Vec<Color32> {
    let mut out = Vec::new();
    visit_shapes(h.output(), |shape| {
        if let egui::Shape::Rect(r) = shape {
            out.push(r.stroke.color);
        }
    });
    out
}

/// First text colour in the last matching galley.
pub fn painted_text_colour<S>(h: &Harness<'_, S>, text: &str) -> Option<Color32> {
    let mut out = None;
    visit_shapes(h.output(), |shape| {
        if let egui::Shape::Text(t) = shape {
            if t.galley.text() == text {
                out = t.galley.job.sections.first().map(|s| s.format.color);
            }
        }
    });
    out
}

/// Inspection hooks for geometry and animation regression tests. These are
/// outside the component API and are available only with the testing feature.
#[doc(hidden)]
pub mod inspect {
    pub use crate::components::data::caption::caption_job;
    pub use crate::components::data::table::{column_widths, header_min_widths};
    pub use crate::components::forms::slider::{
        nearest_tier, place_tier_labels, tier_fraction, tier_step,
    };
    #[cfg(feature = "studio")]
    pub use crate::studio::settings::card::card_total_id;
    #[cfg(feature = "studio")]
    pub use crate::studio::settings::notices::{
        expanded_body_estimate, matching_notices, NOTICE_BODY_GUESS, NOTICE_ROW_H,
    };

    #[cfg(feature = "studio")]
    pub use crate::brand::plans::{decode, FREE_PNG, PLAN_PX, PRO_PNG, TEAM_PNG};
    #[cfg(feature = "studio")]
    pub use crate::studio::save_status::animation::SaveStatusAnim;

    #[cfg(feature = "studio")]
    pub fn plan_png(plan: crate::brand::Plan, height: u32) -> (u32, &'static [u8]) {
        plan.png(height)
    }
    #[cfg(feature = "studio")]
    pub fn short_status_label(label: &str) -> &str {
        crate::studio::header::short_status_label(label)
    }
    #[cfg(feature = "studio")]
    pub fn avatar_seed<'a>(info: &'a crate::studio::AccountInfo<'_>) -> &'a str {
        info.seed()
    }
    pub fn picture_mesh(
        rect: egui::Rect,
        pic: crate::components::AvatarPicture,
        feather: f32,
    ) -> egui::Mesh {
        crate::components::actions::avatar::picture_mesh(rect, pic, feather)
    }
}
