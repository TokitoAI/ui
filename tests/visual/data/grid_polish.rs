//! Geometry regressions for the grid, table, stat tile, code header and skeleton polish
//! (V61–V67, V83–V88). Each asserts a measured edge or centre, never a pixel diff.
use egui::{pos2, vec2, Id, Key, Modifiers, Rect, Role};
use egui_kittest::kittest::Queryable;
use std::num::NonZeroUsize;
use tokito_ui::{components::*, focus, testing, theme, Tokens};

struct Page {
    grid: GridState,
    bounds: Rect,
    text: String,
}

fn grid_harness(
    t: Tokens,
    rtl: bool,
    size: [f32; 2],
    multiple: bool,
) -> egui_kittest::Harness<'static, Page> {
    let keys: Vec<Id> = (0..40).map(Id::unique).collect();
    let sizes = [
        NonZeroUsize::new(5).unwrap(),
        NonZeroUsize::new(10).unwrap(),
    ];
    let mut grid = GridState::default();
    grid.page_size = NonZeroUsize::new(5);
    testing::builder(t).with_size(size).build_ui_state(
        move |ui, s: &mut Page| {
            if rtl {
                theme::set_direction(ui.ctx(), theme::Direction::Rtl);
            }
            s.bounds = ui.max_rect();
            let cols = [
                GridColumn::new(
                    Id::unique("n"),
                    DataColumn::new("Name", ColumnWidth::Flex(100.0)),
                ),
                GridColumn::new(
                    Id::unique("v"),
                    DataColumn::numeric("Count", ColumnWidth::Flex(100.0)),
                ),
            ];
            let editor = Id::unique("part-editor");
            let target = move |i, c| (i == 0 && c == 0).then_some(editor);
            let mut opts = GridOptions::new("Stock", &keys, 1)
                .page_sizes(&sizes)
                .focus_target(&target)
                .compare(&|_, a, b| a.cmp(&b))
                .footer(t.sizes.control_md, |ui| {
                    ui.label("Total inventory");
                });
            if multiple {
                opts = opts.selection(DataSelection::Multiple);
            }
            let text = &mut s.text;
            let _ = data_grid(ui, &t, "stock", &cols, &mut s.grid, opts, |ui, i, c| {
                if i == 0 && c == 0 {
                    text_input(
                        ui,
                        &t,
                        "part-editor",
                        text,
                        "Part name",
                        ui.available_width(),
                    );
                } else if c == 0 {
                    ui.label(format!("R{i}"));
                } else {
                    ui.label(i.to_string());
                }
            });
        },
        Page {
            grid,
            bounds: Rect::NOTHING,
            text: String::from("Capacitor"),
        },
    )
}

fn hlines(h: &egui_kittest::Harness<'_, Page>, within: Rect) -> Vec<f32> {
    let mut ys = Vec::new();
    testing::visit_shapes(h.output(), |shape| {
        if let egui::Shape::LineSegment { points, .. } = shape {
            if (points[0].y - points[1].y).abs() < 0.01
                && within.contains(pos2(points[0].x.min(points[1].x) + 1.0, points[0].y))
            {
                ys.push(points[0].y);
            }
        }
    });
    ys.sort_by(f32::total_cmp);
    ys.dedup_by(|a, b| (*a - *b).abs() < 0.01);
    ys
}

/// V61: the pager's status text centres on its buttons, and the row starts at
/// the container's start edge in both directions.
#[test]
fn pager_labels_centre_on_the_buttons_and_mirror() {
    for t in [Tokens::dark(), Tokens::light()] {
        for rtl in [false, true] {
            let mut h = grid_harness(t, rtl, [620.0, 420.0], false);
            h.run_steps(3);
            let button = h.get_by_label("Next").rect();
            let ink = h.get_by_label("1 / 8").rect();
            assert!(
                (ink.center().y - button.center().y).abs() <= 0.5,
                "rtl={rtl}: label centre {} vs button centre {}",
                ink.center().y,
                button.center().y
            );
            let (left, right) = testing::text_span(&h, "0 selected · 40 results");
            let bounds = h.state().bounds;
            if rtl {
                assert!(
                    (right - bounds.right()).abs() <= 0.5,
                    "{right} vs {}",
                    bounds.right()
                );
            } else {
                assert!(
                    (left - bounds.left()).abs() <= 0.5,
                    "{left} vs {}",
                    bounds.left()
                );
            }
        }
    }
}

