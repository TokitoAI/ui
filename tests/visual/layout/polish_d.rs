//! Visual polish wave 2, workstream D: geometry regressions for the layout components.
//!
//! Every test asserts positions, sizes or painted colours that were wrong before the fix, so none
//! of them rely on a pixel diff.
use egui::{vec2, Key, Modifiers, Rect};
use egui_kittest::kittest::Queryable;
use tokito_ui::{components::*, icons::ph, testing, theme};

fn themes() -> [tokito_ui::Tokens; 2] {
    [tokito_ui::Tokens::light(), tokito_ui::Tokens::dark()]
}

const DIRECTIONS: [theme::Direction; 2] = [theme::Direction::Ltr, theme::Direction::Rtl];

fn focus_by_label<S>(h: &mut egui_kittest::Harness<'_, S>, label: &str) {
    h.get_by_label(label).focus();
    h.run_steps(3);
}

fn tab_forward<S>(h: &mut egui_kittest::Harness<'_, S>) {
    h.key_press(Key::Tab);
    h.run_steps(3);
}

fn tab_back<S>(h: &mut egui_kittest::Harness<'_, S>) {
    h.key_press_modifiers(Modifiers::SHIFT, Key::Tab);
    h.run_steps(3);
}

/// V162: the tab list is one Tab stop, and it is the selected tab.
#[test]
fn tabs_are_a_single_tab_stop_on_the_selected_tab_v162() {
    for t in themes() {
        let mut h = testing::builder(t)
            .with_size(vec2(520.0, 200.0))
            .build_ui_state(
                |ui, active: &mut String| {
                    ui.horizontal(|ui| {
                        let _ = text_button(
                            ui,
                            &t,
                            ButtonKind::Secondary,
                            "Before",
                            t.sizes.control_sm,
                        );
                    });
                    let defs = [
                        TabDef::new("one", "First"),
                        TabDef::new("two", "Second"),
                        TabDef::new("three", "Third"),
                    ];
                    let _ = Tabs::new(ui, "single_stop").show(ui, &t, &defs, active, |_, _| {});
                    let _ = text_button(ui, &t, ButtonKind::Secondary, "After", t.sizes.control_sm);
                },
                "two".to_owned(),
            );
        h.run_steps(3);
        focus_by_label(&mut h, "Before");
        tab_forward(&mut h);
        assert!(
            h.get_by_role_and_label(egui::Role::Tab, "Second")
                .is_focused(),
            "Tab from the control before lands on the selected tab"
        );
        tab_forward(&mut h);
        assert!(
            h.get_by_label("After").is_focused(),
            "the next Tab leaves the tab list instead of visiting every tab"
        );
        tab_back(&mut h);
        assert!(
            h.get_by_role_and_label(egui::Role::Tab, "Second")
                .is_focused(),
            "Shift+Tab re-enters on the selected tab"
        );
        tab_back(&mut h);
        assert!(h.get_by_label("Before").is_focused());
    }
}

/// V91: an RTL tab strip fills the container and ends at its right edge.
#[test]
fn rtl_tabs_strip_fits_the_container_v91() {
    testing::steps(|case| {
        let t = case.tokens;
        let width = 420.0;
        let mut h = testing::builder(t)
            .with_size(vec2(width, 140.0))
            .build_ui_state(
                |ui, active: &mut String| {
                    theme::set_direction(ui.ctx(), theme::Direction::Rtl);
                    let defs = [
                        TabDef::new("a", "Overview"),
                        TabDef::new("b", "Routing"),
                        TabDef::new("c", "Export"),
                    ];
                    let _ = Tabs::new(ui, "rtl_strip").show(ui, &t, &defs, active, |_, _| {});
                },
                "a".to_owned(),
            );
        h.run_steps(4);
        let first = h.get_by_role_and_label(egui::Role::Tab, "Overview").rect();
        let last = h.get_by_role_and_label(egui::Role::Tab, "Export").rect();
        let screen = Rect::from_min_size(egui::Pos2::ZERO, vec2(width, 140.0));
        assert!(
            screen.contains_rect(first),
            "first tab {first:?} lies inside {screen:?}"
        );
        assert!(
            screen.contains_rect(last),
            "last tab {last:?} lies inside {screen:?}"
        );
        assert!(
            first.left() > last.right(),
            "RTL puts the first tab on the right"
        );
        let content_right = screen.right() - 8.0;
        assert!(
            (first.right() - content_right).abs() <= 12.0,
            "the strip ends at the container's right edge: {first:?}"
        );
        case.snapshot(&mut h, "layout/tabs-rtl-strip");
    });
}

