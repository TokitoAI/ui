//! Dialog: every size, chrome and state, with the keyboard and focus contract.
use egui::{vec2, Key, Role};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;
use tokito_ui::{components::*, testing, theme, Tokens};

#[derive(Clone, Copy)]
struct Cfg {
    size: DialogSize,
    chrome: DialogChrome,
    closable: bool,
    lines: usize,
    description: bool,
    footer: bool,
}

const BASE: Cfg = Cfg {
    size: DialogSize::Md,
    chrome: DialogChrome::Padded,
    closable: true,
    lines: 1,
    description: true,
    footer: true,
};

struct State {
    cfg: Cfg,
    open: bool,
    name: String,
    behind: usize,
    saved: usize,
    closed: Option<DismissReason>,
    modal_seen: bool,
    rect: Option<egui::Rect>,
}

fn state(cfg: Cfg, open: bool) -> State {
    State {
        cfg,
        open,
        name: String::new(),
        behind: 0,
        saved: 0,
        closed: None,
        modal_seen: false,
        rect: None,
    }
}

fn page(ui: &mut egui::Ui, s: &mut State, t: &Tokens) {
    s.modal_seen = any_modal_open(ui.ctx());
    ui.label("Project settings");
    if ui.button("Open dialog").clicked() {
        s.open = true;
    }
    if ui.button("Behind").clicked() {
        s.behind += 1;
    }
    let State {
        cfg,
        open,
        name,
        saved,
        closed,
        rect,
        ..
    } = s;
    let mut dialog = Dialog::new("rename", "Rename project")
        .size(cfg.size)
        .chrome(cfg.chrome)
        .closable(cfg.closable)
        .open(open);
    if cfg.description {
        dialog = dialog.description("Pick a name your team will recognise.");
    }
    if cfg.footer {
        dialog = dialog.footer(|ui| {
            if text_button_sized(ui, t, ButtonKind::Secondary, ButtonSize::Md, "Cancel").clicked() {
                ui.close();
            }
            if text_button_sized(ui, t, ButtonKind::Primary, ButtonSize::Md, "Save").clicked() {
                *saved += 1;
                ui.close();
            }
        });
    }
    let lines = cfg.lines;
    let out = dialog.show(ui.ctx(), t, |ui| {
        ui.label("Name");
        ui.add(egui::TextEdit::singleline(name).hint_text("Untitled"));
        for i in 0..lines {
            ui.label(format!("Line {i}"));
        }
    });
    *rect = out.rect;
    if out.closed.is_some() {
        *closed = out.closed;
    }
}

fn harness<'a>(t: Tokens, size: egui::Vec2, cfg: Cfg, open: bool) -> Harness<'a, State> {
    let mut h = testing::builder(t)
        .with_size(size)
        .build_ui_state(move |ui, s: &mut State| page(ui, s, &t), state(cfg, open));
    h.run_steps(4);
    h
}

fn is_modal(h: &Harness<'_, State>, role: Role) -> bool {
    h.get_by_role_and_label(role, "Rename project")
        .accesskit_node()
        .is_modal()
}

#[test]
fn dialog_sizes_fit_the_window_and_the_token_widths() {
    testing::steps(|case| {
        let t = case.tokens;
        for (name, size, window) in [
            ("sm", DialogSize::Sm, vec2(640.0, 400.0)),
            ("md", DialogSize::Md, vec2(640.0, 400.0)),
            ("lg", DialogSize::Lg, vec2(720.0, 400.0)),
            ("xl", DialogSize::Xl, vec2(900.0, 400.0)),
            ("full", DialogSize::Full, vec2(640.0, 400.0)),
        ] {
            let cfg = Cfg { size, ..BASE };
            let mut h = harness(t, window, cfg, true);
            let rect = h.state().rect.expect("the dialog is open");
            let o = overlay_tokens(&h.ctx);
            let expected = match size {
                DialogSize::Sm => o.dialog_widths[0],
                DialogSize::Md => o.dialog_widths[1],
                DialogSize::Lg => o.dialog_widths[2],
                DialogSize::Xl => o.dialog_widths[3],
                _ => window.x - t.spacing.s4 * 2.0,
            };
            assert!(
                (rect.width() - expected).abs() < 1.0,
                "{name}: {} wide, wanted {expected}",
                rect.width()
            );
            case.snapshot(&mut h, &format!("overlays/dialog-size-{name}"));
        }
    });
}

