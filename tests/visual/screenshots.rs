//! The images in docs/images, rendered from the real widgets. `just screenshots` rewrites them.
use super::catalog::{self, BlockId};
use super::Run;
use egui::accesskit::Role;
use egui::{Key, Modifiers};
use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;
use image::{
    codecs::png::{CompressionType, FilterType, PngEncoder},
    ImageEncoder, RgbImage, RgbaImage,
};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use tokito_ui::components::{self as c, CalendarSelection, CivilDate};
use tokito_ui::{icons, testing, Tokens};

const DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/docs/images");

fn updating() -> bool {
    matches!(
        std::env::var("UPDATE_SNAPSHOTS").as_deref(),
        Ok("1" | "true" | "yes" | "on" | "force")
    )
}

fn write(path: &Path, rgb: &RgbImage) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let file = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    PngEncoder::new_with_quality(file, CompressionType::Best, FilterType::Adaptive)
        .write_image(
            rgb.as_raw(),
            rgb.width(),
            rgb.height(),
            image::ExtendedColorType::Rgb8,
        )
        .unwrap();
}

/// Fails when the committed image differs by one pixel. With `UPDATE_SNAPSHOTS` it rewrites the image.
#[track_caller]
fn check(name: &str, rgba: &RgbaImage) {
    assert!(
        rgba.pixels().all(|p| p[3] == 255),
        "docs/images/{name}.png must be opaque"
    );
    let rgb: RgbImage = image::DynamicImage::ImageRgba8(rgba.clone()).to_rgb8();
    let path = Path::new(DIR).join(format!("{name}.png"));
    let new_path = Path::new(DIR).join(format!("{name}.new.png"));
    let _ = std::fs::remove_file(&new_path);
    let same = image::open(&path)
        .ok()
        .map(|i| i.to_rgb8())
        .is_some_and(|old| old.dimensions() == rgb.dimensions() && old.as_raw() == rgb.as_raw());
    if same {
        return;
    }
    if updating() {
        write(&path, &rgb);
        println!("Updated {}", path.display());
        return;
    }
    write(&new_path, &rgb);
    panic!("docs/images/{name}.png is out of date or missing. Run `just screenshots`, look at the image, and commit it.");
}

/// Dark, then light, with motion reduced as `testing::steps` does.
fn presets() -> [(&'static str, Tokens); 2] {
    let mut dark = Tokens::dark();
    let mut light = Tokens::light();
    dark.motion.reduced = true;
    light.motion.reduced = true;
    [("dark", dark), ("light", light)]
}

/// The window's background, painted first so that no pixel of the picture is transparent.
fn fill(ui: &egui::Ui, t: &Tokens) {
    ui.painter()
        .rect_filled(ui.ctx().content_rect(), 0.0, t.colors.background);
}

fn picture<S>(h: &mut Harness<'_, S>) -> RgbaImage {
    h.render().expect("the harness renders")
}

type Show<S, A> = fn(&mut egui::Ui, &Tokens, &mut S) -> Option<A>;

/// A harness at the block's own size on an opaque background.
fn page<'a, S: Default + 'a, A: 'a>(
    t: Tokens,
    id: BlockId,
    ppp: f32,
    show: Show<S, A>,
) -> Harness<'a, Run<S, A>> {
    page_sized(t, id.size(), ppp, show)
}

/// The same, in a window of any size.
fn page_sized<'a, S: Default + 'a, A: 'a>(
    t: Tokens,
    size: impl Into<egui::Vec2>,
    ppp: f32,
    show: Show<S, A>,
) -> Harness<'a, Run<S, A>> {
    testing::builder(t)
        .with_size(size)
        .with_pixels_per_point(ppp)
        .build_ui_state(
            move |ui, run: &mut Run<S, A>| {
                fill(ui, &t);
                if let Some(action) = show(ui, &t, &mut run.state) {
                    run.actions.push(action);
                }
            },
            Run {
                state: S::default(),
                actions: Vec::new(),
            },
        )
}

fn open<S, A>(h: &mut Harness<'_, Run<S, A>>, steps: u32) -> RgbaImage {
    h.run_steps(steps as usize);
    picture(h)
}

