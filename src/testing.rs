//! Deterministic visual fixtures. Run `just snapshots` to write baselines.
//! The comparison permits zero differing pixels at zero YIQ distance.
//! Each step advances egui input time by [`STEP_SECONDS`], without sleeping.
//!
//! Available with the `testing` feature. [`snapshot_both`] renders a view in
//! the dark and light presets and compares it with the stored baseline.
//! [`steps`] and [`Steps`] cover a sequence of interactions, and [`builder`]
//! gives you the underlying kittest harness. The remaining helpers read what a
//! frame painted ([`painted_text`], [`stroke_colours`], [`painted_text_colour`],
//! [`visit_shapes`]) or measure it ([`measure`], [`contrast`]).
//!
//! Most examples here run under `cargo test --doc`, because kittest drives egui
//! without a GPU. The ones that compare images with baselines on disk are
//! marked `no_run`, and each says so.
use crate::{theme, Tokens};
use egui_kittest::{Harness, HarnessBuilder, SnapshotOptions};

/// The input time, in seconds, that each harness step advances (1/60 s).
///
/// ```
/// use tokito_ui::{testing, Tokens};
/// let mut harness = testing::builder(Tokens::dark()).build_ui(|_ui| {});
/// let before = harness.ctx.input(|i| i.time);
/// harness.step();
/// let elapsed = harness.ctx.input(|i| i.time) - before;
/// assert!((elapsed - f64::from(testing::STEP_SECONDS)).abs() < 1e-9);
/// ```
pub const STEP_SECONDS: f32 = 1.0 / 60.0;

/// Returns font definitions with the embedded Inter Variable first in the
/// proportional family, plus the Phosphor icon font. Inter is embedded so CI
/// never consults OS fonts.
///
/// ```
/// let fonts = tokito_ui::testing::fonts();
/// assert_eq!(fonts.families[&egui::FontFamily::Proportional][0], "Inter");
/// assert!(fonts.font_data.contains_key("Inter"));
/// let ctx = egui::Context::default();
/// ctx.set_fonts(fonts);
/// ```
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

/// Returns a kittest harness builder for the palette `t`: the matching egui
/// theme, [`fonts`], [`crate::theme::apply`] with `t`, a fixed step of
/// [`STEP_SECONDS`] and no cursor in rendered images.
///
/// Override the clock with `with_step_dt(seconds)` and advance it with
/// `Harness::run_steps`. Kittest sets the style's animation time to zero
/// after setup. Call [`enable_motion`] to sample a transition.
///
/// ```
/// use tokito_ui::{testing, Tokens};
/// let t = Tokens::dark();
/// let mut harness = testing::builder(t)
///     .with_size(egui::vec2(240.0, 80.0))
///     .build_ui(|ui| {
///         ui.button("Save");
///     });
/// harness.run_steps(3);
/// assert_eq!(harness.ctx.theme(), egui::Theme::Dark);
/// assert_eq!(tokito_ui::theme::tokens(&harness.ctx), t);
/// assert!(testing::painted_text(&harness).iter().any(|(text, ..)| text == "Save"));
/// ```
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

/// Turns transitions on for a built harness: clears `motion.reduced` in its
/// active tokens and sets egui's animation time to `motion.base`. Kittest
/// disables the host animation clock after context setup, so enabling just the
/// theme would leave it paused.
///
/// ```
/// use tokito_ui::{testing, theme, Tokens};
/// let mut harness = testing::builder(Tokens::dark()).build_ui(|ui| {
///     ui.button("Hover me");
/// });
/// assert_eq!(harness.ctx.global_style().animation_time, 0.0);
/// testing::enable_motion(&harness);
/// let t = theme::tokens(&harness.ctx);
/// assert!(!t.motion.reduced);
/// assert_eq!(harness.ctx.global_style().animation_time, t.motion.base);
/// harness.run_steps(10);
/// ```
pub fn enable_motion<S>(h: &Harness<'_, S>) {
    let mut t = theme::tokens(&h.ctx);
    t.motion.reduced = false;
    theme::apply(&h.ctx, &t);
    h.ctx
        .global_style_mut(|style| style.animation_time = t.motion.base);
}

/// Renders the harness and compares it with the baseline `{name}-dark` or
/// `{name}-light`, chosen by `t.colors.dark`. Zero differing pixels are
/// allowed at zero colour distance. The image is first cropped to the painted
/// content plus a margin of `spacing.s2`, keeping its top-left origin.
///
/// # Panics
/// Panics if rendering fails or the image differs from the baseline.
///
/// The example is `no_run`: it renders with wgpu and compares against
/// baseline PNGs on disk, so it only compiles here.
///
/// ```no_run
/// use tokito_ui::{testing, Tokens};
/// let t = Tokens::dark();
/// let mut harness = testing::builder(t).build_ui(|ui| {
///     ui.button("Save");
/// });
/// harness.run_steps(3);
/// testing::assert_snapshot(&mut harness, "button-default", &t);
/// ```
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

