use super::catalog::data_workspace::{count, show, State, StockFilter, LOW_BELOW};
use super::catalog::BlockId;
use egui::accesskit::Role;
use egui::{Event, Key};
use egui_kittest::kittest::{NodeT, Queryable};
use tokito_ui::testing;

#[test]
fn filter_select_and_chip() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size(BlockId::DataWorkspace.size())
            .build_ui_state(move |ui, s: &mut State| show(ui, &t, s), State::default());
        h.run_steps(3);
        assert!(h.query_by_label("40 of 40 parts").is_some());
        assert_eq!(count(StockFilter::All), 40);

        h.get_by_label("Search parts").focus();
        h.run_steps(2);
        h.event(Event::Text("10k".into()));
        h.run_steps(4);
        assert_eq!(h.state().query, "10k");
        assert!(h.query_by_label("2 of 40 parts").is_some());
        assert!(h.query_by_label("R3").is_some() && h.query_by_label("R7").is_some());
        case.snapshot(&mut h, "blocks/data-workspace-search");

        h.get_by_label("Search parts").focus();
        for _ in 0..3 {
            h.key_press(Key::Backspace);
        }
        h.run_steps(3);
        assert_eq!(h.state().query, "");

        let out = count(StockFilter::Out);
        let low = count(StockFilter::Low);
        assert!(out > 0 && low > 0 && LOW_BELOW == 100);
        h.get_by_label_contains("Out").click();
        h.run_steps(4);
        assert_eq!(h.state().stock, StockFilter::Out);
        assert!(h.query_by_label(&format!("{out} of 40 parts")).is_some());
        case.snapshot(&mut h, "blocks/data-workspace-out");

        h.get_by_role(Role::Grid).focus();
        h.run_steps(2);
        h.key_press(Key::ArrowDown);
        h.key_press(Key::Space);
        h.run_steps(3);
        assert_eq!(h.state().grid.selected.len(), 1);
        assert!(h
            .query_all_by_role(Role::Row)
            .any(|row| row.accesskit_node().is_selected() == Some(true)));
        case.snapshot(&mut h, "blocks/data-workspace-selected");
    });
}