/// V92: in RTL the row icon sits to the right of its text.
#[test]
fn list_row_icon_mirrors_in_rtl_v92() {
    for t in themes() {
        for dir in DIRECTIONS {
            let mut h = testing::builder(t)
                .with_size(vec2(320.0, 80.0))
                .build_ui(move |ui| {
                    theme::set_direction(ui.ctx(), dir);
                    let job = tokito_ui::icons::icon_text(
                        ph::HOUSE,
                        t.sizes.icon_md,
                        "Dashboard row",
                        14.0,
                        t.colors.foreground,
                    );
                    let _ = list_row(ui, &t, job, false);
                });
            h.run_steps(3);
            let icon = testing::ink_rect(&h, ph::HOUSE);
            let text = testing::ink_rect(&h, "Dashboard row");
            if dir == theme::Direction::Rtl {
                assert!(
                    icon.left() > text.right(),
                    "RTL icon {icon:?} right of text {text:?}"
                );
            } else {
                assert!(
                    icon.right() < text.left(),
                    "LTR icon {icon:?} left of text {text:?}"
                );
            }
        }
    }
}

/// V95: a card is as wide as it was asked to be, and the footer divider is centred.
#[test]
fn card_outer_width_and_footer_gaps_v95_v105() {
    for t in themes() {
        let mut h = testing::builder(t)
            .with_size(vec2(400.0, 260.0))
            .build_ui(move |ui| {
                let _ = Card::new()
                    .id(ui, "sized")
                    .width(300.0)
                    .show(ui, &t, |ui, slots| {
                        let _ = slots.content(ui, |ui| {
                            ui.label("Body text");
                        });
                        let _ = slots.footer(ui, true, |ui| {
                            let _ = text_button(
                                ui,
                                &t,
                                ButtonKind::Secondary,
                                "Footer text",
                                t.sizes.control_sm,
                            );
                        });
                    });
            });
        h.run_steps(4);
        let body = h.get_by_label("Body text").rect();
        let footer = h.get_by_label("Footer text").rect();
        let mut card = Rect::NOTHING;
        testing::visit_shapes(h.output(), |shape| {
            if let egui::Shape::Rect(r) = shape {
                let holds_both = r.rect.contains_rect(body) && r.rect.contains_rect(footer);
                if holds_both && (card == Rect::NOTHING || r.rect.area() < card.area()) {
                    card = r.rect;
                }
            }
        });
        assert!(card.is_positive(), "the card surface was painted");
        assert!(
            (card.width() - 300.0).abs() <= 0.5,
            "card outer width is the requested 300: {}",
            card.width()
        );
        let divider = h
            .output()
            .shapes
            .iter()
            .filter_map(|s| match &s.shape {
                egui::Shape::LineSegment { points, .. } => Some(points[0].y),
                egui::Shape::Rect(r) if r.rect.height() <= 1.5 && r.rect.width() > 100.0 => {
                    Some(r.rect.center().y)
                }
                _ => None,
            })
            .find(|y| *y > body.bottom() && *y < footer.top())
            .expect("the footer divider is painted between body and footer");
        let above = divider - body.bottom();
        let below = footer.top() - divider;
        assert!(
            (above - below).abs() <= 1.0,
            "gap above the divider {above} equals the gap below {below}"
        );
    }
}

