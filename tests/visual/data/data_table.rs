use egui::{vec2, Color32, Rect};
use tokito_ui::testing::inspect::*;
use tokito_ui::{components::*, testing, Tokens};

use egui::Pos2;

#[test]
fn flex_columns_take_the_remainder_but_never_drop_below_their_minimum() {
    testing::steps(|case| {
        let cols = [
            DataColumn::new("a", ColumnWidth::Fixed(100.0)),
            DataColumn::new("b", ColumnWidth::Flex(50.0)),
            DataColumn::new("c", ColumnWidth::Flex(150.0)),
        ];
        let w = column_widths(&cols, &[], 500.0);
        assert_eq!(w, vec![100.0, 100.0, 300.0]);
        // Narrower than the fixed + minimums: minimums hold (content clips).
        let w = column_widths(&cols, &[], 200.0);
        assert_eq!(w, vec![100.0, 50.0, 150.0]);
        case.render(
            "data/flex_columns_take_the_remainder_but_never_drop_below_their_minimum",
            [470.0, 150.0],
            |ui, t| {
                let columns = [
                    DataColumn::new("Part", ColumnWidth::Flex(100.0)),
                    DataColumn::new("Priced", ColumnWidth::Fixed(96.0)),
                ];
                let _ = data_table(
                    ui,
                    t,
                    "table",
                    &columns,
                    &mut SortState::default(),
                    DataTable::new(2, 36.0),
                    |row, i| {
                        row.col(|ui| {
                            ui.label(["AP2112", "SOT-23"][i]);
                        });
                        row.col(|ui| {
                            ui.label("$0.40");
                        });
                    },
                );
            },
        );
    });
}

#[test]
fn toolbar_controls_share_one_centre_line_and_the_left_field_shrinks() {
    testing::steps(|case| {
        let palette = case.tokens;
        let ctx = egui::Context::default();
        let t = palette;
        ctx.set_fonts(testing::fonts());
        let _ = testing::measure(&ctx, egui::RawInput::default(), |_| {});
        let mut widths = Vec::new();
        for width in [900.0_f32, 520.0] {
            let (mut chip, mut field, mut field_w) = (Rect::NOTHING, Rect::NOTHING, 0.0);
            let (mut add, mut more, mut boards) = (Rect::NOTHING, Rect::NOTHING, Rect::NOTHING);
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(width, 200.0))),
                ..Default::default()
            };
            let _ = testing::measure(&ctx, input, |ui| {
                let mut q = String::new();
                toolbar(
                    ui,
                    &t,
                    34.0,
                    |ui| {
                        chip = filter_chip(ui, &t, "All", Some(7), true, None, 34.0).rect;
                        field_w = ui.available_width().min(280.0);
                        field = search_field(ui, &t, "tb_q", &mut q, "Filter", field_w).rect;
                    },
                    |ui| {
                        add = text_button(ui, &t, ButtonKind::Primary, "Add part", 34.0).rect;
                        more = icon_text_button(ui, &t, ButtonKind::Secondary, "x", "", 34.0).rect;
                        // The inner text edit's rect: centred in the 34 px field.
                        boards = number_input(
                            ui,
                            &t,
                            "tb_n",
                            "Boards",
                            1,
                            1,
                            9,
                            64.0,
                            NumberInputStyle::Field,
                        )
                        .response
                        .rect;
                    },
                );
            });
            let cy = chip.center().y;
            for r in [chip, field, add, more, boards] {
                assert!((r.center().y - cy).abs() < 0.5, "{r:?} off the centre line");
            }
            // (`search_field` / `number_input` report their inner text
            // edit, centred in a 34 px frame; the rest are the control.)
            for r in [chip, add, more] {
                assert!((r.height() - 34.0).abs() < 0.5, "{r:?} not 34 tall");
            }
            // The "⋯" is a square button.
            assert!((more.width() - 34.0).abs() < 0.5);
            // The field (chip, gap, then `field_w` wide) never runs under
            // the right-hand group, and is what gives way when narrow.
            let right_start = [add, more, boards]
                .iter()
                .map(|r| r.left())
                .fold(f32::MAX, f32::min);
            let field_right = chip.right() + t.spacing.s2 + field_w;
            assert!(
                field_right <= right_start - t.spacing.s4 + 0.5,
                "field ends at {field_right}, right group starts at {right_start}"
            );
            widths.push(field_w);
        }
        assert_eq!(widths[0], 280.0);
        assert!(widths[1] < 280.0, "the field shrinks first: {widths:?}");
        case.render(
            "data/toolbar_controls_share_one_centre_line_and_the_left_field_shrinks",
            [470.0, 150.0],
            |ui, t| {
                toolbar(
                    ui,
                    t,
                    t.sizes.header_height,
                    |ui| {
                        ui.label("Results");
                    },
                    |ui| {
                        ui.button("Export").clicked();
                    },
                );
            },
        );
    });
}

