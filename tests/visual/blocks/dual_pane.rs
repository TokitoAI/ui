use super::catalog::dual_pane::{show, Action, SPLIT};
use super::catalog::BlockId;
use super::harness;
use egui::accesskit::Role;
use egui::Key;
use egui_kittest::kittest::Queryable;
use tokito_ui::testing;
use tokito_ui::theme::{self, Direction};

#[test]
fn keyboard_resize_and_select() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = harness(t, BlockId::DualPane, show);
        h.run_steps(3);
        assert_eq!(h.state().sizes, SPLIT);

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
        assert_eq!(h.state_mut().take(), [Action::Select { net: "GND" }]);
        case.snapshot(&mut h, "blocks/dual-pane-gnd");

        h.get_by_role_and_label(Role::Button, "SW, 3 pins").click();
        h.run_steps(3);
        assert_eq!(h.state().selected, 3);
        assert!(h.query_by_label("12.8 mm").is_some());
        assert!(h.query_by_label("120.6 mm").is_none());
        assert_eq!(h.state_mut().take(), [Action::Select { net: "SW" }]);
    });
}

fn visit(shape: &egui::Shape, f: &mut impl FnMut(&egui::Shape)) {
    match shape {
        egui::Shape::Vec(parts) => parts.iter().for_each(|part| visit(part, f)),
        leaf => f(leaf),
    }
}

/// The ring of a focused row at the top of the list lies inside the clip of the
/// scroll area that holds it.
#[test]
fn focus_ring_is_not_clipped() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = harness(t, BlockId::DualPane, show);
        h.run_steps(3);
        h.get_by_role_and_label(Role::Button, "VIN, 3 pins").focus();
        h.run_steps(3);
        let mut rings = 0;
        for clipped in &h.output().shapes {
            visit(&clipped.shape, &mut |shape| {
                let egui::Shape::Rect(rect) = shape else {
                    return;
                };
                if rect.stroke.color != t.colors.ring || rect.stroke.width != t.sizes.ring_width {
                    return;
                }
                rings += 1;
                let outer = rect.rect.expand(rect.stroke.width / 2.0);
                assert!(
                    clipped.clip_rect.contains_rect(outer),
                    "the ring {outer:?} is cut by its clip {:?}",
                    clipped.clip_rect
                );
            });
        }
        assert!(rings >= 1, "a focused row paints a ring");
        case.snapshot(&mut h, "blocks/dual-pane-focus-ring");
    });
}

#[test]
fn mirrors_in_rtl() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = harness(t, BlockId::DualPane, show);
        theme::set_direction(&h.ctx, Direction::Rtl);
        h.run_steps(4);
        let list = h.get_by_role_and_label(Role::Button, "VIN, 3 pins").rect();
        let details = h.get_by_label("42.3 mm").rect();
        assert!(
            list.center().x > details.center().x,
            "the list sits at the start edge"
        );
        case.snapshot(&mut h, "blocks/dual-pane-rtl");
    });
}

#[test]
fn scrollbar_clears_grip_and_uses_the_theme() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = harness(t, BlockId::DualPane, show);
        h.run_steps(5);
        let grip = h.get_by_role(Role::Splitter).rect();
        let bar = h.get_by_role(Role::ScrollBar).rect();
        h.event(egui::Event::PointerMoved(bar.center()));
        h.run_steps(12);
        let gap = grip.center().x - t.spacing.s3 / 2.0 - bar.right();
        assert!(gap >= t.spacing.half, "scrollbar to grip gap {gap}");
        assert_eq!(bar.width(), t.sizes.scrollbar_width);
        let mut found = false;
        for clipped in &h.output().shapes {
            visit(&clipped.shape, &mut |shape| {
                let egui::Shape::Rect(rect) = shape else {
                    return;
                };
                if (rect.rect.center().x - bar.center().x).abs() < 0.5
                    && rect.rect.height() > t.sizes.target_size
                    && rect.fill == t.colors.border_strong
                {
                    found = true;
                }
            });
        }
        assert!(found, "hovered thumb uses the theme border");
        case.snapshot(&mut h, "blocks/dual-pane-scrollbar-hover");
    });
}
