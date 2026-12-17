//! Outside presses with overlays stacked inside each other: a press acts
//! only on the topmost surface, and a dialog belongs to the overlay that
//! opened it.
use egui::{vec2, Key, Pos2, Rect};
use egui_kittest::{
    kittest::{NodeT, Queryable},
    Harness,
};
use tokito_ui::{components::*, testing, Tokens};

fn press_at<S>(h: &mut Harness<'_, S>, pos: Pos2) {
    h.event(egui::Event::PointerMoved(pos));
    for pressed in [true, false] {
        h.event(egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
    }
    h.run_steps(6);
}

#[derive(Default)]
struct Nested {
    outer: bool,
    inner: bool,
    outer_rect: Option<Rect>,
    inner_rect: Option<Rect>,
}

fn dialog_in_dialog(ui: &mut egui::Ui, s: &mut Nested, t: &Tokens) {
    let Nested {
        outer,
        inner,
        outer_rect,
        inner_rect,
    } = s;
    let out = Dialog::new("outer", "Project settings")
        .size(DialogSize::Lg)
        .open(outer)
        .show(ui.ctx(), t, |ui| {
            ui.label("Everything about this project.");
            for i in 0..6 {
                ui.label(format!("Setting {i}"));
            }
            if ui.button("Rename…").clicked() {
                *inner = true;
            }
        });
    *outer_rect = out.rect;
    let out = Dialog::new("inner", "Rename project")
        .size(DialogSize::Sm)
        .open(inner)
        .show(ui.ctx(), t, |ui| {
            ui.label("Pick a new name.");
        });
    *inner_rect = out.rect;
}

#[test]
fn a_press_on_the_inner_backdrop_closes_only_the_inner_dialog() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size(vec2(720.0, 520.0))
            .build_ui_state(
                move |ui, s: &mut Nested| dialog_in_dialog(ui, s, &t),
                Nested {
                    outer: true,
                    ..Nested::default()
                },
            );
        h.run_steps(4);
        h.get_by_label("Rename…").click();
        h.run_steps(6);
        assert!(h.state().inner, "the inner dialog opened");
        let inner = h.state().inner_rect.expect("inner drawn");
        let outer = h.state().outer_rect.expect("outer drawn");

        let both = inner.center();
        assert!(outer.contains(both) && inner.contains(both));
        press_at(&mut h, both);
        assert!(
            h.state().inner && h.state().outer,
            "a press on the inner body, over the outer one, closes nothing"
        );

        case.snapshot(&mut h, "overlays/nested-dialog-both-open");

        let backdrop = Pos2::new(4.0, 4.0);
        assert!(!inner.contains(backdrop) && !outer.contains(backdrop));
        press_at(&mut h, backdrop);
        assert!(!h.state().inner, "a press on the inner backdrop closes it");
        assert!(h.state().outer, "the outer dialog stays open");
        case.snapshot(&mut h, "overlays/nested-dialog-inner-dismissed");

        press_at(&mut h, Pos2::new(4.0, 4.0));
        assert!(!h.state().outer, "with the inner gone, the outer answers");
    });
}

#[derive(Default)]
struct PopoverDialog {
    confirm: bool,
    deleted: usize,
    rect: Option<Rect>,
}

#[test]
fn a_dialog_opened_from_a_popover_keeps_the_popover_open() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size(vec2(640.0, 480.0))
            .build_ui_state(
                move |ui, s: &mut PopoverDialog| {
                    let trigger = ui.button("Filters");
                    popover(&trigger, "filters", 240.0, |ui| {
                        ui.label("Narrow the list");
                        if ui.button("Delete filters…").clicked() {
                            s.confirm = true;
                        }
                    });
                    let out = Dialog::new("confirm", "Delete these filters?")
                        .size(DialogSize::Sm)
                        .open(&mut s.confirm)
                        .show(ui.ctx(), &t, |ui| {
                            if ui.button("Delete").clicked() {
                                s.deleted += 1;
                            }
                        });
                    s.rect = out.rect;
                },
                PopoverDialog::default(),
            );
        h.run_steps(3);
        h.get_by_label("Filters").click();
        h.run_steps(6);
        h.get_by_label("Delete filters…").click();
        h.run_steps(6);
        assert!(h.state().confirm, "the dialog opened");
        let dialog = h.state().rect.expect("dialog drawn");

        press_at(&mut h, dialog.center());
        assert!(h.state().confirm, "a press inside the dialog keeps it open");
        assert!(
            h.query_by_label("Narrow the list").is_some(),
            "a press inside the dialog keeps the popover under it open"
        );
        h.get_by_label("Delete").click();
        h.run_steps(6);
        assert_eq!(h.state().deleted, 1, "the dialog's controls answer");
        assert!(h.query_by_label("Narrow the list").is_some());
        case.snapshot(&mut h, "overlays/dialog-over-popover");

        press_at(&mut h, Pos2::new(630.0, 470.0));
        assert!(
            !h.state().confirm,
            "a press on the backdrop closes the dialog"
        );
        assert!(
            h.query_by_label("Narrow the list").is_some(),
            "the backdrop belongs to the dialog: the popover under it stays"
        );

        h.get_by_label("Delete filters…").click();
        h.run_steps(6);
        assert!(h.state().confirm, "the dialog opened again");
        h.key_press(egui::Key::Escape);
        h.run_steps(6);
        assert!(!h.state().confirm, "Escape closes the dialog");
        assert!(
            h.query_by_label("Narrow the list").is_some(),
            "Escape closes only the dialog"
        );
    });
}

