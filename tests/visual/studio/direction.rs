//! Studio rows and panels start at the inline start edge of the layout direction.
use egui::vec2;
use egui_kittest::kittest::Queryable;
use tokito_ui::studio::*;
use tokito_ui::{icons, testing, theme};

const DIRECTIONS: [theme::Direction; 2] = [theme::Direction::Ltr, theme::Direction::Rtl];

#[test]
fn an_action_row_starts_with_its_chip_and_ends_with_its_button() {
    testing::steps(|case| {
        let t = case.tokens;
        for dir in DIRECTIONS {
            let mut h = testing::builder(t)
                .with_size(vec2(420.0, 80.0))
                .build_ui(move |ui| {
                    theme::set_direction(ui.ctx(), dir);
                    action_row(
                        ui,
                        &t,
                        icons::ph::TRASH,
                        "Bench supply",
                        "Moved to the trash 2 days ago",
                        "Restore",
                    );
                });
            h.run_steps(3);
            let title = testing::text_span(&h, "Bench supply");
            let detail = testing::text_span(&h, "Moved to the trash 2 days ago");
            let button = h.get_by_label("Restore Bench supply").rect();
            if dir == theme::Direction::Rtl {
                assert!(
                    title.1 > 420.0 / 2.0 && title.0 > button.right(),
                    "RTL title starts at the right, after the chip: {title:?}"
                );
                assert!(
                    (title.1 - detail.1).abs() < 1.0,
                    "RTL title and detail share the right edge: {title:?} {detail:?}"
                );
                assert!(
                    button.left() < 40.0,
                    "RTL button is at the left: {button:?}"
                );
                case.snapshot(&mut h, "studio/action-row-rtl");
            } else {
                assert!(
                    title.0 < 60.0 + 40.0,
                    "LTR title starts at the left: {title:?}"
                );
                assert!(
                    (title.0 - detail.0).abs() < 1.0,
                    "LTR title and detail share the left edge: {title:?} {detail:?}"
                );
                assert!(button.right() > 420.0 - 40.0, "LTR button is at the right");
            }
        }
    });
}

#[test]
fn settings_facts_put_the_label_at_the_start_and_the_value_at_the_end() {
    testing::steps(|case| {
        let t = case.tokens;
        for dir in DIRECTIONS {
            let mut h = testing::builder(t)
                .with_size(vec2(360.0, 120.0))
                .build_ui(move |ui| {
                    theme::set_direction(ui.ctx(), dir);
                    settings_facts(
                        ui,
                        &t,
                        &[
                            Fact::new("Plan", "Professional"),
                            Fact::mono("Organization ID", "org_01HZX3"),
                        ],
                    );
                });
            h.run_steps(3);
            let label = testing::text_span(&h, "Plan");
            let value = testing::text_span(&h, "Professional");
            if dir == theme::Direction::Rtl {
                assert!(label.1 > 360.0 - 40.0, "RTL label at the right: {label:?}");
                assert!(value.0 < 40.0, "RTL value at the left: {value:?}");
                case.snapshot(&mut h, "studio/settings-facts-rtl");
            } else {
                assert!(label.0 < 40.0, "LTR label at the left: {label:?}");
                assert!(value.1 > 360.0 - 40.0, "LTR value at the right: {value:?}");
            }
        }
    });
}

#[test]
fn the_composer_and_the_activity_line_start_at_the_start_edge() {
    testing::steps(|case| {
        let t = case.tokens;
        for dir in DIRECTIONS {
            let mut h = testing::builder(t)
                .with_size(vec2(420.0, 300.0))
                .build_ui(move |ui| {
                    theme::set_direction(ui.ctx(), dir);
                    chat_activity(ui, &t, "activity", "Thinking", "");
                    let mut state = ChatComposerState::default();
                    chat_composer(ui, &t, &mut state, "Ask a question");
                });
            h.run_steps(3);
            let activity = testing::text_span(&h, "Thinking");
            let hint = testing::text_span(&h, "Ask a question");
            if dir == theme::Direction::Rtl {
                assert!(
                    activity.0 > 420.0 / 2.0,
                    "RTL activity at the right: {activity:?}"
                );
                assert!(hint.1 > 420.0 / 2.0, "RTL hint hugs the right: {hint:?}");
                case.snapshot(&mut h, "studio/composer-activity-rtl");
            } else {
                assert!(
                    activity.1 < 420.0 / 2.0,
                    "LTR activity at the left: {activity:?}"
                );
                assert!(hint.0 < 420.0 / 2.0, "LTR hint hugs the left: {hint:?}");
            }
        }
    });
}
