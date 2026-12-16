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
/// after setup. To sample a transition, call [`theme::apply`] with a motion-
/// enabled preset on the built harness's context before triggering it.
pub fn builder<S>(t: Tokens) -> HarnessBuilder<S> {
    Harness::builder()
        .with_theme(if t.dark {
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

#[track_caller]
pub fn assert_snapshot<S>(h: &mut Harness<'_, S>, name: &str, t: &Tokens) {
    let variant = if t.dark { "dark" } else { "light" };
    let image = h.render().unwrap_or_else(|error| panic!("{name}: {error}"));
    let image = fit_contents(image, (t.space_2 * h.ctx.pixels_per_point()).ceil() as u32);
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
    for mut t in [Tokens::dark(), Tokens::light()] {
        t.motion.reduced = true;
        let mut h = builder(t).with_size(size).build_ui(|ui| draw(ui, &t));
        h.run_steps(3);
        check(&mut h, &t);
        assert_snapshot(&mut h, name, &t);
    }
}

// Some of the original fixtures construct an eframe App or a 'static callback
// deep inside a helper. Keep the palette scoped to the test thread.
#[cfg(all(test, feature = "testing"))]
mod fixtures {
    use super::*;
    use std::cell::Cell;

    thread_local! {
        static DARK: Cell<bool> = const { Cell::new(true) };
    }

    pub(crate) fn both(mut run: impl FnMut()) {
        for dark in [true, false] {
            DARK.set(dark);
            run();
        }
    }

    pub(crate) fn test_tokens() -> Tokens {
        if DARK.get() {
            Tokens::dark()
        } else {
            Tokens::light()
        }
    }

    pub(crate) fn case_builder<S>() -> HarnessBuilder<S> {
        // Retain the original quarter-second input cadence in interaction tests.
        builder(test_tokens()).with_step_dt(0.25)
    }

    #[track_caller]
    pub(crate) fn capture<S>(h: &mut Harness<'_, S>, name: &str) {
        assert_snapshot(h, name, &test_tokens());
    }

    #[track_caller]
    pub(crate) fn picture(
        name: &str,
        size: [f32; 2],
        mut draw: impl FnMut(&mut egui::Ui, &Tokens),
    ) {
        let t = test_tokens();
        let mut h = builder(t).with_size(size).build_ui(|ui| draw(ui, &t));
        h.run_steps(3);
        capture(&mut h, name);
    }

    // Geometry-only passes have no renderer to consume their texture changes.
    pub(crate) fn measure(
        ctx: &egui::Context,
        input: egui::RawInput,
        draw: impl FnMut(&mut egui::Ui),
    ) -> egui::FullOutput {
        let mut output = ctx.run_ui(input, draw);
        output.textures_delta.clear();
        output
    }
}
#[cfg(all(test, feature = "testing"))]
pub(crate) use fixtures::*;

/// A static grid may cover multiple variants and sizes when every combination
/// is visible. Capture each interaction state separately (hover, focus, pressed,
/// open, invalid or after a key press). Keep the two themes in separate files.
///
/// Exercise a sequence in both themes. The callback owns the harness for
/// this theme, so each call to `capture` records a named interaction state.
/// Use `builder` directly for an app that also needs explicit state.
pub fn steps(
    name: &str,
    size: egui::Vec2,
    mut draw: impl FnMut(&mut egui::Ui, &Tokens),
    mut interact: impl FnMut(&mut Harness<'_>, &Tokens, &mut dyn FnMut(&mut Harness<'_>, &str)),
) {
    for mut t in [Tokens::dark(), Tokens::light()] {
        t.motion.reduced = true;
        let mut h = builder(t).with_size(size).build_ui(|ui| draw(ui, &t));
        h.run_steps(3);
        let mut recorded = std::collections::HashSet::new();
        interact(&mut h, &t, &mut |h, step| {
            assert!(recorded.insert(step.to_owned()), "duplicate step {step}");
            assert_snapshot(h, &format!("{name}-{step}"), &t);
        });
        assert!(!recorded.is_empty(), "no snapshots recorded for {name}");
    }
}
