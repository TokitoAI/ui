use egui::{vec2, Key, Role};
use egui_kittest::kittest::{NodeT, Queryable};
use tokito_ui::{components::*, icons::ph, testing, theme};
#[test]
fn alerts() {
    for rtl in [false, true] {
        testing::snapshot_both(
            if rtl {
                "feedback/alerts-rtl"
            } else {
                "feedback/alerts"
            },
            vec2(420., 680.),
            |ui, t| {
                if rtl {
                    theme::set_direction(ui.ctx(), theme::Direction::Rtl);
                }
                for (i, v) in [AlertVariant::Default, AlertVariant::Destructive]
                    .into_iter()
                    .enumerate()
                {
                    let _ = alert(
                        ui,
                        t,
                        (i, 0),
                        Alert::new("Reconnect to keep saving.").variant(v),
                    );
                    let _ = alert(
                        ui,
                        t,
                        (i, 1),
                        Alert::new("Changes will sync when you reconnect.")
                            .variant(v)
                            .icon(ph::WARNING)
                            .title("Offline")
                            .action("Retry")
                            .dismissible(true),
                    );
                    let _ = alert(
                        ui,
                        t,
                        (i, 2),
                        Alert::new("The workspace is read-only until your connection returns.")
                            .variant(v)
                            .title("Offline")
                            .dismissible(true),
                    );
                }
            },
        );
    }
}
#[test]
fn alert_keyboard_and_live_region() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t).with_size([390., 170.]).build_ui_state(
            move |ui, s: &mut (bool, bool)| {
                if !s.1 {
                    let r = alert(
                        ui,
                        &t,
                        "notice",
                        Alert::new("Retry your upload.")
                            .title("Upload failed")
                            .variant(AlertVariant::Destructive)
                            .announce(Announce::Assertive)
                            .icon(ph::WARNING)
                            .action("Retry")
                            .dismissible(true),
                    );
                    s.0 |= r.action_clicked;
                    s.1 |= r.dismissed;
                }
            },
            (false, false),
        );
        h.run_steps(3);
        assert_eq!(
            h.get_by_role(Role::Alert).accesskit_node().live(),
            egui::accesskit::Live::Assertive
        );
        h.get_by_label("Retry").hover();
        h.run_steps(2);
        case.snapshot(&mut h, "feedback/alert-hover");
        let pos = h.get_by_label("Retry").rect().center();
        for pressed in [true, false] {
            h.event(egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            });
            h.run_steps(1);
            case.snapshot(
                &mut h,
                if pressed {
                    "feedback/alert-pressed"
                } else {
                    "feedback/alert-release"
                },
            );
        }
        assert!(h.state().0);
        h.state_mut().0 = false;
        h.get_by_label("Retry").focus();
        h.run_steps(2);
        case.snapshot(&mut h, "feedback/alert-focus");
        h.key_press(Key::Enter);
        h.run_steps(2);
        assert!(h.state().0);
        case.snapshot_same(
            &mut h,
            "feedback/alert-action",
            "Enter activates the focused action and the alert keeps its focused look; the click is asserted above",
        );
        h.get_by_label("Dismiss alert").click();
        h.run_steps(3);
        assert!(h.state().1);
        case.snapshot(&mut h, "feedback/alert-dismissed");
    });
}
#[test]
fn banner_and_status_tones() {
    for rtl in [false, true] {
        testing::snapshot_both(
            if rtl {
                "feedback/status-rtl"
            } else {
                "feedback/status-tones"
            },
            vec2(520., 1100.),
            |ui, t| {
                if rtl {
                    theme::set_direction(ui.ctx(), theme::Direction::Rtl);
                }
                for kind in [
                    BannerKind::Success,
                    BannerKind::Danger,
                    BannerKind::Warning,
                    BannerKind::Info,
                    BannerKind::Accent,
                ] {
                    ui.push_id(format!("{kind:?}"), |ui| {
                        banner(
                            ui,
                            t,
                            kind,
                            ph::INFO,
                            "Workspace",
                            "Local changes are safe.",
                        );
                        let _ =
                            status_card(ui, t, kind, ph::INFO, "Workspace", Some("Open"), |ui| {
                                ui.label("2 local changes")
                            });
                    });
                }
                inline_notice(ui, t, ph::INFO, "Permission needed", true);
                inline_notice(ui, t, ph::INFO, "Permission needed", false);
            },
        );
    }
}
#[test]
fn gates_and_status_overlay() {
    for busy in [false, true] {
        for badge in [false, true] {
            testing::snapshot(
                &format!(
                    "feedback/gate-{}-{}",
                    if busy { "busy" } else { "ready" },
                    if badge { "badge" } else { "plain" }
                ),
                vec2(420., 380.),
                |ui, t| {
                    gate_overlay_with(
                        ui,
                        t,
                        "gate",
                        Gate::new("Sign in", "Connect to open shared projects.", "Connect")
                            .busy(busy)
                            .badge(if badge { ph::INFO } else { "" })
                            .icon(if badge { ph::CHECK } else { "" }),
                    );
                },
                |h, _| {
                    assert_eq!(
                        h.get_by_label("Connect").accesskit_node().is_disabled(),
                        busy
                    );
                },
            );
        }
    }
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t).with_size([440., 220.]).build_ui_state(
            move |ui, closed: &mut bool| {
                if !*closed {
                    let r = status_overlay(
                        ui.ctx(),
                        &t,
                        "status",
                        vec2(-t.spacing.s4, t.spacing.s4),
                        t.sizes.panel_width,
                        BannerKind::Warning,
                        ph::WARNING,
                        "Disconnected",
                        Some("Retry"),
                        |ui| ui.label("Local changes are safe."),
                    );
                    *closed = r.dismissed;
                }
            },
            false,
        );
        h.run_steps(4);
        case.snapshot(&mut h, "feedback/floating-status");
        h.get_by_label("Dismiss status").focus();
        h.run_steps(2);
        case.snapshot(&mut h, "feedback/floating-status-focus");
        h.key_press(Key::Escape);
        h.run_steps(3);
        assert!(*h.state());
        case.snapshot(&mut h, "feedback/floating-status-dismissed");
    });
}

