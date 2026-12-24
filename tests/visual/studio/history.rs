//! Version history parts: the row, the day heading and the Compare-with-now key.
#![allow(unused_must_use)]
use egui::{vec2, Color32, Key, Rect, Role, Shape};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;
use tokito_ui::studio::*;
use tokito_ui::{testing, theme, Tokens};

fn circle_strokes<S>(h: &Harness<'_, S>) -> Vec<Color32> {
    let mut out = Vec::new();
    testing::visit_shapes(h.output(), |shape| {
        if let Shape::Circle(c) = shape {
            out.push(c.stroke.color);
        }
    });
    out
}

fn circle_fills<S>(h: &Harness<'_, S>) -> Vec<Color32> {
    let mut out = Vec::new();
    testing::visit_shapes(h.output(), |shape| {
        if let Shape::Circle(c) = shape {
            out.push(c.fill);
        }
    });
    out
}

fn segment_colours<S>(h: &Harness<'_, S>) -> Vec<Color32> {
    let mut out = Vec::new();
    testing::visit_shapes(h.output(), |shape| {
        if let Shape::LineSegment { stroke, .. } = shape {
            out.push(stroke.color);
        }
    });
    out
}

fn rect_fills<S>(h: &Harness<'_, S>) -> Vec<Color32> {
    let mut out = Vec::new();
    testing::visit_shapes(h.output(), |shape| {
        if let Shape::Rect(r) = shape {
            out.push(r.fill);
        }
    });
    out
}

fn painted<S>(h: &Harness<'_, S>) -> Vec<String> {
    testing::painted_text(h)
        .into_iter()
        .map(|(text, ..)| text)
        .collect()
}

#[derive(Default)]
struct St {
    clicks: u32,
    actions: u32,
}

/// One row per view, `width` wide, counting clicks and action presses.
fn rows(t: Tokens, width: f32, views: Vec<HistoryRowView<'static>>) -> Harness<'static, St> {
    let height = 24.0 + views.len() as f32 * 56.0;
    let mut h = testing::builder(t)
        .with_size(vec2(width, height))
        .build_ui_state(
            move |ui, st: &mut St| {
                for (i, v) in views.iter().enumerate() {
                    let r = history_row(ui, &t, ("row", i), v);
                    st.clicks += u32::from(r.row.clicked());
                    st.actions += u32::from(r.action);
                }
            },
            St::default(),
        );
    h.run_steps(4);
    h
}

fn one_of_each(t: &Tokens) -> Vec<HistoryRowView<'static>> {
    vec![
        HistoryRowView::new(HistoryMark::Current, "Current version"),
        HistoryRowView::new(
            HistoryMark::Person {
                name: "Joel Libni",
                colour: t.studio.presence.slots[0],
            },
            "Joel Libni",
        )
        .line(Some("Moved R4"))
        .meta(Some("2:10\u{2013}2:45 PM")),
        HistoryRowView::new(HistoryMark::Ai, "Tokito AI"),
        HistoryRowView::new(HistoryMark::Safety, "Before reconnecting"),
        HistoryRowView::new(HistoryMark::Named, "Sent to fab v1").strong(true),
        HistoryRowView::new(HistoryMark::Restore, "Joel restored Tuesday"),
        HistoryRowView::new(HistoryMark::NotAdded, "Your move of R4"),
    ]
}

#[test]
fn every_mark_draws_and_names_itself() {
    testing::steps(|case| {
        let t = case.tokens;
        let views = one_of_each(&t);
        let titles: Vec<&str> = views.iter().map(|v| v.title).collect();
        let mut h = rows(t, 320.0, views);
        assert_eq!(h.query_all_by_role(Role::ListBoxOption).count(), 7);
        for title in titles {
            let row = h.get_by_role_and_label(Role::ListBoxOption, title);
            assert!(row.rect().height() >= t.studio.history.row_one_line);
        }
        // The kind of a glyph mark is in the row's description.
        for (title, word) in [
            ("Current version", "Current version"),
            ("Before reconnecting", "Safety point"),
            ("Sent to fab v1", "Named version"),
            ("Joel restored Tuesday", "Restore"),
            ("Your move of R4", "Not added"),
            ("Tokito AI", "Tokito AI"),
        ] {
            let row = h.get_by_role_and_label(Role::ListBoxOption, title);
            assert_eq!(row.accesskit_node().description().as_deref(), Some(word));
        }
        let joel = h.get_by_role_and_label(Role::ListBoxOption, "Joel Libni");
        assert_eq!(
            joel.accesskit_node().description().as_deref(),
            Some("Moved R4, 2:10\u{2013}2:45 PM")
        );
        case.snapshot(&mut h, "studio/history-row-kinds");
    });
}

