use egui::{pos2, vec2, Rect, Ui};
use tokito_ui::{components::*, testing, theme};

use egui_kittest::{kittest::Queryable, Harness};

#[derive(Default)]
struct ModalApp {
    open: bool,
    clicks: usize,
    background_escapes: usize,
    button_center: Option<egui::Pos2>,
    dialog_is_top_layer: bool,
}

impl eframe::App for ModalApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx();
        let tokens = theme::tokens(ui.ctx());
        tokito_ui::theme::apply(ctx, &tokens);
        modal(ctx, &tokens, &mut self.open, "Settings", 360.0, |ui| {
            let response = ui.button("Interactive setting");
            self.button_center = Some(response.rect.center());
            if response.clicked() {
                self.clicks += 1;
            }
        });
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.background_escapes += 1;
        }
        if let Some(pos) = self.button_center {
            self.dialog_is_top_layer = ctx.layer_id_at(pos)
                == Some(egui::LayerId::new(
                    tokito_ui::tokens::Layers::MODAL,
                    egui::Id::unique(("tokito_ui_modal", "Settings")),
                ));
        }
    }
}

/// TokitoAI/tokito#785: Escape must not leave retained Area ordering in
/// a state where the next modal instance is visible but its controls are
/// covered by the full-screen backdrop.
#[test]
fn modal_controls_remain_clickable_after_escape_and_reopen() {
    testing::steps(|case| {
        let palette = case.tokens;
        let mut harness = testing::builder(palette).build_eframe(|_| ModalApp {
            open: true,
            clicks: 0,
            background_escapes: 0,
            button_center: None,
            dialog_is_top_layer: false,
        });
        harness.run();

        harness.key_press(egui::Key::Escape);
        harness.run();
        assert!(!harness.state().open);
        assert_eq!(
            harness.state().background_escapes,
            0,
            "modal dismissal leaked to workspace"
        );

        harness.state_mut().open = true;
        harness.run();
        assert!(
            harness.get_by_label("Interactive setting").is_focused(),
            "opening a dialog focuses its first content control, not the close button"
        );
        case.snapshot(&mut harness, "overlays/reopened-dialog");
        harness.get_by_label("Interactive setting").click();
        harness.run();

        assert_eq!(harness.state().clicks, 1);
        assert!(harness.state().open);
        assert!(harness.state().dialog_is_top_layer);
        case.snapshot(&mut harness, "overlays/dialog-after-click");
        harness.key_press(egui::Key::Escape);
        harness.run();
        assert!(!harness.state().open);
        assert_eq!(harness.state().background_escapes, 0);
        harness.key_press(egui::Key::Escape);
        harness.run();
        assert_eq!(
            harness.state().background_escapes,
            1,
            "closed modal swallowed workspace input"
        );
        case.snapshot(
            &mut harness,
            "overlays/modal_controls_remain_clickable_after_escape_and_reopen",
        );
    });
}

struct SelectInModalApp {
    open: bool,
    picked: Option<usize>,
    trigger: Option<Rect>,
    rows: Vec<Rect>,
}

const NETS: [&str; 4] = ["GND", "+3V3", "+5V", "VBUS"];

impl eframe::App for SelectInModalApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let tokens = theme::tokens(ui.ctx());
        tokito_ui::theme::apply(&ctx, &tokens);
        let current = self.picked.map_or("Choose a net", |i| NETS[i]);
        let mut rows = Vec::new();
        let mut picked = None;
        let mut trigger = None;
        modal(&ctx, &tokens, &mut self.open, "Create zone", 320.0, |ui| {
            let response = select(ui, &tokens, "zone_net", current, 288.0, |ui| {
                for (i, net) in NETS.iter().enumerate() {
                    let before = ui.cursor().min;
                    if select_option(ui, &tokens, net, self.picked == Some(i)) {
                        picked = Some(i);
                    }
                    rows.push(Rect::from_min_max(
                        before,
                        pos2(ui.min_rect().right(), ui.cursor().min.y),
                    ));
                }
            });
            trigger = Some(response.rect);
            // Priority / connection fields sit under the net picker in
            // the real Create Zone dialog; the open list overlaps them.
            ui.add_space(160.0);
        });
        self.rows = rows;
        self.trigger = trigger;
        if picked.is_some() {
            self.picked = picked;
        }
    }
}

fn click_at(harness: &mut Harness<'_, SelectInModalApp>, pos: egui::Pos2) {
    harness.event(egui::Event::PointerMoved(pos));
    for pressed in [true, false] {
        harness.event(egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
    }
    harness.run();
}

/// TokitoAI/tokito#1026: a select inside a modal must open above the
/// dialog, so its option labels are visible and clickable across the
/// whole row instead of being painted over by the modal body.
#[test]
fn select_options_open_above_modal() {
    testing::steps(|case| {
        let palette = case.tokens;
        let mut harness = testing::builder(palette)
            .with_size(vec2(640.0, 480.0))
            .build_eframe(|_| SelectInModalApp {
                open: true,
                picked: None,
                trigger: None,
                rows: Vec::new(),
            });
        harness.run();
        let trigger = harness.state().trigger.expect("select drawn").center();
        click_at(&mut harness, trigger);

        case.snapshot(&mut harness, "overlays/above-dialog");
        let rows = harness.state().rows.clone();
        assert_eq!(rows.len(), NETS.len(), "select did not open");
        let popup = egui::Id::unique("zone_net");
        // Probe the label text and the middle of each row, not only an edge
        // that happens to stick out past the dialog.
        let probes = |row: &Rect| [row.left_center() + vec2(28.0, 0.0), row.center()];
        for (row, net) in rows.iter().zip(NETS) {
            for point in probes(row) {
                assert_eq!(
                    harness.ctx.layer_id_at(point).map(|layer| layer.id),
                    Some(popup),
                    "modal covers the {net} option at {point:?}"
                );
            }
        }

        click_at(&mut harness, rows[2].center());
        assert_eq!(harness.state().picked, Some(2));
        assert!(harness.state().open, "picking a net closed the modal");
        assert!(harness.state().rows.is_empty(), "select stayed open");
        assert!(
            harness
                .get_by_role(egui::accesskit::Role::ComboBox)
                .is_focused(),
            "picking a net hands focus back to the select"
        );

        case.snapshot(&mut harness, "overlays/net-selected");
        // Escape still dismisses the modal after the popup closed.
        harness.key_press(egui::Key::Escape);
        harness.run();
        assert!(!harness.state().open);
        case.snapshot(&mut harness, "overlays/select_options_open_above_modal");
    });
}