#[derive(Default)]
struct CodeOpened {
    confirm: bool,
    rect: Option<Rect>,
}

/// A dialog opened from code belongs to no overlay, even with the pointer
/// resting on an open popover: where the pointer is never decides who owns
/// a dialog.
#[test]
fn a_dialog_opened_from_code_over_a_popover_does_not_belong_to_it() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size(vec2(640.0, 480.0))
            .build_ui_state(
                move |ui, s: &mut CodeOpened| {
                    let trigger = ui.button("Filters");
                    let _ = Popover::new("filters")
                        .initial_focus(InitialFocus::None)
                        .show(&trigger, &t, |ui| {
                            ui.label("Narrow the list");
                            let _ = ui.button("Apply");
                        });
                    let out = Dialog::new("from-code", "Session expired")
                        .size(DialogSize::Sm)
                        .open(&mut s.confirm)
                        .show(ui.ctx(), &t, |ui| {
                            ui.label("Sign in again to keep working.");
                        });
                    s.rect = out.rect;
                },
                CodeOpened::default(),
            );
        h.run_steps(3);
        h.get_by_label("Filters").click();
        h.run_steps(6);
        let resting = h.get_by_label("Narrow the list").rect().center();
        h.event(egui::Event::PointerMoved(resting));
        h.run_steps(2);

        h.state_mut().confirm = true;
        h.run_steps(6);
        let dialog = h.state().rect.expect("dialog drawn");
        assert!(h.query_by_label("Narrow the list").is_some());
        case.snapshot(&mut h, "overlays/dialog-from-code-over-popover");

        let outside = Pos2::new(630.0, 470.0);
        assert!(!dialog.contains(outside));
        press_at(&mut h, outside);
        assert!(!h.state().confirm, "a press outside both closes the dialog");
        assert!(
            h.query_by_label("Narrow the list").is_some(),
            "the press belongs to the dialog: the popover under it stays"
        );
        h.key_press(egui::Key::Tab);
        h.run_steps(6);
        assert!(
            h.query_by_label("Narrow the list").is_some(),
            "focus in the dialog was never inside the popover, so moving it \
             on does not close the popover"
        );

        press_at(&mut h, outside);
        assert!(
            h.query_by_label("Narrow the list").is_none(),
            "with the dialog gone, the popover answers its own outside press"
        );
    });
}

/// A popover focuses its first control when it opens, and a click on one
/// of its buttons clears that focus. The dialog the click opens still
/// belongs to the popover, so focus moving into the dialog doesn't close
/// the popover under it.
#[test]
fn a_dialog_clicked_open_from_a_focused_popover_keeps_it_open() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size(vec2(640.0, 480.0))
            .build_ui_state(
                move |ui, confirm: &mut bool| {
                    let trigger = ui.button("Filters");
                    let _ = Popover::new("filters").show(&trigger, &t, |ui| {
                        let _ = ui.button("Apply");
                        if ui.button("Delete filters…").clicked() {
                            *confirm = true;
                        }
                    });
                    let _ = Dialog::new("confirm", "Delete these filters?")
                        .size(DialogSize::Sm)
                        .open(confirm)
                        .show(ui.ctx(), &t, |ui| {
                            ui.label("They can't be restored.");
                        });
                },
                false,
            );
        h.run_steps(3);
        h.get_by_label("Filters").click();
        h.run_steps(6);
        h.get_by_label("Delete filters…").click();
        h.run_steps(8);
        assert!(*h.state(), "the dialog opened");
        assert!(
            h.query_by_label("Apply").is_some(),
            "the popover stays open under the dialog it opened"
        );
        case.snapshot(&mut h, "overlays/dialog-from-focused-popover");
    });
}

