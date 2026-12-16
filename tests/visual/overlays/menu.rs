use egui::Ui;
use egui_kittest::{kittest::Queryable, Harness};
use tokito_ui::menu::*;
use tokito_ui::testing::painted_text;
use tokito_ui::{components::*, testing, Tokens};
/// Open a menu the way a caller would on one frame, not on every frame:
/// `set_open` asks for a repaint, so calling it forever never settles.
fn open_once(ctx: &egui::Context, id: egui::Id) {
    if !is_open(ctx, id) {
        set_open(ctx, id, true);
    }
}

fn menu_harness(palette: Tokens) -> Harness<'static> {
    let t = palette;

    let mut h = testing::builder(palette)
        .with_size(egui::vec2(700.0, 420.0))
        .build_ui(move |ui| {
            // Match the app's item spacing, which made the old rows 42 pt apart.
            ui.spacing_mut().item_spacing.y = 10.0;
            let trigger = ui.button("open");
            open_once(ui.ctx(), egui::Id::unique("m"));
            popup_menu(&trigger, &t, "m", |ui| {
                menu_label(ui, &t, "Organization");
                menu_row(ui, &t, {
                    let mut options = MenuRow::default();
                    options.label = "Account";
                    options
                });
                menu_row(ui, &t, {
                    let mut options = MenuRow::default();
                    options.label = "Settings";
                    options.hint = "⌘,";
                    options
                });
                menu_separator(ui, &t);
                menu_row(ui, &t, {
                    let mut options = MenuRow::default();
                    options.label = "Sign out";
                    options
                });
            });
        });
    for _ in 0..4 {
        h.step();
    }
    h
}

/// R1 and R2: the menu is 256 pt (not egui's 600 pt default `Area`) and its
/// rows sit 30 pt apart, whatever the app's item spacing is.
#[test]
fn a_popup_menu_is_256_wide_with_30_pt_rows() {
    testing::steps(|case| {
        let palette = case.tokens;
        assert_eq!(palette.sizes.menu_width, 256.0);
        assert_eq!(palette.sizes.menu_row_height, 30.0);
        let mut h = menu_harness(palette);
        let account = h.get_by_label("Account").rect();
        let settings = h.get_by_label("Settings").rect();
        assert!(
            (account.width() - (case.tokens.sizes.menu_width - 10.0)).abs() < 0.6,
            "row is {} wide, menu is {}",
            account.width(),
            case.tokens.sizes.menu_width
        );
        assert!((account.height() - case.tokens.sizes.menu_row_height).abs() < 0.1);
        assert!(
            (settings.top() - account.top() - case.tokens.sizes.menu_row_height).abs() < 0.1,
            "rows are {} apart",
            settings.top() - account.top()
        );
        // A separator is 9 pt: 4 above the hairline, 1, 4 below.
        let sign_out = h.get_by_label("Sign out").rect();
        assert!((sign_out.top() - settings.bottom() - 9.0).abs() < 0.1);
        case.snapshot(&mut h, "overlays/a_popup_menu_is_256_wide_with_30_pt_rows");
    });
}

#[test]
fn a_menu_uses_theme_dimensions() {
    testing::steps(|case| {
        let mut t = case.tokens;
        t.sizes.menu_width = 312.0;
        t.sizes.menu_row_height = 42.0;
        let mut h = menu_harness(t);
        let account = h.get_by_label("Account").rect();
        let frame = 2.0 * (t.spacing.s1 + t.sizes.stroke);
        assert_eq!(account.width() + frame, 312.0);
        assert_eq!(account.height(), 42.0);
        case.snapshot(&mut h, "overlays/custom-menu-metrics");
    });
}

/// An org row is display-only: it neither clicks nor hovers.
#[test]
fn a_display_only_menu_row_does_not_click() {
    testing::steps(|case| {
        let palette = case.tokens;
        struct S {
            clicked: bool,
        }
        let t = palette;
        let mut h = testing::builder(palette).build_ui_state(
            move |ui: &mut Ui, s: &mut S| {
                s.clicked |= menu_row(ui, &t, {
                    let mut options = MenuRow::default();
                    options.label = "Personal";
                    options.interactive = false;
                    options
                })
                .clicked();
            },
            S { clicked: false },
        );
        h.run();
        case.snapshot(
            &mut h,
            "overlays/a_display_only_menu_row_does_not_click-1-rest",
        );
        h.get_by_label("Personal").click();
        h.run();
        assert!(!h.state().clicked);
        case.snapshot(&mut h, "overlays/a_display_only_menu_row_does_not_click");
    });
}

