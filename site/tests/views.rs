//! The page at three widths in both themes, and what a reader can do with it.
mod common;

use egui::accesskit::Role;
use egui::{vec2, Vec2};
use egui_kittest::kittest::{NodeT, Queryable};
use std::path::PathBuf;
use tokito_ui::theme;
use tokito_ui::Tokens;
use tokito_ui_site::app::SiteApp;
use tokito_ui_site::catalog::BlockId;
use tokito_ui_site::content::{Content, FAMILIES, NAV};
use tokito_ui_site::host;
use tokito_ui_site::layout::{Layout, Measures, NAV_INLINE_FROM};

use common::site;

const PHONE: Vec2 = vec2(390.0, 844.0);
const TABLET: Vec2 = vec2(820.0, 1180.0);
const DESKTOP: Vec2 = vec2(1280.0, 800.0);

const DARK: usize = 1;
const LIGHT: usize = 2;

fn snapshot_path(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/snapshots/views")
        .join(format!("{name}.png"))
}

#[track_caller]
fn picture(name: &str, size: Vec2, choice: usize, section: &str) {
    let mut h = site(size, choice, section);
    h.run_steps(8);
    let image = h.render().expect("the harness renders");
    common::check(&snapshot_path(name), &image);
}

#[test]
fn filename_extension_hides_language_while_preserving_description() {
    use tokito_ui::testing;
    use tokito_ui_site::{layout::Cx, widgets::code_panel};

    let mut h = testing::builder(Tokens::dark())
        .with_size(DESKTOP)
        .build_ui(|ui| {
            let t = theme::tokens(ui.ctx());
            let cx = Cx::new(&t, DESKTOP.x);
            for (name, file, lang, source) in [
                ("Example", "main.rs", "rust", "fn main() {}"),
                ("Install", "Terminal", "sh", "cargo build"),
            ] {
                code_panel(ui, &cx, name, name, file, lang, source);
            }
        });
    h.run_steps(2);
    let code = h.get_by_role_and_label(Role::Code, "Example");
    assert_eq!(
        code.accesskit_node().description().as_deref(),
        Some("main.rs rust")
    );
    let text = testing::painted_text(&h);
    assert!(text.iter().any(|(label, _, _)| label == "main.rs"));
    assert!(!text.iter().any(|(label, _, _)| label == "rust"));
    assert!(text.iter().any(|(label, _, _)| label == "Terminal"));
    assert!(text.iter().any(|(label, _, _)| label == "sh"));
    assert_eq!(
        h.query_all_by_role_and_label(Role::Button, "Copy code")
            .count(),
        2
    );
}

#[test]
fn the_top_of_the_page_in_both_themes_at_three_widths() {
    for (theme_name, choice) in [("dark", DARK), ("light", LIGHT)] {
        picture(
            &format!("{theme_name}-phone-390x844-top"),
            PHONE,
            choice,
            "",
        );
        picture(
            &format!("{theme_name}-tablet-820x1180-top"),
            TABLET,
            choice,
            "",
        );
        picture(
            &format!("{theme_name}-desktop-1280x800-top"),
            DESKTOP,
            choice,
            "",
        );
    }
}

#[test]
fn the_components_and_accessibility_sections_in_both_themes() {
    for (theme_name, choice) in [("dark", DARK), ("light", LIGHT)] {
        for (device, size) in [("phone", PHONE), ("desktop", DESKTOP)] {
            for section in ["components", "accessibility"] {
                picture(
                    &format!("{theme_name}-{device}-{section}"),
                    size,
                    choice,
                    section,
                );
            }
        }
    }
}

fn top_of(h: &egui_kittest::Harness<'_, Option<SiteApp>>, role: Role, label: &str) -> f32 {
    h.get_by_role_and_label(role, label).rect().min.y
}

#[test]
fn a_nav_click_puts_its_section_at_the_top_of_the_window() {
    let content = Content::build();
    let titles = [
        content.components.heading.title,
        content.blocks.heading.title,
        content.theming.heading.title,
        content.accessibility.heading.title,
        content.faq_heading.title,
    ];
    for (item, title) in NAV.iter().zip(titles) {
        let mut h = site(DESKTOP, DARK, "");
        h.get_by_role_and_label(Role::Button, item.label).click();
        h.run_steps(12);
        let y = top_of(&h, Role::Heading, title);
        assert!(
            (64.0..=64.0 + 200.0).contains(&y),
            "{} puts its heading at y = {y}",
            item.label
        );
    }
}

