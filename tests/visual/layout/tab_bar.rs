use egui::vec2;
use tokito_ui::{components::*, testing};

use egui_kittest::kittest::Queryable;
use tokito_ui::icons::ph;

#[test]
fn studio_tabs_keep_labels_and_actions_reachable_when_narrow() {
    testing::steps(|case| {
        let palette = case.tokens;
        let items = [
            TabItem::Tab {
                icon: ph::CHAT_CIRCLE,
                label: "Chat",
            },
            TabItem::Divider,
            TabItem::Tab {
                icon: ph::TREE_STRUCTURE,
                label: "Schematic",
            },
            TabItem::Tab {
                icon: ph::CPU,
                label: "PCB",
            },
            TabItem::Tab {
                icon: ph::SHOPPING_CART,
                label: "BOM",
            },
            TabItem::Tab {
                icon: ph::DOWNLOAD_SIMPLE,
                label: "Export",
            },
        ];
        for width in [240.0, 430.0, 800.0] {
            let t = palette;

            let mut harness = testing::builder(palette)
                .with_size(vec2(width, 160.0))
                .build_ui_state(
                    |ui, clicked| {
                        if let Some(index) = tab_bar(ui, &t, "Views", &items, 3) {
                            *clicked = Some(index);
                        }
                    },
                    None,
                );
            harness.run();
            harness.get_by_label("Views");
            for label in ["Chat", "Schematic", "PCB", "BOM", "Export"] {
                let rect = harness.get_by_label(label).rect();
                assert!(
                    rect.left() >= 0.0 && rect.right() <= width,
                    "{label} at {width}: {rect:?}"
                );
            }
            let chat = harness.get_by_label("Chat").rect();
            let export = harness.get_by_label("Export").rect();
            assert_eq!(export.top() > chat.top(), width == 240.0);
            case.snapshot(&mut harness, &format!("layout/tabs-{width}-rest"));
            harness.get_by_label("Export").click();
            harness.run();
            assert_eq!(*harness.state(), Some(5));
            case.snapshot(&mut harness, &format!("layout/tabs-{width}-clicked"));
        }
    });
}