/// A menu grows for a row whose label needs more room (up to 420 pt) instead
/// of cutting it; past that cap the label is cut with "…" inside the menu.
#[test]
fn a_menu_grows_for_a_long_label_and_cuts_past_its_cap() {
    testing::steps(|case| {
        let palette = case.tokens;
        let t = palette;
        for (label, cut) in [
            ("Review selected footprint’s 3D model…", false),
            (
                "Sync from schematic · 12 not on BOM and a good deal more words that go on and on and on and on",
                true,
            ),
        ] {

            let mut h = testing::builder(palette)
                .with_size(egui::vec2(800.0, 300.0))
                .build_ui(move |ui| {

                    let trigger = ui.button("open");
                    open_once(ui.ctx(), egui::Id::unique("m"));
                    popup_menu(&trigger, &t, "m", |ui| {
                        menu_row(
                            ui,
                            &t,
                            {let mut options=MenuRow::default(); options.icon=Some(tokito_ui::icons::ph::TREE_STRUCTURE); options.label=label; options},
                        );
                    });
                });
            for _ in 0..8 {
                h.step();
            }
            let natural = {
                let text = painted_text(&h);
                let l = text.iter().find(|(s, ..)| s == label).expect("painted");
                l.2
            };
            let row = h.get_by_label(label).rect();
            // Icon 16 + gap 10 + padding 8 + 8, and the menu's 4 + 1 either side.
            let room = row.width() - 8.0 - 26.0 - 8.0;
            if cut {
                assert!(natural <= room + 0.5, "cut label {natural} in room {room}");
                assert!(row.width() <= 420.0 + 0.5, "{}", row.width());
            } else {
                assert!(row.width() > case.tokens.sizes.menu_width - 10.0, "the menu grew: {}", row.width());
                assert!(natural >= room - 0.5 && natural <= room + 0.5, "{natural} vs {room}");
            }
            case.snapshot(&mut h, &format!("overlays/menu-width-cut-{cut}"));
        }
    });
}

/// A `select` popup grows to its longest option instead of cutting it.
#[test]
fn a_select_popup_grows_for_a_long_option() {
    testing::steps(|case| {
        let palette = case.tokens;
        let t = palette;

        let long = "A very long export option name that is wider than the box";
        let mut h = testing::builder(palette)
            .with_size(egui::vec2(700.0, 300.0))
            .build_ui(move |ui| {
                open_once(ui.ctx(), egui::Id::unique("sel"));
                tokito_ui::components::select(ui, &t, "sel", "PDF", 160.0, |ui| {
                    tokito_ui::components::select_option(ui, &t, "PDF", true);
                    tokito_ui::components::select_option(ui, &t, long, false);
                });
            });
        for _ in 0..8 {
            h.step();
        }
        let row = h.get_by_label(long).rect();
        let text = painted_text(&h);
        let label = text.iter().find(|(s, ..)| s == long).expect("painted");
        // The row holds the whole label plus its padding, and not much more.
        assert!(
            row.width() >= label.2 + 16.0 - 0.5,
            "{row:?} vs {}",
            label.2
        );
        assert!(row.width() <= 420.0 + 0.5);
        assert!(
            row.width() > 170.0,
            "the popup grew past the 160 pt trigger"
        );
        case.snapshot(&mut h, "overlays/a_select_popup_grows_for_a_long_option");
    });
}

/// A checked row reports itself as selected to assistive tech.
#[test]
fn a_checked_menu_row_reports_selected() {
    testing::steps(|case| {
        let palette = case.tokens;
        let t = palette;

        let mut h = testing::builder(palette).build_ui(move |ui| {
            menu_row(ui, &t, {
                let mut options = MenuRow::default();
                options.label = "0.1 mm";
                options.checked = true;
                options
            });
        });
        for _ in 0..3 {
            h.step();
        }
        let node = h.get_by_label("0.1 mm");
        use egui_kittest::kittest::NodeT;
        let n = node.accesskit_node();
        assert!(
            n.is_selected() == Some(true) || n.toggled() == Some(egui::accesskit::Toggled::True),
            "{:?}",
            n.data()
        );
        case.snapshot(&mut h, "overlays/a_checked_menu_row_reports_selected");
    });
}