#[test]
fn dialog_chromes_draw_a_padded_header_or_a_title_bar() {
    testing::steps(|case| {
        let t = case.tokens;
        let size = vec2(640.0, 400.0);
        let mut h = harness(t, size, BASE, true);
        assert!(is_modal(&h, Role::Dialog));
        assert_eq!(
            h.get_by_role_and_label(Role::Dialog, "Rename project")
                .accesskit_node()
                .data()
                .label(),
            Some("Rename project")
        );
        assert!(
            h.get_by_role_and_label(Role::Dialog, "Rename project")
                .accesskit_node()
                .data()
                .described_by()
                .len()
                == 1,
            "the description is the dialog's accessible description"
        );
        case.snapshot(&mut h, "overlays/dialog-padded-footer");
        let cfg = Cfg {
            chrome: DialogChrome::Bar,
            ..BASE
        };
        let mut h = harness(t, size, cfg, true);
        case.snapshot(&mut h, "overlays/dialog-bar-footer");
        let cfg = Cfg {
            description: false,
            footer: false,
            ..BASE
        };
        let mut h = harness(t, size, cfg, true);
        case.snapshot(&mut h, "overlays/dialog-padded-plain");
    });
}

#[test]
fn a_long_body_scrolls_while_the_header_and_footer_stay_put() {
    testing::steps(|case| {
        let t = case.tokens;
        let window = vec2(640.0, 360.0);
        let cfg = Cfg { lines: 40, ..BASE };
        let mut h = harness(t, window, cfg, true);
        h.run_steps(2);
        let dialog = h.state().rect.expect("the dialog is open");
        assert!(
            dialog.height() <= window.y - t.spacing.s4 * 2.0 + 1.0,
            "the dialog is {} tall in a {} window",
            dialog.height(),
            window.y
        );
        let save = h.get_by_label("Save").rect();
        assert!(
            save.bottom() <= dialog.bottom(),
            "the footer stays inside the dialog"
        );
        case.snapshot(&mut h, "overlays/dialog-long-body");
    });
}

#[test]
fn a_body_taller_than_eguis_default_area_grows_to_the_room_the_window_has() {
    testing::steps(|case| {
        let t = case.tokens;
        // The area stops at 400 points unless the body lifts that bound. This window has more room.
        let window = vec2(640.0, 600.0);
        let cfg = Cfg {
            size: DialogSize::Sm,
            lines: 14,
            footer: false,
            ..BASE
        };
        let mut h = harness(t, window, cfg, true);
        h.run_steps(8);
        let dialog = h.state().rect.expect("the dialog is open");
        let room = window.y - t.spacing.s4 * 2.0;
        assert!(
            dialog.height() >= room - 1.0,
            "the dialog takes the {room} points the window has to spare, but is {} tall",
            dialog.height()
        );
        case.snapshot(&mut h, "overlays/dialog-tall-body-with-room");
    });
}

#[test]
fn a_dialog_in_a_narrow_zoomed_window_fits_and_stacks_its_footer() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size(vec2(320.0, 300.0))
            .with_pixels_per_point(2.0)
            .build_ui_state(move |ui, s: &mut State| page(ui, s, &t), state(BASE, true));
        h.run_steps(4);
        let dialog = h.state().rect.expect("the dialog is open");
        assert!(dialog.width() <= 320.0 - t.spacing.s4 * 2.0 + 1.0);
        assert!(dialog.left() >= 0.0 && dialog.right() <= 320.0);
        let cancel = h.get_by_label("Cancel").rect();
        let save = h.get_by_label("Save").rect();
        assert!(
            save.top() >= cancel.bottom(),
            "the footer buttons stack on a narrow window"
        );
        case.snapshot(&mut h, "overlays/dialog-narrow-2x");
    });
}

#[test]
fn a_dialog_is_mirrored_in_right_to_left_text() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = harness(t, vec2(640.0, 400.0), BASE, false);
        theme::set_direction(&h.ctx, theme::Direction::Rtl);
        h.state_mut().open = true;
        h.run_steps(4);
        let dialog = h.state().rect.expect("the dialog is open");
        let close = h.get_by_label("Close").rect();
        assert!(
            close.center().x < dialog.center().x,
            "the close button moves to the leading side"
        );
        let cancel = h.get_by_label("Cancel").rect();
        let save = h.get_by_label("Save").rect();
        assert!(
            save.center().x < cancel.center().x,
            "the footer reads right to left"
        );
        case.snapshot(&mut h, "overlays/dialog-rtl");
    });
}

