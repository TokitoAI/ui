use super::catalog::file_tree::{file_id, show, State};
use super::catalog::BlockId;
use egui::accesskit::Role;
use egui::Key;
use egui_kittest::kittest::{NodeT, Queryable};
use tokito_ui::testing;

fn has(h: &egui_kittest::Harness<'_, State>, label: &str) -> bool {
    h.query_all_by_label(label).next().is_some()
}

#[test]
fn keyboard_expand_activate() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size(BlockId::FileTree.size())
            .build_ui_state(move |ui, s: &mut State| show(ui, &t, s), State::default());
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
        assert!(has(&h, "Markdown"));
        case.snapshot(&mut h, "blocks/file-tree-readme");
    });
}
