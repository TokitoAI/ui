use egui::{vec2, Id, Key, Modifiers, Role};
use egui_kittest::kittest::{NodeT, Queryable};
use tokito_ui::{components::*, icons::ph, testing, theme};

#[test]
fn tree_disclosure_and_selection() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t).with_size([370., 220.]).build_ui_state(
            move |ui, state: &mut TreeState| {
                let children = [
                    TreeNode::new(Id::unique("a"), "Analog").disabled(true),
                    TreeNode::new(Id::unique("p"), "Power"),
                ];
                let nodes = [
                    TreeNode::new(Id::unique("root"), "Projects")
                        .glyph(ph::FOLDER_SIMPLE)
                        .children(&children),
                    TreeNode::new(Id::unique("z"), "Sources"),
                ];
                let _ = tree_view(
                    ui,
                    &t,
                    "tree",
                    &nodes,
                    state,
                    TreeOptions::new("Folders").selection(DataSelection::Multiple),
                );
            },
            TreeState::default(),
        );
        h.run_steps(3);
        case.snapshot(&mut h, "data/tree-closed");
        h.get_by_role(Role::Tree).focus();
        h.run_steps(2);
        case.snapshot(&mut h, "data/tree-focus");
        h.key_press(Key::ArrowRight);
        h.run_steps(2);
        assert!(h.state().expanded.contains(&Id::unique("root")));
        assert!(h.get_by_label("Analog").accesskit_node().is_disabled());
        case.snapshot(&mut h, "data/tree-open");
        h.key_press(Key::ArrowRight);
        h.run_steps(2);
        assert_eq!(h.state().active, Some(Id::unique("p")));
        case.snapshot(&mut h, "data/tree-first-child");
        h.key_press(Key::Space);
        h.run_steps(2);
        assert!(h.state().selected.contains(&Id::unique("p")));
        case.snapshot(&mut h, "data/tree-selected");
        h.key_press_modifiers(Modifiers::SHIFT, Key::ArrowDown);
        h.run_steps(2);
        assert_eq!(h.state().selected.len(), 2);
        case.snapshot(&mut h, "data/tree-range");
        h.key_press(Key::Home);
        h.run_steps(2);
        case.snapshot(&mut h, "data/tree-home");
        h.key_press(Key::ArrowLeft);
        h.run_steps(2);
        assert!(h.state().expanded.is_empty());
        case.snapshot(&mut h, "data/tree-collapse");
        h.key_press(Key::End);
        h.run_steps(2);
        assert_eq!(h.state().active, Some(Id::unique("z")));
        case.snapshot(&mut h, "data/tree-end");
    });
}
#[test]
fn grid_is_windowed_and_keyed() {
    #[derive(Default)]
    struct Model {
        grid: GridState,
        built: usize,
        matching: usize,
    }
    testing::steps(|case| {
        let t = case.tokens;
        let keys = (0..10000).map(Id::unique).collect::<Vec<_>>();
        let mut h = testing::builder(t).with_size([620., 420.]).build_ui_state(
            move |ui, s: &mut Model| {
                let cols = [
                    GridColumn::new(
                        Id::unique("n"),
                        DataColumn::new("Name", ColumnWidth::Flex(100.)),
                    ),
                    GridColumn::new(
                        Id::unique("v"),
                        DataColumn::numeric("Count", ColumnWidth::Flex(100.)),
                    ),
                ];
                s.built = 0;
                let opts = GridOptions::new("Stock", &keys, 1)
                    .striped(true)
                    .selection(DataSelection::Multiple)
                    .search(&|i, q| format!("R{i}").contains(q))
                    .compare(&|_, a, b| a.cmp(&b))
                    .disabled(&|i| i == 1)
                    .tone(&|i| {
                        if i == 3 {
                            RowTone::Attention
                        } else {
                            RowTone::Normal
                        }
                    })
                    .footer(t.sizes.control_md, |ui| {
                        ui.label("Total inventory");
                    });
                let response = data_grid(ui, &t, "stock", &cols, &mut s.grid, opts, |ui, i, c| {
                    if c == 0 {
                        s.built += 1;
                        ui.label(format!("R{i}"));
                    } else {
                        ui.label(i.to_string());
                    }
                });
                s.matching = response.matching;
            },
            Model::default(),
        );
        h.run_steps(3);
        assert!((1..30).contains(&h.state().built));
        assert_eq!(h.state().matching, 10000);
        case.snapshot(&mut h, "data/grid-window");
        h.get_by_role(Role::Grid).focus();
        h.run_steps(2);
        case.snapshot(&mut h, "data/grid-focus");
        h.key_press(Key::ArrowDown);
        h.run_steps(2);
        assert_eq!(h.state().grid.active.unwrap().0, Id::unique(2));
        case.snapshot(&mut h, "data/grid-skip-disabled");
        h.key_press(Key::Space);
        h.run_steps(2);
        assert!(h.state().grid.selected.contains(&Id::unique(2)));
        case.snapshot(&mut h, "data/grid-mixed");
        h.key_press_modifiers(Modifiers::COMMAND, Key::End);
        h.run_steps(3);
        assert_eq!(h.state().grid.active.unwrap().0, Id::unique(9999));
        assert!(h.query_by_label("R9999").is_some());
        case.snapshot(&mut h, "data/grid-last");
        h.state_mut().grid.filter = "R99".into();
        h.run_steps(3);
        assert_eq!(h.state().matching, 111);
        case.snapshot(&mut h, "data/grid-filtered");
        h.state_mut().grid.page_size = std::num::NonZeroUsize::new(5);
        h.run_steps(3);
        h.get_by_label("Next").click();
        h.run_steps(3);
        assert_eq!(h.state().grid.page, 1);
        case.snapshot(&mut h, "data/grid-page");
        h.get_by_label("Count").click();
        h.run_steps(3);
        assert_eq!(h.state().grid.sort.dir, SortDir::Asc);
        assert_eq!(h.state().grid.page, 0);
        case.snapshot(&mut h, "data/grid-ascending");
        h.get_by_label("Count").click();
        h.run_steps(3);
        assert_eq!(h.state().grid.sort.dir, SortDir::Desc);
        case.snapshot(&mut h, "data/grid-descending");
        h.get_by_label("Columns").click();
        h.run_steps(3);
        case.snapshot(&mut h, "data/grid-columns");
        h.state_mut().grid.hidden.insert(Id::unique("v"));
        h.key_press(Key::Escape);
        h.run_steps(3);
        assert_eq!(h.state().grid.sort.dir, SortDir::None);
        case.snapshot(&mut h, "data/grid-hidden");
        h.state_mut().grid.filter = "none".into();
        h.run_steps(3);
        assert_eq!(h.state().matching, 0);
        case.snapshot(&mut h, "data/grid-no-match");
    });
}
#[test]
fn reading_and_copying_source() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t).with_size([410., 390.]).build_ui_state(
            move |ui, requested: &mut bool| {
            let sample = "fn main() {\n    // Vérifier\n    println!(\"Ready\");\n}";
            let rust = CodeBlock::new("Rust sample",sample).filename("main.rs").language("rs").line_numbers(true).highlight_lines(&[2..=3]);
            let r = code_block(ui, &t, "source", rust);
            *requested|=r.copy_requested;
            let text = "A string with an unknown language that wraps at the right edge without clipping.";
            let plain = CodeBlock::new("Text",text).language("unknown").wrap(true).copyable(false);
            let _ = code_block(ui,&t,"text",plain);
        },false);
        h.run_steps(3);
        case.snapshot(&mut h, "data/code");
        h.get_by_label("Copy code").focus();
        h.run_steps(2);
        case.snapshot(&mut h, "data/code-focus");
        h.key_press(Key::Enter);
        h.run_steps(3);
        assert!(*h.state());
        case.snapshot(&mut h, "data/code-copy");
    });
}
#[test]
fn density_and_direction() {
    for rtl in [false, true] {
        testing::snapshot_both(
            if rtl {
                "data/density-rtl"
            } else {
                "data/density"
            },
            vec2(530., 1360.),
            |ui, t| {
                if rtl {
                    theme::set_direction(ui.ctx(), theme::Direction::Rtl);
                }
                let start = theme::vertical(ui.ctx());
                ui.with_layout(start, |ui| {
                    for density in [
                        DataDensity::Compact,
                        DataDensity::Default,
                        DataDensity::Comfortable,
                    ] {
                        ui.push_id(format!("{density:?}"), |ui| {
                            caption_label(ui, t, &format!("{density:?}"));
                            let row = vec2(ui.available_width(), ui.spacing().interact_size.y);
                            let layout = theme::horizontal(ui.ctx(), egui::Align::Min);
                            ui.allocate_ui_with_layout(row, layout, |ui| {
                                for (i, (highlighted, clickable)) in
                                    [(false, false), (false, true), (true, false), (true, true)]
                                        .into_iter()
                                        .enumerate()
                                {
                                    stat_tile_with(
                                        ui,
                                        t,
                                        i,
                                        StatTile::new("Stock", "8,301")
                                            .width(115.)
                                            .description("Available")
                                            .density(density)
                                            .highlighted(highlighted)
                                            .clickable(clickable),
                                    );
                                }
                            });
                            let cols = [
                                DataColumn::new("Component", ColumnWidth::Flex(120.)),
                                DataColumn::numeric("Price", ColumnWidth::Fixed(100.)),
                            ];
                            table(
                                ui,
                                t,
                                "parts",
                                &cols,
                                Table::new("Parts", 2)
                                    .caption("Material costs")
                                    .footer(&["Total", "$8"])
                                    .density(density)
                                    .striped(true),
                                |row, i| {
                                    row.col(|ui| {
                                        cell_text(
                                            ui,
                                            &[CellText::new(
                                                ["Resistor", "Diode"][i],
                                                t.colors.foreground,
                                            )
                                            .badge(
                                                t,
                                                "In stock",
                                                PillStyle::Tone(BannerKind::Success),
                                            )],
                                        );
                                    });
                                    row.col(|ui| {
                                        ui.label("$4");
                                    });
                                },
                            );
                            let nodes = [
                                TreeNode::new(Id::unique("r"), "Board").glyph(ph::FOLDER_SIMPLE)
                            ];
                            let _ = tree_view(
                                ui,
                                t,
                                "files",
                                &nodes,
                                &mut TreeState::default(),
                                TreeOptions::new("Files").density(density),
                            );
                            let _ = code_block(
                                ui,
                                t,
                                "sample",
                                CodeBlock::new("Sample", "let a = 2;")
                                    .density(density)
                                    .copyable(false),
                            );
                        });
                    }
                });
            },
        );
    }
}
#[test]
fn data_states() {
    for (name, status) in [
        ("empty", DataStatus::Empty("Nothing here")),
        ("loading", DataStatus::Loading),
        ("error", DataStatus::Error("Could not load")),
    ] {
        testing::snapshot_both(&format!("data/state-{name}"), vec2(360., 350.), |ui, t| {
            table(
                ui,
                t,
                "table",
                &[],
                Table::new("Parts", 0).status(status),
                |_, _| {},
            );
            let _ = data_grid(
                ui,
                t,
                "grid",
                &[],
                &mut GridState::default(),
                GridOptions::new("Inventory", &[], 0).status(status),
                |_, _, _| {},
            );
            let _ = tree_view(
                ui,
                t,
                "tree",
                &[],
                &mut TreeState::default(),
                TreeOptions::new("Files").status(status),
            );
        });
    }
}