#[test]
fn a_column_is_never_narrower_than_its_header_needs() {
    testing::steps(|case| {
        let cols = [
            DataColumn::new("a", ColumnWidth::Fixed(60.0)),
            DataColumn::new("b", ColumnWidth::Flex(50.0)),
            DataColumn::new("c", ColumnWidth::Fixed(100.0)),
        ];
        // A 60 px fixed column whose caption needs 72 grows to 72; the flex
        // column's minimum rises to its caption too and it absorbs the rest.
        let w = column_widths(&cols, &[72.0, 90.0, 40.0], 400.0);
        assert_eq!(w, vec![72.0, 228.0, 100.0]);
        let w = column_widths(&cols, &[72.0, 90.0, 40.0], 100.0);
        assert_eq!(w, vec![72.0, 90.0, 100.0]);
        case.render(
            "data/a_column_is_never_narrower_than_its_header_needs",
            [470.0, 150.0],
            |ui, t| {
                let columns = [
                    DataColumn::new("Part", ColumnWidth::Flex(100.0)),
                    DataColumn::new("Distributor name", ColumnWidth::Fixed(48.0)),
                ];
                let _ = data_table(
                    ui,
                    t,
                    "table",
                    &columns,
                    &mut SortState::default(),
                    DataTable::new(2, 36.0),
                    |row, i| {
                        row.col(|ui| {
                            ui.label(["AP2112", "SOT-23"][i]);
                        });
                        row.col(|ui| {
                            ui.label(["Mouser", "DigiKey"][i]);
                        });
                    },
                );
            },
        );
    });
}

#[test]
fn headers_fit_their_columns_in_a_rendered_table() {
    testing::steps(|case| {
        let palette = case.tokens;
        // "Priced" in a 60 px column with 14 px cell padding used to render
        // as "RICED": the caption was clipped to the 32 px inner rect.
        let ctx = egui::Context::default();
        let t = palette;
        let mut checked = false;
        let _ = testing::measure(&ctx, egui::RawInput::default(), |ui| {
            let cols = [
                DataColumn::new("Distributor", ColumnWidth::Flex(110.0)).unsorted(),
                DataColumn::numeric("Unit @2500", ColumnWidth::Fixed(60.0)).unsorted(),
                DataColumn::numeric("Priced", ColumnWidth::Fixed(60.0)).unsorted(),
            ];
            let need = header_min_widths(ui, &t, &cols, 14.0);
            let widths = column_widths(&cols, &need, 420.0);
            for (col, (w, n)) in cols.iter().zip(widths.iter().zip(&need)) {
                // The caption's own width fits inside the padded cell.
                let g = ui.fonts_mut(|f| {
                    f.layout_job(caption_job(&t, col.label, t.colors.subtle_foreground))
                });
                assert!(*w - 28.0 + 0.5 >= g.size().x, "{} clips", col.label);
                assert!(*w >= *n);
            }
            assert!(widths[2] > 60.0, "\"Priced\" needed more than 60 px");
            checked = true;
        });
        assert!(checked);
        case.render(
            "data/headers_fit_their_columns_in_a_rendered_table",
            [470.0, 150.0],
            |ui, t| {
                let columns = [
                    DataColumn::new("Part", ColumnWidth::Flex(100.0)),
                    DataColumn::numeric("Unit @2500", ColumnWidth::Fixed(48.0)),
                ];
                let _ = data_table(
                    ui,
                    t,
                    "table",
                    &columns,
                    &mut SortState::default(),
                    DataTable::new(2, 36.0),
                    |row, i| {
                        row.col(|ui| {
                            ui.label(["AP2112", "SOT-23"][i]);
                        });
                        row.col(|ui| {
                            ui.label("$0.40");
                        });
                    },
                );
            },
        );
    });
}