#[test]
fn a_row_reports_its_own_bounds() {
    let t = Tokens::dark();
    let h = rows(t, 320.0, one_of_each(&t));
    let first = h.get_by_role_and_label(Role::ListBoxOption, "Current version");
    let r = first.rect();
    assert!(
        (r.width() - (320.0 - 16.0)).abs() < 1.0
            && (r.height() - t.studio.history.row_one_line).abs() < 0.5,
        "{r:?}"
    );
    let two = h.get_by_role_and_label(Role::ListBoxOption, "Joel Libni");
    assert!((two.rect().height() - t.studio.history.row_two_line).abs() < 0.5);
}

#[test]
fn a_person_row_uses_their_presence_ring() {
    let t = Tokens::dark();
    let slot = t.studio.presence.slots[2];
    let h = rows(
        t,
        320.0,
        vec![HistoryRowView::new(
            HistoryMark::Person {
                name: "Grace Hopper",
                colour: slot,
            },
            "Grace Hopper",
        )],
    );
    assert!(circle_strokes(&h).contains(&slot));
    assert!(!circle_strokes(&h).contains(&tokito_ui::components::avatar_color(&t, "Grace Hopper")));
}

#[test]
fn the_ai_row_has_the_dashed_ai_ring() {
    let t = Tokens::dark();
    let h = rows(
        t,
        320.0,
        vec![HistoryRowView::new(HistoryMark::Ai, "Tokito AI")],
    );
    assert!(segment_colours(&h).contains(&t.studio.presence.ai));
}

#[test]
fn selected_row_has_the_primary_wash_and_reports_selected() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = rows(
            t,
            320.0,
            vec![
                HistoryRowView::new(HistoryMark::Current, "Current version").selected(true),
                HistoryRowView::new(HistoryMark::Named, "Sent to fab v1"),
            ],
        );
        assert!(rect_fills(&h).contains(&t.colors.primary_soft));
        let n = h.get_by_role_and_label(Role::ListBoxOption, "Current version");
        assert_eq!(n.accesskit_node().is_selected(), Some(true));
        let other = h.get_by_role_and_label(Role::ListBoxOption, "Sent to fab v1");
        assert_ne!(other.accesskit_node().is_selected(), Some(true));
        case.snapshot(&mut h, "studio/history-row-selected");
    });
}

#[test]
fn long_text_elides_and_meta_stays() {
    let t = Tokens::dark();
    let long: &'static str = Box::leak(
        "Named version of the board "
            .repeat(8)
            .trim_end()
            .to_owned()
            .into_boxed_str(),
    );
    let h = rows(
        t,
        280.0,
        vec![HistoryRowView::new(HistoryMark::Named, long).meta(Some("2:10\u{2013}2:45 PM"))],
    );
    let row = h.get_by_role_and_label(Role::ListBoxOption, long).rect();
    let mut title_rows = 0;
    let mut elided = false;
    testing::visit_shapes(h.output(), |shape| {
        if let Shape::Text(tx) = shape {
            if tx.galley.text().starts_with("Named version") {
                title_rows = tx.galley.rows.len();
                let shown: String = tx.galley.rows.iter().map(|r| r.text()).collect();
                elided = shown.ends_with('\u{2026}');
            }
        }
    });
    assert_eq!(title_rows, 1, "one text row");
    assert!(elided, "the title ends in an ellipsis: {:?}", painted(&h));
    let (l, r) = testing::text_span(&h, "2:10\u{2013}2:45 PM");
    assert!(
        l >= row.left() && r <= row.right(),
        "meta whole inside {row:?}: {l}..{r}"
    );
}

#[test]
fn the_action_is_its_own_tab_stop_and_reports_a_click() {
    let t = Tokens::dark();
    let mut h = rows(
        t,
        360.0,
        vec![
            HistoryRowView::new(HistoryMark::NotAdded, "Your move of R4")
                .line(Some("Not added because Afnan removed R4"))
                .action(Some("Put it back")),
        ],
    );
    h.get_by_role_and_label(Role::ListBoxOption, "Your move of R4")
        .focus();
    h.run_steps(2);
    h.key_press(Key::Tab);
    h.run_steps(2);
    assert!(h.get_by_label("Put it back, Your move of R4").is_focused());
    h.key_press(Key::Enter);
    h.run_steps(3);
    assert_eq!(h.state().actions, 1);
    assert_eq!(h.state().clicks, 0, "the action is not a row click");
}