#[test]
fn a_dialog_fades_in_between_closed_and_open() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = harness(t, vec2(640.0, 400.0), BASE, false);
        testing::enable_motion(&h);
        h.run_steps(5);
        h.state_mut().open = true;
        h.run_steps(5);
        assert!(h.state().modal_seen, "the dialog is on screen mid-fade");
        case.snapshot(&mut h, "overlays/dialog-mid-fade");
        h.run_steps(40);
        case.snapshot(&mut h, "overlays/dialog-faded-in");
    });
}

#[test]
fn a_dialog_is_modal_traps_focus_and_returns_it_to_the_trigger() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = harness(t, vec2(640.0, 400.0), BASE, false);
        assert!(!h.state().modal_seen);
        open_with_keyboard(&mut h, "Open dialog");
        assert!(h.state().modal_seen, "any_modal_open is true while open");
        assert!(is_modal(&h, Role::Dialog), "the dialog reports modal");
        assert!(
            h.get_by_role(Role::TextInput).is_focused(),
            "focus starts on the first control"
        );
        case.snapshot(&mut h, "overlays/dialog-focus-first-control");

        h.get_by_label("Behind").click();
        h.run_steps(3);
        assert_eq!(h.state().behind, 0, "the background does not take clicks");
        assert_eq!(
            h.state().closed,
            Some(DismissReason::PointerOutside),
            "a press on the inert page dismisses the dialog instead"
        );
        h.state_mut().closed = None;
        open_with_keyboard(&mut h, "Open dialog");
        assert!(h.state().open);

        let mut seen = std::collections::HashSet::new();
        for _ in 0..8 {
            h.key_press(Key::Tab);
            h.run_steps(2);
            assert!(
                !h.get_by_label("Behind").is_focused()
                    && !h.get_by_label("Open dialog").is_focused(),
                "Tab left the dialog"
            );
            for label in ["Cancel", "Save", "Close"] {
                if h.get_by_label(label).is_focused() {
                    seen.insert(label);
                }
            }
        }
        assert_eq!(
            seen.len(),
            3,
            "Tab cycles every control, then wraps: {seen:?}"
        );
        assert!(
            h.get_by_label("Close").accesskit_node().data().role() == Role::Button,
            "the close button is a named button"
        );
        h.key_press_modifiers(egui::Modifiers::SHIFT, Key::Tab);
        h.run_steps(2);
        assert!(
            !h.get_by_label("Behind").is_focused(),
            "Shift+Tab stays inside too"
        );
        case.snapshot(&mut h, "overlays/dialog-tab-cycle");

        h.key_press(Key::Escape);
        h.run_steps(4);
        assert!(!h.state().open);
        assert_eq!(h.state().closed, Some(DismissReason::Escape));
        assert!(h.get_by_label("Open dialog").is_focused(), "focus returns");
        assert!(h
            .query_by_role_and_label(Role::Dialog, "Rename project")
            .is_none());
        case.snapshot(&mut h, "overlays/dialog-closed-by-escape");
    });
}

#[test]
fn a_backdrop_press_a_footer_button_and_the_x_each_close_a_dialog() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = harness(t, vec2(640.0, 400.0), BASE, true);
        h.get_by_label("Close").click();
        h.run_steps(4);
        assert_eq!(h.state().closed, Some(DismissReason::CloseButton));
        assert!(!h.state().open);

        h.state_mut().open = true;
        h.state_mut().closed = None;
        h.run_steps(3);
        h.get_by_label("Save").click();
        h.run_steps(4);
        assert_eq!(h.state().saved, 1);
        assert!(!h.state().open, "a footer button closes through ui.close()");

        h.state_mut().open = true;
        h.state_mut().closed = None;
        h.run_steps(3);
        click_at(&mut h, egui::pos2(6.0, 6.0));
        assert_eq!(h.state().closed, Some(DismissReason::PointerOutside));
        assert!(!h.state().open);
        case.snapshot(&mut h, "overlays/dialog-closed-by-backdrop");
    });
}