/// A label that had to be cut shows in full as a tooltip on hover.
#[test]
fn a_cut_menu_label_shows_in_full_on_hover() {
    testing::steps(|case| {
        let palette = case.tokens;
        let t = palette;

        let label = "Sync from schematic · 12 not on BOM and a good deal more words that go on and on and on and on";
        let mut h = testing::builder(palette)
            .with_size(egui::vec2(700.0, 300.0))
            .build_ui(move |ui| {
                ui.ctx()
                    .all_styles_mut(|s| s.interaction.tooltip_delay = 0.0);
                let trigger = ui.button("open");
                open_once(ui.ctx(), egui::Id::unique("m"));
                popup_menu(&trigger, &t, "m", |ui| {
                    menu_row(ui, &t, {
                        let mut options = MenuRow::default();
                        options.label = label;
                        options
                    });
                });
            });
        for _ in 0..4 {
            h.step();
        }
        let at = h.get_by_label(label).rect().center();
        h.hover_at(at);
        for _ in 0..6 {
            h.step();
        }
        let shown = painted_text(&h).iter().filter(|(s, ..)| s == label).count();
        assert!(shown >= 2, "the row and its tooltip: {shown}");
        case.snapshot(&mut h, "overlays/a_cut_menu_label_shows_in_full_on_hover");
    });
}

const LONG_FIT: &str = "Export the manufacturing package with BOM and CPL…";

const LONG_CUT: &str = "Sync from schematic · 12 not on BOM and a good deal more words that go on and on and on and on";

struct MenuSt {
    long: bool,
    open: bool,
}

/// A menu on a button at the left or right edge, whose first row's label and
/// open state the test drives.
fn driven_menu(
    palette: Tokens,
    right: bool,
    long: &'static str,
    short: &'static str,
) -> Harness<'static, MenuSt> {
    let t = palette;

    testing::builder(palette)
        .with_size(egui::vec2(900.0, 400.0))
        .with_max_steps(30)
        .build_ui_state(
            move |ui, s: &mut MenuSt| {
                let trigger = if right {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::TOP), |ui| {
                        ui.button("open")
                    })
                    .inner
                } else {
                    ui.button("open")
                };
                let id = egui::Id::unique("m");
                if s.open != is_open(ui.ctx(), id) {
                    set_open(ui.ctx(), id, s.open);
                }
                let label = if s.long { long } else { short };
                popup_menu(&trigger, &t, "m", |ui| {
                    menu_row(ui, &t, {
                        let mut options = MenuRow::default();
                        options.label = label;
                        options
                    });
                    menu_row(ui, &t, {
                        let mut options = MenuRow::default();
                        options.label = "Short";
                        options
                    });
                });
            },
            MenuSt {
                long: true,
                open: true,
            },
        )
}

/// A label past the cap is cut, and the page still comes to rest: the old
/// code asked for a repaint on every frame while a row was wider than its room.
#[test]
fn a_cut_label_in_a_popup_menu_settles() {
    testing::steps(|case| {
        let palette = case.tokens;
        let mut h = driven_menu(palette, false, LONG_CUT, "Export");
        assert!(h.try_run().is_ok(), "a cut label repaints forever");
        case.snapshot(&mut h, "overlays/a_cut_label_in_a_popup_menu_settles-1");
        let mut h = driven_menu(palette, false, LONG_FIT, "Export");
        assert!(h.try_run().is_ok());
        case.snapshot(&mut h, "overlays/a_cut_label_in_a_popup_menu_settles-2");
    });
}

#[test]
fn a_cut_label_in_a_select_settles() {
    testing::steps(|case| {
        let palette = case.tokens;
        let t = palette;

        let mut h = testing::builder(palette)
            .with_size(egui::vec2(900.0, 400.0))
            .with_max_steps(30)
            .build_ui(move |ui| {
                open_once(ui.ctx(), egui::Id::unique("sel"));
                tokito_ui::components::select(ui, &t, "sel", "PDF", 160.0, |ui| {
                    tokito_ui::components::select_option(ui, &t, "PDF", true);
                    tokito_ui::components::select_option(ui, &t, LONG_CUT, false);
                });
            });
        assert!(h.try_run().is_ok(), "a cut select option repaints forever");
        case.snapshot(&mut h, "overlays/a_cut_label_in_a_select_settles");
    });
}

