use super::catalog::inspector_sheet::{show, State};
use super::catalog::BlockId;
use egui::accesskit::{Role, Toggled};
use egui::{Event, Key};
use egui_kittest::kittest::{NodeT, Queryable};
use tokito_ui::testing;
use tokito_ui::theme::{self, Direction};

#[test]
fn open_trap_toggle_close() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size(BlockId::InspectorSheet.size())
            .build_ui_state(move |ui, s: &mut State| show(ui, &t, s), State::default());
        h.run_steps(3);
        assert!(h.query_by_role(Role::Dialog).is_none());

        h.get_by_label("L1 · 10 µH").click();
        h.run_steps(8);
        assert!(h.state().open);
        assert_eq!(h.state().selected, 1);
        h.get_by_role_and_label(Role::Dialog, "L1 · 10 µH");
        assert!(h.query_by_label("Würth Elektronik").is_some());
        case.snapshot(&mut h, "blocks/inspector-sheet-open");

        // Focus stays inside the sheet however many times Tab is pressed.
        for _ in 0..12 {
            h.key_press(Key::Tab);
            h.run_steps(2);
            for part in ["U1 · TPS54331", "L1 · 10 µH", "C3 · 22 µF", "R1 · 100 kΩ"] {
                assert!(
                    h.query_all_by_label(part).all(|n| !n.is_focused()),
                    "Tab left the sheet"
                );
            }
        }

        h.get_by_role(Role::MultilineTextInput).focus();
        h.run_steps(2);
        h.event(Event::Text("Use the 6 mm shield".into()));
        h.run_steps(3);
        assert_eq!(h.state().notes, "Use the 6 mm shield");

        h.get_by_role(Role::Switch).focus();
        h.key_press(Key::Space);
        h.run_steps(3);
        assert!(h.state().exclude);
        assert_eq!(
            h.get_by_role(Role::Switch).accesskit_node().toggled(),
            Some(Toggled::True)
        );
        case.snapshot(&mut h, "blocks/inspector-sheet-edited");

        h.key_press(Key::Escape);
        h.run_steps(8);
        assert!(!h.state().open, "Escape closes the sheet");
        assert!(h.query_by_role(Role::Dialog).is_none());

        h.get_by_label("C3 · 22 µF").click();
        h.run_steps(8);
        h.get_by_label("Apply").click();
        h.run_steps(8);
        assert!(!h.state().open, "Apply closes the sheet");
        assert_eq!(h.state().notes, "Use the 6 mm shield");

        theme::set_direction(&h.ctx, Direction::Rtl);
        h.get_by_label("R1 · 100 kΩ").click();
        h.run_steps(8);
        let sheet = h.get_by_role(Role::Dialog).rect();
        assert!(
            sheet.center().x < 440.0,
            "the sheet opens at the start edge"
        );
        case.snapshot(&mut h, "blocks/inspector-sheet-rtl");
    });
}
