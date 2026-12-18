//! Menubar: roles, roving focus over the triggers, opening, switching menus
//! by hover and by arrow keys, and submenus.
use egui::accesskit::{HasPopup, Role};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;
use tokito_ui::components::*;
use tokito_ui::testing;

#[derive(Default)]
struct St {
    open_menu: Option<usize>,
    word_wrap: bool,
    profile: u8,
    picked: Vec<&'static str>,
}

fn harness(t: tokito_ui::Tokens, rtl: bool) -> Harness<'static, St> {
    let mut h = testing::builder(t)
        .with_size([620.0, 360.0])
        .build_ui_state(
            move |ui, s: &mut St| {
                ui.add_space(8.0);
                let out = Menubar::new("bar").show(ui, &t, |bar| {
                    bar.menu("File", |m| {
                        if m.item(MenuItem::new("New tab").shortcut("⌘T")).clicked() {
                            s.picked.push("New tab");
                        }
                        m.item(MenuItem::new("New window").shortcut("⌘N"));
                        m.item(MenuItem::new("New incognito window").disabled(true));
                        m.separator();
                        m.sub_menu(MenuItem::new("Share"), |m| {
                            m.item(MenuItem::new("Email link"));
                            m.item(MenuItem::new("Messages"));
                            m.item(MenuItem::new("Notes"));
                        });
                        m.separator();
                        m.item(MenuItem::new("Print…").shortcut("⌘P"));
                    });
                    bar.menu("Edit", |m| {
                        m.item(MenuItem::new("Undo").shortcut("⌘Z"));
                        m.item(MenuItem::new("Redo").shortcut("⇧⌘Z"));
                        m.separator();
                        m.sub_menu(MenuItem::new("Find"), |m| {
                            m.item(MenuItem::new("Search the web"));
                            m.item(MenuItem::new("Find…"));
                        });
                        m.item(MenuItem::new("Cut"));
                    });
                    bar.menu("View", |m| {
                        m.checkbox_item("Always show bookmarks bar", &mut s.word_wrap);
                        m.separator();
                        m.item(MenuItem::new("Reload").shortcut("⌘R").inset(true));
                    });
                    bar.menu("Profiles", |m| {
                        m.radio_group(&mut s.profile, |g| {
                            g.item(0, "Andy");
                            g.item(1, "Benoit");
                            g.item(2, "Luis");
                        });
                    });
                    bar.menu_with(MenuItem::new("Locked").disabled(true), |m| {
                        m.item(MenuItem::new("Never shown"));
                    });
                });
                s.open_menu = out.open_menu;
            },
            St::default(),
        );
    if rtl {
        tokito_ui::theme::set_direction(&h.ctx, tokito_ui::theme::Direction::Rtl);
    }
    h.run_steps(3);
    h
}

fn bar_item<'a>(h: &'a Harness<'_, St>, label: &'a str) -> egui_kittest::Node<'a> {
    h.get_by_role_and_label(Role::MenuItem, label)
}

fn focused(h: &Harness<'_, St>, label: &str) -> bool {
    h.get_by_label(label).is_focused()
}

#[test]
fn menubar_roles_and_closed_state() {
    testing::steps(|case| {
        let mut h = harness(case.tokens, false);
        case.snapshot(&mut h, "overlays/menubar-closed");
        h.get_by_role(Role::MenuBar);
        for label in ["File", "Edit", "View", "Profiles", "Locked"] {
            let n = bar_item(&h, label);
            let data = n.accesskit_node().data();
            assert_eq!(
                data.has_popup(),
                Some(HasPopup::Menu),
                "{label} has a popup"
            );
            assert_eq!(data.is_expanded(), Some(false), "{label} is collapsed");
        }
        assert!(bar_item(&h, "Locked").accesskit_node().data().is_disabled());
        assert_eq!(h.state().open_menu, None);
    });
}

