//! The loading-screen intro, frozen: mid-print, the hold with the ring, and the
//! dock onto the brand tile.
use tokito_ui::studio::{SplashIntro, SplashStatus};
use tokito_ui::{brand_tile, testing, Tokens};

/// The intro (made on the first frame) and the status of the last frame.
type State = (Option<SplashIntro>, Option<SplashStatus>);

fn harness(t: Tokens) -> egui_kittest::Harness<'static, State> {
    testing::builder(t)
        .with_size([640.0, 360.0])
        .build_ui_state(
            |ui, (intro, status): &mut State| {
                let intro = intro.get_or_insert_with(|| SplashIntro::new(ui.ctx()));
                // The brand tile first: the dock lands on its mark.
                brand_tile(ui, 36.0);
                *status = Some(intro.ui(ui, true));
            },
            (None, None),
        )
}

#[test]
fn frozen_frames_show_the_print_and_the_hold_with_the_ring() {
    testing::steps(|case| {
        let mut h = harness(case.tokens);
        h.run_steps(2);
        for (t, name) in [(4.6, "studio/splash_print"), (6.5, "studio/splash_hold")] {
            h.state_mut().0.as_mut().unwrap().set_frozen_time(Some(t));
            h.run_steps(3);
            assert_eq!(h.state().1, Some(SplashStatus::Showing));
            case.snapshot(&mut h, name);
        }
    });
}

#[test]
fn the_dock_lands_on_the_brand_tile() {
    testing::steps(|case| {
        let mut h = harness(case.tokens);
        h.run_steps(2);
        h.state_mut().0.as_mut().unwrap().set_frozen_dock(Some(0.7));
        h.run_steps(3);
        assert_eq!(h.state().1, Some(SplashStatus::Docking));
        case.snapshot(&mut h, "studio/splash_dock");
    });
}
