//! A filterable parts table: search, stock chips, row selection and a result count.
use egui::Id;
use std::num::NonZeroUsize;
use tokito_ui::components::*;
use tokito_ui::icons::ph;
use tokito_ui::Tokens;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StockFilter {
    All,
    InStock,
    Low,
    Out,
}

impl StockFilter {
    const ALL: [(StockFilter, &'static str); 4] = [
        (StockFilter::All, "All"),
        (StockFilter::InStock, "In stock"),
        (StockFilter::Low, "Low"),
        (StockFilter::Out, "Out"),
    ];

    fn admits(self, stock: u32) -> bool {
        match self {
            StockFilter::All => true,
            StockFilter::InStock => stock >= LOW_BELOW,
            StockFilter::Low => (1..LOW_BELOW).contains(&stock),
            StockFilter::Out => stock == 0,
        }
    }
}

/// Below this many units a part counts as low on stock.
pub const LOW_BELOW: u32 = 100;

/// What the workspace tells its host.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    AddPart,
}

pub struct State {
    pub grid: GridState,
    pub query: String,
    pub stock: StockFilter,
    pub revision: u64,
}

impl Default for State {
    fn default() -> Self {
        let mut grid = GridState::default();
        grid.page_size = NonZeroUsize::new(PAGE_SIZE);
        Self {
            grid,
            query: String::new(),
            stock: StockFilter::All,
            revision: 0,
        }
    }
}

const PAGE_SIZE: usize = 10;

pub struct Part {
    pub reference: &'static str,
    pub value: &'static str,
    pub package: &'static str,
    pub category: &'static str,
    pub stock: u32,
}

const fn part(
    reference: &'static str,
    value: &'static str,
    package: &'static str,
    category: &'static str,
    stock: u32,
) -> Part {
    Part {
        reference,
        value,
        package,
        category,
        stock,
    }
}

pub const PARTS: [Part; 40] = [
    part("R1", "100R", "0402", "Resistor", 4200),
    part("R2", "1k", "0402", "Resistor", 3100),
    part("R3", "10k", "0402", "Resistor", 5600),
    part("R4", "4.7k", "0402", "Resistor", 870),
    part("R5", "470R", "0603", "Resistor", 60),
    part("R6", "2.2k", "0402", "Resistor", 2400),
    part("R7", "10k", "0603", "Resistor", 1900),
    part("R8", "47k", "0402", "Resistor", 0),
    part("R9", "220R", "0805", "Resistor", 340),
    part("R10", "100k", "0402", "Resistor", 2750),
    part("R11", "330R", "0603", "Resistor", 45),
    part("R12", "1M", "0402", "Resistor", 920),
    part("C1", "100nF", "0402", "Capacitor", 8800),
    part("C2", "1uF", "0603", "Capacitor", 2600),
    part("C3", "22uF", "0805", "Capacitor", 410),
    part("C4", "4.7uF", "0603", "Capacitor", 95),
    part("C5", "10pF", "0402", "Capacitor", 3000),
    part("C6", "100uF", "1206", "Capacitor", 150),
    part("C7", "47nF", "0402", "Capacitor", 0),
    part("C8", "2.2uF", "0603", "Capacitor", 1200),
    part("C9", "15pF", "0402", "Capacitor", 1800),
    part("C10", "220nF", "0603", "Capacitor", 760),
    part("C11", "470uF", "Radial", "Capacitor", 38),
    part("C12", "1nF", "0402", "Capacitor", 5100),
    part("U1", "TPS54331", "SOIC-8", "IC", 2140),
    part("U2", "STM32G031", "TSSOP-20", "IC", 310),
    part("U3", "LM358", "SOIC-8", "IC", 72),
    part("U4", "AP2112K-3.3", "SOT-23-5", "IC", 4300),
    part("U5", "TUSB320", "WQFN-12", "IC", 0),
    part("U6", "W25Q32", "SOIC-8", "IC", 560),
    part("L1", "10uH", "6x6 mm", "Inductor", 280),
    part("L2", "4.7uH", "4x4 mm", "Inductor", 90),
    part("L3", "1uH", "0603", "Inductor", 1300),
    part("L4", "22uH", "8x8 mm", "Inductor", 0),
    part("J1", "USB-C", "Receptacle", "Connector", 640),
    part("J2", "JST-PH 2", "Through hole", "Connector", 85),
    part("J3", "Header 1x4", "2.54 mm", "Connector", 5200),
    part("J4", "Header 2x5", "1.27 mm", "Connector", 210),
    part("J5", "Barrel jack", "Through hole", "Connector", 33),
    part("J6", "SMA", "Edge mount", "Connector", 120),
];