/// Enter on a focused button is a click egui fakes, with no pointer press,
/// so the engine finds the opener through the focused widget.
#[test]
fn a_dialog_opened_by_enter_from_a_popover_belongs_to_it() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size(vec2(640.0, 480.0))
            .build_ui_state(
                move |ui, confirm: &mut bool| {
                    let trigger = ui.button("Filters");
                    let _ = Popover::new("filters").show(&trigger, &t, |ui| {
                        let _ = ui.button("Apply");
                        if ui.button("Delete filters…").clicked() {
                            *confirm = true;
                        }
                    });
                    let _ = Dialog::new("confirm", "Delete these filters?")
                        .size(DialogSize::Sm)
                        .open(confirm)
                        .show(ui.ctx(), &t, |ui| {
                            ui.label("They can't be restored.");
                        });
                },
                false,
            );
        h.run_steps(3);
        h.get_by_label("Filters").click();
        h.run_steps(6);
        for _ in 0..4 {
            if h.get_by_label("Delete filters…")
                .accesskit_node()
                .is_focused()
            {
                break;
            }
            h.key_press(Key::Tab);
            h.run_steps(2);
        }
        assert!(
            h.get_by_label("Delete filters…")
                .accesskit_node()
                .is_focused(),
            "Tab reaches the popover's button"
        );
        h.key_press(Key::Enter);
        h.run_steps(8);
        assert!(*h.state(), "Enter opened the dialog");
        assert!(
            h.query_by_label("Apply").is_some(),
            "the popover stays open under the dialog it opened"
        );
        case.snapshot(&mut h, "overlays/dialog-from-popover-by-enter");

        h.key_press(Key::Escape);
        h.run_steps(8);
        assert!(!*h.state(), "Escape closed the dialog");
        assert!(
            h.query_by_label("Apply").is_some(),
            "and left the popover it belongs to open"
        );
    });
}

#[derive(Default)]
struct DialogPopover {
    open: bool,
    rect: Option<Rect>,
}

#[test]
fn a_popover_in_a_dialog_takes_presses_outside_the_dialog() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size(vec2(640.0, 520.0))
            .build_ui_state(
                move |ui, s: &mut DialogPopover| {
                    let out = Dialog::new("export", "Export")
                        .size(DialogSize::Sm)
                        .open(&mut s.open)
                        .show(ui.ctx(), &t, |ui| {
                            ui.label("Choose what to export.");
                            let trigger = ui.button("Options");
                            popover(&trigger, "export-options", 220.0, |ui| {
                                for i in 0..6 {
                                    ui.label(format!("Option {i}"));
                                }
                                ui.label("Last option");
                            });
                        });
                    s.rect = out.rect;
                },
                DialogPopover {
                    open: true,
                    rect: None,
                },
            );
        h.run_steps(4);
        h.get_by_label("Options").click();
        h.run_steps(6);
        let dialog = h.state().rect.expect("dialog drawn");
        let last = h.get_by_label("Last option").rect().center();
        assert!(
            !dialog.contains(last),
            "the popover hangs past the dialog: {last:?} vs {dialog:?}"
        );
        press_at(&mut h, last);
        assert!(h.state().open, "a press in the popover keeps the dialog");
        assert!(
            h.query_by_label("Last option").is_some(),
            "a press in the popover keeps the popover"
        );
        case.snapshot(&mut h, "overlays/popover-in-dialog-open");

        let body = Pos2::new(dialog.right() - 12.0, dialog.bottom() - 12.0);
        press_at(&mut h, body);
        assert!(
            h.query_by_label("Last option").is_none(),
            "a press in the dialog outside the popover closes the popover"
        );
        assert!(h.state().open, "and leaves the dialog open");
    });
}

#[derive(Default)]
struct MenuDialog {
    rename: bool,
    renamed: usize,
}

/// A menu item that opens a dialog: the menu closes on the click, and the
/// dialog it opened stays open (and answers) after its opener is gone.
#[test]
fn a_dialog_opened_from_a_menu_item_outlives_the_menu() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size(vec2(640.0, 480.0))
            .build_ui_state(
                move |ui, s: &mut MenuDialog| {
                    let trigger = ui.button("Actions");
                    let _ = DropdownMenu::new("actions").show(&trigger, &t, |m| {
                        if m.item(MenuItem::new("Rename…")).clicked() {
                            s.rename = true;
                        }
                        m.item(MenuItem::new("Duplicate"));
                    });
                    let _ = Dialog::new("rename-from-menu", "Rename project")
                        .size(DialogSize::Sm)
                        .open(&mut s.rename)
                        .show(ui.ctx(), &t, |ui| {
                            if ui.button("Save name").clicked() {
                                s.renamed += 1;
                            }
                        });
                },
                MenuDialog::default(),
            );
        h.run_steps(3);
        h.get_by_label("Actions").click();
        h.run_steps(6);
        h.get_by_label("Rename…").click();
        h.run_steps(10);
        assert!(h.query_by_label("Duplicate").is_none(), "the menu closed");
        assert!(h.state().rename, "the dialog it opened stays open");
        h.get_by_label("Save name").click();
        h.run_steps(6);
        assert_eq!(h.state().renamed, 1, "the dialog answers");
        assert!(h.state().rename);
        case.snapshot(&mut h, "overlays/dialog-from-menu-item");
    });
}