#[test]
fn a_dialog_that_is_not_closable_ignores_escape_the_backdrop_and_has_no_x() {
    testing::steps(|case| {
        let t = case.tokens;
        let cfg = Cfg {
            closable: false,
            ..BASE
        };
        let mut h = harness(t, vec2(640.0, 400.0), cfg, true);
        assert!(h.query_by_label("Close").is_none(), "no X is drawn");
        h.key_press(Key::Escape);
        h.run_steps(3);
        assert!(h.state().open, "Escape does nothing");
        click_at(&mut h, egui::pos2(6.0, 6.0));
        assert!(h.state().open, "a backdrop press does nothing");
        assert_eq!(h.state().closed, None);
        case.snapshot(&mut h, "overlays/dialog-not-closable");
    });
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

/// Focus the trigger and press Enter on it, as a keyboard user does.
fn open_with_keyboard(h: &mut Harness<'_, State>, trigger: &str) {
    h.get_by_label(trigger).focus();
    h.run_steps(2);
    h.key_press(Key::Enter);
    h.run_steps(5);
}

#[test]
fn dialog_labels_name_the_close_button_in_both_chromes() {
    testing::steps(|case| {
        let t = case.tokens;
        for (chrome, name) in [
            (DialogChrome::Padded, "overlays/dialog-labels-padded"),
            (DialogChrome::Bar, "overlays/dialog-labels-bar"),
        ] {
            let mut h = testing::builder(t)
                .with_size(vec2(640.0, 400.0))
                .build_ui_state(
                    move |ui, open: &mut bool| {
                        let mut labels = DialogLabels::default();
                        labels.close = "Fermer".to_owned();
                        let _ = Dialog::new("rename", "Renommer")
                            .chrome(chrome)
                            .labels(labels)
                            .open(open)
                            .show(ui.ctx(), &t, |ui| {
                                ui.label("Nom");
                            });
                    },
                    true,
                );
            h.run_steps(4);
            h.get_by_role_and_label(Role::Button, "Fermer");
            assert!(h.query_by_label("Close").is_none(), "the default is gone");
            case.snapshot(&mut h, name);
        }
    });
}

/// A dialog title used a named text style that only `theme::apply` registers,
/// so every dialog family panicked on a context that never called it.
#[test]
fn dialogs_draw_without_theme_apply() {
    let t = Tokens::dark();
    let mut h = Harness::builder()
        .with_size(vec2(560.0, 360.0))
        .with_context_setup(|ctx| ctx.set_fonts(testing::fonts()))
        .build_ui(move |ui| {
            let ctx = ui.ctx().clone();
            assert!(
                !ctx.global_style()
                    .text_styles
                    .contains_key(&egui::TextStyle::Name("h2".into())),
                "the context must not have the themed text styles"
            );
            let mut open = true;
            let _ = Dialog::new("bare_dialog", "Bare dialog")
                .open(&mut open)
                .show(&ctx, &t, |ui| {
                    ui.label("Body");
                });
            let mut open = true;
            let _ = AlertDialog::new("bare_alert", "Bare alert")
                .action("Go", ActionTone::Default)
                .open(&mut open)
                .show(&ctx, &t);
            let mut open = true;
            modal(&ctx, &t, &mut open, "Bare modal", 320.0, |ui| {
                ui.label("Body");
            });
            let mut open = true;
            let _ = Sheet::new("bare_sheet", SheetSide::End)
                .title("Bare sheet")
                .open(&mut open)
                .show(&ctx, &t, |ui| {
                    ui.label("Body");
                });
            let mut open = true;
            let _ = Drawer::new("bare_drawer")
                .title("Bare drawer")
                .open(&mut open)
                .show(&ctx, &t, |ui| {
                    ui.label("Body");
                });
        });
    h.run_steps(4);
    for title in [
        "Bare dialog",
        "Bare alert",
        "Bare modal",
        "Bare sheet",
        "Bare drawer",
    ] {
        h.get_by_role_and_label(Role::Heading, title);
    }
}

fn ink_centre_y(h: &Harness<'_, State>, glyph: &str) -> f32 {
    testing::ink_rect(h, glyph).center().y
}

/// Opens the dialog of `cfg` in `rtl` text.
fn open_dialog(t: Tokens, cfg: Cfg, rtl: bool) -> Harness<'static, State> {
    let mut h = harness(t, vec2(640.0, 400.0), cfg, false);
    if rtl {
        theme::set_direction(&h.ctx, theme::Direction::Rtl);
    }
    h.state_mut().open = true;
    h.run_steps(4);
    h
}

