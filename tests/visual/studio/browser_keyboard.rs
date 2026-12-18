//! Dragging without a pointer: pick up with Space, Tab to a target, drop with
//! Space, cancel with Escape, each step announced.
#![allow(unused_must_use)]
use egui::accesskit::Role;
use egui::{pos2, vec2, Key, Rect};
use egui_kittest::kittest::{NodeT, Queryable};
use tokito_ui::{studio::*, testing, Tokens};

type St = (Vec<String>, Option<String>);

fn page(t: Tokens) -> impl FnMut(&mut egui::Ui, &mut St) {
    move |ui, st: &mut St| {
        ui.horizontal(|ui| {
            drag_source_named(ui, &t, "card", "Bench supply", "bench".to_owned(), |ui| {
                tokito_ui::components::card(ui, &t, "c", vec2(140.0, 60.0), |ui| {
                    ui.label("Bench supply");
                });
            });
        });
        ui.add_space(t.spacing.s4);
        let top = ui.cursor().min;
        let a = Rect::from_min_size(top, vec2(150.0, 60.0));
        let b = Rect::from_min_size(top + vec2(170.0, 0.0), vec2(150.0, 60.0));
        ui.allocate_rect(
            Rect::from_min_max(a.min, pos2(b.right(), a.bottom())),
            egui::Sense::hover(),
        );
        for (rect, name) in [(a, "Hardware"), (b, "Archive")] {
            ui.painter().text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                name,
                egui::FontId::proportional(t.typography.label),
                t.colors.muted_foreground,
            );
            let z = drop_zone::<String>(ui, &t, name, name, rect, |p| p == "bench");
            if let Some(p) = z.dropped {
                st.0.push(format!("{p} -> {name}"));
            }
        }
        if let Some(n) = &st.1 {
            ui.label(n);
        }
    }
}

fn announced(h: &egui_kittest::Harness<'_, St>) -> String {
    h.query_all_by_role(Role::Status)
        .filter_map(|n| n.accesskit_node().label().map(|l| l.to_string()))
        .collect::<Vec<_>>()
        .join("|")
}

#[test]
fn keyboard_grab_drop_and_cancel_are_announced() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size([360.0, 220.0])
            .build_ui_state(page(t), (Vec::new(), None));
        h.run_steps(4);
        let source = h.get_by_role_and_label(Role::Button, "Bench supply");
        assert_eq!(
            source.accesskit_node().data().description(),
            Some("Press Space to pick up, then Tab to a drop target.")
        );
        case.snapshot(&mut h, "studio/drag-rest");
        h.get_by_role_and_label(Role::Button, "Bench supply")
            .focus();
        h.run_steps(2);
        case.snapshot(&mut h, "studio/drag-source-focused");
        h.key_press(Key::Space);
        h.run_steps(4);
        assert!(
            announced(&h).contains("Grabbed Bench supply. Press Tab to choose a drop target"),
            "{}",
            announced(&h)
        );
        h.get_by_role_and_label(Role::Button, "Hardware");
        h.get_by_role_and_label(Role::Button, "Archive");
        assert!(
            h.get_by_role_and_label(Role::Button, "Hardware")
                .is_focused(),
            "focus moves to the first target"
        );
        case.snapshot(&mut h, "studio/drag-grabbed");
        h.key_press(Key::Tab);
        h.run_steps(3);
        assert!(h
            .get_by_role_and_label(Role::Button, "Archive")
            .is_focused());
        h.key_press(Key::Space);
        h.run_steps(4);
        assert_eq!(h.state().0, ["bench -> Archive"]);
        assert!(
            announced(&h).contains("Dropped Bench supply on Archive."),
            "{}",
            announced(&h)
        );
        assert!(
            h.query_by_role_and_label(Role::Button, "Archive").is_none(),
            "targets are gone after a drop"
        );
        assert!(
            h.get_by_role_and_label(Role::Button, "Bench supply")
                .is_focused(),
            "focus returns to the source after a drop"
        );
        case.snapshot(&mut h, "studio/drag-dropped");
        // Escape cancels a second grab.
        h.get_by_role_and_label(Role::Button, "Bench supply")
            .focus();
        h.run_steps(2);
        h.key_press(Key::Space);
        h.run_steps(3);
        h.key_press(Key::Escape);
        h.run_steps(3);
        assert!(
            announced(&h).contains("Cancelled"),
            "after: {}",
            announced(&h)
        );
        assert_eq!(h.state().0.len(), 1);
        assert!(
            h.get_by_role_and_label(Role::Button, "Bench supply")
                .is_focused(),
            "focus returns to the source after Escape"
        );
        case.snapshot_same(
            &mut h,
            "studio/drag-cancelled",
            "Escape returns the source to rest with no targets, the same frame a drop leaves",
        );
    });
}

#[test]
fn action_row_button_names_its_action_and_row() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size([420.0, 80.0])
            .build_ui(move |ui| {
                action_row(
                    ui,
                    &t,
                    tokito_ui::icons::ph::TRASH,
                    "Bench supply",
                    "Moved to the trash 2 days ago",
                    "Restore",
                );
            });
        h.run_steps(3);
        h.get_by_role_and_label(Role::Button, "Restore Bench supply");
        case.snapshot(&mut h, "studio/action-row");
    });
}
