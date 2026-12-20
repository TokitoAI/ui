//! Drawer: four directions, the handle, snap points, drag, fling and keys.
use egui::{vec2, Key, Pos2, Role};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;
use tokito_ui::{components::*, testing, Tokens};

#[derive(Clone, Copy)]
struct Cfg {
    side: SheetSide,
    handle: bool,
    snaps: &'static [f32],
    initial: usize,
}

struct State {
    cfg: Cfg,
    open: bool,
    snap: Option<usize>,
    closed: Option<DismissReason>,
    rect: Option<egui::Rect>,
}

const WINDOW: egui::Vec2 = vec2(640.0, 420.0);

fn base(side: SheetSide) -> Cfg {
    Cfg {
        side,
        handle: true,
        snaps: &[0.4, 1.0],
        initial: 0,
    }
}

fn harness<'a>(t: Tokens, cfg: Cfg) -> Harness<'a, State> {
    let mut h = testing::builder(t).with_size(WINDOW).build_ui_state(
        move |ui, s: &mut State| {
            ui.label("Inbox");
            if ui.button("Open drawer").clicked() {
                s.open = true;
            }
            let out = Drawer::new("details")
                .direction(s.cfg.side)
                .title("Message details")
                .description("From the project team.")
                .handle(s.cfg.handle)
                .snap_points(s.cfg.snaps)
                .initial_snap(s.cfg.initial)
                .open(&mut s.open)
                .show(ui.ctx(), &t, |ui| {
                    ui.label("Quarterly numbers are attached.");
                    ui.label("Reply by Friday.");
                });
            s.snap = out.snap;
            s.rect = out.rect;
            if out.closed.is_some() {
                s.closed = out.closed;
            }
        },
        State {
            cfg,
            open: true,
            snap: None,
            closed: None,
            rect: None,
        },
    );
    h.run_steps(5);
    h
}

fn handle_center(h: &Harness<'_, State>) -> Pos2 {
    h.get_by_label("Resize drawer").rect().center()
}

fn press(h: &mut Harness<'_, State>, at: Pos2) {
    h.event(egui::Event::PointerMoved(at));
    h.run_steps(1);
    h.event(egui::Event::PointerButton {
        pos: at,
        button: egui::PointerButton::Primary,
        pressed: true,
        modifiers: egui::Modifiers::NONE,
    });
    h.run_steps(1);
}

fn move_to(h: &mut Harness<'_, State>, to: Pos2, steps: usize) {
    for _ in 0..steps {
        h.event(egui::Event::PointerMoved(to));
        h.run_steps(1);
    }
}

fn release(h: &mut Harness<'_, State>, at: Pos2) {
    h.event(egui::Event::PointerButton {
        pos: at,
        button: egui::PointerButton::Primary,
        pressed: false,
        modifiers: egui::Modifiers::NONE,
    });
    h.run_steps(4);
}

fn extent(h: &Harness<'_, State>) -> f32 {
    h.state().rect.expect("open").height()
}

#[test]
fn a_drawer_comes_from_each_direction() {
    testing::steps(|case| {
        let t = case.tokens;
        for (name, side) in [
            ("bottom", SheetSide::Bottom),
            ("top", SheetSide::Top),
            ("left", SheetSide::Left),
            ("right", SheetSide::Right),
        ] {
            let mut h = harness(t, base(side));
            let node = h.get_by_role_and_label(Role::Dialog, "Message details");
            assert!(node.accesskit_node().is_modal());
            assert_eq!(
                node.accesskit_node().data().label(),
                Some("Message details")
            );
            let rect = h.state().rect.expect("open");
            match side {
                SheetSide::Bottom => assert!((rect.bottom() - WINDOW.y).abs() < 1.0),
                SheetSide::Top => assert!(rect.top().abs() < 1.0),
                SheetSide::Left => assert!(rect.left().abs() < 1.0),
                _ => assert!((rect.right() - WINDOW.x).abs() < 1.0),
            }
            case.snapshot(&mut h, &format!("overlays/drawer-{name}"));
        }
    });
}