/// A menu is as wide as its widest row now: once the long label is gone, a
/// reopened menu is back to its least width, not the last frame's.
#[test]
fn a_reopened_menu_shrinks_back() {
    testing::steps(|case| {
        let palette = case.tokens;
        let mut h = driven_menu(palette, false, LONG_FIT, "Export");
        for _ in 0..8 {
            h.step();
        }
        let grown = h.get_by_label("Short").rect().width();
        assert!(grown > case.tokens.sizes.menu_width, "{grown}");
        h.state_mut().open = false;
        for _ in 0..4 {
            h.step();
        }
        h.state_mut().long = false;
        h.state_mut().open = true;
        // Already on the first frame it is drawn: not last time's width.
        h.step();
        let first = h.get_by_label("Short").rect().width();
        assert!(
            first < case.tokens.sizes.menu_width,
            "first frame {first} wide with a short label"
        );
        assert!(h.try_run().is_ok());
        let w = h.get_by_label("Short").rect().width();
        assert!(
            w < case.tokens.sizes.menu_width,
            "stayed {w} wide after the long label went"
        );
        case.snapshot(&mut h, "overlays/a_reopened_menu_shrinks_back");
    });
}

/// A right-aligned menu reopened with a longer label stays on the trigger's
/// right edge at rest, and never shows a row wider than the room it was given.
#[test]
fn a_right_aligned_menu_reopened_longer_stays_aligned() {
    testing::steps(|case| {
        let palette = case.tokens;
        let mut h = driven_menu(palette, true, LONG_FIT, "Export");
        h.state_mut().long = false;
        assert!(h.try_run().is_ok());
        h.state_mut().open = false;
        for _ in 0..4 {
            h.step();
        }
        h.state_mut().long = true;
        h.state_mut().open = true;
        assert!(h.try_run().is_ok());
        let trigger = h.get_by_label("open").rect();
        let row = h.get_by_label("Short").rect();
        // The menu's right edge is the trigger's: 4 padding + 1 border past the row.
        assert!(
            (row.right() + 5.0 - trigger.right()).abs() < 1.0,
            "row {row:?} trigger {trigger:?}"
        );
        assert!(row.width() > case.tokens.sizes.menu_width);
        case.snapshot(
            &mut h,
            "overlays/a_right_aligned_menu_reopened_longer_stays_aligned",
        );
    });
}

/// A section label asks for its natural width too, so a long count has the
/// same padding as a row's label.
#[test]
fn a_long_menu_label_gets_equal_padding() {
    testing::steps(|case| {
        let palette = case.tokens;
        let t = palette;
        let label = "1400 parts without a 3D model";

        let mut h = testing::builder(palette)
            .with_size(egui::vec2(600.0, 400.0))
            .with_max_steps(30)
            .build_ui(move |ui| {
                let trigger = ui.button("open");
                open_once(ui.ctx(), egui::Id::unique("m"));
                tokito_ui::components::popup_menu_w(&trigger, &t, 150.0, "m", |ui| {
                    menu_label(ui, &t, label);
                    menu_row(ui, &t, {
                        let mut options = MenuRow::default();
                        options.label = "U1";
                        options.interactive = false;
                        options
                    });
                });
            });
        assert!(h.try_run().is_ok());
        let row = h.get_by_label("U1").rect();
        let text = painted_text(&h);
        let l = text.iter().find(|(s, ..)| s == label).unwrap();
        let right_gap = row.right() - (l.1.x + l.2);
        assert!((right_gap - 8.0).abs() < 1.0, "right gap {right_gap}");
        case.snapshot(&mut h, "overlays/a_long_menu_label_gets_equal_padding");
    });
}

fn opacity_of(h: &Harness<'_, MenuSt>, text: &str) -> f32 {
    fn walk(s: &egui::epaint::Shape, text: &str, out: &mut f32) {
        match s {
            egui::epaint::Shape::Vec(v) => v.iter().for_each(|s| walk(s, text, out)),
            egui::epaint::Shape::Text(t) if t.galley.text() == text => *out = t.opacity_factor,
            _ => {}
        }
    }
    let mut out = 0.0;
    for c in &h.output().shapes {
        walk(&c.shape, text, &mut out);
    }
    out
}

