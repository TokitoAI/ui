//! An action banner's text column starts at the inline start edge of the layout direction.
use egui::vec2;
use tokito_ui::{components::*, icons::ph, testing, theme};

#[test]
fn action_banner_text_lines_up_at_the_inline_start_edge() {
    testing::steps(|case| {
        let t = case.tokens;
        for dir in [theme::Direction::Ltr, theme::Direction::Rtl] {
            let mut h = testing::builder(t)
                .with_size(vec2(420.0, 90.0))
                .build_ui(move |ui| {
                    theme::set_direction(ui.ctx(), dir);
                    action_banner(
                        ui,
                        &t,
                        BannerKind::Info,
                        ph::INFO,
                        "Sync",
                        "Your local changes are safe until you reconnect.",
                        Some((ph::ARROWS_CLOCKWISE, "Retry")),
                    );
                });
            h.run_steps(3);
            let title = testing::text_span(&h, "Sync");
            let body = testing::text_span(&h, "Your local changes are safe until you reconnect.");
            assert!(title.1 - title.0 < body.1 - body.0, "the title is shorter");
            if dir == theme::Direction::Rtl {
                assert!(
                    (title.1 - body.1).abs() < 1.0,
                    "RTL title and body share the right edge: {title:?} {body:?}"
                );
                case.snapshot(&mut h, "feedback/action-banner-rtl");
            } else {
                assert!(
                    (title.0 - body.0).abs() < 1.0,
                    "LTR title and body share the left edge: {title:?} {body:?}"
                );
            }
        }
    });
}
