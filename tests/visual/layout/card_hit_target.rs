use egui::{vec2, Pos2, Rect};
use egui_kittest::kittest::{NodeT, Queryable};
use tokito_ui::{components::*, testing};

struct State {
    opened: usize,
    child_clicks: usize,
    label: Rect,
    child: Rect,
    body: Pos2,
}

impl Default for State {
    fn default() -> Self {
        Self {
            opened: 0,
            child_clicks: 0,
            label: Rect::NOTHING,
            child: Rect::NOTHING,
            body: Pos2::ZERO,
        }
    }
}

#[test]
fn captions_open_card_but_nested_buttons_do_not_47() {
    testing::steps(|case| {
        let palette = case.tokens;
        let mut h = testing::builder(palette)
            .with_size(vec2(400.0, 240.0))
            .build_ui_state(
                |ui, state: &mut State| {
                    let t = palette;
                    let response = card(ui, &t, "Open power supply", vec2(320.0, 180.0), |ui| {
                        state.label = ui.label("Project name").rect;
                        let button = text_button(ui, &t, ButtonKind::Secondary, "Menu", 30.0);
                        state.child = button.rect;
                        if button.clicked() {
                            state.child_clicks += 1;
                        }
                    });
                    state.body = response.rect.right_bottom() - vec2(12.0, 12.0);
                    if response.clicked() {
                        state.opened += 1;
                    }
                },
                State::default(),
            );
        h.run_steps(2);
        assert_eq!(
            h.get_by_label("Open power supply").accesskit_node().role(),
            egui::accesskit::Role::Button
        );
        case.snapshot(
            &mut h,
            "layout/captions_open_card_but_nested_buttons_do_not_47-1-rest",
        );
        for (point, expected) in [(h.state().label.center(), 1), (h.state().body, 2)] {
            h.hover_at(point);
            h.run_steps(1);
            h.drag_at(point);
            h.run_steps(1);
            h.drop_at(point);
            h.run_steps(2);
            assert_eq!(h.state().opened, expected);
        }
        let point = h.state().child.center();
        h.hover_at(point);
        h.run_steps(1);
        case.snapshot(
            &mut h,
            "layout/captions_open_card_but_nested_buttons_do_not_47-5-hover",
        );
        h.drag_at(point);
        h.run_steps(1);
        case.snapshot(
            &mut h,
            "layout/captions_open_card_but_nested_buttons_do_not_47-6-drag",
        );
        h.drop_at(point);
        h.run_steps(2);
        assert_eq!(h.state().child_clicks, 1);
        assert_eq!(h.state().opened, 2, "child actions must not also navigate");
        case.snapshot(
            &mut h,
            "layout/captions_open_card_but_nested_buttons_do_not_47",
        );
    });
}
