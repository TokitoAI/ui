use tokito_ui::studio::*;
use tokito_ui::testing;
use tokito_ui::testing::inspect::*;

const ALL: [Plan; 3] = [Plan::Free, Plan::Pro, Plan::Team];

#[test]
fn only_the_launch_keys_have_a_bundled_icon() {
    testing::steps(|case| {
        assert_eq!(PlanIcon::for_key("free"), PlanIcon::Bundled(Plan::Free));
        assert_eq!(PlanIcon::for_key("pro"), PlanIcon::Bundled(Plan::Pro));
        assert_eq!(PlanIcon::for_key("team"), PlanIcon::Bundled(Plan::Team));
        assert_eq!(PlanIcon::for_key("enterprise"), PlanIcon::Mark);
        case.render(
            "studio/only_the_launch_keys_have_a_bundled_icon",
            [360.0, 100.0],
            |ui, t| {
                ui.horizontal(|ui| {
                    for key in ["free", "pro", "team", "unknown"] {
                        plan_icon(ui, t, PlanIcon::for_key(key), 32.0);
                    }
                });
            },
        );
    });
}

#[test]
fn every_rendering_decodes_at_its_height_and_the_box_aspect() {
    testing::steps(|case| {
        for plan in ALL {
            let set = match plan {
                Plan::Free => &FREE_PNG,
                Plan::Pro => &PRO_PNG,
                Plan::Team => &TEAM_PNG,
                _ => panic!("unlisted plan"),
            };
            for (i, px_h) in PLAN_PX.into_iter().enumerate() {
                let (h, png) = plan_png(plan, px_h);
                assert_eq!(h, px_h);
                assert_eq!(png, set[i], "{plan:?} @ {px_h}");
                let img = decode(png);
                assert_eq!(img.resolution()[1], px_h as usize, "{plan:?} #{i}");
                let w = (px_h as f32 * PLAN_ICON_ASPECT).round() as usize;
                assert_eq!(img.resolution()[0], w, "{plan:?} @ {px_h}");
                assert!(img.pixels().iter().any(|p| p.a() > 0), "{plan:?} @ {px_h}");
                // Free is a white mask, tinted at paint; the others carry colour.
                let coloured = img
                    .pixels()
                    .iter()
                    .any(|p| p.a() > 0 && (p.r() != p.g() || p.g() != p.b()));
                assert_eq!(coloured, plan != Plan::Free, "{plan:?} @ {px_h}");
                if plan == Plan::Free {
                    // White, alpha = coverage: premultiplied, every channel
                    // equals alpha.
                    assert!(
                        img.pixels().iter().all(|p| p.r() == p.a()),
                        "{plan:?} @ {px_h}"
                    );
                }
            }
        }
        case.render(
            "studio/every_rendering_decodes_at_its_height_and_the_box_aspect",
            [360.0, 100.0],
            |ui, t| {
                ui.horizontal(|ui| {
                    for key in ["free", "pro", "team", "unknown"] {
                        plan_icon(ui, t, PlanIcon::for_key(key), 32.0);
                    }
                });
            },
        );
    });
}

#[test]
fn a_size_between_renderings_uses_the_next_larger_one() {
    testing::steps(|case| {
        assert_eq!(plan_png(Plan::Pro, 20).0, 24);
        assert_eq!(plan_png(Plan::Pro, 1).0, 14);
        assert_eq!(plan_png(Plan::Pro, 200).0, 56);
        case.render(
            "studio/a_size_between_renderings_uses_the_next_larger_one",
            [360.0, 100.0],
            |ui, t| {
                ui.horizontal(|ui| {
                    for key in ["free", "pro", "team", "unknown"] {
                        plan_icon(ui, t, PlanIcon::for_key(key), 32.0);
                    }
                });
            },
        );
    });
}