#[test]
fn the_theme_select_changes_the_theme() {
    let mut h = site(DESKTOP, DARK, "");
    let before = theme::tokens(&h.ctx).base;
    h.get_by_label("Theme").click();
    h.run_steps(4);
    h.get_by_role_and_label(Role::ListBoxOption, "Light")
        .click();
    h.run_steps(6);
    assert_ne!(theme::tokens(&h.ctx).base, before);
    assert!(!theme::tokens(&h.ctx).colors.dark);
}

#[test]
fn a_phone_and_a_tablet_have_a_menu_button_and_a_desktop_has_the_links() {
    for size in [PHONE, TABLET] {
        let narrow = site(size, DARK, "");
        assert!(narrow.query_by_label("Open menu").is_some());
        for item in NAV {
            assert!(
                narrow
                    .query_by_role_and_label(Role::Button, item.label)
                    .is_none(),
                "{} is in the header at {}",
                item.label,
                size.x
            );
        }
    }
    let desktop = site(DESKTOP, DARK, "");
    assert!(desktop.query_by_label("Open menu").is_none());
    for item in NAV {
        assert!(
            desktop
                .query_by_role_and_label(Role::Button, item.label)
                .is_some(),
            "{} is missing from the desktop header",
            item.label
        );
    }
}

#[test]
fn the_phone_menu_goes_to_a_section() {
    let mut h = site(PHONE, DARK, "");
    h.get_by_label("Open menu").click();
    h.run_steps(6);
    h.get_by_role_and_label(Role::Button, "Components").click();
    h.run_steps(12);
    let title = Content::build().components.heading.title;
    assert!(top_of(&h, Role::Heading, title) < 200.0);
}

#[test]
fn the_components_section_has_six_tabs() {
    let h = site(DESKTOP, DARK, "components");
    assert_eq!(h.get_all_by_role(Role::Tab).count(), FAMILIES.len());
    assert_eq!(FAMILIES.len(), 6);
}

#[test]
fn every_family_opens_and_draws() {
    let mut h = site(DESKTOP, DARK, "components");
    for family in FAMILIES {
        h.get_by_role_and_label(Role::Tab, family.name).click();
        h.run_steps(6);
    }
}

#[test]
fn the_faq_has_one_item_per_question() {
    let h = site(DESKTOP, DARK, "faq");
    let questions = Content::build().faq;
    for q in &questions {
        assert!(
            h.query_by_label_contains(q.question).is_some(),
            "the FAQ lacks {:?}",
            q.question
        );
    }
}

#[test]
fn every_block_renders() {
    let mut h = site(DESKTOP, DARK, "blocks");
    for block in BlockId::ALL {
        h.get_by_role_and_label(Role::Button, block.title()).click();
        h.run_steps(4);
    }
}

