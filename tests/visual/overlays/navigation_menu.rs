use egui::accesskit::{AriaCurrent, Role};
use egui::{vec2, Key, Ui};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;
use tokito_ui::components::overlays::{overlay_tokens, NavigationMenu, NavigationOrientation};
use tokito_ui::{testing, theme, Tokens};

struct Bar {
    open: Option<usize>,
    clicked: Vec<&'static str>,
}

fn menu(
    ui: &mut Ui,
    t: &Tokens,
    bar: &mut Bar,
    orientation: NavigationOrientation,
    viewport: bool,
) {
    let out = NavigationMenu::new("nav")
        .orientation(orientation)
        .viewport(viewport)
        .accessible_name("Main")
        .show(ui, t, |nav| {
            nav.trigger("Getting started", |panel| {
                panel.link(
                    "Introduction",
                    Some("Re-usable components built with egui."),
                    false,
                );
                panel.link(
                    "Installation",
                    Some("How to install and structure an app."),
                    false,
                );
            });
            nav.trigger("Components", |panel| {
                panel.link(
                    "Alert dialog",
                    Some("A modal that interrupts the user."),
                    false,
                );
                panel.link("Hover card", None, true);
                panel.link("Tooltip", Some("A short label for a control."), false);
            });
            if nav.link("Docs", true).clicked() {
                bar.clicked.push("Docs");
            }
        });
    bar.open = out.open_item;
}

fn bar(
    t: Tokens,
    orientation: NavigationOrientation,
    viewport: bool,
    rtl: bool,
) -> Harness<'static, Bar> {
    bar_in(t, orientation, viewport, rtl, vec2(560.0, 320.0))
}

fn bar_in(
    t: Tokens,
    orientation: NavigationOrientation,
    viewport: bool,
    rtl: bool,
    size: egui::Vec2,
) -> Harness<'static, Bar> {
    let mut h = testing::builder(t).with_size(size).build_ui_state(
        move |ui, b: &mut Bar| {
            if rtl {
                theme::set_direction(ui.ctx(), theme::Direction::Rtl);
            }
            ui.add_space(8.0);
            menu(ui, &t, b, orientation, viewport);
        },
        Bar {
            open: None,
            clicked: vec![],
        },
    );
    h.run_steps(4);
    h
}

const HORIZONTAL: NavigationOrientation = NavigationOrientation::Horizontal;

/// Closed, and the roles: a navigation landmark holding a list, a link that
/// is the current page, and triggers that are collapsed buttons.
#[test]
fn navigation_menu_closed_roles_and_current_page() {
    testing::steps(|case| {
        let mut h = bar(case.tokens, HORIZONTAL, true, false);
        h.get_by_role(Role::Navigation);
        h.get_by_role(Role::List);
        let docs = h.get_by_role_and_label(Role::Link, "Docs");
        assert_eq!(
            docs.accesskit_node().data().aria_current(),
            Some(AriaCurrent::Page)
        );
        let trigger = h.get_by_role_and_label(Role::Button, "Getting started");
        assert_eq!(trigger.accesskit_node().data().is_expanded(), Some(false));
        assert!(h.state().open.is_none());
        case.snapshot(&mut h, "overlays/navigation-closed");
    });
}

/// A click opens the shared viewport; the trigger is expanded and controls it;
/// the current page link inside it is marked; Escape closes it and focuses the trigger.
#[test]
fn navigation_menu_opens_in_the_viewport_and_escape_returns_focus() {
    testing::steps(|case| {
        let mut h = bar(case.tokens, HORIZONTAL, true, false);
        h.get_by_label("Components").click();
        h.run_steps(6);
        assert_eq!(h.state().open, Some(1));
        let trigger = h.get_by_role_and_label(Role::Button, "Components");
        assert_eq!(trigger.accesskit_node().data().is_expanded(), Some(true));
        assert!(!trigger.accesskit_node().data().controls().is_empty());
        let hover_card = h.get_by_role_and_label(Role::Link, "Hover card");
        assert_eq!(
            hover_card.accesskit_node().data().aria_current(),
            Some(AriaCurrent::Page)
        );
        h.get_by_role_and_label(Role::Link, "Tooltip");
        case.snapshot(&mut h, "overlays/navigation-open-viewport");
        h.key_press(Key::Escape);
        h.run_steps(6);
        assert_eq!(h.state().open, None);
        assert!(h.query_by_label("Tooltip").is_none());
        assert!(h.get_by_label("Components").is_focused());
        case.snapshot(&mut h, "overlays/navigation-escaped");
    });
}