#[test]
fn a_drawer_without_a_handle_rests_at_its_largest_point() {
    testing::steps(|case| {
        let t = case.tokens;
        let cfg = Cfg {
            handle: false,
            ..base(SheetSide::Bottom)
        };
        let mut h = harness(t, cfg);
        assert!(h.query_by_label("Resize drawer").is_none());
        assert_eq!(h.state().snap, Some(1));
        case.snapshot(&mut h, "overlays/drawer-no-handle");
    });
}

#[test]
fn each_snap_point_is_a_resting_size() {
    testing::steps(|case| {
        let t = case.tokens;
        let largest = WINDOW.y * overlay_tokens(&egui::Context::default()).sheet_max_fraction;
        for (name, initial, fraction) in [("small", 0, 0.4), ("full", 1, 1.0)] {
            let mut h = harness(
                t,
                Cfg {
                    initial,
                    ..base(SheetSide::Bottom)
                },
            );
            assert_eq!(h.state().snap, Some(initial));
            let want = largest * fraction;
            assert!(
                (extent(&h) - want).abs() < 1.0,
                "{name}: {} vs {want}",
                extent(&h)
            );
            case.snapshot(&mut h, &format!("overlays/drawer-snap-{name}"));
        }
    });
}

#[test]
fn dragging_the_handle_resizes_and_release_snaps_to_the_nearest_point() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = harness(t, base(SheetSide::Bottom));
        let start = extent(&h);
        let grab = handle_center(&h);
        press(&mut h, grab);
        move_to(&mut h, grab + vec2(0.0, -30.0), 3);
        h.run_steps(2);
        assert!(
            extent(&h) > start + 20.0,
            "the drawer follows the pointer up"
        );
        case.snapshot(&mut h, "overlays/drawer-dragging");
        let to = grab + vec2(0.0, -180.0);
        move_to(&mut h, to, 3);
        release(&mut h, to);
        assert_eq!(
            h.state().snap,
            Some(1),
            "released near the top, snaps to full"
        );
        let full = WINDOW.y * overlay_tokens(&h.ctx).sheet_max_fraction;
        assert!((extent(&h) - full).abs() < 1.0);
        case.snapshot(&mut h, "overlays/drawer-snapped-up");
    });
}

#[test]
fn dragging_past_the_threshold_dismisses_and_a_short_drag_springs_back() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = harness(t, base(SheetSide::Bottom));
        let start = extent(&h);
        let grab = handle_center(&h);
        press(&mut h, grab);
        let short = grab + vec2(0.0, 20.0);
        move_to(&mut h, short, 6);
        release(&mut h, short);
        assert!(h.state().open, "a short drag does not dismiss");
        assert_eq!(h.state().snap, Some(0));
        assert!((extent(&h) - start).abs() < 1.0, "springs back");

        let grab = handle_center(&h);
        press(&mut h, grab);
        let long = grab + vec2(0.0, start * 0.8);
        move_to(&mut h, long, 8);
        case.snapshot(&mut h, "overlays/drawer-dragging-to-dismiss");
        move_to(&mut h, long, 30);
        release(&mut h, long);
        assert!(!h.state().open, "dragged below half the lowest point");
        assert_eq!(h.state().closed, Some(DismissReason::Programmatic));
        case.snapshot(&mut h, "overlays/drawer-dismissed-by-drag");
    });
}

#[test]
fn a_fast_fling_dismisses_even_after_a_short_drag() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = harness(t, base(SheetSide::Bottom));
        let grab = handle_center(&h);
        press(&mut h, grab);
        h.event(egui::Event::PointerMoved(grab + vec2(0.0, 24.0)));
        h.run_steps(1);
        let to = grab + vec2(0.0, 48.0);
        h.event(egui::Event::PointerMoved(to));
        h.run_steps(1);
        release(&mut h, to);
        assert!(!h.state().open, "flung faster than the velocity token");
        case.snapshot(&mut h, "overlays/drawer-flung-away");
    });
}

