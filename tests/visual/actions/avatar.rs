use egui::{pos2, vec2, Color32, Rect};
use tokito_ui::testing::inspect::*;
use tokito_ui::{components::*, testing};
/// R3: the old HSV formula gave pastel discs (white initials at 2.2:1). Every
/// avatar colour now carries white text at 4.5:1 or better, in both themes.
#[test]
fn every_avatar_colour_carries_white_initials_at_4_5_to_1() {
    testing::steps(|case| {
        let mut seen = std::collections::HashSet::new();
        {
            let t = case.tokens;
            for i in 0..400 {
                let c = avatar_color(&t, &format!("person-{i}@x.dev"));
                seen.insert(c);
                assert!(
                    testing::contrast(Color32::WHITE, c) >= 4.5,
                    "{c:?} has {:.2}:1 against white",
                    testing::contrast(Color32::WHITE, c)
                );
            }
        }
        assert_eq!(seen.len(), 8, "the whole palette is in use");
        case.render(
            "actions/every_avatar_colour_carries_white_initials_at_4_5_to_1",
            [360.0, 100.0],
            |ui, t| {
                ui.horizontal(|ui| {
                    for seed in ["Ada Lovelace", "Joel Libni", "joel@x.dev", "AL", "Tokito"] {
                        tokito_ui::components::actions::avatar::avatar(ui, t, seed, 40.0);
                    }
                });
            },
        );
    });
}

use egui::Shape;

#[test]
fn initials_from_names_and_emails() {
    testing::steps(|case| {
        assert_eq!(initials("Joel Libni"), "JL");
        assert_eq!(initials("  ada  "), "A");
        assert_eq!(initials("Ada B. Lovelace"), "AL");
        assert_eq!(initials("ada.lovelace@x.dev"), "AL");
        assert_eq!(initials("joel@x.dev"), "J");
        assert_eq!(initials("émile zola"), "ÉZ");
        assert_eq!(initials(""), "?");
        assert_eq!(initials("  "), "?");
        assert_eq!(initials("@x.dev"), "?");
        case.render(
            "actions/initials_from_names_and_emails",
            [360.0, 100.0],
            |ui, t| {
                ui.horizontal(|ui| {
                    for seed in ["Ada Lovelace", "Joel Libni", "joel@x.dev", "AL", "Tokito"] {
                        tokito_ui::components::actions::avatar::avatar(ui, t, seed, 40.0);
                    }
                });
            },
        );
    });
}

#[test]
fn avatar_color_is_stable_and_case_insensitive() {
    testing::steps(|case| {
        let palette = case.tokens;
        let t = palette;
        assert_eq!(
            avatar_color(&t, "Joel@X.dev"),
            avatar_color(&t, " joel@x.dev ")
        );
        let colours: std::collections::HashSet<_> =
            ["a", "b", "c", "d", "e", "f", "g", "h", "i", "j"]
                .iter()
                .map(|s| avatar_color(&t, s))
                .collect();
        assert!(colours.len() > 3, "seeds spread over several hues");
        case.render(
            "actions/avatar_color_is_stable_and_case_insensitive",
            [360.0, 100.0],
            |ui, t| {
                ui.horizontal(|ui| {
                    for seed in ["Ada Lovelace", "Joel Libni", "joel@x.dev", "AL", "Tokito"] {
                        tokito_ui::components::actions::avatar::avatar(ui, t, seed, 40.0);
                    }
                });
            },
        );
    });
}

// ---- pictures ------------------------------------------------------

/// Every shape one frame of `add` paints, flattened, plus the rect it was
/// given back.
use crate::avatar_helpers::*;
#[test]
fn avatar_shows_initials_with_no_picture() {
    testing::steps(|case| {
        let palette = case.tokens;
        let (ctx, t) = test_ctx(palette);
        let tex = test_texture(&ctx, 8, 8);
        let (shapes, _) = paint_frame(&ctx, |ui| {
            avatar_with_picture(ui, &t, "a@x.dev", "Ada Lovelace", None, 40.0).rect
        });
        assert!(has_text(&shapes), "initials are drawn");
        assert!(!has_texture_mesh(&shapes, tex.id()));
        case.render(
            "actions/avatar_shows_initials_with_no_picture",
            [360.0, 100.0],
            |ui, t| {
                ui.horizontal(|ui| {
                    for seed in ["Ada Lovelace", "Joel Libni", "joel@x.dev", "AL", "Tokito"] {
                        tokito_ui::components::actions::avatar::avatar(ui, t, seed, 40.0);
                    }
                });
            },
        );
    });
}