/// V62: "Select page" stays on the start edge in RTL.
#[test]
fn select_page_follows_the_reading_direction() {
    for t in [Tokens::dark(), Tokens::light()] {
        let mut h = grid_harness(t, true, [620.0, 420.0], true);
        h.run_steps(3);
        let boxed = h.get_by_label("Select page").rect();
        let bounds = h.state().bounds;
        assert!(
            bounds.right() - boxed.right() <= t.spacing.s2,
            "the checkbox ends at {} but the toolbar ends at {}",
            boxed.right(),
            bounds.right()
        );
    }
}

/// V63 and V64: the cell ring surrounds the padded cell, a header ring stays off the frame,
/// and the cell ring steps aside while the editor is open.
#[test]
fn cell_and_header_rings_stay_in_their_cells() {
    for t in [Tokens::dark(), Tokens::light()] {
        let mut h = grid_harness(t, false, [620.0, 420.0], false);
        h.run_steps(3);
        h.get_by_role(Role::Grid).focus();
        h.run_steps(2);
        let bounds = h.state().bounds;
        let rings = testing::ring_rects(&h);
        assert_eq!(rings.len(), 1, "one cell ring: {rings:?}");
        let ring = rings[0].0;
        let cell_text = h.get_by_role_and_label(Role::TextInput, "Part name").rect();
        let inner = ring.shrink(t.sizes.ring_width);
        assert!(
            inner.left() <= cell_text.left() - t.sizes.ring_offset,
            "ring inner edge {} hugs the cell content at {}",
            inner.left(),
            cell_text.left()
        );
        assert!(
            ring.left() >= bounds.left() + t.sizes.stroke
                && ring.right() <= bounds.right() - t.sizes.stroke,
            "ring {ring:?} leaves the grid {bounds:?}"
        );

        h.key_press(Key::ArrowUp);
        h.run_steps(2);
        let rings = testing::ring_rects(&h);
        assert_eq!(rings.len(), 1, "one header ring: {rings:?}");
        let frame = Rect::from_x_y_ranges(
            bounds.shrink(t.sizes.stroke).x_range(),
            rings[0].0.y_range(),
        );
        assert!(
            frame.contains_rect(rings[0].0),
            "the header ring {:?} lies on the frame {frame:?}",
            rings[0].0
        );

        h.key_press(Key::ArrowDown);
        h.run_steps(2);
        h.key_press(Key::F2);
        h.run_steps(3);
        let rings = testing::ring_rects(&h);
        assert_eq!(
            rings.len(),
            1,
            "only the editor rings while editing: {rings:?}"
        );
    }
}

/// V65: the Columns menu is the library dropdown, a gap below its button.
#[test]
fn columns_menu_is_a_library_dropdown() {
    for t in [Tokens::dark(), Tokens::light()] {
        let mut h = grid_harness(t, false, [620.0, 420.0], false);
        h.run_steps(3);
        let button = h.get_by_label("Columns").rect();
        h.get_by_label("Columns").click();
        h.run_steps(4);
        let menu = h.get_by_role(Role::Menu).rect();
        assert!(
            menu.top() - button.bottom() >= t.spacing.s1 + focus::reach(&t) - 0.5,
            "the menu starts {} below its button",
            menu.top() - button.bottom()
        );
        let mut popover = false;
        testing::visit_shapes(h.output(), |shape| {
            if let egui::Shape::Rect(r) = shape {
                popover |= r.fill == t.colors.popover && r.rect.width() >= menu.width() - 1.0;
            }
        });
        assert!(popover, "the menu frame uses the popover fill");
    }
}

/// V66 and V67: no doubled rules under the header or above the footer after scrolling, and the
/// footer text lines up with the first cell.
#[test]
fn rules_do_not_double_and_the_footer_aligns() {
    for t in [Tokens::dark(), Tokens::light()] {
        let mut h = grid_harness(t, false, [620.0, 420.0], false);
        h.state_mut().grid.page_size = None;
        h.run_steps(3);
        h.get_by_role(Role::Grid).focus();
        h.run_steps(2);
        h.key_press_modifiers(Modifiers::COMMAND, Key::End);
        h.run_steps(4);
        let grid = h.state().bounds;
        let ys = hlines(&h, grid);
        for pair in ys.windows(2) {
            assert!(
                pair[1] - pair[0] >= focus::reach(&t) - 0.01,
                "rules at {} and {} double up: {ys:?}",
                pair[0],
                pair[1]
            );
        }
        let footer = testing::text_span(&h, "Total inventory").0;
        let name = testing::text_span(&h, "NAME").0;
        assert!(
            (footer - name).abs() <= 0.5,
            "footer {footer} vs header text {name}"
        );
    }
}

