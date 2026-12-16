//! The open-state API: `any_open`, `is_open`, `set_open` and `close_all`
//! drive uncontrolled overlays from outside, and a tooltip is open without
//! owning the keyboard.
use egui::accesskit::Role;
use egui::{pos2, vec2, Id, Rect};
use egui_kittest::kittest::Queryable;
use egui_kittest::Harness;
use tokito_ui::components::overlays::{any_open, close_all, is_open, set_open};
use tokito_ui::components::*;
use tokito_ui::{testing, Tokens};

const POPOVER: &str = "api-popover";
const MENU: &str = "api-menu";

#[derive(Default)]
struct Ids {
    tooltip: Option<Id>,
}

fn button_at(ui: &mut egui::Ui, x: f32, label: &str) -> egui::Response {
    ui.put(
        Rect::from_min_size(pos2(x, 16.0), vec2(110.0, 28.0)),
        egui::Button::new(label),
    )
}

fn harness(t: Tokens) -> Harness<'static, Ids> {
    let mut h = testing::builder(t)
        .with_size(vec2(520.0, 220.0))
        .build_ui_state(
            move |ui, ids: &mut Ids| {
                let trigger = button_at(ui, 8.0, "Popover");
                let _ = Popover::new(POPOVER).accessible_name("Popover panel").show(
                    &trigger,
                    &t,
                    |ui| {
                        ui.label("Panel body");
                    },
                );
                let trigger = button_at(ui, 188.0, "Menu");
                let _ =
                    DropdownMenu::new(MENU)
                        .label("Actions")
                        .modal(false)
                        .show(&trigger, &t, |m| {
                            m.item(MenuItem::new("Rename"));
                            m.item(MenuItem::new("Delete"));
                        });
                let trigger = button_at(ui, 368.0, "Hint");
                Tooltip::new("A short hint").show(&trigger, &t);
                ids.tooltip = Some(trigger.id.with("tokito_ui.tooltip"));
            },
            Ids::default(),
        );
    h.run_steps(4);
    h
}

fn popover() -> Id {
    Id::unique(POPOVER)
}

fn menu() -> Id {
    Id::unique(MENU)
}

#[test]
fn the_open_state_api_opens_and_closes_uncontrolled_overlays() {
    testing::steps(|case| {
        let mut h = harness(case.tokens);
        let tooltip = h.state().tooltip.expect("the tooltip has an id");
        assert!(!any_open(&h.ctx));
        for id in [popover(), menu(), tooltip] {
            assert!(!is_open(&h.ctx, id));
        }
        case.snapshot(&mut h, "overlays/stack-api-closed");

        set_open(&h.ctx, popover(), true);
        h.run_steps(4);
        assert!(is_open(&h.ctx, popover()));
        assert!(!is_open(&h.ctx, menu()));
        assert!(any_open(&h.ctx));
        h.get_by_role_and_label(Role::Dialog, "Popover panel");

        set_open(&h.ctx, menu(), true);
        h.run_steps(4);
        assert!(is_open(&h.ctx, menu()));
        assert!(any_open(&h.ctx));
        h.get_by_label("Rename");
        case.snapshot(&mut h, "overlays/stack-api-open");

        close_all(&h.ctx);
        h.run_steps(4);
        assert!(!is_open(&h.ctx, popover()));
        assert!(!is_open(&h.ctx, menu()));
        assert!(!any_open(&h.ctx));
        assert!(h.query_by_label("Rename").is_none());
        assert!(h.query_by_role(Role::Dialog).is_none());
        case.snapshot(&mut h, "overlays/stack-api-closed-all");
    });
}

/// A tooltip is on screen, so it is open, but it does not take the keyboard:
/// a global shortcut may still act.
#[test]
fn a_tooltip_is_open_but_does_not_count_as_owning_keys() {
    testing::steps(|case| {
        let mut h = harness(case.tokens);
        let tooltip = h.state().tooltip.expect("the tooltip has an id");
        h.get_by_label("Hint").focus();
        h.run_steps(6);
        h.get_by_role_and_label(Role::Tooltip, "A short hint");
        assert!(is_open(&h.ctx, tooltip));
        assert!(!any_open(&h.ctx), "a tooltip does not own keys");
        case.snapshot(&mut h, "overlays/stack-api-tooltip");

        set_open(&h.ctx, popover(), true);
        h.run_steps(4);
        assert!(any_open(&h.ctx));
        close_all(&h.ctx);
        h.run_steps(4);
        assert!(!is_open(&h.ctx, popover()));
        assert!(!any_open(&h.ctx));
    });
}
