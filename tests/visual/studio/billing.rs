use tokito_ui::studio::*;
use tokito_ui::testing;

#[test]
fn red_is_only_for_nothing_left() {
    testing::steps(|case| {
        assert_eq!(UsageLevel::from(0, false, false), UsageLevel::Quiet);
        assert_eq!(UsageLevel::from(49, false, false), UsageLevel::Quiet);
        assert_eq!(UsageLevel::from(50, false, false), UsageLevel::Accent);
        assert_eq!(UsageLevel::from(74, false, false), UsageLevel::Accent);
        assert_eq!(UsageLevel::from(75, false, false), UsageLevel::Warning);
        // A used-up week with top-ups left still runs: a warning.
        assert_eq!(UsageLevel::from(100, false, true), UsageLevel::Warning);
        assert_eq!(UsageLevel::from(10, false, true), UsageLevel::Warning);
        assert_eq!(UsageLevel::from(100, true, false), UsageLevel::Danger);
        assert_eq!(UsageLevel::from(3, true, false), UsageLevel::Danger);
        case.render(
            "studio/red_is_only_for_nothing_left",
            [360.0, 100.0],
            |ui, t| {
                ui.horizontal(|ui| {
                    for pct in [0, 50, 90, 100] {
                        usage_ring(ui, t, UsageRing::for_window(pct, false, pct == 100));
                    }
                });
            },
        );
    });
}

#[test]
fn a_used_up_window_draws_a_closed_ring() {
    testing::steps(|case| {
        assert!(UsageRing::for_window(100, false, true).full);
        assert!(UsageRing::for_window(100, true, false).full);
        assert!(!UsageRing::for_window(100, false, false).full);
        case.render(
            "studio/a_used_up_window_draws_a_closed_ring",
            [360.0, 100.0],
            |ui, t| {
                ui.horizontal(|ui| {
                    for pct in [0, 50, 90, 100] {
                        usage_ring(ui, t, UsageRing::for_window(pct, false, pct == 100));
                    }
                });
            },
        );
    });
}