#[test]
fn a_disabled_row_takes_no_click_and_explains() {
    let t = Tokens::dark();
    let mut h = rows(
        t,
        320.0,
        vec![
            HistoryRowView::new(HistoryMark::Named, "Old version")
                .enabled(false)
                .tooltip(Some("This version is too old to open.")),
            HistoryRowView::new(HistoryMark::Named, "New version"),
        ],
    );
    let row = h.get_by_role_and_label(Role::ListBoxOption, "Old version");
    assert!(row.accesskit_node().is_disabled());
    assert!(
        row.accesskit_node()
            .description()
            .is_some_and(|d| d.contains("This version is too old to open.")),
        "the reason is in the description: {:?}",
        row.accesskit_node().description()
    );
    row.click();
    h.run_steps(3);
    assert_eq!(h.state().clicks, 0);
    // A press dismisses a tooltip until the pointer leaves.
    h.get_by_role_and_label(Role::ListBoxOption, "New version")
        .hover();
    h.run_steps(3);
    h.get_by_role_and_label(Role::ListBoxOption, "Old version")
        .hover();
    h.run_steps(70);
    assert!(
        painted(&h).iter().any(|s| s.contains("too old to open")),
        "{:?}",
        painted(&h)
    );
    let solo = rows(
        t,
        320.0,
        vec![HistoryRowView::new(HistoryMark::Named, "Old version").enabled(false)],
    );
    assert!(
        circle_fills(&solo).iter().all(|c| c.a() < 255),
        "the mark is drawn at the disabled opacity"
    );
}

/// Review rule 3 of the old line: a disabled row's action is disabled too.
#[test]
fn a_disabled_rows_action_is_disabled_too() {
    let t = Tokens::dark();
    let mut h = rows(
        t,
        360.0,
        vec![
            HistoryRowView::new(HistoryMark::NotAdded, "Your move of R4")
                .line(Some("Not added because Afnan removed R4"))
                .action(Some("Put it back"))
                .enabled(false),
        ],
    );
    let link = h.get_by_role_and_label(Role::Link, "Put it back, Your move of R4");
    assert!(link.accesskit_node().is_disabled(), "announced as disabled");
    let mut ink = None;
    testing::visit_shapes(h.output(), |shape| {
        if let Shape::Text(tx) = shape {
            if tx.galley.text() == "Put it back" {
                ink = Some(tx.override_text_color.unwrap_or(tx.fallback_color));
            }
        }
    });
    assert_eq!(
        ink,
        Some(t.colors.disabled_foreground),
        "drawn in the disabled colour"
    );
    h.key_press(Key::Tab);
    h.run_steps(3);
    assert!(
        !h.get_by_role_and_label(Role::Link, "Put it back, Your move of R4")
            .is_focused(),
        "not in the Tab order"
    );
    h.get_by_role_and_label(Role::Link, "Put it back, Your move of R4")
        .click();
    h.run_steps(3);
    assert_eq!(h.state().actions, 0);
}

#[test]
fn only_the_tab_stop_row_takes_focus() {
    let t = Tokens::dark();
    let mut h = rows(
        t,
        320.0,
        vec![
            HistoryRowView::new(HistoryMark::Named, "One").tab_stop(false),
            HistoryRowView::new(HistoryMark::Named, "Two"),
            HistoryRowView::new(HistoryMark::Named, "Three").tab_stop(false),
        ],
    );
    h.key_press(Key::Tab);
    h.run_steps(3);
    assert!(h
        .get_by_role_and_label(Role::ListBoxOption, "Two")
        .is_focused());
    h.key_press(Key::Tab);
    h.run_steps(3);
    for other in ["One", "Three"] {
        assert!(!h
            .get_by_role_and_label(Role::ListBoxOption, other)
            .is_focused());
    }
    // A row that is not a Tab stop still takes a click.
    h.get_by_role_and_label(Role::ListBoxOption, "One").click();
    h.run_steps(3);
    assert_eq!(h.state().clicks, 1);
}

#[test]
fn rtl_mirrors_the_mark_and_meta() {
    testing::steps(|case| {
        let t = case.tokens;
        let view = || {
            vec![
                HistoryRowView::new(HistoryMark::Safety, "Before reconnecting")
                    .line(Some("Joel"))
                    .meta(Some("2:45 PM")),
            ]
        };
        let build = |dir: theme::Direction| {
            let views = view();
            let mut h = testing::builder(t)
                .with_size(vec2(320.0, 80.0))
                .build_ui(move |ui| {
                    theme::set_direction(ui.ctx(), dir);
                    for v in &views {
                        let _ = history_row(ui, &t, "row", v);
                    }
                });
            h.run_steps(4);
            h
        };
        let mark_x = |h: &Harness<'_, ()>| {
            let mut x = None;
            testing::visit_shapes(h.output(), |shape| {
                if let Shape::Circle(c) = shape {
                    if c.fill == t.colors.muted {
                        x = Some(c.center.x);
                    }
                }
            });
            x.expect("the mark's disc")
        };
        let ltr = build(theme::Direction::Ltr);
        let mut rtl = build(theme::Direction::Rtl);
        let row = ltr
            .get_by_role_and_label(Role::ListBoxOption, "Before reconnecting")
            .rect();
        assert!(
            (mark_x(&ltr) + mark_x(&rtl) - (row.left() + row.right())).abs() < 1.0,
            "the mark mirrors about the row's centre"
        );
        let (ml, mr) = testing::text_span(&ltr, "2:45 PM");
        let (rl, rr) = testing::text_span(&rtl, "2:45 PM");
        assert!(
            ((ml + mr) + (rl + rr) - (row.left() + row.right()) * 2.0).abs() < 1.0,
            "the meta mirrors too: {ml}..{mr} and {rl}..{rr}"
        );
        assert!(mark_x(&rtl) > row.center().x && rr < mark_x(&rtl));
        case.snapshot(&mut rtl, "studio/history-row-rtl");
    });
}

