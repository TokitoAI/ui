use egui::{vec2, Ui};
use tokito_ui::studio::*;
use tokito_ui::testing::inspect::*;
use tokito_ui::{components::*, testing, theme, Tokens};

use egui_kittest::{kittest::Queryable, Harness};
use tokito_ui::icons::ph;

#[test]
fn a_label_change_fades_over_300ms_and_settles() {
    testing::steps(|case| {
        let palette = case.tokens;
        let mut a = SaveStatusAnim::settled(Some("Saved"), 40.0, 8.0);
        assert_eq!(
            a.advance(&palette, Some("Saved"), 10.0),
            1.0,
            "settled starts done"
        );
        let start = a.advance(&palette, Some("Saving"), 11.0);
        assert_eq!(start, 0.0);
        assert_eq!(a.from_w, a.last_w);
        let mid = a.advance(&palette, Some("Saving"), 11.15);
        assert!(mid > 0.3 && mid < 0.7, "mid-fade progress was {mid}");
        assert_eq!(a.advance(&palette, Some("Saving"), 11.3), 1.0);
        assert_eq!(a.prev.as_deref(), Some("Saved"));
        case.render(
            "studio/a_label_change_fades_over_300ms_and_settles",
            [360.0, 100.0],
            |ui, t| {
                save_status(
                    ui,
                    t,
                    "status",
                    &view(a.shown.as_deref(), SaveTone::Neutral),
                );
            },
        );
    });
}

#[test]
fn reversing_a_collapse_keeps_gap_and_opacity_continuous() {
    testing::steps(|case| {
        let palette = case.tokens;
        let mut a = SaveStatusAnim::settled(Some("Saved"), 40.0, 8.0);
        a.advance(&palette, None, 1.0);
        // Halfway through the collapse, as the widget would have drawn it.
        a.last_gap = 4.0;
        a.last_alpha = 0.0;
        a.advance(&palette, Some("Saved"), 1.1);
        assert_eq!(a.from_gap, 4.0, "the gap restarted instead of continuing");
        a.last_alpha = 0.4;
        a.advance(&palette, Some("Other"), 1.2);
        assert_eq!(a.prev_alpha, 0.4, "the outgoing label popped to full");
        case.render(
            "studio/reversing_a_collapse_keeps_gap_and_opacity_continuous",
            [360.0, 100.0],
            |ui, t| {
                save_status(
                    ui,
                    t,
                    "status",
                    &view(a.shown.as_deref(), SaveTone::Neutral),
                );
            },
        );
    });
}

#[test]
fn collapsing_the_label_is_faster_than_a_cross_fade() {
    testing::steps(|case| {
        let palette = case.tokens;
        let mut a = SaveStatusAnim::settled(Some("Saved"), 40.0, 8.0);
        a.advance(&palette, None, 1.0);
        assert_eq!(a.advance(&palette, None, 1.2), 1.0, "collapse takes 200 ms");
        let mut b = SaveStatusAnim::settled(Some("Saved"), 40.0, 8.0);
        b.advance(&palette, Some("Saving"), 1.0);
        assert!(b.advance(&palette, Some("Saving"), 1.2) < 1.0);
        case.render(
            "studio/collapsing_the_label_is_faster_than_a_cross_fade",
            [360.0, 100.0],
            |ui, t| {
                save_status(
                    ui,
                    t,
                    "status",
                    &view(a.shown.as_deref(), SaveTone::Neutral),
                );
            },
        );
    });
}

#[test]
fn a_change_mid_fade_starts_from_the_width_on_screen() {
    testing::steps(|case| {
        let palette = case.tokens;
        let mut a = SaveStatusAnim::settled(Some("Saved"), 40.0, 8.0);
        a.advance(&palette, Some("Saving"), 1.0);
        a.last_w = 55.0;
        a.advance(&palette, Some("Offline"), 1.1);
        assert_eq!(a.from_w, 55.0);
        assert_eq!(a.prev.as_deref(), Some("Saving"));
        case.render(
            "studio/a_change_mid_fade_starts_from_the_width_on_screen",
            [360.0, 100.0],
            |ui, t| {
                save_status(
                    ui,
                    t,
                    "status",
                    &view(a.shown.as_deref(), SaveTone::Neutral),
                );
            },
        );
    });
}

fn view<'a>(label: Option<&'a str>, tone: SaveTone) -> SaveStatusView<'a> {
    SaveStatusView::new(ph::CLOUD_CHECK, label, tone, false)
}

struct App {
    label: Option<&'static str>,
    tone: SaveTone,
    width: f32,
    clicks: u32,
    popover_clicks: u32,
}

fn harness(palette: Tokens, label: Option<&'static str>, tone: SaveTone) -> Harness<'static, App> {
    testing::builder(palette)
        .with_size(vec2(600.0, 300.0))
        .build_eframe(move |_| App {
            label,
            tone,
            width: 0.0,
            clicks: 0,
            popover_clicks: 0,
        })
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let t = theme::tokens(ui.ctx());

        ui.horizontal(|ui| {
            let r = save_status(ui, &t, "s", &view(self.label, self.tone));
            self.width = r.rect.width();
            if r.clicked() {
                self.clicks += 1;
            }
            popover(&r, "pop", 200.0, |ui| {
                if text_button(ui, &t, ButtonKind::Secondary, "Retry now", 28.0).clicked() {
                    self.popover_clicks += 1;
                }
            });
        });
    }
}

