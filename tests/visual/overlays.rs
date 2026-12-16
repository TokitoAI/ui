use egui_kittest::kittest::{NodeT, Queryable};
use tokito_ui::{components::*, testing};

#[test]
fn select_opens_and_dismisses() {
    testing::steps(
        "overlays/select",
        egui::vec2(350.0, 240.0),
        |ui, t| {
            select(ui, t, "formats", "Choose format", 230.0, |ui| {
                for label in ["CSV", "PDF", "SVG"] {
                    select_option(ui, t, label, false);
                }
            });
        },
        |h, _, capture| {
            capture(h, "closed");
            h.get_by_label("Choose format").click();
            h.run_steps(5);
            assert_eq!(
                h.get_by_label("Choose format")
                    .accesskit_node()
                    .data()
                    .is_expanded(),
                Some(true)
            );
            h.get_by_label("PDF");
            capture(h, "open");
            h.key_press(egui::Key::Escape);
            h.run_steps(5);
            assert!(h.query_by_label("PDF").is_none());
            capture(h, "dismissed");
        },
    );
}