#[test]
fn the_day_heading_has_no_count() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size(vec2(320.0, 80.0))
            .build_ui(move |ui| {
                history_day(ui, &t, "Tuesday 9 Dec");
            });
        h.run_steps(4);
        let node = h.get_by_role_and_label(Role::Heading, "Tuesday 9 Dec");
        assert_eq!(node.accesskit_node().level(), Some(3));
        let r = node.rect();
        assert!(r.width() > 200.0 && r.height() > 10.0, "{r:?}");
        let text = painted(&h);
        assert!(
            text.iter().all(|s| !s.contains('(')),
            "no count beside the label: {text:?}"
        );
        case.snapshot(&mut h, "studio/history-day");
    });
}

#[test]
fn the_legend_names_its_parts() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size(vec2(420.0, 60.0))
            .build_ui_state(
                move |ui, got: &mut Option<Rect>| {
                    *got = Some(compare_legend(ui, &t).rect);
                },
                None,
            );
        h.run_steps(4);
        let node = h.get_by_role_and_label(Role::Group, "Compare key").rect();
        let want = h.state().expect("the legend drew");
        assert!(
            (node.min - want.min).abs().max_elem() < 0.5
                && (node.max - want.max).abs().max_elem() < 0.5,
            "{node:?} vs {want:?}"
        );
        let text = painted(&h);
        for word in ["Added since", "Changed since", "Removed since"] {
            assert!(text.iter().any(|s| s == word), "{word} in {text:?}");
        }
        assert!(
            segment_colours(&h).contains(&t.studio.history.added),
            "dashed"
        );
        assert!(testing::stroke_colours(&h).contains(&t.studio.history.changed));
        assert!(rect_fills(&h).contains(&t.studio.history.removed));
        case.snapshot(&mut h, "studio/compare-legend");
    });
}

#[test]
fn the_compare_colours_are_the_themes_own() {
    let presets = [
        ("dark", Tokens::dark(), 0.54),
        ("light", Tokens::light(), 0.69),
        ("high-contrast dark", Tokens::high_contrast_dark(), 0.54),
        ("high-contrast light", Tokens::high_contrast_light(), 0.69),
    ];
    for (name, t, alpha) in presets {
        let h = &t.studio.history;
        if name == "dark" || name == "light" {
            assert_eq!(h.added, t.colors.success, "{name}");
            assert_eq!(h.changed, t.colors.warning, "{name}");
        }
        assert_eq!(
            h.removed,
            t.colors.muted_foreground.gamma_multiply(alpha),
            "{name}: the ghost follows muted_foreground"
        );
        // The ghost over the background, as the blend leaves it.
        let bg = t.colors.background;
        let over = Color32::from_rgb(
            (f32::from(h.removed.r()) + f32::from(bg.r()) * (1.0 - alpha)).round() as u8,
            (f32::from(h.removed.g()) + f32::from(bg.g()) * (1.0 - alpha)).round() as u8,
            (f32::from(h.removed.b()) + f32::from(bg.b()) * (1.0 - alpha)).round() as u8,
        );
        assert!(
            testing::contrast(over, bg) >= 3.0,
            "{name}: the ghost reaches 3:1, got {}",
            testing::contrast(over, bg)
        );
    }
}

#[test]
fn the_legend_swatches_are_sized_by_the_tokens() {
    let swatch_sizes = |t: Tokens| {
        let mut h = testing::builder(t)
            .with_size(vec2(420.0, 60.0))
            .build_ui(move |ui| {
                let _ = compare_legend(ui, &t);
            });
        h.run_steps(4);
        let mut sizes = Vec::new();
        testing::visit_shapes(h.output(), |shape| {
            if let Shape::Rect(r) = shape {
                if r.fill == t.studio.history.removed {
                    sizes.push(r.rect.size());
                }
            }
        });
        sizes
    };
    let mut t = Tokens::dark();
    assert_eq!(swatch_sizes(t), vec![vec2(14.0, 8.0)]);
    t.studio.history.swatch = vec2(20.0, 10.0);
    assert_eq!(swatch_sizes(t), vec![vec2(20.0, 10.0)]);
}