#[test]
fn a_fit_column_widens_to_its_widest_value() {
    testing::steps(|case| {
        let palette = case.tokens;
        let ctx = egui::Context::default();
        let t = palette;
        let mut checked = false;
        let _ = testing::measure(&ctx, egui::RawInput::default(), |ui| {
            let totals = vec!["₹4,840.00".to_string(), "₹9,50,681.25".to_string()];
            let cols = [
                DataColumn::new("Distributor", ColumnWidth::Flex(110.0)).unsorted(),
                DataColumn::numeric("Total", ColumnWidth::Fixed(60.0))
                    .unsorted()
                    .fit_values(&totals),
            ];
            let need = header_min_widths(ui, &t, &cols, 10.0);
            let widths = column_widths(&cols, &need, 420.0);
            let widest = ui
                .painter()
                .layout_no_wrap(
                    totals[1].clone(),
                    egui::FontId::proportional(13.0),
                    Color32::WHITE,
                )
                .size()
                .x;
            assert!(widths[1] - 20.0 + 0.5 >= widest, "{widths:?} < {widest}");
            // The flex column gives way.
            assert!((widths[0] + widths[1] - 420.0).abs() < 0.5);
            checked = true;
        });
        assert!(checked);
        case.render(
            "data/a_fit_column_widens_to_its_widest_value",
            [470.0, 150.0],
            |ui, t| {
                let totals = ["₹4,840.00".to_string(), "₹9,50,681.25".to_string()];
                let columns = [
                    DataColumn::new("Part", ColumnWidth::Flex(100.0)),
                    DataColumn::numeric("Total", ColumnWidth::Fixed(60.0)).fit_values(&totals),
                ];
                let _ = data_table(
                    ui,
                    t,
                    "table",
                    &columns,
                    &mut SortState::default(),
                    DataTable::new(2, 36.0),
                    |row, i| {
                        row.col(|ui| {
                            ui.label(["AP2112", "SOT-23"][i]);
                        });
                        row.col(|ui| {
                            ui.label(egui::RichText::new(&totals[i]).size(t.typography.label));
                        });
                    },
                );
            },
        );
    });
}

/// Paint `lines` in a `width`-wide left-to-right cell; return what the
/// cell allocated.
fn cell_rect(
    palette: Tokens,
    width: f32,
    lines: impl Fn(&Tokens) -> Vec<CellText<'static>>,
) -> Rect {
    let ctx = egui::Context::default();
    let t = palette;
    let mut out = Rect::NOTHING;
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(width, 200.0))),
        ..Default::default()
    };
    let _ = testing::measure(&ctx, input, |ui| {
        out = cell_text(ui, &lines(&t)).rect;
    });
    out
}