/// Trim only the unused rows below a block. Keep the original viewport for layout
/// and preserve full-height surfaces such as the inspector sheet.
fn trim_bottom(mut image: RgbaImage, margin: u32) -> RgbaImage {
    let background = *image.get_pixel(0, 0);
    let last = image
        .rows()
        .rev()
        .position(|mut row| row.any(|p| *p != background));
    let blank = last.expect("the block must paint visible content") as u32;
    let height = image.height() - blank.saturating_sub(margin);
    if height == image.height() {
        return image;
    }
    let width = image.width();
    image::imageops::crop(&mut image, 0, 0, width, height).to_image()
}

#[test]
fn docs_crop_keeps_the_last_row_and_frame_margin() {
    let mut image = RgbaImage::new(10, 20);
    image.put_pixel(9, 5, image::Rgba([255; 4]));
    let cropped = trim_bottom(image, 3);
    assert_eq!(cropped.dimensions(), (10, 9));
    assert_eq!(cropped.get_pixel(9, 5).0, [255; 4]);
    assert_eq!(trim_bottom(cropped.clone(), 3), cropped);
}

/// A block in the state its docs show.
fn block(t: Tokens, id: BlockId, ppp: f32) -> RgbaImage {
    use catalog::*;
    match id {
        BlockId::AppShell => {
            let mut h = page(t, id, ppp, app_shell::show);
            h.run_steps(3);
            h.get_by_label("Toggle sidebar").click();
            open(&mut h, 3)
        }
        BlockId::Dashboard => open(&mut page(t, id, ppp, dashboard::show), 3),
        BlockId::Settings => open(&mut page(t, id, ppp, settings::show), 3),
        BlockId::CommandPalette => {
            let mut h = page_sized(t, [960.0, 480.0], ppp, command_palette::show);
            h.run_steps(3);
            h.key_press_modifiers(Modifiers::COMMAND, Key::K);
            h.run_steps(4);
            h.event(egui::Event::Text("export".to_owned()));
            open(&mut h, 8)
        }
        BlockId::InspectorSheet => {
            let mut h = page(t, id, ppp, inspector_sheet::show);
            h.run_steps(3);
            h.get_by_label("L1 · 10 µH").click();
            open(&mut h, 8)
        }
        BlockId::DataWorkspace => open(&mut page(t, id, ppp, data_workspace::show), 3),
        BlockId::DualPane => open(&mut page(t, id, ppp, dual_pane::show), 3),
        BlockId::FileTree => {
            let mut h = page(t, id, ppp, file_tree::show);
            h.run_steps(3);
            h.get_by_role(Role::Tree).focus();
            for key in [Key::ArrowRight, Key::ArrowDown, Key::Enter] {
                h.run_steps(2);
                h.key_press(key);
            }
            open(&mut h, 3)
        }
        BlockId::ChartsDashboard => open(&mut page(t, id, ppp, charts_dashboard::show), 3),
        BlockId::DateRangeFilter => {
            let mut h = page(t, id, ppp, date_range_filter::show);
            h.run_steps(4);
            h.get_by_role_and_label(Role::Button, "Order date, Dec 10 – Dec 16, 2026")
                .focus();
            h.run_steps(2);
            h.key_press(Key::Enter);
            open(&mut h, 8)
        }
        BlockId::SignInDialog => {
            let mut h = page(t, id, ppp, sign_in_dialog::show);
            h.run_steps(8);
            h.get_by_label("Sign in to Workbench").click();
            open(&mut h, 4)
        }
        BlockId::EmptyStates => open(&mut page(t, id, ppp, empty_states::show), 3),
    }
}

fn card(ui: &mut egui::Ui, t: &Tokens, family: &str, content: impl FnOnce(&mut egui::Ui)) {
    let _ = c::Card::new()
        .accessible_name(family)
        .show(ui, t, |ui, slots| {
            let _ = slots.header_simple(ui, family, None, |_| {});
            slots.content(ui, content);
        });
}

fn actions(ui: &mut egui::Ui, t: &Tokens) {
    ui.horizontal(|ui| {
        let _ = c::Button::new("Save").show(ui, t);
        let _ = c::Button::new("Cancel")
            .variant(c::ActionVariant::Outline)
            .show(ui, t);
        let _ = c::Button::new("Delete")
            .variant(c::ActionVariant::Destructive)
            .show(ui, t);
    });
    ui.horizontal(|ui| {
        c::badge(ui, t, "3 designs");
        let _ = c::kbd_row(ui, t, &["Ctrl", "K"]);
        c::spinner(ui, t, t.sizes.icon_lg);
    });
    let members = ["Jane Lee", "Avery Diaz", "Sam Park", "Flo Kapoor"].map(c::AvatarMember::new);
    let _ = c::avatar_group(ui, t, "Collaborators", &members, 3, t.sizes.control_md);
    let _ = c::Progress::determinate(0.6).label("Upload").show(ui, t);
}