/// V97: nothing the body paints, including its scroll fade, reaches into the docked footer.
#[test]
fn docked_footer_body_stays_above_the_footer_v97() {
    for t in themes() {
        let size = vec2(280.0, 360.0);
        let footer_top_cell = std::cell::Cell::new(f32::NAN);
        let footer_bottom_cell = std::cell::Cell::new(f32::NAN);
        let body_clip_cell = std::cell::Cell::new(Rect::NOTHING);
        let mut h = testing::builder(t).with_size(size).build_ui(|ui| {
            footer_bottom_cell.set(ui.max_rect().bottom());
            docked_footer(ui, &t, "footer", t.sizes.header_height, |ui| {
                ui.label("Save changes");
            });
            footer_top_cell.set(ui.available_rect_before_wrap().bottom());
            scrollable_content(ui, &t, "body", |ui| {
                body_clip_cell.set(ui.clip_rect());
                for i in 0..15 {
                    ui.push_id(i, |ui| {
                        text_input(ui, &t, i, &mut format!("Entry {i}"), "Name", 200.0);
                    });
                }
            });
        });
        h.run_steps(4);
        let (footer_top, body_clip) = (footer_top_cell.get(), body_clip_cell.get());
        let mut offenders = Vec::new();
        for clipped in &h.output().shapes {
            if clipped.clip_rect.is_positive() && clipped.clip_rect.bottom() > footer_top + 0.5 {
                if let egui::Shape::Text(text) = &clipped.shape {
                    if text.galley.text().contains("Entry") {
                        offenders.push((clipped.clip_rect, text.galley.text().to_owned()));
                    }
                }
            }
        }
        assert!(
            body_clip.bottom() <= footer_top + 0.5,
            "body clip {body_clip:?} ends above the footer at {footer_top}"
        );
        assert!(
            offenders.is_empty(),
            "body text is clipped below the footer top {footer_top}: {offenders:?}"
        );
        let label = h.get_by_label("Save changes").rect();
        let footer = Rect::from_min_max(
            egui::pos2(0.0, footer_top),
            egui::pos2(size.x, footer_bottom_cell.get()),
        );
        assert!(
            (label.center().y - footer.center().y).abs() <= 1.5,
            "the footer label {label:?} is centred in the footer {footer:?}"
        );
    }
}

/// The colour a text is painted in, resolving a paint-time override.
fn ink_colour<S>(h: &egui_kittest::Harness<'_, S>, text: &str) -> Option<egui::Color32> {
    let mut out = None;
    testing::visit_shapes(h.output(), |shape| {
        if let egui::Shape::Text(t) = shape {
            if t.galley.text() == text {
                out = t.override_text_color.or_else(|| {
                    t.galley
                        .job
                        .sections
                        .first()
                        .map(|s| s.format.color)
                        .map(|c| {
                            if c == egui::Color32::PLACEHOLDER {
                                t.fallback_color
                            } else {
                                c
                            }
                        })
                });
            }
        }
    });
    out
}

fn fill_colours<S>(h: &egui_kittest::Harness<'_, S>) -> Vec<egui::Color32> {
    let mut fills = Vec::new();
    testing::visit_shapes(h.output(), |shape| {
        if let egui::Shape::Rect(r) = shape {
            fills.push(r.fill);
        }
    });
    fills
}

/// V99: the colour of a crumb follows its state, it is not baked into the galley.
#[test]
fn breadcrumb_ink_follows_state_v99() {
    for t in themes() {
        let mut h = testing::builder(t)
            .with_size(vec2(420.0, 60.0))
            .build_ui(|ui| {
                let items = [
                    BreadcrumbItem::new("Projects"),
                    BreadcrumbItem::new("Hardware").disabled(true),
                    BreadcrumbItem::new("Power"),
                ];
                let _ = Breadcrumb::new(ui, "ink").show(ui, &t, &items);
            });
        h.run_steps(3);
        let link = ink_colour(&h, "Projects").expect("link crumb");
        let disabled = ink_colour(&h, "Hardware").expect("disabled crumb");
        let current = ink_colour(&h, "Power").expect("current crumb");
        assert_eq!(disabled, t.colors.disabled_foreground);
        assert_eq!(current, t.colors.foreground);
        assert!(link != current && link != disabled && current != disabled);
    }
}

