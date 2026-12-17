use super::catalog::date_range_filter::{show, today, State};
use super::catalog::BlockId;
use egui::accesskit::Role;
use egui::Key;
use egui_kittest::kittest::Queryable;
use tokito_ui::components::DateRange;
use tokito_ui::testing;

#[test]
fn open_preset_close() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size(BlockId::DateRangeFilter.size())
            .build_ui_state(move |ui, s: &mut State| show(ui, &t, s), State::default());
        h.run_steps(4);
        assert!(h
            .query_by_label("7 orders, Dec 10 – Dec 16, 2026")
            .is_some());

        let trigger = "Order date, Dec 10 – Dec 16, 2026";
        h.get_by_role_and_label(Role::Button, trigger).focus();
        h.run_steps(2);
        h.key_press(Key::Enter);
        h.run_steps(8);
        h.get_by_role_and_label(Role::Dialog, "Choose date range");
        case.snapshot(&mut h, "blocks/date-range-filter-open");

        h.get_by_role_and_label(Role::ComboBox, "Select a preset")
            .click();
        h.run_steps(8);
        h.get_by_label("Last 30 days").click();
        h.run_steps(8);
        let today = today();
        assert_eq!(
            h.state().range,
            Some(DateRange::new(today.add_days(-29), today))
        );
        assert!(
            h.query_by_role(Role::Dialog).is_none(),
            "a preset closes the popover"
        );
        assert!(h.query_by_label_contains("30 orders").is_some());
        assert!(
            h.query_all_by_role(Role::Button).any(|n| n.is_focused()),
            "focus returns to the trigger"
        );
        case.snapshot(&mut h, "blocks/date-range-filter-30-days");

        h.get_by_label("Amount").click();
        h.run_steps(3);
        assert_eq!(h.state().sort.column, 2);
        case.snapshot(&mut h, "blocks/date-range-filter-sorted");
    });
}
