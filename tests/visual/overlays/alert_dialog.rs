//! Alert dialog: default, destructive, media, small and busy, with the APG
//! alert-dialog keyboard and focus contract.
use egui::{vec2, Key, Role};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;
use tokito_ui::{components::*, icons, testing, Tokens};

#[derive(Clone, Copy)]
struct Cfg {
    size: AlertDialogSize,
    tone: ActionTone,
    media: bool,
    busy: bool,
}

const BASE: Cfg = Cfg {
    size: AlertDialogSize::Default,
    tone: ActionTone::Default,
    media: false,
    busy: false,
};

struct State {
    cfg: Cfg,
    open: bool,
    confirmed: usize,
    cancelled: usize,
    closed: Option<DismissReason>,
    rect: Option<egui::Rect>,
}

fn harness<'a>(t: Tokens, cfg: Cfg, open: bool) -> Harness<'a, State> {
    let mut h = testing::builder(t)
        .with_size(vec2(560.0, 360.0))
        .build_ui_state(
            move |ui, s: &mut State| {
                if ui.button("Delete project").clicked() {
                    s.open = true;
                }
                let out = AlertDialog::new("delete", "Delete this project?")
                    .description("This removes every file in it and cannot be undone.")
                    .size(s.cfg.size)
                    .action("Delete", s.cfg.tone)
                    .busy(s.cfg.busy)
                    .close_on_confirm(!s.cfg.busy)
                    .open(&mut s.open);
                let out = if s.cfg.media {
                    out.media(icons::ph::TRASH)
                } else {
                    out
                };
                let out = out.show(ui.ctx(), &t);
                s.rect = out.rect;
                s.confirmed += usize::from(out.confirmed);
                s.cancelled += usize::from(out.cancelled);
                if out.closed.is_some() {
                    s.closed = out.closed;
                }
            },
            State {
                cfg,
                open,
                confirmed: 0,
                cancelled: 0,
                closed: None,
                rect: None,
            },
        );
    h.run_steps(5);
    h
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
fn an_alert_dialog_is_an_alert_dialog_that_starts_on_cancel() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = harness(t, BASE, false);
        h.get_by_label("Delete project").focus();
        h.run_steps(2);
        h.key_press(Key::Enter);
        h.run_steps(5);
        let node = h.get_by_role(Role::AlertDialog);
        assert!(node.accesskit_node().is_modal());
        assert_eq!(
            node.accesskit_node().data().label(),
            Some("Delete this project?")
        );
        assert_eq!(node.accesskit_node().data().described_by().len(), 1);
        assert!(
            h.get_by_label("Cancel").is_focused(),
            "focus starts on the least destructive action"
        );
        assert!(h.query_by_label("Close").is_none(), "no close button");
        case.snapshot(&mut h, "overlays/alert-dialog-default");
    });
}

#[test]
fn an_alert_dialog_ignores_the_backdrop_and_escape_cancels() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = harness(t, BASE, false);
        h.get_by_label("Delete project").focus();
        h.run_steps(2);
        h.key_press(Key::Enter);
        h.run_steps(5);
        click_at(&mut h, egui::pos2(6.0, 6.0));
        assert!(h.state().open, "a backdrop press does not dismiss it");
        assert_eq!(h.state().closed, None);
        case.snapshot(&mut h, "overlays/alert-dialog-after-backdrop-press");

        h.key_press(Key::Escape);
        h.run_steps(4);
        assert!(!h.state().open);
        assert_eq!(h.state().cancelled, 1, "Escape is Cancel");
        assert_eq!(h.state().closed, Some(DismissReason::Escape));
        assert!(
            h.get_by_label("Delete project").is_focused(),
            "focus returns to the trigger"
        );
        case.snapshot(&mut h, "overlays/alert-dialog-cancelled-by-escape");
    });
}

