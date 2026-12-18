//! Sheet: four sides, logical sides under RTL, sizes, non-modal and mid-slide.
use egui::{vec2, Key, Role};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;
use tokito_ui::{components::*, testing, theme, Tokens};

#[derive(Clone, Copy)]
struct Cfg {
    side: SheetSide,
    size: SheetSize,
    modal: bool,
    close: bool,
}

struct State {
    cfg: Cfg,
    open: bool,
    behind: usize,
    closed: Option<DismissReason>,
    rect: Option<egui::Rect>,
}

fn harness<'a>(t: Tokens, cfg: Cfg, open: bool) -> Harness<'a, State> {
    let mut h = testing::builder(t)
        .with_size(vec2(640.0, 420.0))
        .build_ui_state(
            move |ui, s: &mut State| {
                ui.label("Dashboard");
                if ui.button("Open sheet").clicked() {
                    s.open = true;
                }
                if ui.button("Behind").clicked() {
                    s.behind += 1;
                }
                let out = Sheet::new("filters", s.cfg.side)
                    .title("Filters")
                    .description("Narrow the list of results.")
                    .size(s.cfg.size)
                    .modal(s.cfg.modal)
                    .close_button(s.cfg.close)
                    .open(&mut s.open)
                    .footer(|ui| {
                        if text_button_sized(ui, &t, ButtonKind::Primary, ButtonSize::Md, "Apply")
                            .clicked()
                        {
                            ui.close();
                        }
                    })
                    .show(ui.ctx(), &t, |ui| {
                        ui.label("Status");
                        checkbox(ui, &t, &mut true, "Active", None);
                    });
                s.rect = out.rect;
                if out.closed.is_some() {
                    s.closed = out.closed;
                }
            },
            State {
                cfg,
                open,
                behind: 0,
                closed: None,
                rect: None,
            },
        );
    h.run_steps(5);
    h
}

fn base(side: SheetSide) -> Cfg {
    Cfg {
        side,
        size: SheetSize::Md,
        modal: true,
        close: true,
    }
}

fn click_at(h: &mut Harness<'_, State>, pos: egui::Pos2) {
    h.event(egui::Event::PointerMoved(pos));
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
    }
    h.run_steps(4);
}

#[test]
fn a_sheet_sits_against_each_edge() {
    testing::steps(|case| {
        let t = case.tokens;
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(640.0, 420.0));
        for (name, side) in [
            ("top", SheetSide::Top),
            ("right", SheetSide::Right),
            ("bottom", SheetSide::Bottom),
            ("left", SheetSide::Left),
        ] {
            let mut h = harness(t, base(side), true);
            let rect = h.state().rect.expect("open");
            match side {
                SheetSide::Top => assert!((rect.top() - screen.top()).abs() < 1.0),
                SheetSide::Right => assert!((rect.right() - screen.right()).abs() < 1.0),
                SheetSide::Bottom => assert!((rect.bottom() - screen.bottom()).abs() < 1.0),
                _ => assert!((rect.left() - screen.left()).abs() < 1.0),
            }
            case.snapshot(&mut h, &format!("overlays/sheet-side-{name}"));
        }
    });
}

#[test]
fn start_and_end_mirror_in_right_to_left_text() {
    testing::steps(|case| {
        let t = case.tokens;
        for (name, side) in [("start", SheetSide::Start), ("end", SheetSide::End)] {
            let mut h = harness(t, base(side), false);
            let ltr = {
                h.state_mut().open = true;
                h.run_steps(5);
                h.state().rect.expect("open").center().x
            };
            h.state_mut().open = false;
            h.run_steps(3);
            theme::set_direction(&h.ctx, theme::Direction::Rtl);
            h.state_mut().open = true;
            h.run_steps(5);
            let rtl = h.state().rect.expect("open").center().x;
            assert_ne!(
                ltr < 320.0,
                rtl < 320.0,
                "{name} moves to the other edge under RTL"
            );
            case.snapshot(&mut h, &format!("overlays/sheet-{name}-rtl"));
        }
    });
}

#[test]
fn sheet_sizes_follow_the_tokens() {
    testing::steps(|case| {
        let t = case.tokens;
        let o = overlay_tokens(&egui::Context::default());
        let cfg = |size| Cfg {
            size,
            ..base(SheetSide::Right)
        };
        let window = 640.0;
        let cap = window * o.sheet_max_fraction;
        for (name, size, want) in [
            ("sm", SheetSize::Sm, o.sheet_sizes[0].min(cap)),
            ("md", SheetSize::Md, o.sheet_sizes[1].min(cap)),
            ("lg", SheetSize::Lg, o.sheet_sizes[2].min(cap)),
            ("px", SheetSize::Px(300.0), 300.0),
            ("full", SheetSize::Full, window),
        ] {
            let mut h = harness(t, cfg(size), true);
            let width = h.state().rect.expect("open").width();
            assert!((width - want).abs() < 1.0, "{name}: {width} vs {want}");
            case.snapshot(&mut h, &format!("overlays/sheet-size-{name}"));
        }
    });
}

