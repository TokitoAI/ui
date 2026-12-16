//! A modal Dialog blocks the wheel for the page behind it.
use egui::{vec2, Event, Modifiers, Pos2};
use egui_kittest::Harness;
use tokito_ui::components::*;
use tokito_ui::{testing, Tokens};

struct Page {
    open: bool,
    offset: f32,
}

fn harness(t: Tokens, open: bool) -> Harness<'static, Page> {
    let mut h = testing::builder(t)
        .with_size(vec2(480.0, 360.0))
        .build_ui_state(
            move |ui, s: &mut Page| {
                let out = egui::ScrollArea::vertical()
                    .id_salt("behind")
                    .auto_shrink(false)
                    .show(ui, |ui| {
                        for row in 0..80 {
                            ui.label(format!("Row {row}"));
                        }
                    });
                s.offset = out.state.clamped_offset().y;
                let _ = Dialog::new("lock", "Rename project")
                    .description("Pick a name.")
                    .open(&mut s.open)
                    .show(ui.ctx(), &t, |ui| {
                        ui.label("Name");
                    });
            },
            Page { open, offset: 0.0 },
        );
    h.run_steps(5);
    h
}

/// Over the backdrop, outside the dialog and above the scroll area.
const OVER_BACKDROP: Pos2 = Pos2::new(16.0, 16.0);

fn wheel(h: &mut Harness<'_, Page>) {
    h.event(Event::PointerMoved(OVER_BACKDROP));
    h.run_steps(2);
    for _ in 0..3 {
        h.event(Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: vec2(0.0, -80.0),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Wheel,
            modifiers: Modifiers::NONE,
        });
        h.run_steps(2);
    }
    h.run_steps(4);
}

#[test]
fn an_open_modal_dialog_stops_the_page_behind_from_scrolling() {
    testing::steps(|case| {
        let mut control = harness(case.tokens, false);
        assert_eq!(control.state().offset, 0.0);
        wheel(&mut control);
        assert!(
            control.state().offset > 100.0,
            "with no dialog the wheel scrolls the page: {}",
            control.state().offset
        );

        let mut h = harness(case.tokens, true);
        assert_eq!(h.state().offset, 0.0);
        wheel(&mut h);
        assert_eq!(
            h.state().offset,
            0.0,
            "the page scrolled behind an open modal dialog"
        );
        case.snapshot(&mut h, "overlays/dialog-scroll-locked");
    });
}