#[test]
fn rtl_status_insets_from_the_left() {
    testing::snapshot(
        "feedback/floating-status-rtl",
        vec2(480., 220.),
        |ui, t| {
            theme::set_direction(ui.ctx(), theme::Direction::Rtl);
            let _ = status_overlay(
                ui.ctx(),
                t,
                "rtl-status",
                vec2(-t.spacing.s4, t.spacing.s4),
                t.sizes.panel_width,
                BannerKind::Warning,
                ph::WARNING,
                "Disconnected",
                Some("Retry"),
                |ui| ui.label("Local changes are safe."),
            );
        },
        |h, t| {
            let area = h
                .ctx
                .memory(|m| m.area_rect(egui::Id::unique("rtl-status")))
                .unwrap();
            assert_eq!(area.left(), t.spacing.s4);
            assert_eq!(area.top(), t.spacing.s4);
        },
    );
}

#[test]
fn alert_surface_owns_the_live_region_and_controls() {
    use egui::accesskit::Live;
    testing::snapshot(
        "feedback/alert-surface-roles",
        vec2(430., 380.),
        |ui, t| {
            let _ = alert(
                ui,
                t,
                "connected",
                Alert::new("Changes are saved.")
                    .title("Connected")
                    .announce(Announce::Polite),
            );
            let _ = alert(
                ui,
                t,
                "error",
                Alert::new("Upload failed.")
                    .title("Offline")
                    .variant(AlertVariant::Destructive)
                    .action("Retry")
                    .announce(Announce::Assertive),
            );
            let _ = alert(
                ui,
                t,
                "hint",
                Alert::new("Use a project name.").title("Hint"),
            );
        },
        |h, _| {
            assert_eq!(h.query_all_by_role(Role::Alert).count(), 1);
            assert_eq!(h.query_all_by_role(Role::Status).count(), 2);
            let alert = h.get_by_role_and_label(Role::Alert, "Offline");
            assert!(alert.query_by_label("Retry").is_some());
            assert_eq!(alert.accesskit_node().live(), Live::Assertive);
            assert!(alert.accesskit_node().data().is_live_atomic());
            assert_eq!(
                alert.accesskit_node().description().as_deref(),
                Some("Upload failed.")
            );
            assert_eq!(
                h.get_by_role_and_label(Role::Status, "Connected")
                    .accesskit_node()
                    .live(),
                Live::Polite
            );
            assert_eq!(
                h.get_by_role_and_label(Role::Status, "Hint")
                    .accesskit_node()
                    .live(),
                Live::Off
            );
        },
    );
}
