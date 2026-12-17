use super::catalog::dashboard::{show, State};
use super::catalog::BlockId;
use egui::Key;
use egui_kittest::kittest::{NodeT, Queryable};
use tokito_ui::components::SortDir;
use tokito_ui::testing;

#[test]
fn review_alert_and_focus() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size(BlockId::Dashboard.size())
            .build_ui_state(move |ui, s: &mut State| show(ui, &t, s), State::default());
        h.run_steps(3);
        h.key_press(Key::Tab);
        h.run_steps(3);
        assert!(h.get_by_label("New design").is_focused());
        case.snapshot(&mut h, "blocks/dashboard-focus-new");

        h.get_by_label("Review").click();
        h.run_steps(3);
        assert!(h.state().reviewed);
        assert!(h.query_by_label("Parts need attention").is_none());
        case.snapshot(&mut h, "blocks/dashboard-reviewed");

        h.get_by_label("Duration").click();
        h.run_steps(3);
        assert_eq!(h.state().builds.column, 3);
        assert_eq!(h.state().builds.dir, SortDir::Asc);
        assert_eq!(
            h.get_by_label_contains("Duration").accesskit_node().role(),
            egui::Role::ColumnHeader
        );
        case.snapshot(&mut h, "blocks/dashboard-sorted");
    });
}