#[test]
fn metric_interactions_and_result_variants() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t).with_size([440., 410.]).build_ui_state(
            move |ui, s: &mut (bool, bool)| {
                ui.add_enabled_ui(!s.0, |ui| {
                    let r = stat_tile_with(
                        ui,
                        &t,
                        "s",
                        StatTile::new("Boards", "128")
                            .clickable(true)
                            .highlighted(s.1)
                            .width(150.),
                    );
                    if r.clicked() {
                        s.1 = !s.1;
                    }
                });
                caption_label(ui, &t, "Components");
                result_row(
                    ui,
                    &t,
                    "r1",
                    &ResultRow::new("R1")
                        .mono()
                        .aside("Generic")
                        .meta("$0.10")
                        .badge("Exact", PillStyle::Solid)
                        .chip("0603")
                        .subtitle("Resistor"),
                );
                result_row(
                    ui,
                    &t,
                    "r2",
                    &ResultRow::new("C1")
                        .selected(true)
                        .badge("Low stock", PillStyle::Tone(BannerKind::Warning)),
                );
                result_row_skeleton(ui, &t, 1);
                let _ = tree_row(
                    ui,
                    &t,
                    "leaf",
                    &TreeRowView::new(ph::FOLDER_SIMPLE, "Library"),
                );
            },
            (false, false),
        );
        h.run_steps(3);
        h.get_by_label("Boards 128").hover();
        h.run_steps(2);
        case.snapshot(&mut h, "data/stat-hover");
        let pos = h.get_by_label("Boards 128").rect().center();
        for pressed in [true, false] {
            h.event(egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            });
            h.run_steps(2);
            case.snapshot(
                &mut h,
                if pressed {
                    "data/stat-pressed"
                } else {
                    "data/stat-release"
                },
            );
        }
        assert!(h.state().1);
        h.get_by_label("Boards 128").focus();
        h.key_press(Key::Space);
        h.run_steps(3);
        case.snapshot(&mut h, "data/stat-keyboard");
        h.state_mut().0 = true;
        h.run_steps(2);
        case.snapshot(&mut h, "data/stat-disabled");
        h.get_by_label("R1").hover();
        h.run_steps(2);
        case.snapshot(&mut h, "data/result-hover");
        h.get_by_label("R1").focus();
        h.run_steps(2);
        case.snapshot(&mut h, "data/result-focus");
        h.get_by_label("Library").hover();
        h.run_steps(2);
        case.snapshot(&mut h, "data/tree-hover");
    });
}
#[test]
fn source_scroll() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size([380., 230.])
            .build_ui(move |ui| {
                let source = (1..=40)
                    .map(|i| format!("const ITEM_{i}: u32 = {i};"))
                    .collect::<Vec<_>>()
                    .join("\n");
                let _ = code_block(
                    ui,
                    &t,
                    "src",
                    CodeBlock::new("Contents", &source)
                        .max_height(105.)
                        .line_numbers(true)
                        .language("rs"),
                );
            });
        h.run_steps(3);
        h.get_by_role(Role::ScrollView).focus();
        h.run_steps(2);
        case.snapshot(&mut h, "data/source-focus");
        h.key_press(Key::PageDown);
        h.run_steps(2);
        case.snapshot(&mut h, "data/source-page");
        h.key_press(Key::End);
        h.run_steps(3);
        let viewport = h.get_by_role(Role::ScrollView).rect();
        assert!(testing::painted_text(&h)
            .iter()
            .any(|(text, pos, _)| text.contains("ITEM_40") && viewport.contains(*pos)));
        case.snapshot(&mut h, "data/source-end");
    });
}