fn forms(ui: &mut egui::Ui, t: &Tokens) {
    let mut name = "Arduino shield".to_owned();
    let control = c::Control::new(ui.scope_id().with("name"), "Project name");
    c::field(ui, t, c::FieldOptions::new(control), |ui, control| {
        c::input(ui, t, c::InputOptions::new(control), &mut name)
    });
    let _ = c::checkbox(ui, t, &mut true, "Include drafts", None);
    let _ = c::toggle(ui, t, &mut true, "Email me");
    let mut period = 1;
    let _ = c::segmented(
        ui,
        t,
        "Period",
        &["Day", "Week", "Month"],
        &mut period,
        ui.available_width(),
    );
}

fn overlays(ui: &mut egui::Ui, t: &Tokens) {
    let day = CivilDate::new(2026, 3, 12).unwrap();
    let mut selected = Some(day);
    let mut shown = CivilDate::new(2026, 3, 1).unwrap();
    let _ = c::Calendar::new(
        "docs_calendar",
        CalendarSelection::Single(&mut selected),
        day,
    )
    .month(&mut shown)
    .show(ui, t);
    let mut revision = Some("c");
    let _ = c::Select::new("docs_revision", &mut revision)
        .label("Revision")
        .show(ui, t, |s| {
            s.option("a", "Rev A");
            s.option("b", "Rev B");
            s.option("c", "Rev C");
        });
}

fn layout(ui: &mut egui::Ui, t: &Tokens) {
    let tabs = [
        c::TabDef::new("overview", "Overview"),
        c::TabDef::new("parts", "Parts"),
        c::TabDef::new("history", "History"),
    ];
    let mut active = "overview".to_owned();
    let _ = c::Tabs::new(ui, "docs_tabs").show(ui, t, &tabs, &mut active, |_, _| {});
    let crumbs = [
        c::BreadcrumbItem::new("Projects"),
        c::BreadcrumbItem::new("Shield"),
        c::BreadcrumbItem::new("Schematic"),
    ];
    let _ = c::Breadcrumb::new(ui, "docs_crumbs").show(ui, t, &crumbs);
    let mut page = 2;
    let _ = c::Pagination::new(ui, "docs_pages").show(ui, t, &mut page, 3);
}

fn data(ui: &mut egui::Ui, t: &Tokens) {
    ui.horizontal(|ui| {
        let width = (ui.available_width() - ui.spacing().item_spacing.x) / 2.0;
        c::stat_tile(ui, t, "Parts", "131", false, width, false);
        c::stat_tile(ui, t, "Open issues", "4", false, width, false);
    });
    let labels = ["Res", "Caps", "ICs", "Conn", "PCB"];
    let categories: Vec<_> = labels
        .iter()
        .map(|label| c::ChartDatum::new(egui::Id::unique(("docs-datum", *label)), label))
        .collect();
    let values = [96.0, 64.0, 31.0, 22.0, 15.0].map(Some);
    let series = [c::ChartSeries::new(
        egui::Id::unique("docs-parts"),
        "Parts",
        &values,
    )];
    let mut state = c::ChartState::default();
    let _ = c::chart(
        ui,
        t,
        "docs_chart",
        &categories,
        &series,
        &mut state,
        c::ChartOptions::new(
            c::ChartKind::Bar,
            "Parts by category",
            "Resistors are the largest group with 96 parts",
        )
        .size(c::ChartSize::Compact),
    );
}

fn feedback(ui: &mut egui::Ui, t: &Tokens) {
    let _ = c::alert(
        ui,
        t,
        "docs_alert",
        c::Alert::new("Autosave is on.")
            .title("Heads up")
            .icon(icons::ph::INFO),
    );
    c::banner(
        ui,
        t,
        c::BannerKind::Warning,
        icons::ph::WARNING,
        "End-of-life parts",
        "2 parts are end of life.",
    );
    let _ = c::status_card(
        ui,
        t,
        c::BannerKind::Success,
        icons::ph::CHECK_CIRCLE,
        "Build passed",
        None,
        |ui| ui.label("All checks finished."),
    );
}

