use tokito_ui::studio::*;
use tokito_ui::{components::*, testing};

use egui_kittest::kittest::Queryable;
use tokito_ui::studio::account::{
    account_slot_with, AccountExtras, AccountInfo, AccountOrg, AccountSlot,
};
use tokito_ui::studio::{inline_gate_with, InlineGate, InlineGateResponse};

fn option<'a>(label: &'a str, enabled: bool) -> PlanOption<'a> {
    {
        let mut options = PlanOption::new(
            tokito_ui::brand::PlanIcon::Bundled(tokito_ui::brand::Plan::Free),
            "Plan",
            "₹0",
            "forever",
            {
                let mut options = PlanButton::new(ButtonKind::Primary, label);
                options.enabled = enabled;
                options.busy = false;
                options
            },
        );
        options.badge = None;
        options.tax_line = None;
        options.features = &[];
        options.hint = None;
        options.error = None;
        options.recommended = false;
        options
    }
}

#[test]
fn a_disabled_plan_button_never_reports_a_click() {
    testing::steps(|case| {
        let palette = case.tokens;
        let mut clicks = [0usize; 2];
        let mut h = testing::builder(palette)
            .with_size(egui::vec2(600.0, 400.0))
            .build_ui_state(
                |ui, clicks: &mut [usize; 2]| {
                    let t = palette;
                    let [l, r] = plan_option_pair(
                        ui,
                        &t,
                        option("Current plan", false),
                        option("Upgrade to Pro", true),
                    );
                    clicks[0] += l.clicked() as usize;
                    clicks[1] += r.clicked() as usize;
                },
                clicks,
            );
        h.run();
        case.snapshot(
            &mut h,
            "studio/a_disabled_plan_button_never_reports_a_click-1-rest",
        );
        h.get_by_label("Current plan").click();
        h.run();
        case.snapshot_same(
            &mut h,
            "studio/a_disabled_plan_button_never_reports_a_click-2-click",
            "a disabled plan button does not react to a click",
        );
        h.get_by_label("Upgrade to Pro").click();
        h.run();
        clicks = *h.state();
        assert_eq!(clicks, [0, 1]);
        case.snapshot(
            &mut h,
            "studio/a_disabled_plan_button_never_reports_a_click",
        );
    });
}

#[test]
fn the_gate_reports_its_button_and_its_link_apart() {
    testing::steps(|case| {
        let palette = case.tokens;
        let mut h = testing::builder(palette)
            .with_size(egui::vec2(500.0, 300.0))
            .build_ui_state(
                |ui, got: &mut Vec<InlineGateResponse>| {
                    let t = palette;
                    let r = inline_gate_with(ui, &t, {
                        let mut options = InlineGate::new(
                            "You've used this week's 12 credits",
                            "Your message is kept.",
                        );
                        options.glyph = None;
                        options.note = None;
                        options.button = Some((ButtonKind::Primary, "Upgrade to Pro"));
                        options.link = Some("See usage");
                        options
                    });
                    if r != InlineGateResponse::default() {
                        got.push(r);
                    }
                },
                Vec::new(),
            );
        h.run();
        case.snapshot(
            &mut h,
            "studio/the_gate_reports_its_button_and_its_link_apart-1-rest",
        );
        h.get_by_label("See usage").click();
        h.run();
        case.snapshot(
            &mut h,
            "studio/the_gate_reports_its_button_and_its_link_apart-2-click",
        );
        h.get_by_label("Upgrade to Pro").click();
        h.run();
        assert_eq!(
            h.state().as_slice(),
            &[
                InlineGateResponse {
                    button: false,
                    link: true
                },
                InlineGateResponse {
                    button: true,
                    link: false
                },
            ]
        );
        case.snapshot(
            &mut h,
            "studio/the_gate_reports_its_button_and_its_link_apart",
        );
    });
}

#[test]
fn a_pill_link_is_a_link_that_clicks() {
    testing::steps(|case| {
        let palette = case.tokens;
        let mut h = testing::builder(palette)
            .with_size(egui::vec2(300.0, 60.0))
            .build_ui_state(
                |ui, (ready, n): &mut (bool, usize)| {
                    // Fonts apply from the next frame: draw nothing before.
                    if !*ready {
                        *ready = true;
                        return;
                    }
                    let t = palette;
                    let r = pill_link(ui, &t, {
                        let mut options = PillLink::new("Pro plan", PillTone::Neutral);
                        options.icon = Some(tokito_ui::brand::PlanIcon::Bundled(
                            tokito_ui::brand::Plan::Pro,
                        ));
                        options
                    });
                    *n += r.clicked() as usize;
                },
                (false, 0usize),
            );
        h.run();
        case.snapshot(&mut h, "studio/a_pill_link_is_a_link_that_clicks-1-rest");
        h.get_by_label("Pro plan").click();
        h.run();
        assert_eq!(h.state().1, 1);
        case.snapshot(&mut h, "studio/a_pill_link_is_a_link_that_clicks");
    });
}

