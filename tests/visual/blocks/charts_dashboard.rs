use super::catalog::charts_dashboard::{show, State};
use super::catalog::BlockId;
use egui::accesskit::Role;
use egui::{Id, Key};
use egui_kittest::kittest::Queryable;
use tokito_ui::testing;

#[test]
fn explore_and_hide() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size(BlockId::ChartsDashboard.size())
            .build_ui_state(move |ui, s: &mut State| show(ui, &t, s), State::default());
        h.run_steps(4);
        assert_eq!(h.query_all_by_role(Role::Figure).count(), 4);
        assert_eq!(h.query_all_by_role(Role::ListBox).count(), 4);

        h.query_all_by_role(Role::ListBox)
            .next()
            .expect("the orders chart")
            .focus();
        h.run_steps(3);
        h.key_press(Key::ArrowRight);
        h.run_steps(3);
        assert_eq!(
            h.state().orders.active.expect("a point is active").datum,
            Id::unique(("chart-datum", "Dec 4"))
        );
        assert!(h.state().parts.active.is_none());
        case.snapshot(&mut h, "blocks/charts-dashboard-explore");

        h.key_press(Key::Enter);
        h.run_steps(3);
        h.key_press(Key::Escape);
        h.run_steps(3);

        h.get_by_role_and_label(Role::CheckBox, "Passives").click();
        h.run_steps(4);
        assert_eq!(h.state().cost.hidden.len(), 1);
        assert!(h.state().orders.hidden.is_empty());
        case.snapshot(&mut h, "blocks/charts-dashboard-hidden");
    });
}
