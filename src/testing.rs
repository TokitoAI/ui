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
    compare(name, &snapshot_image(h, t), t);
}

#[track_caller]
fn compare(name: &str, image: &image::RgbaImage, t: &Tokens) {
    let variant = if t.colors.dark { "dark" } else { "light" };
    egui_kittest::try_image_snapshot_options(
        image,
        format!("{name}-{variant}"),
        &SnapshotOptions::new().threshold(0.0).max_failed_pixels(0),
    )
    .unwrap_or_else(|error| panic!("{error}"));
}

/// Renders the harness and returns the image [`assert_snapshot`] compares: cropped to the painted
/// content plus a margin of `spacing.s2`, then laid over `t.colors.background` so every pixel is
/// opaque. The harness paints its own background only behind the content, and the rest of
/// the canvas is transparent, which a viewer shows as black.
///
/// # Panics
/// Panics if rendering fails.
///
/// The example is `no_run`: it renders with wgpu.
///
/// ```no_run
/// use tokito_ui::{testing, Tokens};
/// let t = Tokens::light();
/// let mut harness = testing::builder(t).build_ui(|ui| {
///     ui.button("Save");
/// });
/// harness.run_steps(3);
/// let image = testing::snapshot_image(&mut harness, &t);
/// assert!(image.pixels().all(|pixel| pixel[3] == 255));
/// ```
#[track_caller]
pub fn snapshot_image<S>(h: &mut Harness<'_, S>, t: &Tokens) -> image::RgbaImage {
    let image = h.render().unwrap_or_else(|error| panic!("{error}"));
    let image = fit_contents(
        image,
        (t.spacing.s2 * h.ctx.pixels_per_point()).ceil() as u32,
    );
    flatten(image, t.colors.background)
}

/// Lays every pixel of `image` over the opaque colour `background`. The renderer's
/// output has premultiplied alpha, so the source colour is added as it is.
fn flatten(mut image: image::RgbaImage, background: Color32) -> image::RgbaImage {
    let bg = [background.r(), background.g(), background.b()];
    for pixel in image.pixels_mut() {
        let behind = 255 - u32::from(pixel[3]);
        for (channel, base) in pixel.0[..3].iter_mut().zip(bg) {
            *channel =
                (u32::from(*channel) + (u32::from(base) * behind + 127) / 255).min(255) as u8;
        }
        pixel[3] = 255;
    }
    image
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
    previous: Alias,
}

/// The digest of the last image of a [`Steps`] run, so a snapshot that repeats the one before
/// it, under another name, is caught.
#[derive(Default)]
struct Alias(Option<(String, u64)>);

impl Alias {
    /// Records `image` as `name`. Returns the name of the previous image when it is byte
    /// for byte the same one.
    fn repeats(&mut self, name: &str, image: &image::RgbaImage) -> Option<String> {
        use std::hash::{Hash, Hasher};
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        image.dimensions().hash(&mut hasher);
        image.as_raw().hash(&mut hasher);
        let digest = hasher.finish();
        let previous = self.0.replace((name.to_owned(), digest));
        previous.and_then(|(previous, before)| (before == digest).then_some(previous))
    }
}

impl Steps {
    /// Record the current frame without advancing input time. Names include the family.
    ///
    /// # Panics
    /// Panics when `name` was recorded before, and when the image is byte for byte the image of
    /// the previous snapshot: a second name for the same picture proves nothing. Drive the
    /// state the name promises (hover, press, focus, disable) before recording it, or drop the
    /// name. Use [`Steps::snapshot_same`] where the two identical frames are the point.
    #[track_caller]
    pub fn snapshot<S>(&mut self, h: &mut Harness<'_, S>, name: &str) {
        self.record(h, name, None);
    }

    /// Like [`Steps::snapshot`], for a frame that must equal the one before it. `reason` says why
    /// ("nothing changes after a disabled click") and may not be empty.
    ///
    /// # Panics
    /// Panics when `reason` is empty.
    #[track_caller]
    pub fn snapshot_same<S>(&mut self, h: &mut Harness<'_, S>, name: &str, reason: &str) {
        assert!(
            !reason.trim().is_empty(),
            "snapshot_same {name} needs the reason the frames are the same"
        );
        self.record(h, name, Some(reason));
    }