/// Enter toggles the panel from the keyboard.
#[test]
fn navigation_menu_enter_toggles_a_trigger() {
    testing::steps(|case| {
        let mut h = bar(case.tokens, HORIZONTAL, true, false);
        h.get_by_label("Getting started").focus();
        h.run_steps(2);
        h.key_press(Key::Enter);
        h.run_steps(5);
        assert_eq!(h.state().open, Some(0));
        h.get_by_label("Installation");
        h.key_press(Key::Enter);
        h.run_steps(5);
        assert_eq!(h.state().open, None);
        assert!(h.query_by_label("Installation").is_none());
        case.snapshot(&mut h, "overlays/navigation-enter-toggled");
    });
}

/// Down opens the panel and moves focus to its first link.
#[test]
fn navigation_menu_down_arrow_opens_and_focuses_the_first_link() {
    testing::steps(|case| {
        let mut h = bar(case.tokens, HORIZONTAL, true, false);
        h.get_by_label("Getting started").focus();
        h.run_steps(2);
        h.key_press(Key::ArrowDown);
        h.run_steps(6);
        assert_eq!(h.state().open, Some(0));
        assert!(h
            .get_by_role_and_label(Role::Link, "Introduction")
            .is_focused());
        case.snapshot(&mut h, "overlays/navigation-arrow-down");
    });
}

/// Left and Right, Home and End move between top-level items; RTL mirrors them.
#[test]
fn navigation_menu_arrow_keys_move_between_items() {
    testing::steps(|case| {
        let mut h = bar(case.tokens, HORIZONTAL, true, false);
        h.get_by_label("Getting started").focus();
        h.run_steps(2);
        h.key_press(Key::ArrowRight);
        h.run_steps(3);
        assert!(h.get_by_label("Components").is_focused());
        h.key_press(Key::ArrowRight);
        h.run_steps(3);
        assert!(h.get_by_role_and_label(Role::Link, "Docs").is_focused());
        h.key_press(Key::ArrowRight);
        h.run_steps(3);
        assert!(h.get_by_label("Getting started").is_focused(), "wraps");
        h.key_press(Key::End);
        h.run_steps(3);
        assert!(h.get_by_role_and_label(Role::Link, "Docs").is_focused());
        h.key_press(Key::Home);
        h.run_steps(3);
        assert!(h.get_by_label("Getting started").is_focused());
        h.key_press(Key::ArrowLeft);
        h.run_steps(3);
        assert!(h.get_by_role_and_label(Role::Link, "Docs").is_focused());
        case.snapshot(&mut h, "overlays/navigation-focus-visible");

        let mut h = bar(case.tokens, HORIZONTAL, true, true);
        h.get_by_label("Getting started").focus();
        h.run_steps(2);
        h.key_press(Key::ArrowLeft);
        h.run_steps(3);
        assert!(
            h.get_by_label("Components").is_focused(),
            "under RTL, Left moves to the next item"
        );
        case.snapshot(&mut h, "overlays/navigation-rtl");
    });
}

/// Hover opens after the delay; once open, the next trigger opens at once.
#[test]
fn navigation_menu_hover_delay_and_instant_switch() {
    testing::steps(|case| {
        let mut h = bar(case.tokens, HORIZONTAL, true, false);
        let delay = overlay_tokens(&h.ctx).navigation_delay;
        h.get_by_label("Getting started").hover();
        h.run_steps(6);
        assert_eq!(h.state().open, None, "0.1 s < {delay} s");
        h.run_steps(14);
        assert_eq!(h.state().open, Some(0));
        h.get_by_label("Components").hover();
        h.run_steps(3);
        assert_eq!(h.state().open, Some(1), "no delay between items");
        h.get_by_label("Tooltip");
        h.get_by_role_and_label(Role::Button, "Components").click();
        h.run_steps(3);
        assert_eq!(
            h.state().open,
            Some(1),
            "a click on a pointer-opened trigger keeps it open"
        );
        case.snapshot(&mut h, "overlays/navigation-hover-switched");
        h.hover_at(egui::pos2(540.0, 310.0));
        h.run_steps(40);
        assert_eq!(h.state().open, None, "leaving the bar closes the panel");
    });
}

