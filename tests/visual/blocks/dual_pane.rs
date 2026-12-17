use super::catalog::dual_pane::{show, State};
use super::catalog::BlockId;
use egui::accesskit::Role;
use egui::Key;
use egui_kittest::kittest::Queryable;
use tokito_ui::testing;

#[test]
fn keyboard_resize_and_select() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size(BlockId::DualPane.size())
            .build_ui_state(move |ui, s: &mut State| show(ui, &t, s), State::default());
        h.run_steps(3);
        assert!(h.query_by_label("Split 34% / 66%").is_some());

        h.get_by_role(Role::Splitter).focus();
        h.run_steps(2);
        let start = h.state().sizes[0];
        for _ in 0..4 {
            h.key_press(Key::ArrowRight);
            h.run_steps(2);
        }
        let grown = h.state().sizes[0];
        assert_eq!(
            grown,
            start + 8.0,
            "each ArrowRight widens the list pane by 2%"
        );
        assert!((h.state().sizes[0] + h.state().sizes[1] - 100.0).abs() < 0.01);
        assert!(h
            .query_by_label(&format!(
                "Split {:.0}% / {:.0}%",
                h.state().sizes[0],
                h.state().sizes[1]
            ))
            .is_some());
        case.snapshot(&mut h, "blocks/dual-pane-resized");

        h.get_by_role(Role::Splitter).focus();
        h.run_steps(2);
        for _ in 0..40 {
            h.key_press(Key::ArrowLeft);
            h.run_steps(2);
        }
        h.run_steps(3);
        assert_eq!(
            h.state().sizes[0],
            20.0,
            "forty presses reach the list pane's minimum and stop there"
        );
        assert!(h.state().sizes[0] < grown);

        h.get_by_role_and_label(Role::Button, "GND, 5 pins").focus();
        h.run_steps(2);
        h.key_press(Key::Enter);
        h.run_steps(3);
        assert_eq!(h.state().selected, 2);
        assert!(h.query_by_label("120.6 mm").is_some());
        case.snapshot(&mut h, "blocks/dual-pane-gnd");

        h.get_by_role_and_label(Role::Button, "SW, 3 pins").click();
        h.run_steps(3);
        assert_eq!(h.state().selected, 3);
        assert!(h.query_by_label("12.8 mm").is_some());
        assert!(h.query_by_label("120.6 mm").is_none());
    });
}