/// Draws a static view in the dark and light presets, with motion reduced,
/// and compares each with its baseline. `size` is the viewport in points and
/// `draw` receives the UI and the palette.
///
/// The example is `no_run`: it renders with wgpu and compares against
/// baseline PNGs on disk, so it only compiles here.
///
/// ```no_run
/// use tokito_ui::testing;
/// testing::snapshot_both("badge", egui::vec2(160.0, 40.0), |ui, t| {
///     tokito_ui::components::badge(ui, t, "New");
/// });
/// ```
pub fn snapshot_both(name: &str, size: egui::Vec2, draw: impl FnMut(&mut egui::Ui, &Tokens)) {
    snapshot(name, size, draw, |_, _| {});
}

/// Like [`snapshot_both`], and runs `check` on the harness after three steps
/// and before the comparison, so a test can assert behaviour first.
///
/// The example is `no_run`: it renders with wgpu and compares against
/// baseline PNGs on disk, so it only compiles here.
///
/// ```no_run
/// use tokito_ui::testing;
/// testing::snapshot(
///     "badge-text",
///     egui::vec2(160.0, 40.0),
///     |ui, t| {
///         tokito_ui::components::badge(ui, t, "New");
///     },
///     |harness, _t| {
///         assert!(testing::painted_text(harness).iter().any(|(text, ..)| text == "New"));
///     },
/// );
/// ```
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
/// [`steps`] hands one to your closure for the dark preset and then for the
/// light preset.
///
/// The example is `no_run`: it renders with wgpu and compares against
/// baseline PNGs on disk, so it only compiles here.
///
/// ```no_run
/// use tokito_ui::testing;
/// testing::steps(|case| {
///     case.render("badge-grid", [200.0, 60.0], |ui, t| {
///         tokito_ui::components::badge(ui, t, "New");
///     });
/// });
/// ```
pub struct Steps {
    /// The palette for this run, with `motion.reduced` set.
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

/// Runs `run` once with the dark preset and once with the light preset, each
/// with motion reduced. Use [`builder`] with the case's tokens
/// to drive a stateful UI or an eframe app. Call [`Steps::snapshot`] separately
/// for each interaction (hover, focus, pressed, open, invalid or a key press).
/// A grid can cover several static variants if all combinations are visible.
///
/// # Panics
/// Panics if `run` records no snapshot, or records two with the same name.
///
/// The example is `no_run`: it renders with wgpu and compares against
/// baseline PNGs on disk, so it only compiles here.
///
/// ```no_run
/// use tokito_ui::testing;
/// testing::steps(|case| {
///     let mut open = false;
///     let mut harness = testing::builder(case.tokens).build_ui(move |ui| {
///         ui.checkbox(&mut open, "Open");
///     });
///     harness.run_steps(3);
///     case.snapshot(&mut harness, "checkbox-closed");
/// });
/// ```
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

/// Runs one egui pass with `input` and returns its output with the texture
/// changes dropped. A geometry-only pass has no renderer to consume them.
///
/// ```
/// let ctx = egui::Context::default();
/// let output = tokito_ui::testing::measure(&ctx, egui::RawInput::default(), |ui| {
///     ui.label("Hello");
/// });
/// assert!(output.textures_delta.is_empty());
/// assert!(!output.shapes.is_empty());
/// ```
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

/// Returns the WCAG contrast ratio of two opaque sRGB colours, from 1.0 (the
/// same colour) up to 21.0 (black on white). The order of the arguments does
/// not matter.
///
/// ```
/// use egui::Color32;
/// let ratio = tokito_ui::testing::contrast(Color32::BLACK, Color32::WHITE);
/// assert!((ratio - 21.0).abs() < 1e-9);
/// assert_eq!(ratio, tokito_ui::testing::contrast(Color32::WHITE, Color32::BLACK));
/// assert_eq!(tokito_ui::testing::contrast(Color32::RED, Color32::RED), 1.0);
/// ```
pub fn contrast(fg: Color32, bg: Color32) -> f64 {
    let (a, b) = (luminance(fg), luminance(bg));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// Calls `visit` for each leaf shape of `output` in paint order, descending
/// into nested shape vectors.
///
/// ```
/// # let ctx = egui::Context::default();
/// let output = tokito_ui::testing::measure(&ctx, egui::RawInput::default(), |ui| {
///     ui.label("Hello");
/// });
/// let mut texts = 0;
/// tokito_ui::testing::visit_shapes(&output, |shape| {
///     if matches!(shape, egui::Shape::Text(_)) {
///         texts += 1;
///     }
/// });
/// assert_eq!(texts, 1);
/// ```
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

/// Returns the text shapes of the harness's last frame in paint order, as
/// (text, origin, laid-out width in points).
///
/// ```
/// use tokito_ui::{testing, Tokens};
/// let mut harness = testing::builder(Tokens::dark()).build_ui(|ui| {
///     ui.label("Hello");
/// });
/// harness.run();
/// let (text, _pos, width) = &testing::painted_text(&harness)[0];
/// assert_eq!(text, "Hello");
/// assert!(*width > 0.0);
/// ```
pub fn painted_text<S>(h: &Harness<'_, S>) -> Vec<(String, egui::Pos2, f32)> {
    let mut out = Vec::new();
    visit_shapes(h.output(), |shape| {
        if let egui::Shape::Text(t) = shape {
            out.push((t.galley.text().to_owned(), t.pos, t.galley.size().x));
        }
    });
    out
}

/// Horizontal extent `(left, right)` of the first painted text equal to `text`. Unlike
/// [painted_text] this accounts for galleys anchored at their right edge.
#[track_caller]
pub fn text_span<S>(h: &Harness<'_, S>, text: &str) -> (f32, f32) {
    let mut found = None;
    visit_shapes(h.output(), |shape| {
        if let egui::Shape::Text(t) = shape {
            if found.is_none() && t.galley.text() == text {
                let rect = t.galley.rect.translate(t.pos.to_vec2());
                found = Some((rect.left(), rect.right()));
            }
        }
    });
    found.unwrap_or_else(|| panic!("`{text}` was not painted"))
}

/// Returns the stroke colour of every rectangle in the harness's last frame,
/// in paint order.
///
/// ```
/// use tokito_ui::{testing, Tokens};
/// let t = Tokens::dark();
/// let mut harness = testing::builder(t).build_ui(|ui| {
///     ui.button("Save");
/// });
/// harness.run();
/// let colours = testing::stroke_colours(&harness);
/// assert!(!colours.is_empty());
/// ```
pub fn stroke_colours<S>(h: &Harness<'_, S>) -> Vec<Color32> {
    let mut out = Vec::new();
    visit_shapes(h.output(), |shape| {
        if let egui::Shape::Rect(r) = shape {
            out.push(r.stroke.color);
        }
    });
    out
}

/// Returns the colour of the first section of the last painted text shape
/// whose whole text equals `text`, or `None` if nothing painted that text.
///
/// ```
/// use tokito_ui::{testing, Tokens};
/// let t = Tokens::dark();
/// let mut harness = testing::builder(t).build_ui(|ui| {
///     ui.label("Hello");
/// });
/// harness.run();
/// assert!(testing::painted_text_colour(&harness, "Hello").is_some());
/// assert!(testing::painted_text_colour(&harness, "Missing").is_none());
/// ```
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

    /// Resolves the width of each data table column for a table `width` wide.
    /// `header_min[i]` is the width column `i`'s header needs; a column is
    /// never narrower than that, whatever its [`ColumnWidth`] says.
    ///
    /// [`ColumnWidth`]: crate::components::ColumnWidth
    pub fn column_widths(
        columns: &[crate::components::DataColumn<'_>],
        header_min: &[f32],
        width: f32,
    ) -> Vec<f32> {
        crate::components::data::table::column_widths(columns, header_min, width)
    }

    /// Measures the width each data table column needs for its header caption
    /// or its widest fit value, plus `cell_padding` on both sides.
    ///
    /// ```
    /// # use tokito_ui::{components::*, testing::inspect::*, Tokens};
    /// # egui::__run_test_ui(|ui| {
    /// let t = Tokens::dark();
    /// let columns = [
    ///     DataColumn::new("Name", ColumnWidth::Flex(120.)),
    ///     DataColumn::numeric("Price", ColumnWidth::Fixed(80.)),
    /// ];
    /// let min = header_min_widths(ui, &t, &columns, t.spacing.s2_5);
    /// let widths = column_widths(&columns, &min, 400.);
    /// assert_eq!(widths.len(), 2);
    /// assert!(widths.iter().zip(&min).all(|(w, m)| w >= m));
    /// # });
    /// ```
    pub fn header_min_widths(
        ui: &egui::Ui,
        t: &crate::Tokens,
        columns: &[crate::components::DataColumn<'_>],
        cell_padding: f32,
    ) -> Vec<f32> {
        crate::components::data::table::header_min_widths(ui, t, columns, cell_padding)
    }
    pub use crate::components::forms::slider::{
        nearest_tier, place_tier_labels, tier_fraction, tier_step,
    };
    #[cfg(feature = "studio")]
    pub use crate::studio::settings::card::card_total_id;
    #[cfg(feature = "studio")]
    pub use crate::studio::settings::notices::{expanded_body_estimate, matching_notices};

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
