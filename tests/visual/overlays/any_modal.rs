use egui::Ui;
use tokito_ui::{components::*, testing, theme};

use egui_kittest::kittest::Queryable;

struct App {
    show: bool,
    seen: bool,
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let t = theme::tokens(ui.ctx());

        self.seen = any_modal_open(ui.ctx());
        let mut open = self.show;
        modal(ui.ctx(), &t, &mut open, "Anything", 200.0, |_| {});
    }
}

#[test]
fn a_modal_shown_last_frame_is_reported_and_forgotten_after_it_closes() {
    testing::steps(|case| {
        let palette = case.tokens;
        let mut h = testing::builder(palette).build_eframe(|_| App {
            show: true,
            seen: false,
        });
        h.step();
        h.step();
        assert!(h.state().seen, "shown last frame");
        case.snapshot(&mut h, "overlays/present");
        h.state_mut().show = false;
        for _ in 0..6 {
            h.step();
        }
        assert!(!h.state().seen, "forgotten once it has been closed a while");
        case.snapshot(
            &mut h,
            "overlays/a_modal_shown_last_frame_is_reported_and_forgotten_after_it_closes",
        );
    });
}

struct Locked {
    open: bool,
}

impl eframe::App for Locked {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let t = theme::tokens(ui.ctx());

        modal_closable(ui.ctx(), &t, &mut self.open, "Busy", 240.0, false, |ui| {
            ui.label("Saving");
        });
    }
}

/// An ordinary modal does draw its close button (so the locked test above
/// proves the button's absence, not a missing label).
#[test]
fn an_ordinary_modal_has_a_close_button() {
    testing::steps(|case| {
        let palette = case.tokens;
        struct Plain;
        impl eframe::App for Plain {
            fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
                let t = theme::tokens(ui.ctx());

                let mut open = true;
                modal(ui.ctx(), &t, &mut open, "Plain", 240.0, |_| {});
            }
        }
        let mut h = testing::builder(palette).build_eframe(|_| Plain);
        h.run();
        assert!(h.query_by_label("Close").is_some());
        case.snapshot(&mut h, "overlays/an_ordinary_modal_has_a_close_button");
    });
}

/// A modal that is not closable ignores Escape and a scrim click and
/// stays open, without a flicker frame.
#[test]
fn a_locked_modal_ignores_escape_and_the_scrim() {
    testing::steps(|case| {
        let palette = case.tokens;
        let mut h = testing::builder(palette).build_eframe(|_| Locked { open: true });
        h.run();
        case.snapshot(
            &mut h,
            "overlays/a_locked_modal_ignores_escape_and_the_scrim-1-rest",
        );
        h.key_press(egui::Key::Escape);
        h.run();
        case.snapshot_same(
            &mut h,
            "overlays/a_locked_modal_ignores_escape_and_the_scrim-2-escape",
            "a locked modal ignores Escape, so nothing changes",
        );
        assert!(h.state().open, "Escape did nothing");
        assert!(
            h.query_by_label("Close").is_none(),
            "no close button when locked"
        );
        assert!(h.query_by_label("Saving").is_some(), "still on screen");
        h.get_by_label("Saving").click(); // inside the dialog
        h.run();
        case.snapshot_same(
            &mut h,
            "overlays/a_locked_modal_ignores_escape_and_the_scrim-3-click",
            "a click inside a locked modal on its title changes nothing",
        );
        // A click on the scrim, far from the dialog.
        let pos = egui::pos2(5.0, 5.0);
        h.event(egui::Event::PointerMoved(pos));
        for pressed in [true, false] {
            h.event(egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Default::default(),
            });
            h.run();
        }
        h.run();
        assert!(h.state().open);
        case.snapshot_same(
            &mut h,
            "overlays/a_locked_modal_ignores_escape_and_the_scrim",
            "a click on the scrim of a locked modal changes nothing",
        );
    });
}