/// Every step's visible right-aligned menu: `(overhang past the trigger, label shown cut?)`.
fn trace_visible(h: &mut Harness<'_, MenuSt>, steps: usize) -> Vec<(f32, bool, f32)> {
    let trigger_r = h.get_by_label("open").rect().right();
    let mut out = Vec::new();
    for _ in 0..steps {
        h.step();
        if let Some(node) = h.query_by_label("Short") {
            let r = node.rect();
            if opacity_of(h, "Short") > 0.0 {
                // A menu drawn narrower than its long label is a cut label.
                let cut = painted_text(h)
                    .iter()
                    .find(|(s, ..)| s == LONG_FIT)
                    .is_some_and(|(_, _, w)| *w > r.width() - 16.0 + 0.5);
                out.push((r.right() + 5.0 - trigger_r, cut, r.width()));
            }
        }
    }
    out
}

/// A right-aligned menu reopened with a longer label: on EVERY frame anyone
/// sees, it is on the trigger's right edge and its label is whole. (egui places
/// a reopened popup from its stored narrow size, so the width change redoes the
/// pass instead of showing a frame at the old width.)
#[test]
fn every_visible_frame_of_a_reopened_right_aligned_menu_is_right() {
    testing::steps(|case| {
        let palette = case.tokens;
        let mut h = driven_menu(palette, true, LONG_FIT, "Export");
        h.state_mut().long = false;
        assert!(h.try_run().is_ok());
        h.state_mut().open = false;
        assert!(h.try_run().is_ok());
        h.state_mut().long = true;
        h.state_mut().open = true;
        let frames = trace_visible(&mut h, 6);
        assert!(!frames.is_empty());
        for (overhang, cut, w) in &frames {
            assert!(
                overhang.abs() < 1.0,
                "a visible frame sticks {overhang} past the trigger (row {w})"
            );
            assert!(!cut, "a visible frame shows the label cut (row {w})");
        }
        assert!(h.try_run().is_ok());
        case.snapshot(
            &mut h,
            "overlays/every_visible_frame_of_a_reopened_right_aligned_menu_is_right",
        );
    });
}

/// The first open, and a fast close-and-reopen within two passes, are right on
/// the first visible frame too.
#[test]
fn the_first_visible_frame_of_a_menu_is_right_even_on_a_fast_reopen() {
    testing::steps(|case| {
        let palette = case.tokens;
        let mut h = driven_menu(palette, true, LONG_FIT, "Export");
        let frames = trace_visible(&mut h, 6);
        for (overhang, cut, _) in &frames {
            assert!(overhang.abs() < 1.0 && !cut);
        }
        assert!(h.try_run().is_ok());
        h.set_size(egui::vec2(500.0, 400.0));
        assert!(h.try_run().is_ok());
        let row = h.get_by_label("Short").rect();
        assert!(row.right() <= 500.0, "{row:?}");
        // Close and reopen at once with a short label: no frame at the old width.
        h.state_mut().open = false;
        h.step();
        h.state_mut().long = false;
        h.state_mut().open = true;
        h.step();
        if let Some(n) = h.query_by_label("Short") {
            if opacity_of(&h, "Short") > 0.0 {
                assert!(
                    n.rect().width() < case.tokens.sizes.menu_width,
                    "stale width {}",
                    n.rect().width()
                );
            }
        }
        assert!(h.try_run().is_ok());
        case.snapshot(
            &mut h,
            "overlays/the_first_visible_frame_of_a_menu_is_right_even_on_a_fast_reopen",
        );
    });
}