#[test]
fn grid_header_and_editor_focus() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t).with_size([360., 170.]).build_ui_state(
            move |ui, s: &mut (GridState, String)| {
                let editor = Id::unique("part-editor");
                let keys = [Id::unique("row")];
                let cols = [GridColumn::new(
                    Id::unique("part"),
                    DataColumn::new("Part", ColumnWidth::Flex(100.)),
                )];
                let target = |_, _| Some(editor);
                let options = GridOptions::new("Inventory", &keys, 1)
                    .columns_menu(false)
                    .focus_target(&target)
                    .compare(&|_, a, b| a.cmp(&b));
                let _ = data_grid(ui, &t, "grid", &cols, &mut s.0, options, |ui, _, _| {
                    let response = ui.add(
                        egui::TextEdit::singleline(&mut s.1)
                            .id(editor)
                            .frame(egui::Frame::NONE.inner_margin(t.spacing.s1))
                            .desired_width(ui.available_width()),
                    );
                    tokito_ui::focus::ring_inset(ui, &response, ui.max_rect());
                    tokito_ui::a11y::set_name(ui.ctx(), editor, "Part name");
                });
            },
            (GridState::default(), String::from("Capacitor")),
        );
        h.run_steps(3);
        h.get_by_role(Role::Grid).focus();
        h.run_steps(2);
        h.key_press(Key::ArrowUp);
        h.run_steps(2);
        case.snapshot(&mut h, "data/grid-header");
        h.key_press(Key::Enter);
        h.run_steps(2);
        assert_eq!(h.state().0.sort.dir, SortDir::Asc);
        case.snapshot(&mut h, "data/grid-header-sort");
        h.key_press(Key::ArrowDown);
        h.run_steps(2);
        let owner = h.ctx.memory(|m| m.focused()).expect("grid keyboard focus");
        case.snapshot(&mut h, "data/grid-editor-cell");
        h.key_press(Key::F2);
        h.run_steps(2);
        assert!(h.get_by_role(Role::TextInput).is_focused());
        case.snapshot(&mut h, "data/grid-editing");
        h.key_press(Key::Escape);
        h.run_steps(2);
        assert_eq!(h.ctx.memory(|m| m.focused()), Some(owner));
    });
}