#[test]
fn every_target_is_at_least_24_points_square() {
    for size in [PHONE, TABLET, DESKTOP] {
        for section in [
            "",
            "components",
            "blocks",
            "theming",
            "accessibility",
            "faq",
        ] {
            let h = site(size, DARK, section);
            // Links inside a sentence are exempt from the 24 point minimum (WCAG 2.5.8, inline),
            // so only controls are measured.
            for role in [Role::Button, Role::Tab, Role::CheckBox, Role::Switch] {
                for node in h.query_all_by_role(role) {
                    let r = node.rect();
                    let visible = r.intersects(egui::Rect::from_min_size(egui::Pos2::ZERO, size));
                    if visible && r.width() > 0.0 {
                        assert!(
                            r.width() >= 24.0 && r.height() >= 24.0,
                            "{:?} {:?} is {}x{} at {}",
                            role,
                            node.accesskit_node().label(),
                            r.width(),
                            r.height(),
                            size.x
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn the_text_version_link_is_there() {
    let h = site(DESKTOP, DARK, "");
    assert!(h.query_by_label("Text version").is_some());
}

#[test]
fn tab_runs_out_of_the_page_instead_of_getting_stuck() {
    let mut h = site(DESKTOP, DARK, "");
    let mut left = None;
    for _ in 0..400 {
        h.key_press(egui::Key::Tab);
        h.run_steps(2);
        left = host::take_left(&h.ctx);
        if left.is_some() {
            break;
        }
    }
    assert_eq!(left, Some(true), "Tab never left the page through the end");
}

#[test]
fn shift_tab_from_the_first_control_leaves_at_the_start() {
    let mut h = site(DESKTOP, DARK, "");
    h.key_press(egui::Key::Tab);
    h.run_steps(2);
    let mut left = None;
    for _ in 0..4 {
        h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::Tab);
        h.run_steps(2);
        left = host::take_left(&h.ctx);
        if left.is_some() {
            break;
        }
    }
    assert_eq!(
        left,
        Some(false),
        "Shift+Tab never left the page through the start"
    );
}

#[test]
fn no_width_leaves_the_header_without_links_or_a_menu_button() {
    let tokens = Tokens::dark();
    let mut widths: Vec<f32> = (0..=32).map(|i| 320.0 + 40.0 * i as f32).collect();
    // The widths either side of each breakpoint and of the point where the links start.
    widths.extend([
        319.0,
        639.0,
        640.0,
        1023.0,
        1024.0,
        NAV_INLINE_FROM - 1.0,
        NAV_INLINE_FROM,
    ]);
    for width in widths {
        let h = site(vec2(width, 800.0), DARK, "");
        let links = NAV.iter().all(|item| {
            h.query_by_role_and_label(Role::Button, item.label)
                .is_some()
        });
        let menu = h.query_by_label("Open menu").is_some();
        assert!(links || menu, "the header has neither at {width} points");
        assert!(!(links && menu), "the header has both at {width} points");
        if links {
            let layout = Layout::new(&tokens, width);
            let wanted = Measures::new(&tokens, &layout).select;
            let select = h.get_by_label("Theme").rect().width();
            assert!(
                select >= wanted - 0.5,
                "the theme select is {select} points wide at {width}, it needs {wanted}"
            );
        }
    }
}

#[test]
fn the_menu_holds_the_text_version_and_the_repository() {
    let mut h = site(TABLET, DARK, "");
    h.get_by_label("Open menu").click();
    h.run_steps(6);
    for label in ["Text version", "GitHub"] {
        assert!(
            h.query_by_role_and_label(Role::Button, label).is_some(),
            "the menu lacks {label}"
        );
    }
}

#[test]
fn tab_reaches_a_toast_before_it_leaves_the_page() {
    let mut h = site(DESKTOP, DARK, "components");
    // A toast closes after a few seconds, so show it once the reader has tabbed to the last
    // question, a few stops short of the end of the page.
    let last = Content::build()
        .faq
        .last()
        .expect("a last question")
        .question;
    h.get_by_label(last).focus();
    h.run_steps(6);
    h.state_mut()
        .as_mut()
        .expect("the app")
        .page
        .toasts
        .push_info("Saved");
    h.run_steps(2);
    // The pointer over a toast holds it open while the keys run.
    h.get_all_by_label("Dismiss notification")
        .next()
        .expect("the toast")
        .hover();
    h.run_steps(2);
    for _ in 0..40 {
        h.key_press(egui::Key::Tab);
        h.run_steps(2);
        if h.query_all_by_label("Dismiss notification")
            .any(|n| n.accesskit_node().is_focused())
        {
            return;
        }
        assert_eq!(
            host::take_left(&h.ctx),
            None,
            "Tab left the page before it reached the toast"
        );
    }
    panic!("Tab never reached the toast");
}

#[test]
fn tab_stays_in_the_menu_while_it_is_open() {
    let mut h = site(PHONE, DARK, "");
    h.get_by_label("Open menu").click();
    h.run_steps(6);
    for _ in 0..12 {
        h.key_press(egui::Key::Tab);
        h.run_steps(2);
        assert_eq!(
            host::take_left(&h.ctx),
            None,
            "Tab left through the open menu"
        );
    }
    assert!(h.ctx.memory(|m| m.focused()).is_some());
}

#[test]
fn dashboard_scrolls_horizontally_only_on_narrow_screens() {
    for (width, narrow) in [(1280.0, false), (1024.0, true)] {
        let mut h = site(vec2(width, 1800.0), DARK, "");
        h.run_steps(6);
        let top = h
            .get_by_role_and_label(Role::Label, "Dashboard")
            .rect()
            .top();
        let bottom = top + BlockId::Dashboard.size()[1] + 60.0;
        let bars: Vec<_> = h
            .query_all_by_role(Role::ScrollBar)
            .map(|node| node.rect())
            .filter(|r| r.width() > r.height() && r.center().y > top && r.center().y < bottom)
            .collect();
        assert_eq!(!bars.is_empty(), narrow, "{width}: {bars:?}");
    }
}