/// V109: the first crumb and the first Pagination caption sit on the content edge.
#[test]
fn first_crumb_and_previous_sit_on_the_content_edge_v109() {
    for t in themes() {
        for dir in DIRECTIONS {
            let rtl = dir == theme::Direction::Rtl;
            let mut h = testing::builder(t)
                .with_size(vec2(420.0, 120.0))
                .build_ui(move |ui| {
                    theme::set_direction(ui.ctx(), dir);
                    let items = [
                        BreadcrumbItem::new("Projects"),
                        BreadcrumbItem::new("Power"),
                    ];
                    let _ = Breadcrumb::new(ui, "edge").show(ui, &t, &items);
                    let mut page = 3;
                    let _ = Pagination::new(ui, "pager")
                        .show_edges(false)
                        .show(ui, &t, &mut page, 9);
                });
            h.run_steps(3);
            let edge = if rtl { 412.0 } else { 8.0 };
            let gap = |ink: Rect| {
                if rtl {
                    edge - ink.right()
                } else {
                    ink.left() - edge
                }
            };
            let crumb = gap(testing::ink_rect(&h, "Projects"));
            assert!(
                (-1.5..=1.5).contains(&crumb),
                "the first crumb's text sits on the content edge ({dir:?}), off by {crumb}"
            );
            // The caret leads the caption, so its ink is what meets the edge.
            let caret = if rtl { ph::CARET_RIGHT } else { ph::CARET_LEFT };
            let previous = gap(testing::ink_rect(&h, caret));
            assert!(
                (-2.0..=2.0).contains(&previous),
                "Previous sits on the content edge ({dir:?}), off by {previous}"
            );
        }
    }
}

/// V100: the centre slot of the app header is centred on the bar.
#[test]
fn app_header_centre_is_centred_v100() {
    for t in themes() {
        let mut h = testing::builder(t)
            .with_size(vec2(520.0, 80.0))
            .build_ui(|ui| {
                let _ = AppHeader::new(ui, "bar", "Bar").show(
                    ui,
                    &t,
                    |ui| {
                        ui.label("Leading section with a long caption");
                    },
                    |ui| {
                        ui.label("Centre title");
                    },
                    |ui| {
                        ui.label("End");
                    },
                );
            });
        h.run_steps(4);
        let centre = h.get_by_label("Centre title").rect().center().x;
        assert!(
            (centre - 260.0).abs() <= 0.5,
            "centre text is on the bar's centre line, was at {centre}"
        );
    }
}

/// V101: the title does not shift when editing starts.
#[test]
fn editable_title_keeps_its_x_while_editing_v101() {
    for t in themes() {
        let mut xs = Vec::new();
        for editing in [false, true] {
            let mut h = testing::builder(t)
                .with_size(vec2(360.0, 80.0))
                .build_ui_state(
                    |ui, st: &mut (String, bool)| {
                        let (value, editing) = (&mut st.0, &mut st.1);
                        let _ = editable_title(ui, &t, "title", value, editing, 240.0, "Title");
                    },
                    ("Quarterly plan".to_owned(), editing),
                );
            h.run_steps(4);
            xs.push(testing::ink_rect(&h, "Quarterly plan").left());
        }
        assert!(
            (xs[0] - xs[1]).abs() <= 0.5,
            "title ink starts at {} at rest and {} while editing",
            xs[0],
            xs[1]
        );
    }
}

/// V102: hover on a page-coloured surface is visible in light mode.
#[test]
fn hover_fill_is_visible_on_the_page_v102() {
    let t = tokito_ui::Tokens::light();
    let mut h = testing::builder(t)
        .with_size(vec2(360.0, 120.0))
        .build_ui(|ui| {
            let items = [
                BreadcrumbItem::new("Projects"),
                BreadcrumbItem::new("Power"),
            ];
            let _ = Breadcrumb::new(ui, "hover").show(ui, &t, &items);
            let job = egui::text::LayoutJob::simple_singleline(
                "Row".to_owned(),
                egui::FontId::proportional(14.0),
                t.colors.foreground,
            );
            let _ = list_row(ui, &t, job, false);
        });
    h.run_steps(3);
    let rest = fill_colours(&h);
    for label in ["Projects", "Row"] {
        h.hover_at(h.get_by_label(label).rect().center());
        h.run_steps(4);
        let hovered = fill_colours(&h);
        let new_fill = hovered
            .iter()
            .find(|c| !rest.contains(c) && c.a() > 0)
            .unwrap_or_else(|| panic!("hovering {label} paints a fill"));
        let composite =
            testing::contrast(t.colors.background.blend(*new_fill), t.colors.background);
        assert!(
            composite >= 1.1,
            "hover fill on {label} reads against the page: {composite}"
        );
    }
}

