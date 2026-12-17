use super::catalog::charts_dashboard::{show, Action, Chart};
use super::catalog::BlockId;
use super::harness;
use egui::accesskit::Role;
use egui::{Id, Key};
use egui_kittest::kittest::Queryable;
use tokito_ui::testing;

#[test]
fn explore_and_hide() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = harness(t, BlockId::ChartsDashboard, show);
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
        let actions = h.state_mut().take();
        assert!(
            matches!(
                actions.as_slice(),
                [Action::Activate {
                    chart: Chart::Orders,
                    ..
                }]
            ),
            "Enter on the active point reports it: {actions:?}"
        );
        h.key_press(Key::Escape);
        h.run_steps(3);

        h.get_by_role_and_label(Role::CheckBox, "Passives").click();
        h.run_steps(4);
        assert_eq!(h.state().cost.hidden.len(), 1);
        assert!(h.state().orders.hidden.is_empty());
        case.snapshot(&mut h, "blocks/charts-dashboard-hidden");
    });
}

/// The two cards of the bottom row are as tall as each other.
#[test]
fn bottom_cards_are_equally_tall() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = harness(t, BlockId::ChartsDashboard, show);
        h.run_steps(4);
        let mut cards = Vec::new();
        testing::visit_shapes(h.output(), |shape| {
            if let egui::Shape::Rect(rect) = shape {
                if rect.stroke.color == t.colors.border && rect.rect.width() > t.sizes.sidebar_width
                {
                    cards.push(rect.rect);
                }
            }
        });
        let top_row = cards.iter().map(|r| r.top()).fold(f32::MAX, f32::min);
        let bottom: Vec<_> = cards.iter().filter(|r| r.top() > top_row + 1.0).collect();
        assert_eq!(bottom.len(), 2, "two cards in the bottom row: {cards:?}");
        assert!(
            (bottom[0].height() - bottom[1].height()).abs() <= 1.0,
            "the line chart card and the donut card are as tall as each other: {bottom:?}"
        );
        case.snapshot(&mut h, "blocks/charts-dashboard-default");
    });
}
