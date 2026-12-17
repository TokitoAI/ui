use super::catalog::date_range_filter::State;
use super::catalog::date_range_filter::{show, shown, today, Action};
use super::catalog::BlockId;
use super::{harness, top_to_bottom};
use egui::accesskit::Role;
use egui::Key;
use egui_kittest::kittest::{NodeT, Queryable};
use tokito_ui::components::DateRange;
use tokito_ui::testing;

fn listed_ids(state: &State) -> Vec<String> {
    shown(state).into_iter().map(|order| order.id).collect()
}

/// The drawn rows are the first of the listed orders, in the table's order. The table
/// only draws the rows that fit, so the rest are not in the tree.
fn assert_drawn_in_order<S>(h: &egui_kittest::Harness<'_, S>, listed: &[String]) {
    let labels: Vec<&str> = listed
        .iter()
        .map(String::as_str)
        .filter(|label| h.query_by_label(label).is_some())
        .collect();
    assert!(labels.len() >= 8, "a screenful of rows is drawn");
    assert_eq!(
        top_to_bottom(h, &labels),
        labels,
        "every row is drawn in the table's order"
    );
    assert_eq!(labels, &listed[..labels.len()], "the first rows are drawn");
}

#[test]
fn open_preset_close() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = harness(t, BlockId::DateRangeFilter, show);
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
        assert_eq!(
            h.state_mut().take(),
            [Action::Range(Some(DateRange::new(
                today.add_days(-29),
                today
            )))]
        );
        let focused: Vec<_> = h
            .query_all_by_role(Role::Button)
            .filter(|n| n.is_focused())
            .collect();
        assert_eq!(focused.len(), 1, "one button has focus");
        assert!(
            focused[0]
                .accesskit_node()
                .label()
                .is_some_and(|label| label.starts_with("Order date")),
            "focus returns to the trigger, not to some other button"
        );
        case.snapshot(&mut h, "blocks/date-range-filter-30-days");

        h.get_by_label("Amount").click();
        h.run_steps(3);
        assert_eq!(h.state().sort.column, 2);
        assert_drawn_in_order(&h, &listed_ids(h.state()));
        let early = ["PO-1001", "PO-1012", "PO-1023", "PO-1004", "PO-1015"];
        assert_eq!(
            top_to_bottom(&h, &early),
            early,
            "smallest amounts first, ties in date order"
        );
        h.get_by_label("Amount").click();
        h.run_steps(3);
        assert_drawn_in_order(&h, &listed_ids(h.state()));
        let largest = ["PO-1009", "PO-1020", "PO-1006", "PO-1017", "PO-1028"];
        assert_eq!(
            top_to_bottom(&h, &largest),
            largest,
            "largest amounts first"
        );
        case.snapshot(&mut h, "blocks/date-range-filter-sorted");
    });
}