#[test]
fn virtual_tree_keeps_its_accessible_parent() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t).with_size([330., 188.]).build_ui_state(
            move |ui, state: &mut TreeState| {
                let labels: Vec<_> = (1..=120).map(|i| format!("Board {i}")).collect();
                let children: Vec<_> = labels
                    .iter()
                    .enumerate()
                    .map(|(i, label)| TreeNode::new(Id::unique(i), label).disabled(i == 1))
                    .collect();
                let nodes = [TreeNode::new(Id::unique("project"), "Project").children(&children)];
                let _ = tree_view(
                    ui,
                    &t,
                    "tree",
                    &nodes,
                    state,
                    TreeOptions::new("Boards")
                        .selection(DataSelection::Multiple)
                        .max_height(150.),
                );
            },
            TreeState::default(),
        );
        h.run_steps(3);
        h.get_by_role(Role::Tree).focus();
        h.run_steps(2);
        h.key_press(Key::ArrowRight);
        h.run_steps(2);
        case.snapshot(&mut h, "data/tree-viewport");
        h.key_press(Key::End);
        h.run_steps(3);
        assert_eq!(h.state().active, Some(Id::unique(119usize)));
        assert!(
            h.get_by_label("Project")
                .get_by_label("Board 120")
                .accesskit_node()
                .role()
                == Role::TreeItem
        );
        assert!(h.query_by_label("Board 1").is_none());
        case.snapshot(&mut h, "data/tree-viewport-end");
        h.key_press_modifiers(Modifiers::COMMAND, Key::A);
        h.run_steps(2);
        assert_eq!(h.state().selected.len(), 120);
        assert!(!h.state().selected.contains(&Id::unique(1usize)));
        case.snapshot(&mut h, "data/tree-select-all");
        h.event(egui::Event::Text("p".into()));
        h.run_steps(3);
        assert_eq!(h.state().active, Some(Id::unique("project")));
        case.snapshot(&mut h, "data/tree-typeahead");
    });
}

