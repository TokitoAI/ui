//! Context Menu: opens at the pointer, by keyboard and by long press, and
//! keeps itself on screen.
use egui::accesskit::Role;
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;
use tokito_ui::components::*;
use tokito_ui::testing;

#[derive(Default)]
struct St {
    picked: Vec<&'static str>,
    show_grid: bool,
    open: bool,
    last: Option<DismissReason>,
}

fn harness(t: tokito_ui::Tokens, size: [f32; 2], rtl: bool) -> Harness<'static, St> {
    let mut h = testing::builder(t).with_size(size).build_ui_state(
        move |ui, s: &mut St| {
            let target_rect = target_rect(size, rtl);
            let target = ui.interact(
                target_rect,
                egui::Id::unique("ctx_target"),
                egui::Sense::click(),
            );
            tokito_ui::a11y::describe(&target, Role::Button, "Right click here");
            ui.painter().rect_stroke(
                target_rect,
                t.radius.md,
                egui::Stroke::new(t.sizes.stroke, t.colors.border),
                egui::StrokeKind::Inside,
            );
            let out = ContextMenu::new("ctx").show(&target, &t, |m| {
                if m.item(MenuItem::new("Back").shortcut("⌘[")).clicked() {
                    s.picked.push("Back");
                }
                m.item(MenuItem::new("Forward").shortcut("⌘]").disabled(true));
                m.item(MenuItem::new("Reload").shortcut("⌘R"));
                m.sub_menu(MenuItem::new("More tools"), |m| {
                    m.item(MenuItem::new("Save page as…").shortcut("⇧⌘S"));
                    m.item(MenuItem::new("Developer tools"));
                    m.separator();
                    m.item(MenuItem::new("Delete").variant(MenuItemVariant::Destructive));
                });
                m.separator();
                m.checkbox_item("Show grid", &mut s.show_grid);
            });
            s.open = out.open;
            if out.closed.is_some() {
                s.last = out.closed;
            }
        },
        St::default(),
    );
    if rtl {
        tokito_ui::theme::set_direction(&h.ctx, tokito_ui::theme::Direction::Rtl);
    }
    h.run_steps(3);
    h
}

fn target_rect(size: [f32; 2], rtl: bool) -> egui::Rect {
    let (w, h) = (220.0, 120.0);
    let x = if rtl { size[0] - 24.0 - w } else { 24.0 };
    egui::Rect::from_min_size(egui::pos2(x, 24.0), egui::vec2(w, h))
}

fn secondary_click(h: &mut Harness<'_, St>, pos: egui::Pos2) {
    h.hover_at(pos);
    h.run_steps(1);
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
        h.run_steps(1);
    }
    h.run_steps(6);
}

/// The menu node has no bounds of its own, so take those of its rows.
fn menu_rect(h: &Harness<'_, St>) -> egui::Rect {
    h.get_all_by_role(Role::MenuItem)
        .chain(h.get_all_by_role(Role::MenuItemCheckBox))
        .map(|n| n.rect())
        .reduce(|a, b| a.union(b))
        .expect("an open menu has rows")
}

fn focus_target(h: &mut Harness<'_, St>) {
    h.get_by_role_and_label(Role::Button, "Right click here")
        .focus();
    h.run_steps(2);
}

fn is_focused(h: &Harness<'_, St>, label: &str) -> bool {
    h.get_by_label(label).is_focused()
}