/// V6: the close button sits on the middle of the title's capitals in both chromes and both
/// directions, and the title keeps one distance from the description with or without it.
#[test]
fn the_close_button_is_centred_on_the_title_and_the_header_keeps_one_height() {
    for t in [Tokens::dark(), Tokens::light()] {
        for chrome in [DialogChrome::Padded, DialogChrome::Bar] {
            for rtl in [false, true] {
                let cfg = Cfg { chrome, ..BASE };
                let h = open_dialog(t, cfg, rtl);
                let title = ink_centre_y(&h, "R");
                let x = ink_centre_y(&h, tokito_ui::icons::ph::X);
                assert!(
                    (x - title).abs() <= 0.75,
                    "{chrome:?} rtl {rtl}: the close glyph is at {x}, the title capitals at {title}"
                );
                let gap = |closable: bool| {
                    let h = open_dialog(t, Cfg { closable, ..cfg }, rtl);
                    let at = |text: &str| {
                        testing::painted_text(&h)
                            .iter()
                            .find(|(shown, ..)| shown == text)
                            .map(|(_, pos, _)| pos.y)
                            .unwrap()
                    };
                    at("Pick a name your team will recognise.") - at("Rename project")
                };
                let (with, without) = (gap(true), gap(false));
                assert!(
                    (with - without).abs() <= 0.5,
                    "{chrome:?} rtl {rtl}: the description is {with} below the title with a close button, {without} without"
                );
            }
        }
    }
}

/// V7: in right-to-left text the description and the body start at the same edge as the title.
#[test]
fn the_description_and_the_body_start_at_the_title_edge_in_right_to_left_text() {
    for t in [Tokens::dark(), Tokens::light()] {
        for chrome in [DialogChrome::Padded, DialogChrome::Bar] {
            let h = open_dialog(t, Cfg { chrome, ..BASE }, true);
            let description = testing::text_span(&h, "Pick a name your team will recognise.").1;
            let title = testing::text_span(&h, "Rename project").1;
            let name = h.get_by_label("Name").rect().right();
            let edge = if chrome == DialogChrome::Padded {
                title
            } else {
                description
            };
            assert!(
                (description - edge).abs() <= 0.5,
                "{chrome:?}: the description ends at {description}, the title at {title}"
            );
            assert!(
                (name - description).abs() <= 0.5,
                "{chrome:?}: the body starts at {name}, the description at {description}"
            );
        }
    }
}

/// V8: a bar dialog's body is inset on every side, also with no footer under it.
#[test]
fn a_bar_dialog_body_keeps_its_insets() {
    for t in [Tokens::dark(), Tokens::light()] {
        let cfg = Cfg {
            chrome: DialogChrome::Bar,
            footer: false,
            ..BASE
        };
        let h = open_dialog(t, cfg, false);
        let dialog = h.state().rect.expect("the dialog is open");
        let last = h.get_by_label("Line 0").rect();
        assert!(
            last.bottom() <= dialog.bottom() - t.spacing.s3 + 0.5,
            "the last line ends at {}, the dialog at {}",
            last.bottom(),
            dialog.bottom()
        );
        let name = h.get_by_label("Name").rect();
        assert!(
            name.left() - dialog.left() >= t.spacing.s4_5 - 0.5,
            "the body starts {} in, the inset is {}",
            name.left() - dialog.left(),
            t.spacing.s4_5
        );
    }
}

/// V9: a narrow footer stacks its buttons at one width.
#[test]
fn a_narrow_footer_stacks_buttons_of_one_width() {
    for t in [Tokens::dark(), Tokens::light()] {
        let mut h = testing::builder(t)
            .with_size(vec2(320.0, 300.0))
            .with_pixels_per_point(2.0)
            .build_ui_state(move |ui, s: &mut State| page(ui, s, &t), state(BASE, true));
        h.run_steps(4);
        let chrome = |label: &str| {
            let centre = testing::ink_rect(&h, label).center();
            let mut rect = egui::Rect::EVERYTHING;
            testing::visit_shapes(h.output(), |shape| {
                if let egui::Shape::Rect(r) = shape {
                    if r.rect.contains(centre)
                        && (r.fill != egui::Color32::TRANSPARENT || !r.stroke.is_empty())
                        && r.rect.area() < rect.area()
                    {
                        rect = r.rect;
                    }
                }
            });
            assert!(rect.is_finite() && rect.height() <= t.sizes.control_md + 1.0);
            rect
        };
        let cancel = chrome("Cancel");
        let save = chrome("Save");
        assert!(save.top() >= cancel.bottom(), "the footer stacks");
        assert!(
            (cancel.width() - save.width()).abs() <= 0.5,
            "Cancel is {} wide, Save {}",
            cancel.width(),
            save.width()
        );
        click_at(&mut h, save.right_center() + vec2(2.0, 0.0));
        assert_eq!(h.state().saved, 0, "a click outside Save activated it");
    }
}