fn tile_fixture(t: Tokens) -> egui_kittest::Harness<'static, ()> {
    testing::builder(t)
        .with_size(vec2(520.0, 160.0))
        .build_ui(move |ui| {
            ui.horizontal(|ui| {
                for (i, (caption, highlighted)) in
                    [("Plain", false), ("Marked", true)].into_iter().enumerate()
                {
                    stat_tile_with(
                        ui,
                        &t,
                        i,
                        StatTile::new(caption, "8,301")
                            .highlighted(highlighted)
                            .width(150.0),
                    );
                }
            });
        })
}

/// V83 and V84: a highlighted tile is filled with `card` before its wash, both tiles share a
/// top and the card radius, and the outline's outer edge is the tile's bounds.
#[test]
fn stat_tiles_share_the_card_geometry() {
    for t in [Tokens::dark(), Tokens::light()] {
        let mut h = tile_fixture(t);
        h.run_steps(2);
        let plain = h.get_by_label("Plain 8,301").rect();
        let marked = h.get_by_label("Marked 8,301").rect();
        assert!((plain.top() - marked.top()).abs() <= 0.01);
        let mut fills = Vec::new();
        let mut outline = None;
        testing::visit_shapes(h.output(), |shape| {
            if let egui::Shape::Rect(r) = shape {
                let on_tile = (r.rect.min - marked.min).length() < 0.5
                    && (r.rect.max - marked.max).length() < 0.5;
                if on_tile && r.fill != egui::Color32::TRANSPARENT {
                    fills.push((r.fill, r.corner_radius));
                }
                if on_tile && r.stroke.width > 0.0 {
                    outline = Some(r.clone());
                }
            }
        });
        assert_eq!(fills.first().map(|f| f.0), Some(t.colors.card), "{fills:?}");
        assert_eq!(fills[0].1, t.radius.rounding_md());
        let outline = outline.expect("the highlighted tile has an outline");
        assert_eq!(outline.stroke_kind, egui::StrokeKind::Inside);
        assert!(
            outline.rect.expand(0.01).contains_rect(marked)
                && marked.expand(0.01).contains_rect(outline.rect)
        );
    }
}

/// V85: the light placeholder is a quiet tint of the page.
#[test]
fn the_light_skeleton_reads_as_a_placeholder() {
    let t = Tokens::light();
    let mut h = testing::builder(t)
        .with_size(vec2(160.0, 60.0))
        .build_ui(move |ui| {
            skeleton(ui, &t, vec2(100.0, 14.0));
        });
    h.run_steps(2);
    let mut fill = None;
    testing::visit_shapes(h.output(), |shape| {
        if let egui::Shape::Rect(r) = shape {
            if r.rect.size() == vec2(100.0, 14.0) {
                fill = Some(r.fill);
            }
        }
    });
    let ratio = testing::contrast(fill.expect("the bar painted"), t.colors.background);
    assert!(ratio <= 1.6, "skeleton contrast {ratio}");
}

/// V86: a header with only a language is `control_sm` tall and names the language once, as a
/// badge; a filename with an extension already says it.
#[test]
fn code_header_names_the_language_once() {
    for t in [Tokens::dark(), Tokens::light()] {
        let mut h = testing::builder(t)
            .with_size(vec2(420.0, 220.0))
            .build_ui(move |ui| {
                let _ = code_block(
                    ui,
                    &t,
                    "a",
                    CodeBlock::new("Plain", "let a = 1;")
                        .language("rs")
                        .copyable(false),
                );
                let _ = code_block(
                    ui,
                    &t,
                    "b",
                    CodeBlock::new("Named", "let b = 2;")
                        .language("rust")
                        .filename("demo.rs")
                        .copyable(false),
                );
            });
        h.run_steps(3);
        let mut frame = None;
        testing::visit_shapes(h.output(), |shape| {
            if let egui::Shape::Rect(r) = shape {
                if frame.is_none()
                    && r.stroke.color == t.colors.border
                    && r.corner_radius == t.radius.rounding_md()
                {
                    frame = Some(r.rect);
                }
            }
        });
        let frame = frame.expect("the code frame painted");
        let badge = h.get_by_label("rs");
        let centre = badge.rect().center().y;
        let top = frame.top() + t.sizes.stroke + t.spacing.s2_5;
        assert!(
            (centre - (top + t.sizes.control_sm * 0.5)).abs() <= 0.75,
            "badge centre {centre} vs header centre {}",
            top + t.sizes.control_sm * 0.5
        );
        assert!(
            h.query_all_by_label("rs").count() == 1,
            "the language is named once"
        );
        let texts = testing::painted_text(&h);
        assert!(texts.iter().any(|(s, _, _)| s == "demo.rs"));
        assert!(!texts.iter().any(|(s, _, _)| s == "rust"));
        assert!(texts.iter().all(|(s, _, _)| !s.contains("  ")), "{texts:?}");
    }
}