#[test]
fn context_menu_opens_at_the_pointer_on_secondary_click() {
    testing::steps(|case| {
        let size = [460.0, 360.0];
        let mut h = harness(case.tokens, size, false);
        case.snapshot(&mut h, "overlays/context-closed");
        let target = h.get_by_role_and_label(Role::Button, "Right click here");
        assert_eq!(target.accesskit_node().data().is_expanded(), Some(false));
        let at = egui::pos2(110.0, 70.0);
        secondary_click(&mut h, at);
        assert!(h.state().open, "a secondary click opens the menu");
        h.get_by_role(Role::Menu);
        let back = h.get_by_role_and_label(Role::MenuItem, "Back").rect();
        assert!(
            (back.top() - at.y).abs() < 16.0 && back.left() >= at.x && back.left() - at.x < 16.0,
            "the first row sits at the pointer: {back:?} vs {at:?}"
        );
        assert!(h
            .get_by_role_and_label(Role::MenuItem, "Forward")
            .accesskit_node()
            .data()
            .is_disabled());
        let target = h.get_by_role_and_label(Role::Button, "Right click here");
        assert_eq!(target.accesskit_node().data().is_expanded(), Some(true));
        case.snapshot(&mut h, "overlays/context-open");
        h.get_by_label("Show grid").click();
        h.run_steps(6);
        assert!(h.state().show_grid);
        assert!(!h.state().open, "choosing a row closes the menu");
        assert_eq!(h.state().last, Some(DismissReason::ItemSelected));
        assert!(
            h.get_by_role_and_label(Role::Button, "Right click here")
                .is_focused(),
            "focus returns to the target"
        );
    });
}

#[test]
fn context_menu_stays_on_screen_at_a_corner() {
    testing::steps(|case| {
        let size = [460.0, 360.0];
        let mut h = harness(case.tokens, size, false);
        let at = egui::pos2(236.0, 140.0);
        secondary_click(&mut h, at);
        let menu = menu_rect(&h);
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(size[0], size[1]));
        assert!(
            screen.contains_rect(menu),
            "{menu:?} stays inside {screen:?}"
        );
        h.get_by_role_and_label(Role::MenuItem, "More tools");
        h.get_by_role_and_label(Role::MenuItem, "More tools")
            .focus();
        h.run_steps(2);
        h.key_press(egui::Key::ArrowRight);
        h.run_steps(8);
        let sub = h
            .get_by_role_and_label(Role::MenuItem, "Developer tools")
            .rect();
        assert!(
            screen.contains_rect(sub),
            "the submenu stays inside too: {sub:?}"
        );
        let parent = h
            .get_by_role_and_label(Role::MenuItem, "More tools")
            .rect();
        assert!(
            sub.max.x <= parent.min.x || sub.min.x >= parent.max.x,
            "neither side fits the submenu's minimum width, so it narrows to \
             the room beside its parent row instead of covering it: \
             {sub:?} vs {parent:?}"
        );
        case.snapshot(&mut h, "overlays/context-corner-flip");
    });
}

#[test]
fn context_menu_flips_above_near_the_bottom_edge() {
    testing::steps(|case| {
        let size = [460.0, 200.0];
        let mut h = harness(case.tokens, size, false);
        let at = egui::pos2(110.0, 130.0);
        secondary_click(&mut h, at);
        let menu = menu_rect(&h);
        assert!(menu.bottom() <= size[1], "{menu:?} fits the short window");
        assert!(menu.top() >= 0.0);
        case.snapshot(&mut h, "overlays/context-short-window");
    });
}

#[test]
fn context_menu_opens_from_the_keyboard() {
    testing::steps(|case| {
        let size = [460.0, 360.0];
        let mut h = harness(case.tokens, size, false);
        focus_target(&mut h);
        h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::F10);
        h.run_steps(8);
        assert!(h.state().open, "Shift+F10 opens");
        assert!(is_focused(&h, "Back"), "and focuses the first row");
        let rect = target_rect(size, false);
        let back = h.get_by_role_and_label(Role::MenuItem, "Back").rect();
        assert!(
            (back.left() - rect.left()).abs() < 16.0 && back.top() > rect.bottom() - 4.0,
            "it hangs from the target's bottom start corner: {back:?}"
        );
        case.snapshot(&mut h, "overlays/context-keyboard-shift-f10");
        h.key_press(egui::Key::ArrowDown);
        h.run_steps(3);
        assert!(is_focused(&h, "Reload"), "the disabled Forward is skipped");
        h.key_press(egui::Key::Escape);
        h.run_steps(6);
        assert!(!h.state().open);
        assert!(
            h.get_by_role_and_label(Role::Button, "Right click here")
                .is_focused(),
            "Escape returns focus to the target"
        );
        h.key_press(egui::Key::Menu);
        h.run_steps(8);
        assert!(h.state().open, "the Menu key opens it too");
        assert!(is_focused(&h, "Back"));
        h.key_press(egui::Key::Enter);
        h.run_steps(6);
        assert_eq!(h.state().picked, vec!["Back"], "Enter activates a row");
        assert!(!h.state().open);
        case.snapshot(&mut h, "overlays/context-keyboard-chosen");
    });
}