#[test]
fn the_handle_is_a_slider_the_arrow_keys_step_between_snap_points() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = harness(t, base(SheetSide::Bottom));
        let handle = h.get_by_role(Role::Slider);
        assert_eq!(
            handle.accesskit_node().data().label(),
            Some("Resize drawer")
        );
        assert_eq!(handle.accesskit_node().data().numeric_value(), Some(0.0));
        assert!(handle.is_focused(), "the handle is the first control");
        case.snapshot(&mut h, "overlays/drawer-handle-focus");

        h.key_press(Key::ArrowUp);
        h.run_steps(3);
        assert_eq!(h.state().snap, Some(1), "Up grows a bottom drawer");
        assert_eq!(
            h.get_by_role(Role::Slider)
                .accesskit_node()
                .data()
                .numeric_value(),
            Some(1.0)
        );
        case.snapshot(&mut h, "overlays/drawer-key-up");
        h.key_press(Key::ArrowDown);
        h.run_steps(3);
        assert_eq!(h.state().snap, Some(0));
        h.key_press(Key::End);
        h.run_steps(3);
        assert_eq!(h.state().snap, Some(1), "End goes to the largest");
        h.key_press(Key::Home);
        h.run_steps(3);
        assert_eq!(h.state().snap, Some(0), "Home goes to the smallest");
        case.snapshot(&mut h, "overlays/drawer-key-home");
    });
}

#[test]
fn a_side_drawer_grows_towards_the_screen_and_escape_dismisses() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = harness(t, base(SheetSide::Right));
        h.key_press(Key::ArrowLeft);
        h.run_steps(3);
        assert_eq!(h.state().snap, Some(1), "Left grows a right drawer");
        h.key_press(Key::Escape);
        h.run_steps(4);
        assert_eq!(h.state().closed, Some(DismissReason::Escape));
        assert!(!h.state().open);
        case.snapshot(&mut h, "overlays/drawer-right-escaped");
    });
}

#[test]
fn a_drawer_that_is_not_dismissible_ignores_escape_and_the_backdrop() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t).with_size(WINDOW).build_ui_state(
            move |ui, open: &mut bool| {
                let _ = Drawer::new("locked")
                    .title("Locked")
                    .dismissible(false)
                    .open(open)
                    .show(ui.ctx(), &t, |ui| {
                        ui.label("Body");
                    });
            },
            true,
        );
        h.run_steps(5);
        h.key_press(Key::Escape);
        h.run_steps(3);
        assert!(*h.state(), "Escape is ignored");
        case.snapshot(&mut h, "overlays/drawer-not-dismissible");
    });
}

#[test]
fn dialog_labels_name_an_untitled_drawer_and_its_handle() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut h = testing::builder(t).with_size(WINDOW).build_ui_state(
            move |ui, open: &mut bool| {
                let mut labels = DialogLabels::default();
                labels.drawer = "Tiroir".to_owned();
                labels.resize_drawer = "Redimensionner le tiroir".to_owned();
                let _ = Drawer::new("details")
                    .labels(labels)
                    .open(open)
                    .show(ui.ctx(), &t, |ui| {
                        ui.label("Contenu");
                    });
            },
            true,
        );
        h.run_steps(5);
        h.get_by_role_and_label(Role::Dialog, "Tiroir");
        let handle = h.get_by_role_and_label(Role::Slider, "Redimensionner le tiroir");
        assert_eq!(handle.accesskit_node().data().role(), Role::Slider);
        assert!(h.query_by_label("Drawer").is_none(), "the default is gone");
        assert!(
            h.query_by_label("Resize drawer").is_none(),
            "the default is gone"
        );
        case.snapshot(&mut h, "overlays/drawer-labels");
    });
}

/// V6: a drawer's header is its title and description alone: it has no close button, and its
/// title row keeps the title's own height (`each_snap_point_is_a_resting_size` holds the size).
#[test]
fn a_drawer_header_has_no_close_button() {
    for t in [Tokens::dark(), Tokens::light()] {
        let h = harness(t, base(SheetSide::Bottom));
        assert!(
            h.query_by_label("Close").is_none(),
            "the drawer has no close button"
        );
    }
}