    #[track_caller]
    fn record<S>(&mut self, h: &mut Harness<'_, S>, name: &str, same: Option<&str>) {
        assert!(
            self.recorded.insert(name.to_owned()),
            "duplicate snapshot {name}"
        );
        let image = snapshot_image(h, &self.tokens);
        if let Some(previous) = self.previous.repeats(name, &image) {
            assert!(
                same.is_some(),
                "snapshot {name} is byte for byte the same as {previous}: drive the state its name \
                 promises before recording it, delete the name, or use snapshot_same with a reason"
            );
        }
        compare(name, &image, &self.tokens);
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
/// Panics if `run` records no snapshot, records two with the same name, or records a snapshot that
/// is byte for byte the one before it (see [`Steps::snapshot`]).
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
            previous: Alias::default(),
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

/// The ink of `text` in the harness's last frame: the union of the glyph ink boxes of the first
/// painted text that contains `text`, in screen points. Only glyphs in the first match
/// count, so `ink_rect(h, "H")` finds the capital H of a longer label, and the box of an
/// icon is `ink_rect(h, ph::X)`. The boxes are the ones the renderer paints, snapped to pixels.
///
/// Compare an icon with a label by the centres of their ink, not by the line boxes the layout
/// reserves: a line box carries room for descenders that the eye does not read as text.
///
/// ```
/// use tokito_ui::{testing, Tokens};
/// let mut harness = testing::builder(Tokens::dark()).build_ui(|ui| {
///     ui.label("Hello world Hello");
/// });
/// harness.run();
/// let ink = testing::ink_rect(&harness, "Hello");
/// assert!(ink.right() < testing::ink_rect(&harness, "world").left());
/// assert!(ink.width() > 0.0 && ink.height() > 0.0);
/// ```
///
/// # Panics
/// Panics when nothing painted contains `text`, or none of its glyphs left ink.
#[track_caller]
pub fn ink_rect<S>(h: &Harness<'_, S>, text: &str) -> egui::Rect {
    let ppp = h.ctx.pixels_per_point();
    let snap = |v: f32| (v * ppp).round() / ppp;
    let mut ink: Option<egui::Rect> = None;
    let mut found = false;
    visit_shapes(h.output(), |shape| {
        let egui::Shape::Text(t) = shape else { return };
        if found {
            return;
        }
        let shown = t.galley.text();
        let Some(byte) = shown.find(text) else { return };
        found = true;
        let start = shown[..byte].chars().count();
        let matched = start..start + text.chars().count();
        let mut row_start = 0;
        for placed in &t.galley.rows {
            for (column, glyph) in placed.glyphs.iter().enumerate() {
                if !matched.contains(&(row_start + column)) || glyph.uv_rect.is_nothing() {
                    continue;
                }
                let min = t.pos + placed.pos.to_vec2() + glyph.pos.to_vec2() + glyph.uv_rect.offset;
                let min = egui::pos2(snap(min.x), snap(min.y));
                let rect = egui::Rect::from_min_size(min, glyph.uv_rect.size);
                ink = Some(ink.map_or(rect, |u| u.union(rect)));
            }
            row_start += placed.glyphs.len() + usize::from(placed.ends_with_newline);
        }
    });
    ink.unwrap_or_else(|| panic!("`{text}` left no ink"))
}

/// The rings painted in the harness's last frame: for each stroke in `colors.ring` that is
/// `sizes.ring_width` wide, the outer edge of the stroke and the clip rectangle it was painted
/// under. A ring is clipped when its outer rectangle is not inside its clip.
///
/// ```
/// use tokito_ui::{testing, Tokens};
/// let mut harness = testing::builder(Tokens::dark()).build_ui(|ui| {
///     ui.label("No focus here");
/// });
/// harness.run();
/// assert!(testing::ring_rects(&harness).is_empty());
/// ```
pub fn ring_rects<S>(h: &Harness<'_, S>) -> Vec<(egui::Rect, egui::Rect)> {
    fn walk(
        shape: &egui::Shape,
        clip: egui::Rect,
        t: &Tokens,
        out: &mut Vec<(egui::Rect, egui::Rect)>,
    ) {
        let ring = |stroke: &egui::Stroke| {
            stroke.color == t.colors.ring && (stroke.width - t.sizes.ring_width).abs() < 1e-3
        };
        match shape {
            egui::Shape::Vec(parts) => {
                for part in parts {
                    walk(part, clip, t, out);
                }
            }
            egui::Shape::Rect(r) if ring(&r.stroke) => {
                let grow = match r.stroke_kind {
                    egui::StrokeKind::Inside => 0.0,
                    egui::StrokeKind::Middle => r.stroke.width / 2.0,
                    egui::StrokeKind::Outside => r.stroke.width,
                };
                out.push((r.rect.expand(grow), clip));
            }
            egui::Shape::Circle(c) if ring(&c.stroke) => {
                let reach = c.radius + c.stroke.width / 2.0;
                out.push((
                    egui::Rect::from_center_size(c.center, egui::Vec2::splat(reach * 2.0)),
                    clip,
                ));
            }
            _ => {}
        }
    }
    let t = theme::tokens(&h.ctx);
    let mut out = Vec::new();
    for clipped in &h.output().shapes {
        walk(&clipped.shape, clipped.clip_rect, &t, &mut out);
    }
    out
}

/// Asserts that the node named by each of `labels` has bounds that lie inside the viewport, so
/// nothing the test names was pushed off the canvas.
///
/// ```
/// use tokito_ui::{testing, Tokens};
/// let mut harness = testing::builder(Tokens::dark())
///     .with_size(egui::vec2(200.0, 80.0))
///     .build_ui(|ui| {
///         ui.button("Save");
///     });
/// harness.run();
/// testing::assert_all_visible(&harness, &["Save"]);
/// ```
///
/// # Panics
/// Panics, naming the label, when a node is missing or reaches outside the viewport.
#[track_caller]
pub fn assert_all_visible<S>(h: &Harness<'_, S>, labels: &[&str]) {
    use egui_kittest::kittest::Queryable;
    let viewport = h.ctx.content_rect();
    for label in labels {
        let rect = h.get_by_label(label).rect();
        assert!(
            viewport.expand(0.01).contains_rect(rect),
            "`{label}` at {rect:?} is outside the viewport {viewport:?}"
        );
    }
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

/// Returns the colour the text `text` is drawn in: the colour its galley
/// carries, or the one it is painted with when the galley leaves the choice to
/// the painter, as a button's does. Panics when `text` was not painted.
///
/// ```
/// use tokito_ui::{testing, Tokens};
/// let t = Tokens::dark();
/// let mut harness = testing::builder(t).build_ui(|ui| {
///     ui.label(egui::RichText::new("Hello").color(egui::Color32::RED));
/// });
/// harness.run();
/// assert_eq!(testing::drawn_colour(&harness, "Hello"), egui::Color32::RED);
/// ```
#[track_caller]
pub fn drawn_colour<S>(h: &Harness<'_, S>, text: &str) -> Color32 {
    let mut out = None;
    visit_shapes(h.output(), |shape| {
        if let egui::Shape::Text(t) = shape {
            if t.galley.text() == text {
                let own = t.galley.job.sections.first().map(|s| s.format.color);
                out = Some(match own {
                    Some(c) if c != Color32::PLACEHOLDER => c,
                    _ => t.override_text_color.unwrap_or(t.fallback_color),
                });
            }
        }
    });
    out.unwrap_or_else(|| panic!("`{text}` was not painted"))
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

#[cfg(test)]
mod tests {
    use super::*;

    fn solid(w: u32, h: u32, pixel: [u8; 4]) -> image::RgbaImage {
        image::RgbaImage::from_pixel(w, h, image::Rgba(pixel))
    }

    #[test]
    fn flatten_makes_every_pixel_opaque_over_the_background() {
        let bg = Color32::from_rgb(10, 20, 30);
        let mut image = solid(3, 2, [0, 0, 0, 0]);
        // A premultiplied half-covered white pixel and a fully opaque one.
        image.put_pixel(1, 0, image::Rgba([128, 128, 128, 128]));
        image.put_pixel(2, 1, image::Rgba([200, 100, 50, 255]));
        let flat = flatten(image, bg);
        assert!(flat.pixels().all(|pixel| pixel[3] == 255));
        assert_eq!(flat.get_pixel(0, 0).0, [10, 20, 30, 255]);
        assert_eq!(flat.get_pixel(2, 1).0, [200, 100, 50, 255]);
        let blended = flat.get_pixel(1, 0).0;
        assert!(blended[0] > 128 && blended[0] < 255, "{blended:?}");
        assert_eq!(
            flat.get_pixel(2, 0),
            flat.get_pixel(0, 1),
            "the corner shows the background"
        );
    }

    #[test]
    fn two_identical_consecutive_images_are_caught() {
        let mut alias = Alias::default();
        let image = solid(4, 4, [1, 2, 3, 255]);
        assert_eq!(alias.repeats("a", &image), None);
        assert_eq!(alias.repeats("b", &image).as_deref(), Some("a"));
        let other = solid(4, 4, [9, 2, 3, 255]);
        assert_eq!(alias.repeats("c", &other), None);
        let same_bytes_other_shape = solid(2, 8, [9, 2, 3, 255]);
        assert_eq!(alias.repeats("d", &same_bytes_other_shape), None);
        // Only the previous image counts, so a state that comes back is fine.
        assert_eq!(alias.repeats("e", &other), None);
        assert_eq!(alias.repeats("f", &image), None);
    }
}