#[test]
fn avatar_draws_the_picture_instead_of_initials_once_loaded() {
    testing::steps(|case| {
        let palette = case.tokens;
        let (ctx, t) = test_ctx(palette);
        let tex = test_texture(&ctx, 8, 8);
        let pic = AvatarPicture::of(&tex);
        let (shapes, _) = paint_frame(&ctx, |ui| {
            avatar_with_picture(ui, &t, "a@x.dev", "Ada Lovelace", Some(pic), 40.0).rect
        });
        assert!(has_texture_mesh(&shapes, tex.id()), "picture is drawn");
        assert!(!has_text(&shapes), "no initials over a picture");
        snapshot_picture(
            case,
            "actions/avatar_draws_the_picture_instead_of_initials_once_loaded",
        );
    });
}

#[test]
fn a_wide_picture_is_cropped_to_a_centred_square() {
    testing::steps(|case| {
        let palette = case.tokens;
        let (ctx, _) = test_ctx(palette);
        let tex = test_texture(&ctx, 200, 100);
        let mesh = picture_mesh(
            Rect::from_min_size(pos2(0.0, 0.0), vec2(40.0, 40.0)),
            AvatarPicture::of(&tex),
            0.5,
        );
        for v in &mesh.vertices {
            assert!(v.uv.x >= 0.23 && v.uv.x <= 0.77, "u {}", v.uv.x);
            assert!(v.uv.y >= -0.03 && v.uv.y <= 1.03, "v {}", v.uv.y);
        }
        // The rim is feathered: the outermost ring is transparent.
        assert!(mesh
            .vertices
            .iter()
            .any(|v| v.color == Color32::TRANSPARENT));
        // Everything stays within half a pixel of the circle.
        for v in &mesh.vertices {
            assert!((v.pos - pos2(20.0, 20.0)).length() <= 20.51);
        }
        snapshot_picture(
            case,
            "actions/a_wide_picture_is_cropped_to_a_centred_square",
        );
    });
}

#[test]
fn the_feather_is_half_a_physical_pixel_at_any_scale() {
    testing::steps(|case| {
        let palette = case.tokens;
        let (ctx, _) = test_ctx(palette);
        let tex = test_texture(&ctx, 8, 8);
        let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(40.0, 40.0));
        for ppp in [1.0_f32, 2.0, 3.0] {
            let mesh = picture_mesh(rect, AvatarPicture::of(&tex), 0.5 / ppp);
            let far = mesh
                .vertices
                .iter()
                .map(|v| (v.pos - pos2(20.0, 20.0)).length())
                .fold(0.0_f32, f32::max);
            assert!((far - (20.0 + 0.5 / ppp)).abs() < 0.01, "ppp {ppp}: {far}");
        }
        snapshot_picture(
            case,
            "actions/the_feather_is_half_a_physical_pixel_at_any_scale",
        );
    });
}

#[test]
fn a_picture_is_feathered_and_ringed_at_the_scale_it_is_painted_at() {
    testing::steps(|case| {
        let palette = case.tokens;
        let (ctx, t) = test_ctx(palette);
        ctx.set_pixels_per_point(2.0);
        let tex = test_texture(&ctx, 8, 8);
        let pic = AvatarPicture::of(&tex);
        let (shapes, rect) = paint_frame(&ctx, |ui| {
            avatar_with_picture(ui, &t, "a@x.dev", "Ada", Some(pic), 40.0).rect
        });
        let mesh = shapes
            .iter()
            .find_map(|s| match s {
                Shape::Mesh(m) if m.texture_id == tex.id() => Some(m.clone()),
                _ => None,
            })
            .expect("the picture mesh");
        let far = mesh
            .vertices
            .iter()
            .map(|v| (v.pos - rect.center()).length())
            .fold(0.0_f32, f32::max);
        assert!(
            (far - 20.25).abs() < 0.01,
            "feather reaches r + 0.25, got {far}"
        );
        let ring = shapes.iter().find_map(|s| match s {
            Shape::Circle(c) if c.stroke.width > 0.0 => Some(*c),
            _ => None,
        });
        let ring = ring.expect("a hairline ring is painted over a picture");
        assert!((ring.stroke.width - 0.5).abs() < 1e-4, "1 physical px");
        assert!((ring.radius - 19.75).abs() < 1e-3);
        // Initials: a filled disc and text, and no ring.
        let (plain, _) = paint_frame(&ctx, |ui| {
            avatar_with_picture(ui, &t, "a@x.dev", "Ada", None, 40.0).rect
        });
        assert!(
            !plain
                .iter()
                .any(|s| matches!(s, Shape::Circle(c) if c.stroke.width > 0.0)),
            "no ring without a picture"
        );
        snapshot_picture(
            case,
            "actions/a_picture_is_feathered_and_ringed_at_the_scale_it_is_painted_at",
        );
    });
}