/// V103: a disabled item is dimmed once, by its token colour.
#[test]
fn disabled_item_is_dimmed_once_v103() {
    for t in themes() {
        let mut h = testing::builder(t)
            .with_size(vec2(360.0, 120.0))
            .build_ui(|ui| {
                let _ = Item::new("Disabled title")
                    .description("Disabled caption")
                    .variant(ItemVariant::Muted)
                    .disabled(true)
                    .show(ui, &t);
            });
        h.run_steps(3);
        assert_eq!(
            ink_colour(&h, "Disabled title"),
            Some(t.colors.disabled_foreground),
            "the title is drawn in the disabled token colour"
        );
        let once = t.colors.muted.gamma_multiply(t.opacity.disabled);
        let fills = fill_colours(&h);
        assert!(
            fills.contains(&once),
            "the surface is the muted fill dimmed once ({once:?}), not again by the painter: {fills:?}"
        );
    }
}

/// V104: collapsible caret and body line up with the label in both directions.
#[test]
fn collapsible_caret_and_body_align_v104() {
    for t in themes() {
        let mut insets = Vec::new();
        for dir in DIRECTIONS {
            let mut h = testing::builder(t)
                .with_size(vec2(360.0, 140.0))
                .build_ui(move |ui| {
                    theme::set_direction(ui.ctx(), dir);
                    let _ = Collapsible::new(ui, "sec").default_open(true).show(
                        ui,
                        &t,
                        "Section label",
                        |ui| {
                            ui.label("Body line");
                        },
                    );
                });
            h.run_steps(4);
            let caret = testing::ink_rect(&h, ph::CARET_DOWN);
            let label = testing::ink_rect(&h, "Section label");
            let body = testing::ink_rect(&h, "Body line");
            if dir == theme::Direction::Rtl {
                insets.push(352.0 - caret.right());
                assert!(
                    (label.right() - body.right()).abs() <= 1.5,
                    "RTL body {body:?} lines up with the label {label:?}"
                );
            } else {
                insets.push(caret.left() - 8.0);
                assert!(
                    (label.left() - body.left()).abs() <= 1.5,
                    "LTR body {body:?} lines up with the label {label:?}"
                );
            }
        }
        assert!(
            (insets[0] - insets[1]).abs() <= 1.0,
            "RTL caret inset {} equals LTR inset {}",
            insets[1],
            insets[0]
        );
    }
}

/// V93 and V107: pane content follows the direction, and the splitter ring stays in its gutter.
#[test]
fn resizable_panes_mirror_and_ring_stays_in_the_gutter_v93_v107() {
    for t in themes() {
        for dir in DIRECTIONS {
            let mut h = testing::builder(t)
                .with_size(vec2(540.0, 220.0))
                .build_ui_state(
                    move |ui, sizes: &mut [f32; 2]| {
                        theme::set_direction(ui.ctx(), dir);
                        let specs = [PanelSpec::new(50.0), PanelSpec::new(50.0)];
                        let _ = ResizableGroup::new(ui, "split")
                            .handle_style(HandleStyle::WithGrip)
                            .size(vec2(500.0, 200.0))
                            .show_controlled(ui, &t, &specs, sizes, |ui, idx, collapsed| {
                                if !collapsed {
                                    ui.label(format!("Pane {} text", idx + 1));
                                }
                            });
                    },
                    [50.0, 50.0],
                );
            h.run_steps(4);
            let first = testing::ink_rect(&h, "Pane 1 text");
            let second = testing::ink_rect(&h, "Pane 2 text");
            let handle = h.get_by_label("Resize panels 1 and 2").rect();
            if dir == theme::Direction::Rtl {
                assert!(
                    first.left() > handle.right() - 1.5 && second.right() < handle.left() + 1.5,
                    "RTL panes are mirrored: {first:?} {handle:?} {second:?}"
                );
                assert!(
                    first.right() > 480.0,
                    "the RTL pane's text starts at its right edge: {first:?}"
                );
            } else {
                assert!(
                    first.right() < handle.left() + 1.5 && second.left() > handle.right() - 1.5
                );
            }
            h.get_by_label("Resize panels 1 and 2").focus();
            h.run_steps(3);
            let rings = testing::ring_rects(&h);
            assert!(!rings.is_empty(), "the focused splitter paints a ring");
            for (outer, _) in rings {
                assert!(
                    handle.expand(0.5).contains_rect(outer),
                    "ring {outer:?} lies inside the gutter {handle:?}"
                );
            }
        }
    }
}

