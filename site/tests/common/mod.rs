//! Helpers the site's integration tests share.
#![allow(dead_code)]
use egui::{Rect, Vec2};
use egui_kittest::Harness;
use image::{
    codecs::png::{CompressionType, FilterType, PngEncoder},
    ImageEncoder, RgbImage, RgbaImage,
};
use std::path::Path;
use tokito_ui::components::CivilDate;
use tokito_ui::{testing, Tokens};
use tokito_ui_site::app::{Options, SiteApp};

fn updating() -> bool {
    matches!(
        std::env::var("UPDATE_SNAPSHOTS").as_deref(),
        Ok("1" | "true" | "yes" | "on" | "force")
    )
}

fn write(path: &Path, rgb: &RgbImage) -> image::ImageResult<()> {
    use std::io::Write;
    std::fs::create_dir_all(path.parent().unwrap())?;
    let mut file = std::io::BufWriter::new(std::fs::File::create(path)?);
    PngEncoder::new_with_quality(&mut file, CompressionType::Best, FilterType::Adaptive)
        .write_image(
            rgb.as_raw(),
            rgb.width(),
            rgb.height(),
            image::ExtendedColorType::Rgb8,
        )?;
    file.flush()?;
    Ok(())
}

/// Fails when the committed image differs by one pixel. With `UPDATE_SNAPSHOTS` it rewrites the image.
#[track_caller]
pub fn check(path: &Path, rgba: &RgbaImage) {
    assert!(
        rgba.pixels().all(|p| p[3] == 255),
        "{} must be opaque",
        path.display()
    );
    let rgb: RgbImage = image::DynamicImage::ImageRgba8(rgba.clone()).to_rgb8();
    let new_path = path.with_extension("new.png");
    let _ = std::fs::remove_file(&new_path);
    let same = image::open(path)
        .ok()
        .map(|i| i.to_rgb8())
        .is_some_and(|old| old.dimensions() == rgb.dimensions() && old.as_raw() == rgb.as_raw());
    if same {
        return;
    }
    if updating() {
        write(path, &rgb).unwrap_or_else(|err| panic!("Cannot update {}: {err}", path.display()));
        println!("Updated {}", path.display());
        return;
    }
    if let Err(err) = write(&new_path, &rgb) {
        eprintln!("Cannot save comparison {}: {err}", new_path.display());
    }
    panic!("{} is out of date or missing. Run `just site-snapshots`, look at the image, and commit it.", path.display());
}

/// The date the pages open their date pickers on, so pictures do not change with the calendar.
pub fn today() -> CivilDate {
    CivilDate::new(2026, 12, 17).expect("a real date")
}

/// A harness running the whole page in a window of `size` points, in the theme `choice`
/// (an index into `content::THEME_CHOICES`) and opened at `section`.
pub fn site(size: Vec2, choice: usize, section: &str) -> Harness<'static, Option<SiteApp>> {
    let base = if choice == 2 {
        Tokens::light()
    } else {
        Tokens::dark()
    };
    let section = section.to_owned();
    let mut h = testing::builder(base)
        .with_size(size)
        .with_pixels_per_point(1.0)
        .build_ui_state(
            move |ui, app: &mut Option<SiteApp>| {
                let rect = ui.ctx().content_rect();
                let app = app.get_or_insert_with(|| {
                    SiteApp::new(
                        ui.ctx(),
                        Options {
                            section: section.clone(),
                            theme: choice,
                            reduced_motion: true,
                            high_contrast: false,
                            today: today(),
                        },
                    )
                });
                ui.scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| {
                    ui.set_clip_rect(rect);
                    app.show(ui);
                });
            },
            None,
        );
    h.run_steps(8);
    h
}

/// The window rectangle of a harness.
pub fn window(size: Vec2) -> Rect {
    Rect::from_min_size(egui::Pos2::ZERO, size)
}