/// A button, a list of three rows with actions (B selected), a button.
fn three_row_list(t: Tokens) -> Harness<'static, St> {
    let mut h = testing::builder(t)
        .with_size(vec2(360.0, 260.0))
        .build_ui_state(
            move |ui, st: &mut St| {
                ui.button("Before");
                history_list(ui, &t, "versions", "Versions", |list| {
                    for (name, selected) in [("A", false), ("B", true), ("C", false)] {
                        let r = list.row(
                            HistoryRowView::new(HistoryMark::NotAdded, name)
                                .line(Some("Not added"))
                                .action(Some("Put it back"))
                                .selected(selected),
                        );
                        st.clicks += u32::from(r.row.clicked());
                        st.actions += u32::from(r.action);
                    }
                });
                ui.button("After");
            },
            St::default(),
        );
    h.run_steps(4);
    h
}

/// `n` entries: a day every 25th, a two-line row every 7th (i % 7 == 3), else a row titled "Row {i}".
fn long_items(n: usize) -> Vec<HistoryItem> {
    (0..n)
        .map(|i| {
            if i % 25 == 0 {
                HistoryItem::Day
            } else if i % 7 == 3 {
                HistoryItem::RowTwoLines
            } else {
                HistoryItem::Row
            }
        })
        .collect()
}

/// The item index of each row, in order.
fn row_items(items: &[HistoryItem]) -> Vec<usize> {
    (0..items.len())
        .filter(|&i| items[i] != HistoryItem::Day)
        .collect()
}

#[derive(Default)]
struct Win {
    window: HistoryWindow,
}

/// A 320×400 window over `items`; rows at `disabled` (item indices) are disabled.
fn window(t: Tokens, items: Vec<HistoryItem>, disabled: Vec<usize>) -> Harness<'static, Win> {
    let mut h = testing::builder(t)
        .with_size(vec2(320.0, 400.0))
        .build_ui_state(
            move |ui, st: &mut Win| {
                st.window =
                    history_list_window(ui, &t, "versions", "Versions", &items, |list, i| {
                        if items[i] == HistoryItem::Day {
                            list.day(&format!("Day {i}"));
                            return;
                        }
                        let title = format!("Row {i}");
                        let mut v = HistoryRowView::new(HistoryMark::Named, &title)
                            .enabled(!disabled.contains(&i));
                        if items[i] == HistoryItem::RowTwoLines {
                            v = v.line(Some("Second line"));
                        }
                        let _ = list.row(v);
                    });
            },
            Win::default(),
        );
    h.run_steps(4);
    h
}

fn press(h: &mut Harness<'_, Win>, key: Key, times: usize) {
    for _ in 0..times {
        h.key_press(key);
        h.run_steps(3);
    }
    h.run_steps(40);
}

#[test]
fn tab_enters_the_list_on_the_selected_row_and_its_action_only() {
    let t = Tokens::dark();
    let mut h = three_row_list(t);
    h.get_by_label("Before").focus();
    h.run_steps(2);
    let mut seen = Vec::new();
    for _ in 0..3 {
        h.key_press(Key::Tab);
        h.run_steps(3);
        let focused: Vec<String> = [
            ("A", Role::ListBoxOption),
            ("B", Role::ListBoxOption),
            ("C", Role::ListBoxOption),
            ("Put it back, A", Role::Link),
            ("Put it back, B", Role::Link),
            ("Put it back, C", Role::Link),
            ("After", Role::Button),
        ]
        .into_iter()
        .filter(|(l, r)| h.get_by_role_and_label(*r, l).is_focused())
        .map(|(l, _)| l.to_owned())
        .collect();
        seen.push(focused);
    }
    assert_eq!(
        seen,
        vec![vec!["B"], vec!["Put it back, B"], vec!["After"]],
        "Tab: the stop row, its action, then out of the list"
    );
    // Down from B moves to C; the next Tab is C's action.
    h.get_by_role_and_label(Role::ListBoxOption, "B").focus();
    h.run_steps(3);
    h.key_press(Key::ArrowDown);
    h.run_steps(3);
    assert!(h
        .get_by_role_and_label(Role::ListBoxOption, "C")
        .is_focused());
    h.key_press(Key::Tab);
    h.run_steps(3);
    assert!(h
        .get_by_role_and_label(Role::Link, "Put it back, C")
        .is_focused());
    // Shift+Tab from C's action goes back to row C.
    h.key_press_modifiers(egui::Modifiers::SHIFT, Key::Tab);
    h.run_steps(3);
    assert!(h
        .get_by_role_and_label(Role::ListBoxOption, "C")
        .is_focused());
}

#[test]
fn a_history_list_is_a_named_list_box_with_places_in_the_set() {
    let t = Tokens::dark();
    let h = three_row_list(t);
    h.get_by_role_and_label(Role::ListBox, "Versions");
    for (i, name) in ["A", "B", "C"].into_iter().enumerate() {
        let n = h.get_by_role_and_label(Role::ListBoxOption, name);
        assert_eq!(n.accesskit_node().position_in_set(), Some(i + 1), "{name}");
        assert_eq!(n.accesskit_node().size_of_set(), Some(3), "{name}");
    }
}