#[test]
fn menubar_click_opens_a_menu_and_hover_switches_it() {
    testing::steps(|case| {
        let mut h = harness(case.tokens, false);
        bar_item(&h, "File").click();
        h.run_steps(8);
        assert_eq!(h.state().open_menu, Some(0));
        assert_eq!(
            bar_item(&h, "File").accesskit_node().data().is_expanded(),
            Some(true)
        );
        h.get_by_role_and_label(Role::MenuItem, "New tab");
        case.snapshot(&mut h, "overlays/menubar-file-open");
        let edit = bar_item(&h, "Edit").rect().center();
        h.hover_at(edit - egui::vec2(6.0, 0.0));
        h.run_steps(2);
        h.hover_at(edit);
        h.run_steps(8);
        assert_eq!(h.state().open_menu, Some(1), "hovering Edit switches to it");
        assert!(h.query_by_label("New tab").is_none());
        h.get_by_label("Undo");
        case.snapshot(&mut h, "overlays/menubar-edit-hover-switched");
        h.key_press(egui::Key::Escape);
        h.run_steps(6);
        assert_eq!(h.state().open_menu, None);
        assert!(focused(&h, "Edit"), "Escape puts focus on the trigger");
    });
}

#[test]
fn menubar_keyboard_follows_the_menubar_pattern() {
    testing::steps(|case| {
        let mut h = harness(case.tokens, false);
        bar_item(&h, "File").focus();
        h.run_steps(2);
        // The trigger's ring sits inside the bar, off its border.
        let t = case.tokens;
        let bar = super::polish::frame_rect(&h, t.colors.border);
        let rings = testing::ring_rects(&h);
        assert_eq!(rings.len(), 1, "one focused trigger, one ring");
        assert!(
            bar.shrink(t.sizes.stroke)
                .expand(0.5)
                .contains_rect(rings[0].0),
            "ring {:?} reaches the border of the bar {bar:?}",
            rings[0].0
        );
        case.snapshot(&mut h, "overlays/menubar-focus-file");
        h.key_press(egui::Key::ArrowRight);
        h.run_steps(3);
        assert!(focused(&h, "Edit"), "Right moves to the next trigger");
        h.key_press(egui::Key::End);
        h.run_steps(3);
        assert!(focused(&h, "Profiles"), "End skips the disabled trigger");
        h.key_press(egui::Key::ArrowRight);
        h.run_steps(3);
        assert!(focused(&h, "File"), "Right wraps");
        h.key_press(egui::Key::ArrowLeft);
        h.run_steps(3);
        assert!(focused(&h, "Profiles"), "Left wraps");
        h.key_press(egui::Key::Home);
        h.run_steps(3);
        assert!(focused(&h, "File"));
        h.key_press(egui::Key::ArrowDown);
        h.run_steps(8);
        assert_eq!(h.state().open_menu, Some(0), "Down opens");
        assert!(focused(&h, "New tab"), "and focuses the first item");
        h.key_press(egui::Key::ArrowRight);
        h.run_steps(8);
        assert_eq!(
            h.state().open_menu,
            Some(1),
            "Right on a plain item moves to the next menu"
        );
        h.key_press(egui::Key::Escape);
        h.run_steps(6);
        assert_eq!(h.state().open_menu, None);
    });
}

#[test]
fn menubar_arrows_move_between_open_menus() {
    testing::steps(|case| {
        let mut h = harness(case.tokens, false);
        bar_item(&h, "File").focus();
        h.run_steps(2);
        h.key_press(egui::Key::ArrowDown);
        h.run_steps(8);
        h.key_press(egui::Key::ArrowRight);
        h.run_steps(8);
        assert_eq!(h.state().open_menu, Some(1), "Right opens the next menu");
        assert!(focused(&h, "Undo"), "with its first item focused");
        case.snapshot(&mut h, "overlays/menubar-arrow-switched");
        h.key_press(egui::Key::ArrowLeft);
        h.run_steps(8);
        assert_eq!(h.state().open_menu, Some(0), "Left goes back");
        assert!(focused(&h, "New tab"));
        h.key_press(egui::Key::ArrowLeft);
        h.run_steps(8);
        assert_eq!(
            h.state().open_menu,
            Some(3),
            "Left wraps to the last enabled menu"
        );
        h.key_press(egui::Key::Escape);
        h.run_steps(6);
        bar_item(&h, "Profiles").focus();
        h.run_steps(2);
        h.key_press(egui::Key::ArrowUp);
        h.run_steps(8);
        assert!(focused(&h, "Luis"), "Up opens a menu on its last item");
        assert_eq!(
            h.get_by_role_and_label(Role::MenuItemRadio, "Andy")
                .accesskit_node()
                .data()
                .toggled(),
            Some(egui::accesskit::Toggled::True)
        );
        case.snapshot(&mut h, "overlays/menubar-profiles-up");
        h.key_press(egui::Key::Enter);
        h.run_steps(8);
        assert_eq!(h.state().profile, 2, "Enter chooses a radio item");
        assert_eq!(h.state().open_menu, None);
    });
}

