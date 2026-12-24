use egui::vec2;
use tokito_ui::{components::*, icons, testing, Tokens};

use egui::Rect;
use egui_kittest::{
    kittest::{NodeT, Queryable},
    Harness,
};

struct State {
    out: BannerResponse,
    banner: Rect,
}

fn harness(
    palette: Tokens,
    width: f32,
    actions: BannerActions<'static>,
) -> Harness<'static, State> {
    testing::builder(palette)
        .with_size(vec2(width, 240.0))
        .build_ui_state(
            move |ui, state: &mut State| {
                let top = ui.cursor().top();
                let out = action_banner_with(
                    ui,
                    &palette,
                    BannerKind::Warning,
                    icons::ph::WARNING,
                    "You've been signed out",
                    "Your work is saved on this computer. Sign in to keep saving to Tokito Cloud.",
                    actions,
                );
                state.banner =
                    Rect::from_x_y_ranges(ui.min_rect().x_range(), top..=ui.min_rect().bottom());
                state.out.primary |= out.primary;
                state.out.secondary |= out.secondary;
                state.out.dismissed |= out.dismissed;
            },
            State {
                out: BannerResponse::default(),
                banner: Rect::NOTHING,
            },
        )
}

fn all() -> BannerActions<'static> {
    {
        let mut options = BannerActions::default();
        options.primary = Some((icons::ph::SIGN_IN, "Sign in"));
        options.secondary = Some("Later");
        options.dismissible = true;
        options
    }
}

/// A narrow window wraps the body; every control stays inside the banner.
#[test]
fn a_narrow_banner_keeps_its_controls_inside() {
    testing::steps(|case| {
        let palette = case.tokens;
        let mut h = harness(palette, 380.0, all());
        h.run();
        let banner = h.state().banner;
        for label in ["Sign in", "Later", "Dismiss"] {
            let rect = h.get_by_label(label).rect();
            assert!(
                banner.contains_rect(rect),
                "{label} at {rect:?} is outside the banner {banner:?}"
            );
        }
        let body = h.get_by_label_contains("Sign in to keep saving").rect();
        let sign_in = h.get_by_label("Sign in").rect();
        assert!(
            body.right() <= sign_in.left() || body.bottom() <= sign_in.top(),
            "the body runs under the buttons: {body:?} {sign_in:?}"
        );
        assert!(body.height() > 20.0, "the body did not wrap: {body:?}");
        case.snapshot(&mut h, "feedback/a_narrow_banner_keeps_its_controls_inside");
    });
}

#[test]
fn each_control_reports_its_click() {
    testing::steps(|case| {
        let palette = case.tokens;
        for (label, check) in [
            (
                "Sign in",
                (|o: &BannerResponse| o.primary) as fn(&BannerResponse) -> bool,
            ),
            ("Later", |o| o.secondary),
            ("Dismiss", |o| o.dismissed),
        ] {
            let mut h = harness(palette, 900.0, all());
            h.run();
            h.get_by_label(label).click();
            h.run();
            assert!(check(&h.state().out), "{label} click not reported");
            let others = [
                h.state().out.primary,
                h.state().out.secondary,
                h.state().out.dismissed,
            ];
            assert_eq!(
                others.iter().filter(|c| **c).count(),
                1,
                "{label}: {:?}",
                h.state().out
            );
            case.snapshot(&mut h, &format!("feedback/banner-click-{label}"));
        }
    });
}

/// Given a tall area, the banner is as tall as its text, and its
/// actions sit on the text's row, centred.
#[test]
fn a_banner_is_as_tall_as_its_text() {
    testing::steps(|case| {
        let palette = case.tokens;
        let mut h = harness(palette, 900.0, all());
        h.run();
        let banner = h.state().banner;
        assert!(banner.height() < 80.0, "the banner grew to {banner:?}");
        let title = h.get_by_label("You've been signed out").rect();
        let body = h.get_by_label_contains("Sign in to keep saving").rect();
        let text_mid = (title.top() + body.bottom()) / 2.0;
        let sign_in = h.get_by_label("Sign in").rect();
        assert!(
            (sign_in.center().y - text_mid).abs() < 3.0,
            "Sign in at {sign_in:?}, text centred at {text_mid}"
        );
        case.snapshot(&mut h, "feedback/a_banner_is_as_tall_as_its_text");
    });
}

#[test]
fn without_the_flag_there_is_no_dismiss() {
    testing::steps(|case| {
        let palette = case.tokens;
        let mut h = harness(palette, 900.0, BannerActions::default());
        h.run();
        assert!(h.query_by_label("Dismiss").is_none());
        case.snapshot(&mut h, "feedback/without_the_flag_there_is_no_dismiss");
    });
}

fn tooltip_harness(actions: BannerActions<'static>) -> Harness<'static, State> {
    let palette = Tokens::dark();
    testing::builder(palette)
        .with_size(vec2(640.0, 240.0))
        .build_ui_state(
            move |ui, state: &mut State| {
                ui.ctx()
                    .all_styles_mut(|s| s.interaction.tooltip_delay = 0.0);
                let out = action_banner_with(
                    ui,
                    &palette,
                    BannerKind::Warning,
                    icons::ph::WARNING,
                    "You've been signed out",
                    "Your work is saved on this computer. Sign in to keep saving to Tokito Cloud.",
                    actions,
                );
                state.out.secondary |= out.secondary;
            },
            State {
                out: BannerResponse::default(),
                banner: Rect::NOTHING,
            },
        )
}

const TIP: &str = "Bench supply, rev B power board (copy)";

fn painted_tip(actions: BannerActions<'static>) -> bool {
    let mut h = tooltip_harness(actions);
    h.run();
    h.hover_at(h.get_by_label("Later").rect().center());
    for _ in 0..6 {
        h.step();
    }
    testing::painted_text(&h)
        .iter()
        .any(|(text, _, _)| text == TIP)
}

#[test]
fn the_secondary_button_shows_its_tooltip() {
    let mut a = all();
    a.secondary_tooltip = Some(TIP);
    assert!(painted_tip(a), "the tooltip was not painted");
    let mut h = tooltip_harness(a);
    h.run();
    assert_eq!(
        h.get_by_label("Later")
            .accesskit_node()
            .data()
            .description(),
        Some(TIP),
        "the tooltip text must reach screen readers"
    );
}

#[test]
fn without_a_tooltip_the_secondary_shows_none() {
    let mut h = tooltip_harness(all());
    h.run();
    let before = testing::painted_text(&h);
    h.hover_at(h.get_by_label("Later").rect().center());
    for _ in 0..6 {
        h.step();
    }
    let after = testing::painted_text(&h);
    assert_eq!(before, after, "hovering showed a tooltip");
}