#[test]
fn the_action_confirms_and_cancel_cancels() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = harness(t, BASE, true);
        h.get_by_label("Cancel").click();
        h.run_steps(4);
        assert_eq!((h.state().cancelled, h.state().confirmed), (1, 0));
        assert!(!h.state().open);
        h.state_mut().open = true;
        h.state_mut().closed = None;
        h.run_steps(4);
        h.get_by_label("Delete").click();
        h.run_steps(4);
        assert_eq!((h.state().cancelled, h.state().confirmed), (1, 1));
        assert_eq!(h.state().closed, Some(DismissReason::ItemSelected));
        assert!(!h.state().open);
        case.snapshot(&mut h, "overlays/alert-dialog-confirmed");
    });
}

#[test]
fn an_alert_dialog_shows_a_destructive_action_media_and_a_small_size() {
    testing::steps(|case| {
        let t = case.tokens;
        let cfg = Cfg {
            tone: ActionTone::Destructive,
            ..BASE
        };
        let mut h = harness(t, cfg, true);
        case.snapshot(&mut h, "overlays/alert-dialog-destructive");
        let cfg = Cfg {
            tone: ActionTone::Destructive,
            media: true,
            ..BASE
        };
        let mut h = harness(t, cfg, true);
        case.snapshot(&mut h, "overlays/alert-dialog-media");
        let cfg = Cfg {
            size: AlertDialogSize::Sm,
            tone: ActionTone::Destructive,
            media: true,
            ..BASE
        };
        let mut h = harness(t, cfg, true);
        let sm = h.state().rect.expect("open").width();
        let o = overlay_tokens(&h.ctx);
        assert!(
            (sm - o.alert_dialog_widths[0]).abs() < 1.0,
            "small is {sm} wide"
        );
        case.snapshot(&mut h, "overlays/alert-dialog-sm");
    });
}

#[test]
fn a_busy_alert_dialog_cannot_be_dismissed() {
    testing::steps(|case| {
        let t = case.tokens;
        let cfg = Cfg {
            tone: ActionTone::Destructive,
            busy: true,
            ..BASE
        };
        let mut h = harness(t, cfg, true);
        h.key_press(Key::Escape);
        h.run_steps(4);
        assert!(h.state().open, "Escape does nothing while busy");
        assert_eq!(h.state().cancelled, 0);
        assert!(
            h.get_by_label("Delete")
                .accesskit_node()
                .data()
                .is_disabled(),
            "the action is disabled while busy"
        );
        case.snapshot(&mut h, "overlays/alert-dialog-busy");
    });
}

/// V9: the spinner of a busy alert shares a centre line with its buttons.
#[test]
fn the_busy_spinner_is_centred_on_the_action_button() {
    for t in [Tokens::dark(), Tokens::light()] {
        let h = harness(t, Cfg { busy: true, ..BASE }, true);
        let track = t.colors.primary.gamma_multiply(t.opacity.spinner_track);
        let mut spinner = None;
        testing::visit_shapes(h.output(), |shape| {
            if let egui::Shape::Circle(c) = shape {
                if c.stroke.color == track {
                    spinner = Some(c.center.y);
                }
            }
        });
        let spinner = spinner.expect("the busy action paints a spinner");
        let action = h.get_by_label("Delete").rect().center().y;
        assert!(
            (spinner - action).abs() <= 0.5,
            "the spinner is at {spinner}, the action at {action}"
        );
    }
}

/// V9: the footer of a small alert is centred under its centred title.
#[test]
fn a_small_alert_centres_its_footer_under_the_title() {
    for t in [Tokens::dark(), Tokens::light()] {
        let cfg = Cfg {
            size: AlertDialogSize::Sm,
            ..BASE
        };
        let h = harness(t, cfg, true);
        let title = testing::text_span(&h, "Delete this project?");
        let cancel = h.get_by_label("Cancel").rect();
        let delete = h.get_by_label("Delete").rect();
        let footer = (cancel.left().min(delete.left()) + cancel.right().max(delete.right())) / 2.0;
        assert!(
            (footer - (title.0 + title.1) / 2.0).abs() <= 0.5,
            "the footer is centred at {footer}, the title at {}",
            (title.0 + title.1) / 2.0
        );
    }
}