/// Clicking a link in a panel reports it and a link at the top level reports it too.
#[test]
fn navigation_menu_top_level_link_reports_its_click() {
    testing::steps(|case| {
        let mut h = bar(case.tokens, HORIZONTAL, true, false);
        h.get_by_role_and_label(Role::Link, "Docs").click();
        h.run_steps(3);
        assert_eq!(h.state().clicked, ["Docs"]);
        h.get_by_label("Components").click();
        h.run_steps(6);
        assert_eq!(h.state().open, Some(1));
        h.get_by_role_and_label(Role::Link, "Docs").click();
        h.run_steps(6);
        assert_eq!(h.state().open, None, "following a link closes the panel");
        case.snapshot(&mut h, "overlays/navigation-link-clicked");
    });
}

/// Without the viewport each item has its own popover under its trigger.
#[test]
fn navigation_menu_without_a_viewport_opens_a_popover_per_item() {
    testing::steps(|case| {
        let mut h = bar(case.tokens, HORIZONTAL, false, false);
        h.get_by_label("Components").click();
        h.run_steps(6);
        assert_eq!(h.state().open, Some(1));
        let trigger = h.get_by_role_and_label(Role::Button, "Components").rect();
        let panel = h.get_by_role_and_label(Role::Link, "Tooltip").rect();
        assert!(
            panel.top() > trigger.bottom(),
            "{panel:?} under {trigger:?}"
        );
        assert!(
            panel.left() <= trigger.left(),
            "starts at its trigger, shifted left to fit: {panel:?} vs {trigger:?}"
        );
        assert!(panel.right() <= 560.0, "shifted to stay inside the window");
        case.snapshot(&mut h, "overlays/navigation-popover-per-item");
        h.get_by_label("Getting started").click();
        h.run_steps(6);
        assert_eq!(h.state().open, Some(0));
        assert!(h.query_by_label("Tooltip").is_none());
    });
}

/// Vertical: items stack and the panel opens beside the bar; Down moves down.
#[test]
fn navigation_menu_vertical_opens_beside_the_bar() {
    testing::steps(|case| {
        let mut h = bar(case.tokens, NavigationOrientation::Vertical, true, false);
        let first = h
            .get_by_role_and_label(Role::Button, "Getting started")
            .rect();
        let second = h.get_by_role_and_label(Role::Button, "Components").rect();
        assert!(second.top() >= first.bottom());
        h.get_by_label("Getting started").focus();
        h.run_steps(2);
        h.key_press(Key::ArrowDown);
        h.run_steps(3);
        assert!(h.get_by_label("Components").is_focused());
        h.key_press(Key::ArrowRight);
        h.run_steps(6);
        assert_eq!(h.state().open, Some(1));
        let panel = h.get_by_role_and_label(Role::Link, "Tooltip").rect();
        assert!(panel.left() > second.right(), "{panel:?} beside {second:?}");
        case.snapshot(&mut h, "overlays/navigation-vertical-open");
    });
}

/// A vertical bar in a window with little room beside it: the panel is cut
/// down to the room, so it never runs off the window.
#[test]
fn a_vertical_navigation_panel_stays_inside_a_narrow_window() {
    testing::steps(|case| {
        let size = vec2(300.0, 320.0);
        let mut h = bar_in(
            case.tokens,
            NavigationOrientation::Vertical,
            true,
            false,
            size,
        );
        h.get_by_label("Components").focus();
        h.run_steps(2);
        h.key_press(Key::ArrowRight);
        h.run_steps(8);
        assert_eq!(h.state().open, Some(1));
        let panel = h.get_by_role_and_label(Role::Group, "Components").rect();
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, size);
        assert!(
            screen.expand(0.5).contains_rect(panel),
            "panel {panel:?} runs out of the window {screen:?}"
        );
        case.snapshot(&mut h, "overlays/navigation-vertical-narrow");
    });
}