/// The header sheds the ring before the chip loses its name.
#[test]
fn a_narrow_slot_sheds_the_usage_ring() {
    testing::steps(|case| {
        let palette = case.tokens;
        for (max_w, want_ring) in [(400.0, true), (60.0, false)] {
            let mut h = testing::builder(palette)
                .with_size(egui::vec2(500.0, 60.0))
                .build_ui_state(
                    move |ui, drawn: &mut Option<bool>| {
                        let t = palette;
                        let orgs = [AccountOrg::new("o", "Personal", true)];
                        let info = AccountInfo::new("Joel Libni", "joel@tokito.dev", &orgs);
                        let extras = {
                            let mut options = AccountExtras::default();
                            options.usage = Some(UsageRing::for_window(35, false, false));
                            options
                        };
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let out = account_slot_with(
                                ui,
                                &t,
                                "slot",
                                &AccountSlot::SignedIn(info),
                                max_w,
                                &extras,
                            );
                            *drawn = Some(out.usage.is_some());
                        });
                    },
                    None,
                );
            h.run();
            assert_eq!(*h.state(), Some(want_ring), "max_w {max_w}");
            case.snapshot(&mut h, &format!("studio/usage-slot-{max_w}"));
        }
    });
}

#[test]
fn a_busy_or_disabled_button_never_clicks() {
    testing::steps(|case| {
        let palette = case.tokens;
        use tokito_ui::components::{text_button_state, ButtonSize, ButtonState};
        let mut h = testing::builder(palette)
            .with_size(egui::vec2(500.0, 80.0))
            .build_ui_state(
                |ui, n: &mut [usize; 3]| {
                    let t = palette;
                    ui.horizontal(|ui| {
                        for (i, (label, state)) in [
                            ("Live", ButtonState::default()),
                            ("Busy", {
                                let mut options = ButtonState::default();
                                options.busy = true;
                                options
                            }),
                            ("Off", {
                                let mut options = ButtonState::default();
                                options.enabled = false;
                                options
                            }),
                        ]
                        .into_iter()
                        .enumerate()
                        {
                            let r = text_button_state(
                                ui,
                                &t,
                                ButtonKind::Secondary,
                                ButtonSize::Sm,
                                label,
                                state,
                            );
                            n[i] += r.clicked() as usize;
                        }
                    });
                },
                [0usize; 3],
            );
        h.run_steps(3);
        case.snapshot(
            &mut h,
            "studio/a_busy_or_disabled_button_never_clicks-1-rest",
        );
        for label in ["Live", "Busy", "Off"] {
            h.get_by_label(label).click();
            h.run_steps(3);
            let name = format!("studio/button-click-{label}");
            if label == "Live" {
                case.snapshot(&mut h, &name);
            } else {
                case.snapshot_same(
                    &mut h,
                    &name,
                    "a busy or a disabled button ignores the click, so the frame is the one before",
                );
            }
        }
        assert_eq!(*h.state(), [1, 0, 0]);
        case.snapshot_same(
            &mut h,
            "studio/a_busy_or_disabled_button_never_clicks",
            "nothing changed after the last ignored click",
        );
    });
}

#[test]
fn a_held_composer_keeps_the_draft_and_sends_nothing() {
    testing::steps(|case| {
        let palette = case.tokens;
        use tokito_ui::studio::{chat_composer, ChatComposerState};
        let state = {
            let mut options = ChatComposerState::default();
            options.text = "route the USB pair".into();
            options.held = true;
            options
        };
        let mut h = testing::builder(palette)
            .with_size(egui::vec2(500.0, 120.0))
            .build_ui_state(
                |ui, (ready, st, sent): &mut (bool, ChatComposerState, usize)| {
                    // Fonts apply from the next frame: draw nothing before.
                    if !*ready {
                        *ready = true;
                        return;
                    }
                    let t = palette;
                    if chat_composer(ui, &t, st, "Ask").is_some() {
                        *sent += 1;
                    }
                },
                (false, state, 0usize),
            );
        h.run();
        case.snapshot(
            &mut h,
            "studio/a_held_composer_keeps_the_draft_and_sends_nothing-1-rest",
        );
        h.get_by_label("Send").click();
        h.run();
        case.snapshot_same(
            &mut h,
            "studio/a_held_composer_keeps_the_draft_and_sends_nothing-2-click",
            "a held composer ignores the Send click, so nothing changes",
        );
        // Focus the editor, then press Enter: nothing is sent and the draft
        // gains no blank line.
        h.get_all_by_value("route the USB pair")
            .next()
            .expect("the editor")
            .click();
        h.run();
        case.snapshot(
            &mut h,
            "studio/a_held_composer_keeps_the_draft_and_sends_nothing-3-click",
        );
        h.key_press(egui::Key::Enter);
        h.run();
        case.snapshot(
            &mut h,
            "studio/a_held_composer_keeps_the_draft_and_sends_nothing-4-enter",
        );
        assert_eq!(h.state().2, 0);
        assert_eq!(h.state().1.text, "route the USB pair");
        // Shift+Enter still adds a line to the kept draft.
        h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::Enter);
        h.run();
        assert_eq!(h.state().2, 0);
        assert!(h.state().1.text.contains('\n'), "{:?}", h.state().1.text);
        case.snapshot(
            &mut h,
            "studio/a_held_composer_keeps_the_draft_and_sends_nothing",
        );
    });
}
