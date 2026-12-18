use egui_kittest::kittest::{NodeT, Queryable};
use tokito_ui::{components::*, testing};
#[test]
fn stats_and_selected_result() {
    testing::snapshot(
        "data/results",
        egui::vec2(450.0, 210.0),
        |ui, t| {
            ui.horizontal(|ui| {
                stat_tile(ui, t, "Total", "119", false, 136.0, false);
                stat_tile(ui, t, "Matched", "23", true, 136.0, true);
            });
            result_row(
                ui,
                t,
                "match",
                &ResultRow::new("R220")
                    .selected(true)
                    .subtitle("Resistor")
                    .chip("In stock"),
            );
        },
        |h, _| {
            assert_eq!(
                h.get_by_label("Matched 23").accesskit_node().role(),
                egui::Role::Button
            );
            assert_eq!(
                h.get_by_label("R220").accesskit_node().data().is_selected(),
                Some(true)
            );
        },
    );
}

#[path = "data/data_table.rs"]
mod data_table;

#[path = "data/category_axis.rs"]
mod category_axis;

#[path = "data/chart_geometry.rs"]
mod chart_geometry;
#[path = "data/charts.rs"]
mod charts;
#[path = "data/explorer.rs"]
mod explorer;

#[path = "data/grid_engine.rs"]
mod grid_engine;

#[path = "data/grid_polish.rs"]
mod grid_polish;