/// The title elides first: it ends before the meta begins, with a gap, in both
/// directions.
#[test]
fn the_title_ends_before_the_meta_with_a_gap_in_both_directions() {
    let t = Tokens::dark();
    let long: &'static str = Box::leak(
        "Named version of the board "
            .repeat(8)
            .trim_end()
            .to_owned()
            .into_boxed_str(),
    );
    let meta = "2:10\u{2013}2:45 PM";
    for dir in [theme::Direction::Ltr, theme::Direction::Rtl] {
        let mut h = testing::builder(t)
            .with_size(vec2(280.0, 80.0))
            .build_ui(move |ui| {
                theme::set_direction(ui.ctx(), dir);
                let v = HistoryRowView::new(HistoryMark::Named, long).meta(Some(meta));
                let _ = history_row(ui, &t, "row", &v);
            });
        h.run_steps(4);
        let (tl, tr) = testing::text_span(&h, long);
        let (ml, mr) = testing::text_span(&h, meta);
        if matches!(dir, theme::Direction::Ltr) {
            assert!(
                tr <= ml - t.spacing.s2 + 0.5,
                "LTR title {tl}..{tr} ends before meta {ml}..{mr} by a gap"
            );
        } else {
            assert!(
                tl >= mr + t.spacing.s2 - 0.5,
                "RTL title {tl}..{tr} starts after meta {ml}..{mr} by a gap"
            );
        }
    }
}

/// A list with a day heading and one of each row state that is not in the
/// other scenes: an action, a disabled action, an elided title with its meta, a
/// focused row.
fn states_scene(t: Tokens, dir: theme::Direction, snapshot: &str, case: &mut testing::Steps) {
    let long = "Named version of the board ".repeat(8);
    let long = long.trim_end().to_owned();
    let mut h = testing::builder(t)
        .with_size(vec2(360.0, 330.0))
        .build_ui(move |ui| {
            theme::set_direction(ui.ctx(), dir);
            history_list(ui, &t, "states", "Versions", |list| {
                list.day("Today");
                let _ = list.row(
                    HistoryRowView::new(HistoryMark::NotAdded, "Your move of R4")
                        .line(Some("Not added because Afnan removed R4"))
                        .action(Some("Put it back")),
                );
                let _ = list.row(
                    HistoryRowView::new(HistoryMark::NotAdded, "Your move of C2")
                        .line(Some("Not added"))
                        .action(Some("Put it back"))
                        .enabled(false)
                        .tooltip(Some("This version is too old to open.")),
                );
                let _ = list.row(
                    HistoryRowView::new(HistoryMark::Named, &long)
                        .meta(Some("2:10\u{2013}2:45 PM")),
                );
                let _ = list.row(
                    HistoryRowView::new(HistoryMark::Safety, "Focused row")
                        .line(Some("Before reconnecting"))
                        .meta(Some("1:05 PM")),
                );
            });
        });
    h.run_steps(4);
    // Reach the row by keyboard, so the ring shows: Tab into the list, then
    // Down past the disabled row to the last one.
    h.key_press(Key::Tab);
    h.run_steps(3);
    h.key_press(Key::ArrowDown);
    h.run_steps(3);
    h.key_press(Key::ArrowDown);
    h.run_steps(4);
    assert!(
        h.get_by_role_and_label(Role::ListBoxOption, "Focused row")
            .is_focused(),
        "the keyboard reached the last row"
    );
    case.snapshot(&mut h, snapshot);
}

#[test]
fn history_row_states_scene() {
    testing::steps(|case| {
        states_scene(
            case.tokens,
            theme::Direction::Ltr,
            "studio/history-row-states",
            case,
        );
    });
}

#[test]
fn history_row_states_scene_rtl() {
    testing::steps(|case| {
        states_scene(
            case.tokens,
            theme::Direction::Rtl,
            "studio/history-row-states-rtl",
            case,
        );
    });
}

#[test]
fn a_window_draws_only_what_shows_and_numbers_the_whole_set() {
    let h = window(Tokens::dark(), long_items(5000), vec![]);
    let n = h.query_all_by_role(Role::ListBoxOption).count();
    assert!((1..40).contains(&n), "drawn rows: {n}");
    let first = h.get_by_role_and_label(Role::ListBoxOption, "Row 1");
    assert_eq!(first.accesskit_node().position_in_set(), Some(1));
    assert_eq!(first.accesskit_node().size_of_set(), Some(4800));
    assert_eq!(h.state().window.start, 0);
    assert!(h.state().window.end < 60, "end {}", h.state().window.end);
}