#[test]
fn width_eases_to_the_new_label_and_the_dot_adds_room() {
    testing::steps(|case| {
        let palette = case.tokens;
        let mut h = harness(palette, Some("Saved"), SaveTone::Neutral);
        testing::enable_motion(&h);
        h.run_steps(3);
        case.snapshot(
            &mut h,
            "studio/width_eases_to_the_new_label_and_the_dot_adds_room-1-rest",
        );
        let saved = h.state().width;
        h.state_mut().label = Some("Offline, your work is safe");
        h.step();
        let first = h.state().width;
        assert!(
            (first - saved).abs() < 0.5,
            "width jumped from {saved} to {first}"
        );
        case.snapshot_same(
            &mut h,
            "studio/save-status-transition-start",
            "the width has not started to ease on the first step, so the frame is the rest frame",
        );
        h.run_steps(9);
        assert!(h.state().width > saved);
        case.snapshot(&mut h, "studio/save-status-transition-midpoint");
        h.run_steps(15);
        case.snapshot(
            &mut h,
            "studio/width_eases_to_the_new_label_and_the_dot_adds_room-2-state",
        );
        let wide = h.state().width;
        assert!(wide > saved + 40.0, "{wide} vs {saved}");
        h.state_mut().label = None;
        h.run_steps(24);
        case.snapshot(
            &mut h,
            "studio/width_eases_to_the_new_label_and_the_dot_adds_room-3-state",
        );
        let glyph_only = h.state().width;
        assert!(glyph_only < saved, "{glyph_only} vs {saved}");
        h.state_mut().tone = SaveTone::Attention;
        h.run_steps(2);
        assert!((h.state().width - glyph_only - 14.0).abs() < 0.5);
        case.snapshot(
            &mut h,
            "studio/width_eases_to_the_new_label_and_the_dot_adds_room",
        );
    });
}

#[test]
fn clicking_requests_the_popover_which_stays_open_for_inner_clicks() {
    testing::steps(|case| {
        let palette = case.tokens;
        let mut h = harness(palette, Some("Saved"), SaveTone::Neutral);
        h.run_steps(3);
        case.snapshot(
            &mut h,
            "studio/clicking_requests_the_popover_which_stays_open_for_inner_clicks-1-rest",
        );
        h.get_by_role_and_label(egui::accesskit::Role::Button, "Saved")
            .click();
        h.run_steps(3);
        case.snapshot(
            &mut h,
            "studio/clicking_requests_the_popover_which_stays_open_for_inner_clicks-2-click",
        );
        assert_eq!(h.state().clicks, 1);
        h.get_by_label("Retry now").click();
        h.run_steps(3);
        case.snapshot(
            &mut h,
            "studio/clicking_requests_the_popover_which_stays_open_for_inner_clicks-3-click",
        );
        assert_eq!(h.state().popover_clicks, 1);
        assert!(
            h.query_by_label("Retry now").is_some(),
            "popover closed on an inner click"
        );
        h.get_by_label("Retry now").click();
        h.run_steps(3);
        case.snapshot_same(
            &mut h,
            "studio/clicking_requests_the_popover_which_stays_open_for_inner_clicks-4-click",
            "a second inner click leaves the popover as the first one did",
        );
        assert_eq!(h.state().popover_clicks, 2);
        // The trigger toggles it closed. The open popover is labelled by the
        // trigger, so a label query alone finds the popover; ask for the button.
        h.get_by_role_and_label(egui::accesskit::Role::Button, "Saved")
            .click();
        h.run_steps(3);
        assert!(h.query_by_label("Retry now").is_none());
        case.snapshot(
            &mut h,
            "studio/clicking_requests_the_popover_which_stays_open_for_inner_clicks",
        );
    });
}

#[cfg(feature = "studio")]
#[test]
fn app_header_hands_back_the_status_response() {
    testing::steps(|case| {
        let palette = case.tokens;
        let t = palette;
        let mut name = String::from("Board");
        let mut editing = false;
        let mut got = false;

        let mut h = testing::builder(palette)
            .with_size(vec2(800.0, 200.0))
            .build_ui(|ui| {
                let v = view(Some("Saved"), SaveTone::Neutral);
                let a = tokito_ui::studio::studio_header(
                    ui,
                    &t,
                    &mut name,
                    &mut editing,
                    Some(&v),
                    "acct",
                    &tokito_ui::studio::AccountSlot::Gear,
                );
                got = a.status_response.is_some();
                let none = tokito_ui::studio::studio_header(
                    ui,
                    &t,
                    &mut name,
                    &mut editing,
                    None,
                    "acct",
                    &tokito_ui::studio::AccountSlot::Gear,
                );
                assert!(none.status_response.is_none());
            });
        h.run_steps(3);
        case.snapshot(&mut h, "studio/app_header_hands_back_the_status_response");
        drop(h);
        assert!(got);
    });
}
