//! Reduced motion, one test per overlay family. Animation stays enabled
//! (`animation_time > 0`) and only the reduced-motion preference is on, so a
//! family that ignores the preference slides or scales for several frames.
//! With the preference honoured, TokitoUI places the surface at its final
//! bounds and full opacity on the pass it first appears, and neither its
//! bounds nor its pixels change afterwards.
use egui::accesskit::Role;
use egui::{vec2, Key, Modifiers, Pos2, Rect};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;
use tokito_ui::components::*;
use tokito_ui::testing::{self, Steps};
use tokito_ui::{theme, Tokens};

/// Passes run after the opening input before the first snapshot.
struct Open {
    passes: usize,
}

fn bounds<S>(h: &Harness<'_, S>, role: Role, label: &str) -> Option<Rect> {
    let node = h.query_by_role_and_label(role, label)?;
    let b = node.accesskit_node().bounding_box()?;
    Some(Rect::from_min_max(
        Pos2::new(b.x0 as f32, b.y0 as f32),
        Pos2::new(b.x1 as f32, b.y1 as f32),
    ))
}

/// A menu node has no bounds of its own, so take those of its rows.
fn menu_rows<S>(h: &Harness<'_, S>) -> Option<Rect> {
    h.query_all_by_role(Role::MenuItem)
        .filter_map(|n| n.accesskit_node().bounding_box())
        .map(|b| {
            Rect::from_min_max(
                Pos2::new(b.x0 as f32, b.y0 as f32),
                Pos2::new(b.x1 as f32, b.y1 as f32),
            )
        })
        .reduce(|a, b| a.union(b))
}

fn reduce_but_keep_animating<S>(h: &Harness<'_, S>) {
    testing::enable_motion(h);
    let mut t = theme::tokens(&h.ctx);
    t.motion.reduced = true;
    theme::apply(&h.ctx, &t);
    assert!(
        h.ctx.global_style().animation_time > 0.0,
        "animation must stay on for the test to prove anything"
    );
}

/// Run the open action, take the first snapshot after `open.passes` passes and
/// check the bounds are final: they do not change over the next frames.
fn check<S>(
    case: &mut Steps,
    name: &str,
    mut h: Harness<'_, S>,
    open: Open,
    act: impl FnOnce(&mut Harness<'_, S>),
    probe: impl Fn(&Harness<'_, S>) -> Option<Rect>,
) {
    h.run_steps(3);
    assert!(probe(&h).is_none(), "{name} starts closed");
    reduce_but_keep_animating(&h);
    act(&mut h);
    h.run_steps(open.passes);
    let first =
        probe(&h).unwrap_or_else(|| panic!("{name} is on screen after {} passes", open.passes));
    assert!(
        first.width() > 8.0 && first.height() > 8.0,
        "{name}: {first:?}"
    );
    case.snapshot(&mut h, &format!("overlays/{name}-reduced-motion"));
    let mut pixels = None;
    for pass in 1..=12 {
        h.run_steps(1);
        assert_eq!(
            probe(&h),
            Some(first),
            "{name} moved on pass {pass} after it appeared"
        );
        if pass == 3 {
            pixels = Some(h.render().expect("frame after focus lands"));
        }
    }
    // Pixels are compared from the third pass on: a dialog's first control
    // takes focus, and draws its ring, a frame or two after the dialog appears.
    // egui's own area fade-in, which ignores reduced motion, runs well past it.
    assert!(
        Some(h.render().expect("settled frame")) == pixels,
        "{name} kept animating after it appeared"
    );
}

struct Flag {
    open: bool,
}

const WINDOW: egui::Vec2 = vec2(640.0, 420.0);

fn flag_harness<'a>(
    t: Tokens,
    show: impl Fn(&mut egui::Ui, &mut bool, &Tokens) + 'a,
) -> Harness<'a, Flag> {
    testing::builder(t).with_size(WINDOW).build_ui_state(
        move |ui, s: &mut Flag| {
            ui.label("Page behind");
            show(ui, &mut s.open, &t);
        },
        Flag { open: false },
    )
}

#[test]
fn dialog_honours_reduced_motion() {
    testing::steps(|case| {
        let h = flag_harness(case.tokens, |ui, open, t| {
            let _ = Dialog::new("rm", "Rename project")
                .description("Pick a name.")
                .open(open)
                .show(ui.ctx(), t, |ui| {
                    ui.label("Name");
                });
        });
        check(
            case,
            "dialog",
            h,
            Open {
                passes: PASSES.dialog,
            },
            |h| h.state_mut().open = true,
            |h| bounds(h, Role::Dialog, "Rename project"),
        );
    });
}

#[test]
fn sheet_honours_reduced_motion() {
    testing::steps(|case| {
        let h = flag_harness(case.tokens, |ui, open, t| {
            let _ = Sheet::new("rm", SheetSide::Right)
                .title("Filters")
                .open(open)
                .show(ui.ctx(), t, |ui| {
                    ui.label("Status");
                });
        });
        check(
            case,
            "sheet",
            h,
            Open {
                passes: PASSES.sheet,
            },
            |h| h.state_mut().open = true,
            |h| bounds(h, Role::Dialog, "Filters"),
        );
    });
}

#[test]
fn drawer_honours_reduced_motion() {
    testing::steps(|case| {
        let h = flag_harness(case.tokens, |ui, open, t| {
            let _ = Drawer::new("rm")
                .direction(SheetSide::Bottom)
                .title("Message details")
                .open(open)
                .show(ui.ctx(), t, |ui| {
                    ui.label("Reply by Friday.");
                });
        });
        check(
            case,
            "drawer",
            h,
            Open {
                passes: PASSES.drawer,
            },
            |h| h.state_mut().open = true,
            |h| bounds(h, Role::Dialog, "Message details"),
        );
    });
}