#[test]
fn first_shift_arrow_includes_the_starting_row() {
    testing::steps(|case| {
        let t = case.tokens;
        let keys = [Id::unique(0), Id::unique(1), Id::unique(2)];
        let mut h = testing::builder(t).with_size([350., 260.]).build_ui_state(
            move |ui, grid: &mut GridState| {
                let columns = [GridColumn::new(
                    Id::unique("name"),
                    DataColumn::new("Part", ColumnWidth::Flex(100.)),
                )];
                let _ = data_grid(
                    ui,
                    &t,
                    "parts",
                    &columns,
                    grid,
                    GridOptions::new("Parts", &keys, 0)
                        .columns_menu(false)
                        .selection(DataSelection::Multiple),
                    |ui, i, _| {
                        ui.label(["Capacitor", "Diode", "Resistor"][i]);
                    },
                );
            },
            GridState::default(),
        );
        h.run_steps(3);
        h.get_by_role(Role::Grid).focus();
        h.run_steps(2);
        assert_eq!(h.state().active.unwrap().0, keys[0]);
        h.key_press_modifiers(Modifiers::SHIFT, Key::ArrowDown);
        h.run_steps(3);
        assert_eq!(h.state().selected, [keys[0], keys[1]].into());
        case.snapshot(&mut h, "data/grid-first-shift-down");
    });
}

