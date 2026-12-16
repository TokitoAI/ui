use egui::Ui;
use egui_kittest::kittest::Queryable;
use tokito_ui::{components::*, testing};
/// A small button is 30 pt tall with 12 pt of padding either side.
#[test]
fn a_small_button_is_30_tall() {
    testing::steps(|case| {
        let palette = case.tokens;
        let t = palette;

        let mut h = testing::builder(palette).build_ui(move |ui| {
            text_button_sized(ui, &t, ButtonKind::Primary, ButtonSize::Sm, "Sign in");
        });
        h.run();
        assert!((h.get_by_label("Sign in").rect().height() - 30.0).abs() < 0.1);
        case.snapshot(&mut h, "actions/a_small_button_is_30_tall");
    });
}

/// A danger button is a button, and says its label.
#[test]
fn danger_button_clicks() {
    testing::steps(|case| {
        let palette = case.tokens;
        struct S(bool);
        let t = palette;

        let mut h = testing::builder(palette).build_ui_state(
            move |ui: &mut Ui, s: &mut S| {
                s.0 |= tokito_ui::components::text_button_sized(
                    ui,
                    &t,
                    tokito_ui::components::ButtonKind::Danger,
                    tokito_ui::components::ButtonSize::Sm,
                    "Uninstall now",
                )
                .clicked();
            },
            S(false),
        );
        for _ in 0..3 {
            h.step();
        }
        h.get_by_label("Uninstall now").click();
        h.run();
        assert!(h.state().0);
        case.snapshot(&mut h, "actions/danger_button_clicks");
    });
}