#[test]
fn popover_honours_reduced_motion() {
    testing::steps(|case| {
        let t = case.tokens;
        let h = testing::builder(t).with_size(WINDOW).build_ui(move |ui| {
            let trigger = ui.button("Dimensions");
            let _ =
                Popover::new("rm")
                    .accessible_name("Dimensions form")
                    .show(&trigger, &t, |ui| {
                        ui.label("Width");
                    });
        });
        check(
            case,
            "popover",
            h,
            Open {
                passes: PASSES.popover,
            },
            |h| h.get_by_label("Dimensions").click(),
            |h| bounds(h, Role::Dialog, "Dimensions form"),
        );
    });
}

#[test]
fn tooltip_honours_reduced_motion() {
    testing::steps(|case| {
        let t = case.tokens;
        let h = testing::builder(t).with_size(WINDOW).build_ui(move |ui| {
            ui.add_space(60.0);
            let trigger = ui.button("Trigger");
            Tooltip::new("Add to library").show(&trigger, &t);
        });
        check(
            case,
            "tooltip",
            h,
            Open {
                passes: PASSES.tooltip,
            },
            |h| h.get_by_label("Trigger").focus(),
            |h| bounds(h, Role::Tooltip, "Add to library"),
        );
    });
}

#[test]
fn dropdown_menu_honours_reduced_motion() {
    testing::steps(|case| {
        let t = case.tokens;
        let h = testing::builder(t).with_size(WINDOW).build_ui(move |ui| {
            let trigger = ui.button("Account");
            let _ = DropdownMenu::new("rm").show(&trigger, &t, |m| {
                m.item(MenuItem::new("Profile"));
                m.item(MenuItem::new("Billing"));
            });
        });
        check(
            case,
            "dropdown-menu",
            h,
            Open {
                passes: PASSES.dropdown,
            },
            |h| h.get_by_label("Account").click(),
            menu_rows,
        );
    });
}

#[test]
fn combobox_honours_reduced_motion() {
    testing::steps(|case| {
        let t = case.tokens;
        let h = testing::builder(t).with_size(WINDOW).build_ui_state(
            move |ui, value: &mut Option<&'static str>| {
                ui.set_width(280.0);
                let items = [ComboItem::new("rust", "Rust"), ComboItem::new("go", "Go")];
                let _ = Combobox::single("rm", value)
                    .items(&items)
                    .label("Language")
                    .placeholder("Select language")
                    .show(ui, &t);
            },
            None,
        );
        check(
            case,
            "combobox",
            h,
            Open {
                passes: PASSES.combobox,
            },
            |h| {
                h.get_by_role(Role::ComboBox).focus();
                h.run_steps(2);
                h.key_press(Key::ArrowDown);
            },
            |h| {
                let b = h
                    .query_by_role(Role::ListBox)?
                    .accesskit_node()
                    .bounding_box()?;
                Some(Rect::from_min_max(
                    Pos2::new(b.x0 as f32, b.y0 as f32),
                    Pos2::new(b.x1 as f32, b.y1 as f32),
                ))
            },
        );
    });
}

#[test]
fn command_dialog_honours_reduced_motion() {
    testing::steps(|case| {
        let t = case.tokens;
        let h = testing::builder(t).with_size(WINDOW).build_ui_state(
            move |ui, s: &mut (bool, String)| {
                ui.label("Page behind");
                if command_shortcut_pressed(ui.ctx()) {
                    s.0 = !s.0;
                }
                let (open, query) = s;
                let _ = CommandDialog::new("rm", open, query)
                    .title("Command palette")
                    .show(ui.ctx(), &t, |c| {
                        c.item(CommandItem::new("new", "New file"));
                        c.item(CommandItem::new("open", "Open folder"));
                    });
            },
            (false, String::new()),
        );
        check(
            case,
            "command-dialog",
            h,
            Open {
                passes: PASSES.command,
            },
            |h| h.key_press_modifiers(Modifiers::COMMAND, Key::K),
            |h| bounds(h, Role::Dialog, "Command palette"),
        );
    });
}

#[test]
fn date_picker_honours_reduced_motion() {
    testing::steps(|case| {
        let t = case.tokens;
        let h = testing::builder(t)
            .with_size([440.0, 470.0])
            .build_ui_state(
                move |ui, date: &mut Option<overlays::CivilDate>| {
                    let today = overlays::CivilDate::new(2026, 12, 16).expect("a date");
                    let _ = overlays::DatePicker::new("rm", date, today).show(ui, &t);
                },
                None,
            );
        check(
            case,
            "date-picker",
            h,
            Open {
                passes: PASSES.date_picker,
            },
            |h| {
                h.get_by_role_and_label(Role::Button, "Date, not set")
                    .click()
            },
            |h| bounds(h, Role::Dialog, "Choose date"),
        );
    });
}

/// The fewest passes after the opening input in which each overlay is on
/// screen at its final bounds. A floating surface gets its size on the pass
/// after it first appears (the tooltip, placed from a guess, takes a third).
struct Passes {
    dialog: usize,
    sheet: usize,
    drawer: usize,
    popover: usize,
    tooltip: usize,
    dropdown: usize,
    combobox: usize,
    command: usize,
    date_picker: usize,
}

const PASSES: Passes = Passes {
    dialog: 2,
    sheet: 2,
    drawer: 2,
    popover: 2,
    tooltip: 3,
    dropdown: 2,
    combobox: 1,
    command: 1,
    date_picker: 2,
};