#[test]
fn down_walks_across_the_window_edge() {
    let items = long_items(5000);
    let rows = row_items(&items);
    let mut h = window(Tokens::dark(), items, vec![]);
    h.get_by_role_and_label(Role::ListBoxOption, "Row 1")
        .focus();
    h.run_steps(2);
    press(&mut h, Key::ArrowDown, 40);
    let name = format!("Row {}", rows[40]);
    assert!(h
        .get_by_role_and_label(Role::ListBoxOption, &name)
        .is_focused());
    assert!(h.state().window.start > 0);
    assert!(h.state().window.focused);
}

#[test]
fn end_and_home_cross_the_whole_list() {
    let mut h = window(Tokens::dark(), long_items(5000), vec![]);
    h.get_by_role_and_label(Role::ListBoxOption, "Row 1")
        .focus();
    h.run_steps(2);
    press(&mut h, Key::End, 1);
    let last = h.get_by_role_and_label(Role::ListBoxOption, "Row 4999");
    assert!(last.is_focused());
    assert_eq!(last.accesskit_node().position_in_set(), Some(4800));
    press(&mut h, Key::Home, 1);
    assert!(h
        .get_by_role_and_label(Role::ListBoxOption, "Row 1")
        .is_focused());
}

#[test]
fn page_down_moves_ten_rows_across_the_window() {
    let items = long_items(5000);
    let rows = row_items(&items);
    let mut h = window(Tokens::dark(), items, vec![]);
    h.get_by_role_and_label(Role::ListBoxOption, "Row 1")
        .focus();
    h.run_steps(2);
    press(&mut h, Key::PageDown, 5);
    let name = format!("Row {}", rows[50]);
    assert!(h
        .get_by_role_and_label(Role::ListBoxOption, &name)
        .is_focused());
}

#[test]
fn end_lands_on_the_last_enabled_row_when_the_tail_is_disabled() {
    let mut h = window(Tokens::dark(), long_items(5000), vec![4997, 4998, 4999]);
    h.get_by_role_and_label(Role::ListBoxOption, "Row 1")
        .focus();
    h.run_steps(2);
    press(&mut h, Key::End, 1);
    assert!(h
        .get_by_role_and_label(Role::ListBoxOption, "Row 4996")
        .is_focused());
}

#[test]
fn clicking_a_row_focuses_it() {
    let mut h = three_row_list(Tokens::dark());
    h.get_by_role_and_label(Role::ListBoxOption, "A").click();
    h.run_steps(3);
    assert!(h
        .get_by_role_and_label(Role::ListBoxOption, "A")
        .is_focused());
}

#[test]
fn a_cut_title_shows_whole_on_hover_and_a_whole_one_does_not() {
    let t = Tokens::dark();
    let long: &'static str = Box::leak(
        "Named version of the board "
            .repeat(8)
            .trim_end()
            .to_owned()
            .into_boxed_str(),
    );
    let mut h = rows(
        t,
        280.0,
        vec![
            HistoryRowView::new(HistoryMark::Named, long).meta(Some("2:10\u{2013}2:45 PM")),
            HistoryRowView::new(HistoryMark::Named, "Short"),
        ],
    );
    let count = |h: &Harness<'_, St>, s: &str| painted(h).iter().filter(|p| *p == s).count();
    assert_eq!(count(&h, long), 1);
    // A whole title first, while no other tooltip can cover its row.
    h.get_by_role_and_label(Role::ListBoxOption, "Short")
        .hover();
    h.run_steps(70);
    assert_eq!(count(&h, "Short"), 1, "a whole title has no tooltip");
    assert!(h.query_by_role(Role::Tooltip).is_none());
    h.get_by_role_and_label(Role::ListBoxOption, long).hover();
    h.run_steps(70);
    assert_eq!(count(&h, long), 2, "the tooltip shows the whole title");
    assert!(h.query_by_role(Role::Tooltip).is_some());
}

#[test]
fn down_on_the_last_enabled_row_before_a_long_disabled_tail_keeps_focus() {
    // Items 4800..5000 are off: about 190 rows, far more than the window draws.
    let mut h = window(Tokens::dark(), long_items(5000), (4800..5000).collect());
    h.get_by_role_and_label(Role::ListBoxOption, "Row 1")
        .focus();
    h.run_steps(2);
    press(&mut h, Key::End, 1);
    h.run_steps(120);
    assert!(h
        .get_by_role_and_label(Role::ListBoxOption, "Row 4799")
        .is_focused());
    press(&mut h, Key::ArrowDown, 1);
    h.run_steps(200);
    assert!(
        h.query_by_role_and_label(Role::ListBoxOption, "Row 4799")
            .is_some_and(|n| n.is_focused()),
        "Down on the last enabled row keeps focus on it"
    );
    assert!(h.state().window.focused);
}

