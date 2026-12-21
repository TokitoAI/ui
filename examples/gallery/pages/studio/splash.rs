//! The loading screen: the intro, frozen on the hold, with a replay button.
use super::super::super::c;
use eframe::egui;
use tokito_ui::studio::{SplashIntro, SplashStatus};
use tokito_ui::Tokens;

/// The time the preview is frozen at: the hold, with the ring.
const HOLD_T: f64 = 6.5;

/// The intro, and whether it is playing live (after "Replay").
#[derive(Default)]
pub(crate) struct SplashDemo {
    intro: Option<SplashIntro>,
    live: bool,
}

pub(super) fn show(ui: &mut egui::Ui, t: &Tokens, demo: &mut SplashDemo) {
    c::section_header(ui, t, "Loading screen", None);
    ui.add_space(t.spacing.s2_5);
    ui.label("The intro in a fixed 640 by 360 area, frozen on the hold. Replay plays it live");
    ui.add_space(t.spacing.s2);

    let replay = c::text_button(
        ui,
        t,
        c::ButtonKind::Secondary,
        "Replay",
        t.sizes.control_sm,
    )
    .clicked();
    if replay || demo.intro.is_none() {
        let mut intro = SplashIntro::new(ui.ctx());
        if !replay {
            intro.set_frozen_time(Some(HOLD_T));
        }
        demo.live = replay;
        demo.intro = Some(intro);
    }
    ui.add_space(t.spacing.s2);

    let (rect, _) = ui.allocate_exact_size(egui::vec2(640.0, 360.0), egui::Sense::hover());
    if let Some(intro) = demo.intro.as_mut() {
        let mut area = ui.new_child(egui::UiBuilder::new().max_rect(rect));
        area.set_clip_rect(rect);
        // Not ready, so it holds on the lockup with the scan line.
        let status = intro.ui(&mut area, false);
        debug_assert_ne!(status, SplashStatus::Docking);
    }
    ui.add_space(t.spacing.s2);
}
