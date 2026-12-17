use super::catalog::dashboard::{show, Action};
use super::catalog::BlockId;
use super::{harness, top_to_bottom};
use egui::Key;
use egui_kittest::kittest::{NodeT, Queryable};
use tokito_ui::components::SortDir;
use tokito_ui::testing;

#[test]
fn review_alert_and_focus() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = harness(t, BlockId::Dashboard, show);
        h.run_steps(3);
        let last_row_bottom = h.query_by_label("#124").map(|row| row.rect().bottom());
        assert!(
            last_row_bottom.is_some_and(|b| b + t.spacing.s4 <= BlockId::Dashboard.size()[1]),
            "the default state fits the window: the last row ends at {last_row_bottom:?}"
        );
        assert_eq!(
            top_to_bottom(&h, &["#128", "#127", "#126", "#125", "#124"]),
            ["#128", "#127", "#126", "#125", "#124"]
        );
        h.key_press(Key::Tab);
        h.run_steps(3);
        assert!(h.get_by_label("New design").is_focused());
        h.key_press(Key::Enter);
        h.run_steps(3);
        assert_eq!(h.state_mut().take(), [Action::NewDesign]);
        case.snapshot(&mut h, "blocks/dashboard-focus-new");

        h.get_by_label("Review").click();
        h.run_steps(3);
        assert!(h.state().reviewed);
        assert_eq!(h.state_mut().take(), [Action::ReviewParts]);
        assert!(h.query_by_label("Parts need attention").is_none());
        case.snapshot(&mut h, "blocks/dashboard-reviewed");

        h.get_by_label("Duration").click();
        h.run_steps(3);
        assert_eq!(h.state().builds.column, 3);
        assert_eq!(h.state().builds.dir, SortDir::Asc);
        assert_eq!(
            top_to_bottom(&h, &["#128", "#127", "#126", "#125", "#124"]),
            ["#124", "#125", "#127", "#126", "#128"],
            "shortest build first"
        );
        assert_eq!(
            h.get_by_label_contains("Duration").accesskit_node().role(),
            egui::Role::ColumnHeader
        );
        case.snapshot(&mut h, "blocks/dashboard-sorted");
    });
}