#[test]
fn menubar_submenu_inside_a_bar_menu() {
    testing::steps(|case| {
        let mut h = harness(case.tokens, false);
        bar_item(&h, "File").focus();
        h.run_steps(2);
        h.key_press(egui::Key::ArrowDown);
        h.run_steps(8);
        h.get_by_label("Share").focus();
        h.run_steps(2);
        h.key_press(egui::Key::ArrowRight);
        h.run_steps(8);
        assert!(focused(&h, "Email link"), "Right opens the submenu");
        assert_eq!(h.state().open_menu, Some(0), "and the bar stays on File");
        case.snapshot(&mut h, "overlays/menubar-submenu-open");
        h.key_press(egui::Key::ArrowLeft);
        h.run_steps(8);
        assert!(focused(&h, "Share"), "Left closes only the submenu");
        assert_eq!(h.state().open_menu, Some(0));
    });
}

#[test]
fn menubar_mirrors_under_rtl() {
    testing::steps(|case| {
        let mut h = harness(case.tokens, true);
        // The bar is as wide as its triggers, whichever way the text runs.
        let ltr = harness(case.tokens, false);
        let (rtl_bar, ltr_bar) = (
            super::polish::frame_rect(&h, case.tokens.colors.border).width(),
            super::polish::frame_rect(&ltr, case.tokens.colors.border).width(),
        );
        assert!(
            (rtl_bar - ltr_bar).abs() <= 0.5,
            "RTL bar {rtl_bar} wide, LTR bar {ltr_bar}"
        );
        let file = bar_item(&h, "File").rect();
        let edit = bar_item(&h, "Edit").rect();
        assert!(file.left() > edit.left(), "File comes first, on the right");
        bar_item(&h, "File").focus();
        h.run_steps(2);
        h.key_press(egui::Key::ArrowLeft);
        h.run_steps(3);
        assert!(
            focused(&h, "Edit"),
            "Left moves to the next trigger under RTL"
        );
        h.key_press(egui::Key::ArrowDown);
        h.run_steps(8);
        case.snapshot(&mut h, "overlays/menubar-rtl-edit-open");
    });
}

#[test]
fn menubar_checkbox_item_in_a_bar_menu() {
    testing::steps(|case| {
        let mut h = harness(case.tokens, false);
        bar_item(&h, "View").click();
        h.run_steps(8);
        h.get_by_label("Always show bookmarks bar").click();
        h.run_steps(8);
        assert!(h.state().word_wrap);
        assert_eq!(
            h.state().open_menu,
            None,
            "choosing an item closes the bar menu"
        );
        bar_item(&h, "View").click();
        h.run_steps(8);
        assert_eq!(
            h.get_by_role_and_label(Role::MenuItemCheckBox, "Always show bookmarks bar")
                .accesskit_node()
                .data()
                .toggled(),
            Some(egui::accesskit::Toggled::True)
        );
        case.snapshot(&mut h, "overlays/menubar-view-checked");
    });
}

#[test]
fn menu_labels_name_the_separator_of_a_menubar_menu() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size([620.0, 360.0])
            .build_ui(move |ui| {
                let mut labels = MenuLabels::default();
                labels.separator = "Séparateur".to_owned();
                let _ = Menubar::new("bar").labels(labels).show(ui, &t, |bar| {
                    bar.menu("File", |m| {
                        m.item(MenuItem::new("New tab"));
                        m.separator();
                        m.item(MenuItem::new("Print"));
                    });
                });
            });
        h.run_steps(3);
        h.get_by_role_and_label(Role::MenuItem, "File").click();
        h.run_steps(8);
        h.get_by_role_and_label(Role::Splitter, "Séparateur");
        assert!(h
            .query_by_role_and_label(Role::Splitter, "Separator")
            .is_none());
        case.snapshot(&mut h, "overlays/menubar-labels");
    });
}
