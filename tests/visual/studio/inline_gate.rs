use egui::Ui;
use tokito_ui::studio::*;
use tokito_ui::{icons, testing, theme};

use egui_kittest::kittest::Queryable;

struct App {
    clicks: usize,
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let t = theme::tokens(ui.ctx());

        if inline_gate(
            ui,
            &t,
            icons::ph::LOCK_KEY,
            "Sign in to send this",
            "The AI assistant needs an account.",
            Some("Kept. This sends right after you sign in."),
            "Sign in or create an account",
        ) {
            self.clicks += 1;
        }
    }
}

#[test]
fn the_card_shows_its_note_and_reports_the_button() {
    testing::steps(|case| {
        let palette = case.tokens;
        let mut h = testing::builder(palette).build_eframe(|_| App { clicks: 0 });
        h.run();
        case.snapshot(
            &mut h,
            "studio/the_card_shows_its_note_and_reports_the_button-1-rest",
        );
        assert!(h
            .query_by_label_contains("Kept. This sends right after you sign in.")
            .is_some());
        h.get_by_label("Sign in or create an account").click();
        h.run();
        assert_eq!(h.state().clicks, 1);
        case.snapshot(
            &mut h,
            "studio/the_card_shows_its_note_and_reports_the_button",
        );
    });
}
