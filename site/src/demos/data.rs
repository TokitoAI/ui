//! Data: stat tiles, a chart, a table and a tree.
use egui::Ui;
use tokito_ui::{components as c, icons::ph, Tokens};

/// What the demo remembers.
#[derive(Default)]
pub struct State {
    chart: c::ChartState,
    sort: c::SortState,
    tree: c::TreeState,
}

const PARTS: [(&str, &str, &str, u32); 5] = [
    ("R1", "10 kΩ", "0603", 4200),
    ("C3", "100 nF", "0402", 9100),
    ("U1", "STM32G0", "QFN-32", 310),
    ("J2", "USB-C", "SMD", 1204),
    ("L1", "4.7 µH", "1210", 880),
];

/// Draws the demo.
pub fn show(ui: &mut Ui, t: &Tokens, s: &mut State) {
    // snippet:start
    ui.horizontal(|ui| {
        let width = (ui.available_width() - ui.spacing().item_spacing.x) / 2.0;
        c::stat_tile(ui, t, "Parts", "131", false, width, false);
        c::stat_tile(ui, t, "Open issues", "4", false, width, false);
    });
    let labels = ["Resistors", "Capacitors", "ICs", "Connectors", "PCB"];
    let categories: Vec<_> = labels
        .iter()
        .map(|label| c::ChartDatum::new(egui::Id::unique(("demo-datum", *label)), label))
        .collect();
    let values = [96.0, 64.0, 31.0, 22.0, 15.0].map(Some);
    let series = [c::ChartSeries::new(
        egui::Id::unique("demo-parts"),
        "Parts",
        &values,
    )];
    let options = c::ChartOptions::new(
        c::ChartKind::Bar,
        "Parts by category",
        "Resistors are the largest group with 96 parts",
    )
    .size(c::ChartSize::Compact);
    let _ = c::chart(
        ui,
        t,
        "demo-chart",
        &categories,
        &series,
        &mut s.chart,
        options,
    );
    ui.add_space(t.spacing.s3);
    let columns = [
        c::DataColumn::new("Ref", c::ColumnWidth::Fixed(56.0)),
        c::DataColumn::new("Value", c::ColumnWidth::Flex(80.0)),
        c::DataColumn::new("Package", c::ColumnWidth::Flex(80.0)),
        c::DataColumn::numeric("Stock", c::ColumnWidth::Fixed(72.0)),
    ];
    let _ = c::data_table(
        ui,
        t,
        "demo-table",
        &columns,
        &mut s.sort,
        c::DataTable::new(PARTS.len(), t.sizes.control_md).scroll(false),
        |row, i| {
            let (reference, value, package, stock) = PARTS[i];
            for text in [reference, value, package] {
                row.col(|ui| {
                    ui.label(text);
                });
            }
            row.col(|ui| {
                ui.label(stock.to_string());
            });
        },
    );
    ui.add_space(t.spacing.s3);
    let sheets = [
        c::TreeNode::new(egui::Id::unique("demo-power"), "Power"),
        c::TreeNode::new(egui::Id::unique("demo-mcu"), "Controller"),
    ];
    let roots = [
        c::TreeNode::new(egui::Id::unique("demo-schematic"), "Schematic")
            .glyph(ph::FOLDER_SIMPLE)
            .children(&sheets),
    ];
    let _ = c::tree_view(
        ui,
        t,
        "demo-tree",
        &roots,
        &mut s.tree,
        c::TreeOptions::new("Project files").max_height(240.0),
    );
    // snippet:end
}