/// V94: the toolbar clip is wide enough for its focus rings.
#[test]
fn toolbar_clip_keeps_the_focus_ring_v94() {
    for t in themes() {
        let mut h = testing::builder(t)
            .with_size(vec2(420.0, 100.0))
            .build_ui(|ui| {
                let _ = toolbar_labeled(
                    ui,
                    &t,
                    Some("Actions"),
                    t.sizes.control_md,
                    |ui| {
                        let _ =
                            text_button(ui, &t, ButtonKind::Secondary, "Alpha", t.sizes.control_sm);
                        let _ =
                            text_button(ui, &t, ButtonKind::Secondary, "Beta", t.sizes.control_sm);
                    },
                    |ui| {
                        let _ =
                            text_button(ui, &t, ButtonKind::Primary, "Omega", t.sizes.control_sm);
                    },
                );
            });
        h.run_steps(3);
        for label in ["Alpha", "Omega"] {
            h.get_by_label(label).focus();
            h.run_steps(3);
            let rings = testing::ring_rects(&h);
            assert!(!rings.is_empty(), "{label} paints a focus ring");
            for (outer, clip) in rings {
                assert!(
                    clip.expand(0.5).contains_rect(outer),
                    "{label}'s ring {outer:?} is cut by its clip {clip:?}"
                );
            }
        }
    }
}

/// V96: the dashed tile border is a rounded path as thick as `stroke`.
#[test]
fn dashed_tile_border_is_rounded_and_one_stroke_thick_v96() {
    for t in themes() {
        let mut h = testing::builder(t)
            .with_size(vec2(240.0, 160.0))
            .build_ui(|ui| {
                let _ = new_tile(ui, &t, "New project", None, vec2(200.0, 120.0));
            });
        h.run_steps(3);
        let mut widths = Vec::new();
        let mut diagonal = 0;
        testing::visit_shapes(h.output(), |shape| match shape {
            egui::Shape::LineSegment { points, stroke } => {
                widths.push(stroke.width);
                let d = points[1] - points[0];
                if d.x.abs() > 0.05 && d.y.abs() > 0.05 {
                    diagonal += 1;
                }
            }
            egui::Shape::Path(p) => {
                widths.push(p.stroke.width);
                diagonal += p
                    .points
                    .windows(2)
                    .filter(|w| (w[1].x - w[0].x).abs() > 0.05 && (w[1].y - w[0].y).abs() > 0.05)
                    .count();
            }
            _ => {}
        });
        assert!(!widths.is_empty(), "the dashed border is painted as paths");
        assert!(
            widths.iter().all(|w| (*w - t.sizes.stroke).abs() < 0.01),
            "dash width is the stroke token {}, was {widths:?}",
            t.sizes.stroke
        );
        assert!(diagonal >= 4, "the corners are arcs, not square joins");
    }
}

/// V106: the overlay carousel arrows have a solid fill.
#[test]
fn carousel_overlay_arrows_are_solid_v106() {
    for t in themes() {
        // On the first slide the previous arrow is disabled, which is where it went see-through.
        let mut h = testing::builder(t)
            .with_size(vec2(420.0, 220.0))
            .build_ui_state(
                |ui, state: &mut CarouselState| {
                    let _ = Carousel::new(ui, "car").show(ui, &t, state, 3, |ui, i| {
                        ui.label(format!("Slide {i}"));
                    });
                },
                CarouselState::new(0),
            );
        h.run_steps(4);
        for label in ["Previous slide", "Next slide"] {
            let arrow = h.get_by_label(label).rect();
            let (mut fills, mut strokes) = (Vec::new(), Vec::new());
            testing::visit_shapes(h.output(), |shape| {
                if let egui::Shape::Rect(r) = shape {
                    if arrow.contains_rect(r.rect.shrink(0.5)) {
                        fills.push(r.fill.a());
                        if r.stroke.width > 0.0 {
                            strokes.push(r.stroke.color.a());
                        }
                    }
                }
            });
            assert!(
                fills.contains(&255) && strokes.iter().all(|a| *a == 255) && !strokes.is_empty(),
                "{label}: the arrow has a solid fill {fills:?} and border {strokes:?}"
            );
        }
    }
}