/// One popup id opened from two triggers in one frame, and a label that
/// changes with every pass, both come to rest.
#[test]
fn a_shared_popup_id_and_an_oscillating_label_settle() {
    testing::steps(|case| {
        let palette = case.tokens;
        let t = palette;

        let mut h = testing::builder(palette)
            .with_size(egui::vec2(900.0, 400.0))
            .with_max_steps(30)
            .build_ui(move |ui| {
                let a = ui.button("a");
                let b = ui.button("b");
                open_once(ui.ctx(), egui::Id::unique("m"));
                popup_menu(&a, &t, "m", |ui| {
                    menu_row(ui, &t, {
                        let mut options = MenuRow::default();
                        options.label = LONG_FIT;
                        options
                    });
                });
                popup_menu(&b, &t, "m", |ui| {
                    menu_row(ui, &t, {
                        let mut options = MenuRow::default();
                        options.label = "Short";
                        options
                    });
                });
            });
        assert!(
            h.try_run().is_ok(),
            "one id from two triggers repaints forever"
        );

        case.snapshot(
            &mut h,
            "overlays/a_shared_popup_id_and_an_oscillating_label_settle-1",
        );
        let mut h = testing::builder(palette)
            .with_size(egui::vec2(900.0, 400.0))
            .with_max_steps(30)
            .build_ui(move |ui| {
                let a = ui.button("a");
                open_once(ui.ctx(), egui::Id::unique("m"));
                let odd = ui.ctx().cumulative_pass_nr() % 2 == 1;
                let label = if odd { LONG_FIT } else { "Short label" };
                popup_menu(&a, &t, "m", |ui| {
                    menu_row(ui, &t, {
                        let mut options = MenuRow::default();
                        options.label = label;
                        options
                    });
                });
            });
        assert!(
            h.try_run().is_ok(),
            "a label that changes every pass repaints forever"
        );
        case.snapshot(
            &mut h,
            "overlays/a_shared_popup_id_and_an_oscillating_label_settle-2",
        );
    });
}

/// A menu is no wider than the window: a `select` in a 330 pt window with a
/// long option stays on screen.
#[test]
fn a_select_in_a_narrow_window_stays_on_screen() {
    testing::steps(|case| {
        let palette = case.tokens;
        for win_w in [900.0_f32, 330.0] {
            let t = palette;

            let mut h = testing::builder(palette)
                .with_size(egui::vec2(win_w, 400.0))
                .with_max_steps(30)
                .build_ui(move |ui| {
                    open_once(ui.ctx(), egui::Id::unique("sel"));
                    tokito_ui::components::select(ui, &t, "sel", "No net", 180.0, |ui| {
                        tokito_ui::components::select_option(ui, &t, "No net", true);
                        tokito_ui::components::select_option(ui, &t, LONG_FIT, false);
                    });
                });
            assert!(h.try_run().is_ok());
            let row = h.get_by_label(LONG_FIT).rect();
            assert!(
                row.left() >= 0.0 && row.right() <= win_w,
                "win {win_w}: {row:?}"
            );
            case.snapshot(&mut h, &format!("overlays/select-window-{win_w}"));
        }
    });
}

fn select_harness(palette: Tokens, n: usize, checked: usize) -> Harness<'static> {
    let t = palette;

    testing::builder(palette)
        .with_size(egui::vec2(500.0, 900.0))
        .build_ui(move |ui| {
            open_once(ui.ctx(), egui::Id::unique("long"));
            tokito_ui::components::select(ui, &t, "long", "x", 200.0, |ui| {
                for i in 0..n {
                    tokito_ui::components::select_option(
                        ui,
                        &t,
                        &format!("Option {i}"),
                        i == checked,
                    );
                }
            });
        })
}

fn area_rect(h: &Harness<'_>) -> egui::Rect {
    egui::AreaState::load(&h.ctx, egui::Id::unique("long"))
        .expect("the popup is open")
        .rect()
}

/// A select with many options scrolls its popup instead of growing.
#[test]
fn a_long_select_is_capped_in_height() {
    testing::steps(|case| {
        let palette = case.tokens;
        let mut h = select_harness(palette, 40, 0);
        for _ in 0..5 {
            h.step();
        }
        let height = area_rect(&h).height();
        assert!(
            height < case.tokens.sizes.menu_scroll_height + 40.0,
            "the list is not capped: {height}"
        );
        case.snapshot(&mut h, "overlays/a_long_select_is_capped_in_height");
    });
}

/// A short select has no scrollbar: its popup is no wider than the same
/// options would make it, and narrower than a list that scrolls.
#[test]
fn a_short_select_has_no_scrollbar_gutter() {
    testing::steps(|case| {
        let palette = case.tokens;
        let mut short = select_harness(palette, 3, 0);
        let mut long = select_harness(palette, 40, 0);
        for _ in 0..6 {
            short.step();
            long.step();
        }
        let gap =
            |h: &Harness<'_>| area_rect(h).width() - h.get_by_label("Option 0").rect().width();
        let (s, l) = (gap(&short), gap(&long));
        assert!(
            s + 4.0 < l,
            "short gap {s} should be less than scrolling gap {l}"
        );
        assert!(s < 14.0, "short gap {s}");
        case.snapshot(
            &mut long,
            "overlays/a_short_select_has_no_scrollbar_gutter-2",
        );
        case.snapshot(
            &mut short,
            "overlays/a_short_select_has_no_scrollbar_gutter-1",
        );
    });
}