/// V87: an elided caption never ends with a space before the ellipsis.
#[test]
fn elision_drops_the_trailing_space() {
    for t in [Tokens::dark(), Tokens::light()] {
        let mut elided = 0;
        for step in 0..320 {
            let width = 90.0 + step as f32 * 0.25;
            let mut h = testing::builder(t)
                .with_size(vec2(260.0, 120.0))
                .build_ui(move |ui| {
                    stat_tile_with(
                        ui,
                        &t,
                        "x",
                        StatTile::new("Total inventory value", "1").width(width),
                    );
                });
            h.run_steps(2);
            for (text, _, _) in testing::painted_text(&h) {
                if text.ends_with('…') {
                    elided += 1;
                    let before = text.chars().rev().nth(1).unwrap();
                    assert!(!before.is_whitespace(), "width {width}: {text:?}");
                }
            }
        }
        assert!(elided > 0, "the sweep elided only {elided} captions");
    }
}

/// V88: the body scrollbar keeps off the frame border.
#[test]
fn the_body_scrollbar_keeps_off_the_frame() {
    for t in [Tokens::dark(), Tokens::light()] {
        let mut h = grid_harness(t, false, [620.0, 420.0], false);
        h.state_mut().grid.page_size = None;
        h.run_steps(3);
        let bounds = h.state().bounds;
        let limit = bounds.right() - t.sizes.stroke - t.spacing.s1;
        let mut bars = Vec::new();
        testing::visit_shapes(h.output(), |shape| {
            if let egui::Shape::Rect(r) = shape {
                let slim = r.rect.width() <= t.spacing.s1;
                if slim && r.rect.right() > bounds.right() - t.spacing.s4 {
                    bars.push(r.rect);
                }
            }
        });
        assert!(!bars.is_empty(), "the body scrolls, so it has a bar");
        for bar in bars {
            assert!(
                bar.right() <= limit + 0.01,
                "the bar {bar:?} reaches past {limit}"
            );
        }
    }
}

/// V67: a table's footer text starts where the cell text above it does, in both directions.
#[test]
fn table_footer_text_lines_up_with_the_cells() {
    for t in [Tokens::dark(), Tokens::light()] {
        for rtl in [false, true] {
            let mut h = testing::builder(t)
                .with_size(vec2(360.0, 200.0))
                .build_ui(move |ui| {
                    if rtl {
                        theme::set_direction(ui.ctx(), theme::Direction::Rtl);
                    }
                    let cols = [
                        DataColumn::new("Part", ColumnWidth::Flex(100.0)),
                        DataColumn::numeric("Price", ColumnWidth::Fixed(100.0)),
                    ];
                    table(
                        ui,
                        &t,
                        "parts",
                        &cols,
                        Table::new("Parts", 2).footer(&["Total", "$8"]),
                        |row, i| {
                            row.col(|ui| {
                                ui.label(["Resistor", "Diode"][i]);
                            });
                            row.col(|ui| {
                                ui.label("$4");
                            });
                        },
                    );
                });
            h.run_steps(3);
            let (cell_left, cell_right) = testing::text_span(&h, "Resistor");
            let (foot_left, foot_right) = testing::text_span(&h, "Total");
            let (a, b) = if rtl {
                (cell_right, foot_right)
            } else {
                (cell_left, foot_left)
            };
            assert!(
                (a - b).abs() <= 0.5,
                "rtl={rtl}: cell edge {a}, footer edge {b}"
            );
        }
    }
}
