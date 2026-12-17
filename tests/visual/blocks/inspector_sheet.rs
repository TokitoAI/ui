use super::catalog::inspector_sheet::{show, Action, Details};
use super::catalog::BlockId;
use super::harness;
use egui::accesskit::{Role, Toggled};
use egui::{Event, Key};
use egui_kittest::kittest::{NodeT, Queryable};
use tokito_ui::testing;
use tokito_ui::theme::{self, Direction};

#[test]
fn open_trap_toggle_close() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = harness(t, BlockId::InspectorSheet, show);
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
        assert_eq!(h.state().draft.notes, "Use the 6 mm shield");

        h.get_by_role(Role::Switch).focus();
        h.key_press(Key::Space);
        h.run_steps(3);
        assert!(h.state().draft.exclude);
        assert_eq!(
            h.get_by_role(Role::Switch).accesskit_node().toggled(),
            Some(Toggled::True)
        );
        assert!(
            h.state().saved[1].notes.is_empty(),
            "nothing is saved before Apply"
        );
        case.snapshot(&mut h, "blocks/inspector-sheet-edited");

        h.key_press(Key::Escape);
        h.run_steps(8);
        assert!(!h.state().open, "Escape closes the sheet");
        assert!(h.query_by_role(Role::Dialog).is_none());
        assert_eq!(
            h.state_mut().take(),
            [Action::Cancel { part: 1 }],
            "Escape drops the draft"
        );
        assert_eq!(h.state().saved[1], Details::default());

        // Another part starts from its own details, not from the dropped draft.
        h.get_by_label("C3 · 22 µF").click();
        h.run_steps(8);
        assert_eq!(h.state().draft, Details::default());
        h.get_by_role(Role::MultilineTextInput).focus();
        h.run_steps(2);
        h.event(Event::Text("Keep clear of the heatsink".into()));
        h.run_steps(3);
        h.get_by_label("Apply").click();
        h.run_steps(8);
        assert!(!h.state().open, "Apply closes the sheet");
        let applied = Details {
            notes: "Keep clear of the heatsink".into(),
            exclude: false,
        };
        assert_eq!(
            h.state_mut().take(),
            [Action::Apply {
                part: 2,
                details: applied.clone()
            }]
        );
        assert_eq!(h.state().saved[2], applied, "Apply commits to its own part");
        assert_eq!(
            h.state().saved[1],
            Details::default(),
            "other parts keep theirs"
        );

        // Reopening shows what each part saved.
        h.get_by_label("L1 · 10 µH").click();
        h.run_steps(8);
        assert_eq!(h.state().draft, Details::default());
        h.key_press(Key::Escape);
        h.run_steps(8);
        h.state_mut().take();
        h.get_by_label("C3 · 22 µF").click();
        h.run_steps(8);
        assert_eq!(h.state().draft, applied);
        h.get_by_role(Role::MultilineTextInput).focus();
        h.run_steps(2);
        h.event(Event::Text(" and the inductor".into()));
        h.run_steps(3);
        h.get_by_label("Cancel").click();
        h.run_steps(8);
        assert_eq!(h.state_mut().take(), [Action::Cancel { part: 2 }]);
        assert_eq!(
            h.state().saved[2],
            applied,
            "Cancel keeps the saved details"
        );

        theme::set_direction(&h.ctx, Direction::Rtl);
        h.get_by_label("R1 · 100 kΩ").click();
        h.run_steps(8);
        let sheet = h.get_by_role(Role::Dialog).rect();
        assert!(
            sheet.center().x < h.ctx.content_rect().center().x,
            "in RTL SheetSide::End opens at the end edge, which is the left"
        );
        case.snapshot(&mut h, "blocks/inspector-sheet-rtl");
    });
}