#[test]
fn a_line_badge_sits_on_its_own_line_and_never_elides_the_others() {
    testing::steps(|case| {
        let palette = case.tokens;
        let sku = |t: &Tokens| {
            CellText::new("497-6063-1-ND", t.colors.muted_foreground)
                .size(11.0)
                .mono()
        };
        // Without a badge: the SKU line's width.
        let plain = cell_rect(palette, 400.0, |t| {
            vec![CellText::new("DigiKey", t.colors.foreground), sku(t)]
        });
        // With a badge on the first line only: the block widens to the
        // badged line, but no wider than needed — the SKU keeps its width.
        let badged = cell_rect(palette, 400.0, |t| {
            vec![
                CellText::new("DigiKey", t.colors.foreground).badge(t, "Best", PillStyle::Solid),
                sku(t),
            ]
        });
        assert!(badged.width() >= plain.width());
        let ctx = egui::Context::default();
        let _ = testing::measure(&ctx, egui::RawInput::default(), |ui| {
            let sku_w = ui
                .painter()
                .layout_no_wrap(
                    "497-6063-1-ND".into(),
                    egui::FontId::monospace(11.0),
                    Color32::WHITE,
                )
                .size()
                .x;
            assert!(badged.width() >= sku_w - 0.5, "SKU line was squeezed");
        });
        // The pill is taller than a 13 px line, so the badged line grows
        // the block a little rather than overlapping the SKU below.
        assert!(badged.height() >= plain.height());
        case.render(
            "data/a_line_badge_sits_on_its_own_line_and_never_elides_the_others",
            [470.0, 150.0],
            |ui, t| {
                cell_text(
                    ui,
                    &[
                        sku(t),
                        CellText::new("In stock", t.colors.subtle_foreground),
                    ],
                );
            },
        );
    });
}

#[test]
fn result_rows_keep_one_height_with_or_without_extras() {
    testing::steps(|case| {
        let palette = case.tokens;
        let ctx = egui::Context::default();
        let t = palette;
        let mut heights = Vec::new();
        let _ = testing::measure(&ctx, egui::RawInput::default(), |ui| {
            let plain = result_row(ui, &t, "a", &ResultRow::new("LM358"));
            let rich = result_row(
                ui,
                &t,
                "b",
                &ResultRow::new("STM32F103C8T6")
                    .mono()
                    .aside("STMicroelectronics")
                    .badge("Exact", PillStyle::Tone(BannerKind::Accent))
                    .badge("Obsolete", PillStyle::Tone(BannerKind::Warning))
                    .subtitle("ARM Cortex-M3 MCU")
                    .meta("₹787.33 · 7,606 in stock")
                    .chip("LQFP-48"),
            );
            let skeleton = result_row_skeleton(ui, &t, 0);
            heights = vec![
                plain.rect.height(),
                rich.rect.height(),
                skeleton.rect.height(),
            ];
        });
        assert_eq!(heights, vec![case.tokens.sizes.result_row_height; 3]);
        case.render(
            "data/result_rows_keep_one_height_with_or_without_extras",
            [470.0, 150.0],
            |ui, t| {
                result_row(ui, t, "one", &ResultRow::new("AP2112"));
                result_row(
                    ui,
                    t,
                    "two",
                    &ResultRow::new("AP2112")
                        .subtitle("Regulator")
                        .chip("In stock"),
                );
            },
        );
    });
}

fn table_height(t: &Tokens, header: Option<f32>) -> f32 {
    let ctx = egui::Context::default();
    ctx.set_fonts(testing::fonts());
    let mut height = 0.0;
    let _ = testing::measure(&ctx, egui::RawInput::default(), |ui| {
        let columns = [DataColumn::new("Part", ColumnWidth::Flex(100.0))];
        let mut table = DataTable::new(2, 36.0).scroll(false);
        if let Some(h) = header {
            table = table.header_height(h);
        }
        let _ = data_table(
            ui,
            t,
            "table",
            &columns,
            &mut SortState::default(),
            table,
            |row, _| {
                row.col(|ui| {
                    ui.label("AP2112");
                });
            },
        );
        height = ui.min_rect().height();
    });
    height
}

