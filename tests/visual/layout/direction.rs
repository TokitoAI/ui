//! Headers and toolbars start at the inline start edge of the layout direction.
use egui::vec2;
use egui_kittest::kittest::Queryable;
use tokito_ui::{components::*, testing, theme};

const WIDTH: f32 = 360.0;
const DIRECTIONS: [theme::Direction; 2] = [theme::Direction::Ltr, theme::Direction::Rtl];

/// Asserts that `span` hugs the start edge of a `WIDTH` wide view: the left in LTR, the right in RTL.
fn assert_at_start(dir: theme::Direction, what: &str, span: (f32, f32)) {
    if dir == theme::Direction::Rtl {
        assert!(
            span.1 > WIDTH - 40.0 && span.0 > 0.0,
            "{what} starts at the right edge in RTL: {span:?}"
        );
    } else {
        assert!(
            span.0 < 40.0 && span.1 < WIDTH,
            "{what} starts at the left edge in LTR: {span:?}"
        );
    }
}

#[test]
fn tab_header_starts_at_the_inline_start_edge() {
    testing::steps(|case| {
        let t = case.tokens;
        for dir in DIRECTIONS {
            let mut h = testing::builder(t)
                .with_size(vec2(WIDTH, 90.0))
                .build_ui(move |ui| {
                    theme::set_direction(ui.ctx(), dir);
                    let _ =
                        TabHeader::new("Bill of materials")
                            .meta("7 lines")
                            .show(ui, &t, |ui| {
                                let _ = text_button(
                                    ui,
                                    &t,
                                    ButtonKind::Secondary,
                                    "Export",
                                    t.sizes.control_sm,
                                );
                            });
                });
            h.run_steps(3);
            let title = testing::text_span(&h, "Bill of materials");
            let meta = testing::text_span(&h, "7 lines");
            assert_at_start(dir, "the tab title", title);
            assert_at_start(dir, "the tab meta line", meta);
            let action = h.get_by_label("Export").rect();
            if dir == theme::Direction::Rtl {
                assert!(action.right() < title.0, "RTL action sits at the left edge");
                case.snapshot(&mut h, "layout/tab-header-rtl");
            } else {
                assert!(action.left() > title.1, "LTR action sits at the right edge");
            }
        }
    });
}

#[test]
fn page_header_with_actions_starts_at_the_inline_start_edge() {
    testing::steps(|case| {
        let t = case.tokens;
        for dir in DIRECTIONS {
            let mut h = testing::builder(t)
                .with_size(vec2(WIDTH, 100.0))
                .build_ui(move |ui| {
                    theme::set_direction(ui.ctx(), dir);
                    let _ = PageHeader::new("Design overview")
                        .subtitle("Every board in one place")
                        .show_with_actions(ui, &t, |ui| {
                            let _ = text_button(
                                ui,
                                &t,
                                ButtonKind::Secondary,
                                "Share",
                                t.sizes.control_sm,
                            );
                        });
                });
            h.run_steps(3);
            let title = testing::text_span(&h, "Design overview");
            let subtitle = testing::text_span(&h, "Every board in one place");
            assert_at_start(dir, "the page title", title);
            assert_at_start(dir, "the page subtitle", subtitle);
            let action = h.get_by_label("Share").rect();
            if dir == theme::Direction::Rtl {
                assert!(action.right() < title.0, "RTL action sits at the left edge");
                case.snapshot(&mut h, "layout/page-header-rtl");
            } else {
                assert!(action.left() > title.1, "LTR action sits at the right edge");
            }
        }
    });
}

#[test]
fn a_vertical_toolbar_lines_its_items_up_at_the_start_edge() {
    testing::steps(|case| {
        let t = case.tokens;
        for dir in DIRECTIONS {
            let mut h = testing::builder(t)
                .with_size(vec2(WIDTH, 160.0))
                .build_ui(move |ui| {
                    theme::set_direction(ui.ctx(), dir);
                    let _ = Toolbar::new(ui, "direction_tb")
                        .orientation(ToolbarOrientation::Vertical)
                        .accessible_label("Drawing tools")
                        .show(
                            ui,
                            &t,
                            |slot| {
                                for label in ["Select", "Place a wire"] {
                                    let _ = slot.add(|ui| {
                                        text_button(
                                            ui,
                                            &t,
                                            ButtonKind::Secondary,
                                            label,
                                            t.sizes.control_sm,
                                        )
                                    });
                                }
                            },
                            |_| {},
                        );
                });
            h.run_steps(3);
            let short = h.get_by_label("Select").rect();
            let long = h.get_by_label("Place a wire").rect();
            assert!(long.width() > short.width(), "the items differ in width");
            if dir == theme::Direction::Rtl {
                assert!(
                    (short.right() - long.right()).abs() < 1.0,
                    "RTL items share the right edge: {short:?} {long:?}"
                );
                case.snapshot(&mut h, "layout/toolbar-vertical-rtl");
            } else {
                assert!(
                    (short.left() - long.left()).abs() < 1.0,
                    "LTR items share the left edge: {short:?} {long:?}"
                );
            }
        }
    });
}