#[test]
fn external_collapse_focuses_nearest_visible_ancestor() {
    testing::steps(|case| {
        let t = case.tokens;
        let folder = Id::unique("project");
        let branch = Id::unique("board");
        let leaf = Id::unique("net");
        let mut state = TreeState::default();
        state.expanded.extend([folder, branch]);
        state.active = Some(leaf);
        let mut h = testing::builder(t).with_size([320., 230.]).build_ui_state(
            move |ui, state: &mut TreeState| {
                let nets = [TreeNode::new(leaf, "Power")];
                let boards = [TreeNode::new(branch, "Board").children(&nets)];
                let roots = [
                    TreeNode::new(Id::unique("first"), "Parts"),
                    TreeNode::new(folder, "Project").children(&boards),
                ];
                let _ = tree_view(
                    ui,
                    &t,
                    "project-tree",
                    &roots,
                    state,
                    TreeOptions::new("Projects"),
                );
            },
            state,
        );
        h.run_steps(3);
        h.get_by_role(Role::Tree).focus();
        h.run_steps(2);
        assert_eq!(h.state().active, Some(leaf));
        h.state_mut().expanded.remove(&branch);
        h.run_steps(3);
        assert_eq!(h.state().active, Some(branch));
        assert!(h.query_by_label("Power").is_none());
        case.snapshot(&mut h, "data/tree-host-collapse-branch");
        h.state_mut().expanded.remove(&folder);
        h.run_steps(3);
        assert_eq!(h.state().active, Some(folder));
        case.snapshot(&mut h, "data/tree-host-collapse-root");
    });
}

#[test]
fn code_keywords_keep_their_role_across_block_order() {
    testing::snapshot(
        "data/code-scope-colors",
        vec2(460., 290.),
        |ui, t| {
            for (name, source) in [
                ("Bare", "fn one() -> u32 { 42 }"),
                ("Prefixed", "// Multi-line sample\nfn two() -> u32 { 24 }"),
            ] {
                let _ = code_block(
                    ui,
                    t,
                    name,
                    CodeBlock::new(name, source).language("rs").copyable(false),
                );
            }
        },
        |h, t| {
            let first = testing::painted_text_colour(h, "fn one() -> u32 { 42 }").unwrap();
            let second = testing::painted_text_colour(h, "fn two() -> u32 { 24 }").unwrap();
            assert_eq!(first, second);
            assert_eq!(first, t.colors.violet);
            assert_eq!(
                testing::painted_text_colour(h, "// Multi-line sample"),
                Some(t.colors.muted_foreground)
            );
        },
    );
}