/// Opening a long select shows the checked option.
#[test]
fn a_long_select_opens_on_its_checked_option() {
    testing::steps(|case| {
        let palette = case.tokens;
        let mut h = select_harness(palette, 40, 30);
        for _ in 0..8 {
            h.step();
        }
        let area = area_rect(&h);
        let r = h.get_by_label("Option 30").rect();
        assert!(
            r.top() >= area.top() && r.bottom() <= area.bottom() + 1.0,
            "{r:?} not in {area:?}"
        );
        case.snapshot(&mut h, "overlays/a_long_select_opens_on_its_checked_option");
    });
}

/// Arrowing down through a long list keeps the focused row in view.
#[test]
fn keyboard_focus_scrolls_into_view() {
    testing::steps(|case| {
        let palette = case.tokens;
        let mut h = select_harness(palette, 40, 0);
        for _ in 0..4 {
            h.step();
        }
        h.get_by_role(egui::accesskit::Role::ComboBox).focus();
        for i in 1..=12 {
            h.key_press(egui::Key::ArrowDown);
            h.step();
            h.step();
            case.snapshot(&mut h, &format!("overlays/select-arrow-down-{i}"));
        }
        for _ in 0..4 {
            h.step();
        }
        let area = area_rect(&h);
        let r = h.get_by_label("Option 12").rect();
        assert!(
            r.top() >= area.top() && r.bottom() <= area.bottom() + 1.0,
            "{r:?} not in {area:?}"
        );
        case.snapshot(&mut h, "overlays/keyboard_focus_scrolls_into_view");
    });
}

fn two_selects(palette: Tokens, second: bool) -> Harness<'static> {
    let t = palette;

    testing::builder(palette)
        .with_size(egui::vec2(500.0, 900.0))
        .build_ui(move |ui| {
            open_once(ui.ctx(), egui::Id::unique("long"));
            tokito_ui::components::select(ui, &t, "long", "x", 200.0, |ui| {
                for i in 0..40 {
                    tokito_ui::components::select_option(ui, &t, &format!("Option {i}"), i == 30);
                }
            });
            if second {
                tokito_ui::components::select(ui, &t, "other", "y", 200.0, |ui| {
                    tokito_ui::components::select_option(ui, &t, "Z", true);
                });
            }
        })
}

/// With another select closed on the page, an open long select settles and
/// still scrolls with the wheel (the checked-option scroll runs once).
#[test]
fn an_open_select_settles_and_scrolls_beside_another_select() {
    testing::steps(|case| {
        let palette = case.tokens;
        let mut h = two_selects(palette, true);
        for _ in 0..6 {
            h.step();
        }
        h.try_run()
            .expect("a second select keeps the page repainting");
        let before = h.get_by_label("Option 30").rect().top();
        let area = egui::AreaState::load(&h.ctx, egui::Id::unique("long"))
            .unwrap()
            .rect();
        h.event(egui::Event::PointerMoved(area.center()));
        for _ in 0..3 {
            h.event(egui::Event::MouseWheel {
                source: egui::MouseWheelSource::Wheel,
                unit: egui::MouseWheelUnit::Point,
                delta: egui::vec2(0.0, -200.0),
                modifiers: Default::default(),
                phase: egui::TouchPhase::Move,
            });
            h.step();
        }
        for _ in 0..30 {
            h.step();
        }
        let after = h.get_by_label("Option 30").rect().top();
        assert!((after - before).abs() > 20.0, "{before} -> {after}");
        case.snapshot(
            &mut h,
            "overlays/an_open_select_settles_and_scrolls_beside_another_select",
        );
    });
}

/// Open a legacy `select` on the first frame only, as a user click would.
fn open_once(ctx: &egui::Context, id: egui::Id) {
    let key = id.with("opened-once");
    if ctx.data(|d| d.get_temp::<bool>(key)).is_none() {
        ctx.data_mut(|d| d.insert_temp(key, true));
        tokito_ui::components::overlays::set_open(ctx, id, true);
    }
}