#[test]
fn a_table_header_follows_the_theme_unless_the_caller_sets_it() {
    testing::steps(|case| {
        let mut t = case.tokens;
        let default = table_height(&t, None);
        t.sizes.table_header_height += 40.0;
        let themed = table_height(&t, None);
        assert!(
            (themed - default - 40.0).abs() < 0.5,
            "a taller themed header grows the table: {default} -> {themed}"
        );
        let explicit = table_height(&t, Some(60.0));
        let explicit_default = table_height(&case.tokens, Some(60.0));
        assert!(
            (explicit - explicit_default).abs() < 0.5,
            "an explicit header height ignores the theme: {explicit} vs {explicit_default}"
        );
        case.render(
            "data/a_table_header_follows_the_theme_unless_the_caller_sets_it",
            [300.0, 200.0],
            |ui, _| {
                let columns = [DataColumn::new("Part", ColumnWidth::Flex(100.0))];
                let _ = data_table(
                    ui,
                    &t,
                    "table",
                    &columns,
                    &mut SortState::default(),
                    DataTable::new(2, 36.0).scroll(false),
                    |row, _| {
                        row.col(|ui| {
                            ui.label("AP2112");
                        });
                    },
                );
            },
        );
    });
}

#[test]
fn a_row_reports_its_rect() {
    let t = Tokens::dark();
    let mut h = testing::builder(t)
        .with_size(vec2(400.0, 160.0))
        .build_ui_state(
            move |ui, rects: &mut Vec<(usize, Rect)>| {
                rects.clear();
                rects.push((
                    usize::MAX,
                    Rect::from_min_size(egui::Pos2::ZERO, vec2(ui.available_width(), 0.0)),
                ));
                let columns = [
                    DataColumn::new("A", ColumnWidth::Fixed(100.0)),
                    DataColumn::new("B", ColumnWidth::Fixed(100.0)),
                    DataColumn::new("C", ColumnWidth::Flex(100.0)),
                ];
                // A box shorter than the window, so a row clipped to the table
                // body differs from one clipped to the screen.
                let boxed = ui.allocate_ui(vec2(ui.available_width(), 100.0), |ui| {
                    let _ = data_table(
                        ui,
                        &t,
                        "rect-table",
                        &columns,
                        &mut SortState::default(),
                        DataTable::new(5, 36.0),
                        |row, i| {
                            rects.push((i, row.rect()));
                            for _ in 0..3 {
                                row.col(|ui| {
                                    ui.label("x");
                                });
                            }
                        },
                    );
                });
                rects.push((usize::MAX - 1, boxed.response.rect));
            },
            Vec::new(),
        );
    h.run_steps(3);
    let rects = h.state().clone();
    let get = |i: usize| rects.iter().find(|(n, _)| *n == i).map(|(_, r)| *r);
    let avail = get(usize::MAX).expect("width recorded").width();
    let r0 = get(0).expect("row 0 is built");
    let r1 = get(1).expect("row 1 is built");
    let columns = [
        DataColumn::new("A", ColumnWidth::Fixed(100.0)),
        DataColumn::new("B", ColumnWidth::Fixed(100.0)),
        DataColumn::new("C", ColumnWidth::Flex(100.0)),
    ];
    let sum: f32 = column_widths(&columns, &[], avail).iter().sum();
    assert!(
        (r0.width() - sum).abs() <= 1.0,
        "row 0 is {r0:?}, the columns sum to {sum}"
    );
    assert!(r0.height() > 0.0 && r1.height() > 0.0);
    assert!(
        r0.intersect(r1).height() <= 0.5,
        "rows overlap: {r0:?} {r1:?}"
    );
    assert!(r1.top() >= r0.bottom() - 0.5);
    let body = get(usize::MAX - 1).expect("table box recorded");
    assert!(
        body.height() < 160.0,
        "the box must be shorter than the window: {body:?}"
    );
    let mut seen = 0;
    for i in 0..5 {
        if let Some(r) = get(i) {
            if r.width() > 0.0 && r.height() > 0.0 {
                seen += 1;
                assert!(
                    r.bottom() <= body.bottom() + 0.5 && r.top() >= body.top() - 0.5,
                    "row {i} reports {r:?} outside the table body {body:?}"
                );
            }
        }
    }
    assert!(
        seen >= 2,
        "too few visible rows ({seen}) to check the bound"
    );
}