#[test]
fn a_modal_sheet_traps_focus_and_returns_it() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = harness(t, base(SheetSide::Right), false);
        h.get_by_label("Open sheet").click();
        h.run_steps(5);
        assert!(h
            .get_by_role_and_label(Role::Dialog, "Filters")
            .accesskit_node()
            .is_modal());
        assert_eq!(
            h.get_by_role_and_label(Role::Dialog, "Filters")
                .accesskit_node()
                .data()
                .label(),
            Some("Filters")
        );
        assert!(h.get_by_label("Active").is_focused(), "first control");
        click_at(&mut h, egui::pos2(6.0, 6.0));
        assert_eq!(h.state().closed, Some(DismissReason::PointerOutside));
        assert!(!h.state().open);

        h.get_by_label("Open sheet").focus();
        h.run_steps(2);
        h.key_press(Key::Enter);
        h.run_steps(5);
        for _ in 0..6 {
            h.key_press(Key::Tab);
            h.run_steps(2);
            assert!(!h.get_by_label("Behind").is_focused(), "Tab left the sheet");
        }
        case.snapshot(&mut h, "overlays/sheet-tab-trap");
        h.key_press(Key::Escape);
        h.run_steps(4);
        assert_eq!(h.state().closed, Some(DismissReason::Escape));
        assert!(h.get_by_label("Open sheet").is_focused(), "focus returns");
        case.snapshot(&mut h, "overlays/sheet-closed");
    });
}

#[test]
fn a_non_modal_sheet_leaves_the_page_live() {
    testing::steps(|case| {
        let t = case.tokens;
        let cfg = Cfg {
            modal: false,
            ..base(SheetSide::Right)
        };
        let mut h = harness(t, cfg, true);
        let node = h.get_by_role_and_label(Role::Dialog, "Filters");
        assert!(!node.accesskit_node().is_modal(), "not modal");
        h.get_by_label("Behind").click();
        h.run_steps(3);
        assert_eq!(h.state().behind, 1, "the page still takes clicks");
        assert!(h.state().open, "a press outside does not close it");
        case.snapshot(&mut h, "overlays/sheet-non-modal");
        h.get_by_label("Close").click();
        h.run_steps(4);
        assert_eq!(h.state().closed, Some(DismissReason::CloseButton));
        case.snapshot(&mut h, "overlays/sheet-non-modal-closed");
    });
}

#[test]
fn a_sheet_slides_in_from_its_edge() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = harness(t, base(SheetSide::Right), false);
        testing::enable_motion(&h);
        h.run_steps(5);
        h.state_mut().open = true;
        h.run_steps(4);
        case.snapshot(&mut h, "overlays/sheet-mid-slide-in");
        let mid = h.get_by_label("Apply").rect().left();
        h.run_steps(40);
        let rest = h.get_by_label("Apply").rect().left();
        assert!(mid > rest + 1.0, "mid-slide at {mid}, rest at {rest}");
        h.state_mut().open = false;
        h.run_steps(3);
        case.snapshot(&mut h, "overlays/sheet-mid-slide-out");
    });
}

#[test]
fn the_docked_side_sheet_narrows_the_content_beside_it() {
    testing::steps(|case| {
        let t = case.tokens;
        for open in [false, true] {
            let mut h = testing::builder(t)
                .with_size(vec2(520.0, 200.0))
                .build_ui_state(
                    move |ui, open: &mut bool| {
                        let _ = side_sheet(ui, &t, "inspector", *open, 200.0, |ui| {
                            ui.label("Selected row");
                        });
                        ui.label("Table content that sits beside the inspector");
                    },
                    open,
                );
            h.run_steps(4);
            assert_eq!(h.query_by_label("Selected row").is_some(), open);
            case.snapshot(
                &mut h,
                if open {
                    "overlays/side-sheet-docked-open"
                } else {
                    "overlays/side-sheet-docked-closed"
                },
            );
        }
    });
}

#[test]
fn dialog_labels_name_an_untitled_sheet_and_its_close_button() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size(vec2(640.0, 420.0))
            .build_ui_state(
                move |ui, open: &mut bool| {
                    let mut labels = DialogLabels::default();
                    labels.close = "Fermer".to_owned();
                    labels.sheet = "Panneau".to_owned();
                    let _ = Sheet::new("filters", SheetSide::End)
                        .labels(labels)
                        .open(open)
                        .show(ui.ctx(), &t, |ui| {
                            ui.label("Statut");
                        });
                },
                true,
            );
        h.run_steps(5);
        h.get_by_role_and_label(Role::Dialog, "Panneau");
        h.get_by_role_and_label(Role::Button, "Fermer");
        assert!(h.query_by_label("Sheet").is_none(), "the default is gone");
        assert!(h.query_by_label("Close").is_none(), "the default is gone");
        case.snapshot(&mut h, "overlays/sheet-labels");
    });
}

#[test]
fn sheet_close_and_content_follow_the_title_in_both_directions() {
    for t in [Tokens::dark(), Tokens::light()] {
        for side in [SheetSide::Start, SheetSide::End] {
            for rtl in [false, true] {
                let open = |close| {
                    let mut h = harness(
                        t,
                        Cfg {
                            close,
                            ..base(side)
                        },
                        true,
                    );
                    if rtl {
                        theme::set_direction(&h.ctx, theme::Direction::Rtl);
                        h.run_steps(5);
                    }
                    h
                };
                let h = open(true);
                let title = testing::ink_rect(&h, "F").center().y;
                let x = testing::ink_rect(&h, tokito_ui::icons::ph::X).center().y;
                assert!(
                    (title - x).abs() <= 0.75,
                    "{side:?} rtl {rtl}: title {title}, close {x}"
                );
                let edge = |label| {
                    let (left, right) = testing::text_span(&h, label);
                    if rtl {
                        right
                    } else {
                        left
                    }
                };
                for label in ["Narrow the list of results.", "Status"] {
                    assert!(
                        (edge("Filters") - edge(label)).abs() <= 0.5,
                        "{side:?} rtl {rtl}: {label} is misaligned"
                    );
                }
                let gap = |h: &Harness<'_, State>| {
                    testing::ink_rect(h, "Narrow").top() - testing::ink_rect(h, "Filters").top()
                };
                assert!(
                    (gap(&h) - gap(&open(false))).abs() <= 0.5,
                    "{side:?} rtl {rtl}: title gap changed"
                );
            }
        }
    }
}
