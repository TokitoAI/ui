use super::super::*;
#[path = "../../../src/components/data/chart/gallery.rs"]
mod presets;
#[derive(Clone, Default)]
struct DataDemo {
    tree: c::TreeState,
    grid: c::GridState,
    chart: c::ChartState,
    sort: c::SortState,
    preset: usize,
    group: usize,
    rtl: bool,
    narrow: bool,
    reduced: bool,
}
impl Gallery {
    pub(crate) fn data(&mut self, ui: &mut egui::Ui, t: &Tokens) {
        let id = ui.make_persistent_id("data-gallery");
        let mut demo = ui
            .data_mut(|d| d.remove_temp::<DataDemo>(id))
            .unwrap_or_default();
        ui.horizontal_wrapped(|ui| {
            ui.checkbox(&mut demo.narrow, "Narrow");
            ui.checkbox(&mut demo.rtl, "RTL");
            ui.checkbox(&mut demo.reduced, "Reduce motion");
        });
        let original = tokito_ui::theme::direction(ui.ctx());
        if demo.rtl {
            tokito_ui::theme::set_direction(ui.ctx(), tokito_ui::theme::Direction::Rtl);
        }
        let mut local = *t;
        local.motion.reduced |= demo.reduced;
        if demo.reduced {
            tokito_ui::theme::apply(ui.ctx(), &local);
        }
        ui.scope(|ui| {
            if demo.narrow {
                ui.set_max_width(t.sizes.panel_width);
            }
            demo.show(ui, &local);
        });
        if demo.reduced {
            tokito_ui::theme::apply(ui.ctx(), t);
        }
        if demo.rtl {
            tokito_ui::theme::set_direction(ui.ctx(), original);
        }
        ui.data_mut(|d| d.insert_temp(id, demo));
    }
}
impl DataDemo {
    fn show(&mut self, ui: &mut egui::Ui, t: &Tokens) {
        let id = egui::Id::unique;
        c::section_header(ui, t, "Production", None);
        ui.horizontal_wrapped(|ui| {
            c::stat_tile(ui, t, "Boards", "131", true, t.spacing.s8 * 4., false);
            c::stat_tile_with(
                ui,
                t,
                "active",
                c::StatTile::new("Modules", "92")
                    .width(t.spacing.s8 * 4.)
                    .clickable(true)
                    .description("Last 6 months"),
            );
        });
        ui.horizontal_wrapped(|ui| {
            for (i, (family, _)) in presets::PRESETS.iter().enumerate() {
                if ui.selectable_label(self.group == i, *family).clicked() {
                    self.group = i;
                    self.preset = 0;
                    self.chart = c::ChartState::default();
                }
            }
        });
        let (family, options) = presets::PRESETS[self.group];
        let choices = options.split_whitespace().collect::<Vec<_>>();
        ui.horizontal_wrapped(|ui| {
            for (i, name) in choices.iter().enumerate() {
                if ui.selectable_label(self.preset == i, *name).clicked() {
                    self.preset = i;
                    self.chart = c::ChartState::default();
                }
            }
        });
        let _ = presets::render(
            ui,
            t,
            family,
            choices[self.preset],
            &mut self.chart,
            c::ChartSize::Default,
        );
        ui.label("Use arrows to explore a chart and Enter to pin a value.");
        c::section_header(ui, t, "Bill of materials", None);
        let cols = [
            c::DataColumn::new("Component", c::ColumnWidth::Flex(t.sizes.control_lg)),
            c::DataColumn::numeric("Count", c::ColumnWidth::Fixed(t.sizes.menu_min_width)),
        ];
        let parts = [("Capacitor", 21), ("Resistor", 29), ("Connector", 4)];
        c::table(
            ui,
            t,
            "bom",
            &cols,
            c::Table::new("Parts", parts.len())
                .striped(true)
                .footer(&["Total", "54"]),
            |row, i| {
                row.col(|ui| {
                    c::cell_text(ui, &[c::CellText::new(parts[i].0, t.colors.foreground)]);
                });
                row.col(|ui| {
                    ui.label(parts[i].1.to_string());
                });
            },
        );
        ui.collapsing("Caller-managed order", |ui| {
            c::sortable_header(ui, t, "Name", 0, &mut self.sort);
            let mut rows = parts;
            match self.sort.dir {
                c::SortDir::Asc => rows.sort_by_key(|p| p.0),
                c::SortDir::Desc => rows.sort_by_key(|p| std::cmp::Reverse(p.0)),
                _ => {}
            }
            let _ = c::data_table(
                ui,
                t,
                "manual",
                &cols,
                &mut self.sort,
                c::DataTable::new(rows.len(), t.sizes.control_md).scroll(false),
                |row, i| {
                    row.col(|ui| {
                        ui.label(rows[i].0);
                    });
                    row.col(|ui| {
                        ui.label(rows[i].1.to_string());
                    });
                },
            );
        });
        c::caption_label(ui, t, "Inventory");
        let grid_cols = [
            c::GridColumn::new(id("part"), cols[0]),
            c::GridColumn::new(id("qty"), cols[1]),
        ];
        let keys = (0..10000).map(egui::Id::unique).collect::<Vec<_>>();
        let sizes = [10, 25, 50].map(|n| std::num::NonZeroUsize::new(n).unwrap());
        ui.allocate_ui(
            egui::vec2(
                ui.available_width(),
                t.sizes.panel_width + t.sizes.header_height * 3.,
            ),
            |ui| {
                let _ = c::data_grid(
                    ui,
                    t,
                    "inventory",
                    &grid_cols,
                    &mut self.grid,
                    c::GridOptions::new("Inventory", &keys, 1)
                        .selection(c::DataSelection::Multiple)
                        .page_sizes(&sizes)
                        .search(&|i, q| format!("R{i}").to_lowercase().contains(&q.to_lowercase()))
                        .compare(&|c, a, b| {
                            if c == 0 {
                                a.cmp(&b)
                            } else {
                                (a % 100).cmp(&(b % 100))
                            }
                        })
                        .footer(t.sizes.control_md, |ui| {
                            ui.label("10,000 stocked parts");
                        }),
                    |ui, i, c| {
                        ui.label(if c == 0 {
                            format!("R{i}")
                        } else {
                            (i % 100).to_string()
                        });
                    },
                );
            },
        );
        c::section_header(ui, t, "Project files", None);
        let children = [
            c::TreeNode::new(id("power"), "Power"),
            c::TreeNode::new(id("archives"), "Archives").disabled(true),
        ];
        let roots = [c::TreeNode::new(id("hw"), "Hardware")
            .glyph(icons::ph::FOLDER_SIMPLE)
            .children(&children)];
        let _ = c::tree_view(
            ui,
            t,
            "tree",
            &roots,
            &mut self.tree,
            c::TreeOptions::new("Project files"),
        );
        let _ = c::tree_row(
            ui,
            t,
            "shared",
            &c::TreeRowView::new(icons::ph::FOLDER_SIMPLE, "Shared files"),
        );
        c::result_row(
            ui,
            t,
            "result",
            &c::ResultRow::new("USB-C PD controller")
                .subtitle("Power")
                .chip("Available"),
        );
        c::result_row_skeleton(ui, t, 0);
        let _ = c::code_block(
            ui,
            t,
            "rust",
            c::CodeBlock::new(
                "Configuration",
                "pub fn assembly_count() -> usize {\n    131\n}",
            )
            .language("rs")
            .filename("assembly.rs")
            .line_numbers(true)
            .highlight_lines(&[2..=2]),
        );
    }
}
