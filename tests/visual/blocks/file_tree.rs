use super::catalog::file_tree::{file_id, show, Action};
use super::catalog::BlockId;
use super::harness;
use egui::accesskit::Role;
use egui::Key;
use egui_kittest::kittest::{NodeT, Queryable};
use tokito_ui::testing;
use tokito_ui::theme::{self, Direction};

fn has<S>(h: &egui_kittest::Harness<'_, S>, label: &str) -> bool {
    h.query_all_by_label(label).next().is_some()
}

#[test]
fn keyboard_expand_activate() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = harness(t, BlockId::FileTree, show);
        h.run_steps(3);
        assert!(has(&h, "Choose a file to see its details"));
        assert!(h.get_by_label("fabrication").accesskit_node().is_disabled());

        h.get_by_role(Role::Tree).focus();
        h.run_steps(2);
        h.key_press(Key::ArrowRight);
        h.run_steps(2);
        assert!(has(&h, "buck.kicad_sch"), "power expands");
        h.key_press(Key::ArrowDown);
        h.run_steps(2);
        case.snapshot(&mut h, "blocks/file-tree-expanded");

        h.key_press(Key::Enter);
        h.run_steps(3);
        assert_eq!(h.state().open, Some(file_id("buck")));
        assert_eq!(h.state_mut().take(), [Action::Open { file: "buck" }]);
        assert!(has(&h, "KiCad schematic"));
        assert!(has(&h, "184 KB"));
        assert!(!has(&h, "Choose a file to see its details"));
        case.snapshot(&mut h, "blocks/file-tree-open");

        // Down from the last folder skips the disabled one and lands on the README.
        for _ in 0..3 {
            h.key_press(Key::ArrowDown);
            h.run_steps(2);
        }
        assert_eq!(h.state().tree.active, Some(file_id("readme")));
        h.key_press(Key::Enter);
        h.run_steps(3);
        assert_eq!(h.state().open, Some(file_id("readme")));
        assert_eq!(h.state_mut().take(), [Action::Open { file: "readme" }]);
        assert!(has(&h, "Markdown"));
        case.snapshot(&mut h, "blocks/file-tree-readme");
    });
}

#[test]
fn mirrors_in_rtl() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = harness(t, BlockId::FileTree, show);
        theme::set_direction(&h.ctx, Direction::Rtl);
        h.run_steps(4);
        let tree = h.get_by_label("power").rect();
        let details = h
            .query_all_by_label("Choose a file to see its details")
            .next()
            .expect("the details pane")
            .rect();
        assert!(
            tree.center().x > details.center().x,
            "the tree sits at the start edge: {tree:?} vs {details:?}"
        );
        case.snapshot(&mut h, "blocks/file-tree-rtl");
    });
}
