//! A sheet's or drawer's body gets the room under its header. Edge surfaces
//! fix their content's height to the whole sheet, so a body that measured the
//! header from `min_rect` got no room at all and its controls were clipped
//! away.
use egui::vec2;
use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;
use tokito_ui::{components::*, testing, Tokens};

#[derive(Clone, Copy)]
enum Surface {
    Sheet(SheetSide),
    Drawer(SheetSide),
}

struct State {
    surface: Surface,
    open: bool,
    presses: usize,
}

fn harness<'a>(t: Tokens, surface: Surface) -> Harness<'a, State> {
    let mut h = testing::builder(t)
        .with_size(vec2(640.0, 420.0))
        .build_ui_state(
            move |ui, s: &mut State| {
                ui.label("Page");
                let body = |ui: &mut egui::Ui, presses: &mut usize| {
                    ui.label("Body text");
                    if ui.button("Count").clicked() {
                        *presses += 1;
                    }
                };
                let presses = &mut s.presses;
                match s.surface {
                    Surface::Sheet(side) => {
                        let _ = Sheet::new("edge", side)
                            .title("Filters")
                            .description("Narrow the list of results.")
                            .open(&mut s.open)
                            .show(ui.ctx(), &t, |ui| body(ui, presses));
                    }
                    Surface::Drawer(side) => {
                        let _ = Drawer::new("edge")
                            .direction(side)
                            .title("Message details")
                            .description("From the project team.")
                            .open(&mut s.open)
                            .show(ui.ctx(), &t, |ui| body(ui, presses));
                    }
                }
            },
            State {
                surface,
                open: true,
                presses: 0,
            },
        );
    h.run_steps(5);
    h
}

#[test]
fn a_sheet_or_drawer_body_takes_clicks_under_its_header() {
    testing::steps(|case| {
        for (surface, name) in [
            (Surface::Sheet(SheetSide::Right), "overlays/edge-body-sheet"),
            (
                Surface::Sheet(SheetSide::Bottom),
                "overlays/edge-body-sheet-bottom",
            ),
            (
                Surface::Drawer(SheetSide::Left),
                "overlays/edge-body-drawer",
            ),
        ] {
            let mut h = harness(case.tokens, surface);
            h.get_by_label("Count").click();
            h.run_steps(2);
            assert_eq!(
                h.state().presses,
                1,
                "{name}: the body button took the click"
            );
            case.snapshot(&mut h, name);
        }
    });
}