#[test]
fn tab_into_a_scrolled_window_lands_on_a_row_that_shows() {
    let mut h = window(Tokens::dark(), long_items(5000), vec![]);
    h.event(egui::Event::PointerMoved(egui::pos2(160.0, 200.0)));
    h.run_steps(2);
    for _ in 0..10 {
        h.event(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: vec2(0.0, -200.0),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Wheel,
            modifiers: egui::Modifiers::NONE,
        });
        h.run_steps(2);
    }
    h.run_steps(10);
    assert!(h.state().window.start > 0, "the wheel scrolled the window");
    h.key_press(Key::Tab);
    h.run_steps(4);
    let r = h
        .query_all_by_role(Role::ListBoxOption)
        .find(|n| n.is_focused())
        .expect("Tab focused a row")
        .rect();
    assert!(
        r.top() >= 0.0 && r.bottom() <= 400.0,
        "focused row at {r:?}"
    );
}

#[test]
fn down_skips_a_disabled_run_longer_than_the_window() {
    // Items 2..100 are off (about 94 rows); item 100 is a day, 101 the next row.
    let mut h = window(Tokens::dark(), long_items(5000), (2..100).collect());
    h.get_by_role_and_label(Role::ListBoxOption, "Row 1")
        .focus();
    h.run_steps(2);
    press(&mut h, Key::ArrowDown, 1);
    assert!(h
        .get_by_role_and_label(Role::ListBoxOption, "Row 101")
        .is_focused());
    assert!(h.state().window.start > 0);
}

#[test]
fn a_pending_move_stops_when_focus_leaves_the_list() {
    let t = Tokens::dark();
    let items = long_items(5000);
    let mut h = testing::builder(t)
        .with_size(vec2(320.0, 400.0))
        .build_ui_state(
            move |ui, st: &mut Win| {
                let _ = ui.add(egui::Button::new("Outside"));
                st.window =
                    history_list_window(ui, &t, "versions", "Versions", &items, |list, i| {
                        if items[i] == HistoryItem::Day {
                            list.day(&format!("Day {i}"));
                            return;
                        }
                        let title = format!("Row {i}");
                        let _ = list.row(
                            HistoryRowView::new(HistoryMark::Named, &title)
                                .enabled(!(2..100).contains(&i)),
                        );
                    });
            },
            Win::default(),
        );
    h.run_steps(4);
    h.get_by_role_and_label(Role::ListBoxOption, "Row 1")
        .focus();
    h.run_steps(2);
    // Items 2..100 are off, so ArrowDown walks several passes to Row 101.
    h.key_press(Key::ArrowDown);
    h.run_steps(1);
    // Still walking: the target row is not focused yet.
    assert!(h
        .query_by_role_and_label(Role::ListBoxOption, "Row 101")
        .is_none_or(|n| !n.is_focused()));
    h.get_by_label("Outside").focus();
    h.run_steps(40);
    assert!(h.get_by_label("Outside").is_focused());
    assert!(h
        .query_by_role_and_label(Role::ListBoxOption, "Row 101")
        .is_none_or(|n| !n.is_focused()));
}

#[test]
fn page_down_into_a_disabled_tail_lands_on_the_last_enabled_row() {
    let items = long_items(60); // 57 rows; the last three (items 57..=59) are off
    let rows = row_items(&items);
    let n = rows.len();
    let mut h = window(Tokens::dark(), items, rows[n - 3..].to_vec());
    h.get_by_role_and_label(Role::ListBoxOption, "Row 1")
        .focus();
    h.run_steps(2);
    press(&mut h, Key::ArrowDown, n - 11);
    let from = format!("Row {}", rows[n - 11]);
    assert!(h
        .get_by_role_and_label(Role::ListBoxOption, &from)
        .is_focused());
    // The PageDown target (the last row) is not drawn yet, so the window's own
    // jump runs, not the roving group.
    let last = format!("Row {}", rows[n - 1]);
    assert!(h
        .query_by_role_and_label(Role::ListBoxOption, &last)
        .is_none());
    press(&mut h, Key::PageDown, 1);
    let on = format!("Row {}", rows[n - 4]);
    assert!(h
        .get_by_role_and_label(Role::ListBoxOption, &on)
        .is_focused());
}

#[test]
fn a_keyed_row_keeps_focus_when_a_row_is_added_before_it() {
    let t = Tokens::dark();
    let mut h = testing::builder(t)
        .with_size(vec2(320.0, 300.0))
        .build_ui_state(
            move |ui, keys: &mut Vec<&'static str>| {
                history_list(ui, &t, "versions", "Versions", |list| {
                    for k in keys.iter() {
                        let _ = list.row_keyed(*k, HistoryRowView::new(HistoryMark::Named, k));
                    }
                });
            },
            vec!["B", "C"],
        );
    h.run_steps(4);
    h.get_by_role_and_label(Role::ListBoxOption, "B").focus();
    h.run_steps(3);
    h.state_mut().insert(0, "A");
    h.run_steps(4);
    assert!(h
        .get_by_role_and_label(Role::ListBoxOption, "B")
        .is_focused());
}