fn matches(part: &Part, query: &str) -> bool {
    let query = query.trim().to_lowercase();
    query.is_empty()
        || part.reference.to_lowercase().contains(&query)
        || part.value.to_lowercase().contains(&query)
}

pub fn count(filter: StockFilter) -> usize {
    PARTS.iter().filter(|p| filter.admits(p.stock)).count()
}

pub fn show(ui: &mut egui::Ui, t: &Tokens, s: &mut State) -> Option<Action> {
    let mut action = None;
    egui::Frame::new()
        .fill(t.colors.background)
        .inner_margin(t.spacing.s4)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            let before = (s.stock, s.query.clone());
            // The toolbar clips each slot, so reserve ring space inside the row.
            let reach = tokito_ui::focus::reach(t);
            let _ = Toolbar::new(ui, "part_list_actions")
                .accessible_label("Part list actions")
                .height(t.sizes.control_md.max(t.sizes.target_size) + 2.0 * reach)
                .show(
                    ui,
                    t,
                    |slot| {
                        slot.ui().add_space(reach);
                        let control = Control::new(Id::unique("part_search"), "Search parts")
                            .width(t.sizes.sidebar_width);
                        let _ = slot.add(|ui| {
                            input(
                                ui,
                                t,
                                InputOptions::new(control)
                                    .kind(InputKind::Search)
                                    .hint("Search parts"),
                                &mut s.query,
                            )
                        });
                        for (filter, label) in StockFilter::ALL {
                            let chip = slot.add(|ui| {
                                filter_chip(
                                    ui,
                                    t,
                                    label,
                                    Some(count(filter)),
                                    s.stock == filter,
                                    None,
                                    t.sizes.control_sm,
                                )
                            });
                            if chip.clicked() {
                                s.stock = filter;
                            }
                        }
                    },
                    |slot| {
                        let add = slot
                            .add(|ui| Button::new("Add part").leading_icon(ph::PLUS).show(ui, t));
                        slot.ui().add_space(reach);
                        if add.clicked() {
                            action = Some(Action::AddPart);
                        }
                    },
                );
            if before != (s.stock, s.query.clone()) {
                s.revision += 1;
            }
            ui.add_space(t.spacing.s3);
            let rows: Vec<usize> = (0..PARTS.len())
                .filter(|&i| s.stock.admits(PARTS[i].stock) && matches(&PARTS[i], &s.query))
                .collect();
            let keys: Vec<Id> = rows.iter().map(|&i| Id::unique(("part", i))).collect();
            let columns = [
                GridColumn::new(
                    Id::unique("reference"),
                    DataColumn::new("Reference", ColumnWidth::Flex(t.sizes.column_medium)),
                ),
                GridColumn::new(
                    Id::unique("value"),
                    DataColumn::new("Value", ColumnWidth::Flex(t.sizes.column_wide)),
                ),
                GridColumn::new(
                    Id::unique("package"),
                    DataColumn::new("Package", ColumnWidth::Flex(t.sizes.column_wide)),
                ),
                GridColumn::new(
                    Id::unique("category"),
                    DataColumn::new("Category", ColumnWidth::Flex(t.sizes.column_wide)),
                ),
                GridColumn::new(
                    Id::unique("stock"),
                    DataColumn::numeric("Stock", ColumnWidth::Fixed(t.sizes.column_narrow)),
                ),
            ];
            let page = [NonZeroUsize::new(PAGE_SIZE).expect("the page size is not zero")];
            let _ = data_grid(
                ui,
                t,
                "parts",
                &columns,
                &mut s.grid,
                GridOptions::new("Parts", &keys, s.revision)
                    .filterable(false)
                    .columns_menu(false)
                    .selection(DataSelection::Multiple)
                    .page_sizes(&page),
                |ui, row, column| {
                    let part = &PARTS[rows[row]];
                    match column {
                        0 => ui.label(part.reference),
                        1 => ui.label(part.value),
                        2 => ui.label(part.package),
                        3 => ui.label(part.category),
                        _ => ui.label(part.stock.to_string()),
                    };
                },
            );
        });
    action
}
