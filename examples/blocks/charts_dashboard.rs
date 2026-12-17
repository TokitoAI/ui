//! Four charts side by side, each keyboard-explorable and with a legend that can hide a series.
use egui::Id;
use tokito_ui::components::*;
use tokito_ui::Tokens;

/// The four charts of the block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Chart {
    Orders,
    Parts,
    Build,
    Cost,
}

/// What the block tells its host.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// A point was activated with Enter or a click.
    Activate { chart: Chart, point: ChartPoint },
}

#[derive(Default)]
pub struct State {
    pub orders: ChartState,
    pub parts: ChartState,
    pub build: ChartState,
    pub cost: ChartState,
}

const DAYS: [&str; 14] = [
    "Dec 3", "Dec 4", "Dec 5", "Dec 6", "Dec 7", "Dec 8", "Dec 9", "Dec 10", "Dec 11", "Dec 12",
    "Dec 13", "Dec 14", "Dec 15", "Dec 16",
];
const ORDERS: [f64; 14] = [
    12.0, 15.0, 9.0, 18.0, 22.0, 17.0, 25.0, 21.0, 19.0, 27.0, 24.0, 30.0, 28.0, 33.0,
];
const CATEGORIES: [(&str, f64); 5] = [
    ("Resistors", 96.0),
    ("Capacitors", 84.0),
    ("ICs", 31.0),
    ("Inductors", 12.0),
    ("Connectors", 25.0),
];
const BUILD_MINUTES: [f64; 8] = [4.2, 3.9, 4.0, 4.4, 3.8, 3.7, 3.9, 3.6];
const COST: [(&str, f64); 4] = [
    ("ICs", 7.40),
    ("Passives", 3.10),
    ("Connectors", 2.20),
    ("PCB", 1.50),
];

fn data<'a>(labels: &[&'a str]) -> Vec<ChartDatum<'a>> {
    labels
        .iter()
        .map(|label| ChartDatum::new(Id::unique(("chart-datum", *label)), label))
        .collect()
}

fn card(ui: &mut egui::Ui, t: &Tokens, title: &str, draw: impl FnOnce(&mut egui::Ui)) {
    let _ = Card::new().id(ui, title).show(ui, t, |ui, slots| {
        slots.content(ui, draw);
    });
}

pub fn show(ui: &mut egui::Ui, t: &Tokens, s: &mut State) -> Option<Action> {
    let mut action = None;
    egui::Frame::new()
        .fill(t.colors.background)
        .inner_margin(t.spacing.s4)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing = egui::vec2(t.spacing.s3, t.spacing.s3);
            ui.columns(2, |columns| {
                card(&mut columns[0], t, "Orders per day", |ui| {
                    let days = data(&DAYS);
                    let values = ORDERS.map(Some);
                    let series = [ChartSeries::new(Id::unique("orders"), "Orders", &values)];
                    let response = chart(
                        ui,
                        t,
                        "orders_chart",
                        &days,
                        &series,
                        &mut s.orders,
                        ChartOptions::new(
                            ChartKind::Area,
                            "Orders per day",
                            "Orders rose from 12 to 33 over two weeks",
                        )
                        .size(ChartSize::Compact)
                        .axes(true, false),
                    );
                    if let Some(point) = response.activated {
                        action = Some(Action::Activate {
                            chart: Chart::Orders,
                            point,
                        });
                    }
                });
                card(&mut columns[1], t, "Parts by category", |ui| {
                    let labels = CATEGORIES.map(|(label, _)| label);
                    let categories = data(&labels);
                    let values = CATEGORIES.map(|(_, value)| Some(value));
                    let series = [ChartSeries::new(Id::unique("parts"), "Parts", &values)];
                    let response = chart(
                        ui,
                        t,
                        "parts_chart",
                        &categories,
                        &series,
                        &mut s.parts,
                        ChartOptions::new(
                            ChartKind::Bar,
                            "Parts by category",
                            "Resistors are the largest group with 96 parts",
                        )
                        .size(ChartSize::Compact),
                    );
                    if let Some(point) = response.activated {
                        action = Some(Action::Activate {
                            chart: Chart::Parts,
                            point,
                        });
                    }
                });
            });
            ui.columns(2, |columns| {
                card(&mut columns[0], t, "Build time (minutes)", |ui| {
                    let labels = ["#1", "#2", "#3", "#4", "#5", "#6", "#7", "#8"];
                    let builds = data(&labels);
                    let values = BUILD_MINUTES.map(Some);
                    let series = [ChartSeries::new(Id::unique("build"), "Minutes", &values)];
                    let response = chart(
                        ui,
                        t,
                        "build_chart",
                        &builds,
                        &series,
                        &mut s.build,
                        ChartOptions::new(
                            ChartKind::Line,
                            "Build time (minutes)",
                            "Build time fell from 4.2 to 3.6 minutes",
                        )
                        .size(ChartSize::Compact)
                        .legend(LegendPosition::Bottom),
                    );
                    if let Some(point) = response.activated {
                        action = Some(Action::Activate {
                            chart: Chart::Build,
                            point,
                        });
                    }
                });
                card(&mut columns[1], t, "BOM cost", |ui| {
                    let labels = COST.map(|(label, _)| label);
                    let parts = data(&labels);
                    let values = COST.map(|(_, value)| Some(value));
                    let series = [ChartSeries::new(Id::unique("cost"), "Cost", &values)];
                    let response = chart(
                        ui,
                        t,
                        "cost_chart",
                        &parts,
                        &series,
                        &mut s.cost,
                        ChartOptions::new(
                            ChartKind::Donut,
                            "BOM cost",
                            "ICs are the largest part of the $14.20 bill of materials",
                        )
                        .size(ChartSize::Compact)
                        .legend(LegendPosition::Bottom),
                    );
                    if let Some(point) = response.activated {
                        action = Some(Action::Activate {
                            chart: Chart::Cost,
                            point,
                        });
                    }
                });
            });
        });
    action
}