/// A card for each family of components, stacked in three columns.
fn overview(ui: &mut egui::Ui, t: &Tokens) {
    fill(ui, t);
    egui::Frame::new()
        .inner_margin(t.spacing.s6)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing = egui::vec2(t.spacing.s4, t.spacing.s4);
            ui.columns(3, |cols| {
                card(&mut cols[0], t, "Data", |ui| data(ui, t));
                card(&mut cols[0], t, "Actions", |ui| actions(ui, t));
                card(&mut cols[1], t, "Forms", |ui| forms(ui, t));
                card(&mut cols[1], t, "Feedback", |ui| feedback(ui, t));
                card(&mut cols[2], t, "Overlays", |ui| overlays(ui, t));
                card(&mut cols[2], t, "Layout", |ui| layout(ui, t));
            });
        });
}

/// One small panel in the preset `t`.
fn sample(ui: &mut egui::Ui, t: &Tokens, preset: &str) {
    fill(ui, t);
    egui::Frame::new()
        .inner_margin(t.spacing.s4)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            c::section_header(ui, t, preset, None);
            let _ = c::toggle(ui, t, &mut true, "Email me");
            let _ = c::checkbox(ui, t, &mut true, "Include drafts", None);
            ui.horizontal(|ui| {
                let _ = c::Button::new("Save").show(ui, t);
                let _ = c::Button::new("Cancel")
                    .variant(c::ActionVariant::Outline)
                    .show(ui, t);
            });
            c::badge(ui, t, "3 designs");
        });
}

/// The four presets side by side. A preset is context-wide in egui, so each one gets its own frame.
fn themes() -> RgbaImage {
    const PANEL: [f32; 2] = [300.0, 220.0];
    let panels = [
        ("Dark", Tokens::dark()),
        ("Light", Tokens::light()),
        ("High-contrast dark", Tokens::high_contrast_dark()),
        ("High-contrast light", Tokens::high_contrast_light()),
    ];
    let mut strip = RgbaImage::new(PANEL[0] as u32 * panels.len() as u32, PANEL[1] as u32);
    for (i, (name, mut t)) in panels.into_iter().enumerate() {
        t.motion.reduced = true;
        let mut h = testing::builder(t)
            .with_size(PANEL)
            .build_ui(move |ui| sample(ui, &t, name));
        h.run_steps(3);
        image::imageops::replace(&mut strip, &picture(&mut h), i as i64 * PANEL[0] as i64, 0);
    }
    strip
}

fn image_files(dir: &Path, found: &mut BTreeSet<String>, root: &Path) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<PathBuf> = entries.map(|e| e.unwrap().path()).collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            image_files(&path, found, root);
        } else if path.to_string_lossy().ends_with(".new.png") {
            continue;
        } else {
            let name = path.strip_prefix(root).unwrap();
            let name = if path.extension().is_some_and(|e| e == "png") {
                name.with_extension("")
            } else {
                name.to_path_buf()
            };
            found.insert(name.to_string_lossy().replace('\\', "/"));
        }
    }
}

#[test]
fn docs_images_are_current() {
    let mut rendered = BTreeSet::new();
    let mut record = |name: String, image: RgbaImage| {
        check(&name, &image);
        assert!(rendered.insert(name.clone()), "{name} rendered twice");
    };
    for (theme, t) in presets() {
        record(format!("hero-{theme}"), block(t, BlockId::Dashboard, 2.0));
        let mut harness = testing::builder(t)
            .with_size([1080.0, 730.0])
            .build_ui(move |ui| overview(ui, &t));
        harness.run_steps(3);
        record(format!("components-{theme}"), picture(&mut harness));
        for id in BlockId::ALL {
            let margin = (t.spacing.s4 + t.spacing.s2).round() as u32;
            record(
                format!("blocks/{}-{theme}", id.slug()),
                trim_bottom(block(t, id, 1.0), margin),
            );
        }
    }
    record("themes".to_owned(), themes());

    let mut on_disk = BTreeSet::new();
    image_files(Path::new(DIR), &mut on_disk, Path::new(DIR));
    assert_eq!(
        on_disk, rendered,
        "docs/images must hold exactly the rendered images: delete any other file or run `just screenshots`"
    );
}