#[test]
fn context_menu_mirrors_under_rtl() {
    testing::steps(|case| {
        let size = [560.0, 360.0];
        let mut h = harness(case.tokens, size, true);
        focus_target(&mut h);
        h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::F10);
        h.run_steps(8);
        let rect = target_rect(size, true);
        let menu = menu_rect(&h);
        assert!(
            (menu.right() - rect.right()).abs() < 16.0,
            "an RTL menu hangs from the right corner: {menu:?} under {rect:?}"
        );
        h.get_by_role_and_label(Role::MenuItem, "More tools")
            .focus();
        h.run_steps(2);
        h.key_press(egui::Key::ArrowLeft);
        h.run_steps(8);
        assert!(
            is_focused(&h, "Save page as…"),
            "Left opens a submenu under RTL"
        );
        case.snapshot(&mut h, "overlays/context-rtl");
    });
}

#[test]
fn context_menu_opens_on_long_press() {
    testing::steps(|case| {
        let size = [460.0, 360.0];
        let mut h = harness(case.tokens, size, false);
        let at = egui::pos2(110.0, 70.0);
        h.event(egui::Event::Touch {
            device_id: egui::TouchDeviceId(0),
            id: egui::TouchId(1),
            phase: egui::TouchPhase::Start,
            pos: at,
            force: None,
        });
        h.event(egui::Event::PointerMoved(at));
        h.event(egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: egui::Modifiers::NONE,
        });
        h.run_steps(1);
        assert!(!h.state().open, "a touch alone does not open it");
        // The harness advances time by one frame per step; the long press
        // takes half a second.
        h.run_steps(20);
        assert!(!h.state().open, "a short hold does not open it");
        h.run_steps(20);
        assert!(h.state().open, "holding for the long-press time opens it");
        case.snapshot(&mut h, "overlays/context-long-press");
    });
}

#[test]
fn menu_labels_name_the_separator_of_a_context_menu() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size([460.0, 360.0])
            .build_ui(move |ui| {
                let target = ui.interact(
                    target_rect([460.0, 360.0], false),
                    egui::Id::unique("ctx_target"),
                    egui::Sense::click(),
                );
                let mut labels = MenuLabels::default();
                labels.separator = "Séparateur".to_owned();
                let _ = ContextMenu::new("ctx")
                    .labels(labels)
                    .show(&target, &t, |m| {
                        m.item(MenuItem::new("Back"));
                        m.separator();
                        m.item(MenuItem::new("Reload"));
                    });
            });
        h.run_steps(3);
        // reuse the St-typed helper's input sequence
        let at = egui::pos2(110.0, 70.0);
        h.hover_at(at);
        h.run_steps(1);
        for pressed in [true, false] {
            h.event(egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Secondary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            });
            h.run_steps(1);
        }
        h.run_steps(6);
        h.get_by_role_and_label(Role::Splitter, "Séparateur");
        assert!(h
            .query_by_role_and_label(Role::Splitter, "Separator")
            .is_none());
        case.snapshot(&mut h, "overlays/context-labels");
    });
}