/// V110: the page header follows the layout direction.
#[test]
fn page_header_mirrors_in_rtl_v110() {
    for t in themes() {
        let mut h = testing::builder(t)
            .with_size(vec2(400.0, 120.0))
            .build_ui(|ui| {
                theme::set_direction(ui.ctx(), theme::Direction::Rtl);
                page_header(ui, &t, "Page title", "Page subtitle");
            });
        h.run_steps(3);
        for text in ["Page title", "Page subtitle"] {
            let ink = testing::ink_rect(&h, text);
            assert!(
                ink.right() > 380.0,
                "{text} starts at the right edge: {ink:?}"
            );
        }
    }
}

fn sidebar_fixture(
    ui: &mut egui::Ui,
    t: &tokito_ui::Tokens,
    sb: &mut SidebarState,
    variant: SidebarVariant,
) {
    let mut rail_state = sb.clone();
    let _ = Sidebar::new(ui, "polish_sb")
        .collapsible(SidebarCollapsible::Icon)
        .variant(variant)
        .mobile_breakpoint(300.0)
        .show(
            ui,
            t,
            sb,
            |s| {
                let icon_only = s.is_icon_collapsed();
                s.header(|ui| {
                    if !icon_only {
                        ui.strong("Header text");
                    }
                });
                s.content(|c| {
                    c.group(Some("Workspace"), |g| {
                        let _ = g.group_action(ph::PLUS, "New workspace");
                        g.menu(|m| {
                            let _ = m.item(
                                SidebarMenuItem::new("Projects")
                                    .icon(ph::FOLDER)
                                    .action(ph::DOTS_THREE, "Project options"),
                            );
                            let _ =
                                m.item(SidebarMenuItem::new("Templates").icon(ph::SQUARES_FOUR));
                        });
                    });
                });
                let _ = s.rail(&mut rail_state);
            },
            |ui, _| {
                ui.label("Main area");
            },
        );
}

/// V108: group action, row action, group label and icons share their alignment lines.
#[test]
fn sidebar_alignment_lines_agree_v108() {
    for t in themes() {
        let mut h = testing::builder(t)
            .with_size(vec2(520.0, 300.0))
            .build_ui_state(
                |ui, sb: &mut SidebarState| sidebar_fixture(ui, &t, sb, SidebarVariant::Sidebar),
                SidebarState::new(true),
            );
        h.run_steps(4);
        let group_action = h.get_by_label("New workspace").rect().center().x;
        let row_action = h.get_by_label("Project options").rect().center().x;
        assert!(
            (group_action - row_action).abs() <= 1.0,
            "group action centre {group_action} equals row action centre {row_action}"
        );
        let group_label = testing::ink_rect(&h, "Workspace").left();
        let row_icon = testing::ink_rect(&h, ph::FOLDER);
        assert!(
            (group_label - row_icon.left()).abs() <= 3.0,
            "group label starts at {group_label}, the row icon at {}",
            row_icon.left()
        );
        let expanded_icon = row_icon.center().x;
        h.key_press_modifiers(Modifiers::COMMAND, Key::B);
        h.run_steps(6);
        let rail_icon = testing::ink_rect(&h, ph::FOLDER).center().x;
        assert!(
            (expanded_icon - rail_icon).abs() <= 1.0,
            "the row icon stays put when the sidebar collapses: {expanded_icon} vs {rail_icon}"
        );
    }
}

/// V98: the hover rail lies on the panel's outer edge, against the border.
#[test]
fn sidebar_rail_sits_on_the_border_v98() {
    for t in themes() {
        for variant in [SidebarVariant::Sidebar, SidebarVariant::Floating] {
            let mut h = testing::builder(t)
                .with_size(vec2(520.0, 300.0))
                .build_ui_state(
                    move |ui, sb: &mut SidebarState| sidebar_fixture(ui, &t, sb, variant),
                    SidebarState::new(true),
                );
            h.run_steps(4);
            let rail = h.get_by_label("Toggle sidebar").rect();
            let projects = h.get_by_label("Projects").rect();
            let main = testing::ink_rect(&h, "Main area");
            let edge = 8.0 + t.sizes.sidebar_width;
            assert!(
                (rail.right() - edge).abs() <= t.sizes.stroke_heavy,
                "{variant:?}: rail {rail:?} ends on the panel's outer edge {edge}"
            );
            assert!(rail.left() > projects.right() - t.sizes.resize_handle_hit * 2.0);
            assert!(
                rail.right() <= main.left() + 1.0,
                "{rail:?} stays left of main {main:?}"
            );
        }
    }
}