#[test]
fn the_handle_ring_stays_inside_the_drawer_and_clear_of_the_body() {
    for t in [Tokens::dark(), Tokens::light()] {
        for side in [
            SheetSide::Bottom,
            SheetSide::Top,
            SheetSide::Left,
            SheetSide::Right,
        ] {
            let mut h = harness(t, base(side));
            h.get_by_label("Resize drawer").focus();
            h.run_steps(3);
            let rings = testing::ring_rects(&h);
            assert_eq!(rings.len(), 1, "one focused handle, one ring");
            let ring = rings[0].0;
            let drawer = h.state().rect.expect("open");
            assert!(
                drawer.shrink(t.spacing.s1).expand(0.5).contains_rect(ring),
                "{side:?}: ring {ring:?} reaches the edge of the drawer {drawer:?}"
            );
            // The dialog and its title carry the same name; the title is the smaller.
            let title = h
                .get_all_by_label("Message details")
                .map(|n| n.rect())
                .min_by(|a, b| a.area().total_cmp(&b.area()))
                .expect("the title");
            match side {
                SheetSide::Bottom => assert!(
                    title.top() >= ring.bottom() + t.spacing.s1 - 0.5,
                    "the title at {} touches the ring ending at {}",
                    title.top(),
                    ring.bottom()
                ),
                SheetSide::Right => assert!(
                    title.left() >= ring.right() + t.spacing.s1 - 0.5,
                    "the title at {} touches the ring ending at {}",
                    title.left(),
                    ring.right()
                ),
                _ => {}
            }
        }
    }
}

/// The fade painted at a clipped body edge: a mesh from the surface fill to
/// clear, as tall as `spacing.s3`.
fn fade_meshes(h: &Harness<'_, State>, t: &Tokens) -> Vec<egui::Rect> {
    let mut out = Vec::new();
    testing::visit_shapes(h.output(), |shape| {
        if let egui::Shape::Mesh(m) = shape {
            let opaque = m
                .vertices
                .iter()
                .filter(|v| v.color == t.colors.background)
                .count();
            let clear = m.vertices.iter().filter(|v| v.color.a() == 0).count();
            if m.vertices.len() == 4 && opaque == 2 && clear == 2 {
                out.push(m.calc_bounds());
            }
        }
    });
    out
}

#[test]
fn a_clipped_body_fades_into_the_surface_at_a_snap_point() {
    for t in [Tokens::dark(), Tokens::light()] {
        let small = harness(
            t,
            Cfg {
                initial: 0,
                ..base(SheetSide::Bottom)
            },
        );
        let fades = fade_meshes(&small, &t);
        assert_eq!(fades.len(), 1, "a fade where the body is cut off");
        assert!(
            (fades[0].height() - t.spacing.s3).abs() <= 0.5,
            "the fade is {} tall",
            fades[0].height()
        );
        let drawer = small.state().rect.expect("open");
        assert!(
            drawer.contains_rect(fades[0]),
            "{:?} in {drawer:?}",
            fades[0]
        );
        let full = harness(
            t,
            Cfg {
                initial: 1,
                ..base(SheetSide::Bottom)
            },
        );
        assert!(
            fade_meshes(&full, &t).is_empty(),
            "nothing is cut off at the full size, so nothing fades"
        );
    }
}

#[test]
fn quiet_surfaces_keep_the_resize_handle_visible() {
    for t in [Tokens::dark(), Tokens::light()] {
        let render = |p: Tokens| {
            let mut h = harness(p, base(SheetSide::Bottom));
            let center = handle_center(&h) * h.ctx.pixels_per_point();
            let image = h.render().unwrap();
            *image.get_pixel(center.x as u32, center.y as u32)
        };
        assert_eq!(render(t).0, t.colors.border_strong.to_array());
        assert_eq!(render(t), render(t.with_quiet_surfaces()));
    }
}