fn has_text(shapes: &[egui::Shape]) -> bool {
    shapes.iter().any(|s| matches!(s, egui::Shape::Text(_)))
}

/// Records an avatar that shows a picture. The texture handle outlives the frames, so the
/// picture is really there, and the frame is checked for it before it is recorded.
fn snapshot_picture(case: &mut testing::Steps, name: &str) {
    let t = case.tokens;
    let texture = std::cell::RefCell::new(None);
    let mut h = testing::builder(t)
        .with_size(vec2(360.0, 100.0))
        .build_ui(|ui| {
            let mut slot = texture.borrow_mut();
            let tex = slot.get_or_insert_with(|| test_texture(ui.ctx(), 32, 16));
            let picture = Some(AvatarPicture::of(tex));
            avatar_with_picture(ui, &t, "ada@example.com", "Ada Lovelace", picture, 40.0);
        });
    h.run_steps(3);
    let id = texture.borrow().as_ref().expect("texture").id();
    let mut drawn = false;
    testing::visit_shapes(h.output(), |shape| {
        if let Shape::Mesh(m) = shape {
            drawn |= m.texture_id == id;
        }
    });
    assert!(drawn, "{name}: the picture is in the frame");
    case.snapshot(&mut h, name);
}

/// `Avatar::square(true)` paints a rounded square, not a disc: a textured
/// rounded rect (no picture mesh) with the org mark's corner radius and a
/// hairline edge, or a filled rounded rect under the initials.
#[test]
fn a_square_avatar_is_a_textured_rounded_rect_not_a_disc() {
    testing::steps(|case| {
        let palette = case.tokens;
        let (ctx, t) = test_ctx(palette);
        let tex = test_texture(&ctx, 8, 8);
        let pic = AvatarPicture::of(&tex);
        let radius = (40.0 * t.sizes.org_mark_radius_ratio).round() as u8;

        let (shapes, _) = paint_frame(&ctx, |ui| {
            Avatar::new("a@x.dev")
                .initials("Ada")
                .picture(Some(pic))
                .diameter(40.0)
                .square(true)
                .show(ui, &t)
                .rect
        });
        assert!(
            !has_texture_mesh(&shapes, tex.id()),
            "a square picture is not the disc mesh"
        );
        assert!(
            !shapes.iter().any(|s| matches!(s, Shape::Circle(_))),
            "no disc outline"
        );
        let textured = shapes.iter().find_map(|s| match s {
            Shape::Rect(r) if r.fill_texture_id() == tex.id() => Some(r.clone()),
            _ => None,
        });
        let textured = textured.expect("a textured rounded rect");
        assert_eq!(textured.corner_radius, egui::CornerRadius::same(radius));
        assert!(
            shapes.iter().any(|s| matches!(
                s,
                Shape::Rect(r) if r.fill_texture_id() != tex.id() && r.stroke.width > 0.0
            )),
            "a hairline edge over the picture"
        );

        let (shapes, _) = paint_frame(&ctx, |ui| {
            Avatar::new("a@x.dev")
                .initials("Ada")
                .diameter(40.0)
                .square(true)
                .show(ui, &t)
                .rect
        });
        assert!(
            !shapes.iter().any(|s| matches!(s, Shape::Circle(_))),
            "initials sit on a square, not a disc"
        );
        assert!(shapes.iter().any(|s| matches!(
            s,
            Shape::Rect(r) if r.fill == avatar_color(&t, "a@x.dev")
                && r.corner_radius == egui::CornerRadius::same(radius)
        )));
        assert!(has_text(&shapes), "the initials are drawn");

        let texture = std::cell::RefCell::new(None);
        let mut h = testing::builder(palette)
            .with_size(vec2(200.0, 80.0))
            .build_ui(|ui| {
                let mut slot = texture.borrow_mut();
                let tex = slot.get_or_insert_with(|| test_texture(ui.ctx(), 32, 16));
                let picture = Some(AvatarPicture::of(tex));
                ui.horizontal(|ui| {
                    let _ = Avatar::new("a@x.dev")
                        .initials("Ada")
                        .diameter(40.0)
                        .show(ui, &t);
                    let _ = Avatar::new("a@x.dev")
                        .initials("Ada")
                        .diameter(40.0)
                        .square(true)
                        .show(ui, &t);
                    let _ = Avatar::new("a@x.dev")
                        .picture(picture)
                        .diameter(40.0)
                        .square(true)
                        .show(ui, &t);
                });
            });
        h.run_steps(3);
        case.snapshot(
            &mut h,
            "actions/a_square_avatar_is_a_textured_rounded_rect_not_a_disc",
        );
    });
}
