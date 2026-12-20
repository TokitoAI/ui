//! Visual polish for feedback: centring, alignment, edges and rings are asserted as geometry.
use egui::{vec2, Rect, Role};
use egui_kittest::kittest::{NodeT, Queryable};
use egui_kittest::Harness;
use tokito_ui::{components::*, icons::ph, testing, theme, Tokens};

const DIRECTIONS: [theme::Direction; 2] = [theme::Direction::Ltr, theme::Direction::Rtl];

fn centre_y(rect: Rect) -> f32 {
    rect.center().y
}

fn close(a: f32, b: f32, tolerance: f32, what: &str) {
    assert!(
        (a - b).abs() <= tolerance,
        "{what}: {a} and {b} differ by more than {tolerance}"
    );
}

fn dir_name(dir: theme::Direction) -> &'static str {
    if dir == theme::Direction::Rtl {
        "rtl"
    } else {
        "ltr"
    }
}

/// The colour a label is drawn in: the colour its galley carries, or the one it is painted with
/// when the galley leaves the choice to the painter, as a button's does.
fn drawn_colour<S>(h: &Harness<'_, S>, text: &str) -> egui::Color32 {
    let mut out = None;
    testing::visit_shapes(h.output(), |shape| {
        if let egui::Shape::Text(t) = shape {
            if t.galley.text() == text {
                let own = t.galley.job.sections.first().map(|s| s.format.color);
                out = Some(match own {
                    Some(c) if c != egui::Color32::PLACEHOLDER => c,
                    _ => t.override_text_color.unwrap_or(t.fallback_color),
                });
            }
        }
    });
    out.unwrap_or_else(|| panic!("`{text}` was not painted"))
}

fn toast_card<S>(h: &Harness<'_, S>, id: &str) -> Rect {
    h.ctx
        .memory(|m| m.area_rect(egui::Id::unique(id)))
        .expect("the toast area was painted")
}

/// V118, V125: the body of a status card starts under the title, on the start side, in both
/// directions, and the card's icon is the banner's icon size.
#[test]
fn status_card_body_starts_under_the_title() {
    testing::steps(|case| {
        let t = case.tokens;
        for dir in DIRECTIONS {
            let mut h = testing::builder(t)
                .with_size(vec2(360.0, 140.0))
                .build_ui(move |ui| {
                    theme::set_direction(ui.ctx(), dir);
                    let _ = status_card(
                        ui,
                        &t,
                        BannerKind::Warning,
                        ph::WARNING,
                        "Offline",
                        Some("Retry"),
                        |ui| ui.label("Working locally"),
                    );
                });
            h.run_steps(3);
            let card = h.get_by_role(Role::Status).rect();
            let title = testing::text_span(&h, "Offline");
            let body = testing::text_span(&h, "Working locally");
            let icon = testing::ink_rect(&h, ph::WARNING);
            assert!(icon.height() <= t.sizes.icon_button, "{icon:?}");
            if dir == theme::Direction::Rtl {
                close(body.1, title.1, 1.0, "RTL body and title right edges");
                assert!(
                    body.1 <= card.right() - t.spacing.s3 + 0.5,
                    "RTL body {body:?} reaches the card edge {card:?}"
                );
            } else {
                close(body.0, title.0, 1.0, "LTR body and title left edges");
            }
            case.snapshot(
                &mut h,
                &format!("feedback/polish-status-card-{}", dir_name(dir)),
            );
        }
    });
}

/// V122: a floating status card keeps the anchor offset as a margin on both sides.
#[test]
fn floating_status_keeps_its_margin_on_a_narrow_screen() {
    testing::steps(|case| {
        let t = case.tokens;
        for dir in DIRECTIONS {
            let screen = vec2(300.0, 200.0);
            let mut h = testing::builder(t).with_size(screen).build_ui(move |ui| {
                theme::set_direction(ui.ctx(), dir);
                let _ = status_overlay(
                    ui.ctx(),
                    &t,
                    "floating",
                    vec2(-t.spacing.s4, t.spacing.s4),
                    1000.0,
                    BannerKind::Warning,
                    ph::WARNING,
                    "Offline",
                    None,
                    |ui| ui.label("Working locally"),
                );
            });
            h.run_steps(4);
            let card = toast_card(&h, "floating");
            let inside =
                Rect::from_min_size(egui::Pos2::ZERO, screen).shrink2(vec2(t.spacing.s4, 0.0));
            assert!(
                inside.expand(0.5).contains_rect(card),
                "{card:?} outside {inside:?}"
            );
            case.snapshot(
                &mut h,
                &format!("feedback/polish-floating-status-{}", dir_name(dir)),
            );
        }
    });
}

fn banner_harness(t: Tokens, width: f32, actions: BannerActions<'static>) -> Harness<'static, ()> {
    testing::builder(t)
        .with_size(vec2(width, 220.0))
        .build_ui(move |ui| {
            let _ = action_banner_with(
                ui,
                &t,
                BannerKind::Warning,
                ph::WARNING,
                "Heads up",
                "Your work is saved on this computer. Sign in to keep saving to the cloud.",
                actions,
            );
        })
}

fn all_actions() -> BannerActions<'static> {
    let mut options = BannerActions::default();
    options.primary = Some((ph::SIGN_IN, "Sign in"));
    options.secondary = Some("Later");
    options.dismissible = true;
    options
}

/// V123: a banner too narrow for its text beside the buttons puts the buttons on a row under it.
#[test]
fn a_narrow_banner_wraps_its_actions_under_the_text() {
    testing::steps(|case| {
        let t = case.tokens;
        for width in [250.0, 300.0] {
            let mut h = banner_harness(t, width, all_actions());
            h.run_steps(3);
            let body = h.get_by_label_contains("Sign in to keep saving").rect();
            let sign_in = h.get_by_label("Sign in").rect();
            assert!(
                sign_in.top() >= body.bottom() - 0.5,
                "at {width}: the buttons {sign_in:?} are not under the text {body:?}"
            );
            assert!(
                body.width() >= width * 0.5,
                "at {width}: the text is squeezed to {}",
                body.width()
            );
            testing::assert_all_visible(&h, &["Sign in", "Later", "Dismiss"]);
            case.snapshot(&mut h, &format!("feedback/polish-banner-narrow-{width}"));
        }
    });
}

/// V124: `banner` and `action_banner_with` are one recipe, and the icon centres on the title.
#[test]
fn banners_share_one_recipe_and_centre_the_icon_on_the_title() {
    testing::steps(|case| {
        let t = case.tokens;
        for dir in DIRECTIONS {
            let mut plain = testing::builder(t)
                .with_size(vec2(420.0, 120.0))
                .build_ui(move |ui| {
                    theme::set_direction(ui.ctx(), dir);
                    banner(
                        ui,
                        &t,
                        BannerKind::Info,
                        ph::INFO,
                        "Heads up",
                        "Changes are saved.",
                    );
                });
            let mut acting =
                testing::builder(t)
                    .with_size(vec2(420.0, 120.0))
                    .build_ui(move |ui| {
                        theme::set_direction(ui.ctx(), dir);
                        let _ = action_banner_with(
                            ui,
                            &t,
                            BannerKind::Info,
                            ph::INFO,
                            "Heads up",
                            "Changes are saved.",
                            BannerActions::default(),
                        );
                    });
            plain.run_steps(3);
            acting.run_steps(3);
            for h in [&plain, &acting] {
                close(
                    centre_y(testing::ink_rect(h, ph::INFO)),
                    centre_y(testing::ink_rect(h, "H")),
                    0.75,
                    "icon and title capitals",
                );
            }
            let a = testing::text_span(&plain, "Heads up");
            let b = testing::text_span(&acting, "Heads up");
            close(a.0, b.0, 0.5, "title start");
            close(a.1, b.1, 0.5, "title end");
            let a = testing::ink_rect(&plain, "H");
            let b = testing::ink_rect(&acting, "H");
            close(a.top(), b.top(), 0.5, "title top");
            case.snapshot(
                &mut plain,
                &format!("feedback/polish-banner-{}", dir_name(dir)),
            );
        }
    });
}

/// V126: an info toast takes the `info` colour.
#[test]
fn an_info_toast_is_drawn_in_the_info_colour() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut stack = ToastStack::default();
        stack.push_info("Heads up");
        let mut h = testing::builder(t)
            .with_size(vec2(400.0, 200.0))
            .build_ui_state(
                move |ui, stack: &mut ToastStack| {
                    let _ = toaster(ui.ctx(), &t, "info", stack, Toaster::new("Updates"));
                },
                stack,
            );
        h.run_steps(4);
        assert_eq!(
            testing::painted_text_colour(&h, ph::INFO),
            Some(t.colors.info)
        );
        case.snapshot(&mut h, "feedback/polish-info-toast");
    });
}

fn toast_harness(
    t: Tokens,
    stack: ToastStack,
    dir: theme::Direction,
) -> Harness<'static, ToastStack> {
    testing::builder(t)
        .with_size(vec2(520.0, 320.0))
        .build_ui_state(
            move |ui, stack: &mut ToastStack| {
                theme::set_direction(ui.ctx(), dir);
                let _ = toaster(ui.ctx(), &t, "polish", stack, Toaster::new("Updates"));
            },
            stack,
        )
}

/// V119: the close button and the icon centre on the title's capitals, and a one-line toast has
/// the same room above and below.
#[test]
fn a_toast_centres_its_close_button_and_its_text() {
    testing::steps(|case| {
        let t = case.tokens;
        for dir in DIRECTIONS {
            let mut stack = ToastStack::default();
            stack.push_error("Hello");
            let mut h = toast_harness(t, stack, dir);
            h.run_steps(4);
            let cap = testing::ink_rect(&h, "H");
            close(
                centre_y(testing::ink_rect(&h, ph::X)),
                centre_y(cap),
                0.75,
                "× and capitals",
            );
            close(
                centre_y(testing::ink_rect(&h, ph::WARNING_CIRCLE)),
                centre_y(cap),
                0.75,
                "icon and capitals",
            );
            let card = toast_card(&h, "polish");
            close(
                cap.top() - card.top(),
                card.bottom() - cap.bottom(),
                1.0,
                "top and bottom inset",
            );
            case.snapshot(
                &mut h,
                &format!("feedback/polish-toast-error-{}", dir_name(dir)),
            );
        }
    });
}

/// V119: the same for an alert.
#[test]
fn an_alert_centres_its_close_button_on_the_title() {
    testing::steps(|case| {
        let t = case.tokens;
        for dir in DIRECTIONS {
            let mut h = testing::builder(t)
                .with_size(vec2(420.0, 160.0))
                .build_ui(move |ui| {
                    theme::set_direction(ui.ctx(), dir);
                    let _ = alert(
                        ui,
                        &t,
                        "alert",
                        Alert::new("Reconnect to keep saving.")
                            .title("Heads up")
                            .icon(ph::INFO)
                            .dismissible(true),
                    );
                });
            h.run_steps(3);
            let cap = testing::ink_rect(&h, "H");
            close(
                centre_y(testing::ink_rect(&h, ph::X)),
                centre_y(cap),
                0.75,
                "× and title",
            );
            // An icon's ink box is snapped to whole pixels, so its centre is good to a pixel.
            close(
                centre_y(testing::ink_rect(&h, ph::INFO)),
                centre_y(cap),
                1.0,
                "icon and title",
            );
            case.snapshot(&mut h, &format!("feedback/polish-alert-{}", dir_name(dir)));
        }
    });
}

/// V120: in a stack anchored to an edge, a narrower toast sits against that edge.
#[test]
fn narrower_toasts_hug_the_anchored_edge() {
    use tokito_ui::components::ToastPosition::*;
    testing::steps(|case| {
        let t = case.tokens;
        for (position, edge) in [
            (TopRight, 1),
            (BottomRight, 1),
            (TopLeft, -1),
            (TopCenter, 0),
        ] {
            for dir in DIRECTIONS {
                let mut stack = ToastStack::default();
                stack.push_success("A message wide enough to fill a whole toast card, wrapping");
                stack.push_action_line("k", "Short", ToastKind::Info, "Undo", "tag");
                let mut h = testing::builder(t)
                    .with_size(vec2(700.0, 400.0))
                    .build_ui_state(
                        move |ui, stack: &mut ToastStack| {
                            theme::set_direction(ui.ctx(), dir);
                            let _ = toaster(
                                ui.ctx(),
                                &t,
                                "polish",
                                stack,
                                Toaster::new("Updates").position(position).expand(true),
                            );
                        },
                        stack,
                    );
                h.run_steps(4);
                let cards: Vec<Rect> = h
                    .query_all_by_role(Role::Group)
                    .filter(|n| {
                        n.accesskit_node()
                            .label()
                            .is_some_and(|l| l == "Short" || l.starts_with("A message"))
                    })
                    .map(|n| n.rect())
                    .collect();
                assert_eq!(cards.len(), 2, "{position:?} {dir:?}");
                let widths = (cards[0].width(), cards[1].width());
                assert!(
                    (widths.0 - widths.1).abs() > 20.0,
                    "the cards are one width: {widths:?}"
                );
                let (a, b) = match edge {
                    1 => (cards[0].right(), cards[1].right()),
                    -1 => (cards[0].left(), cards[1].left()),
                    _ => (cards[0].center().x, cards[1].center().x),
                };
                close(a, b, 0.5, &format!("{position:?} {dir:?} stack edge"));
                if matches!(position, TopRight | TopCenter) {
                    case.snapshot(
                        &mut h,
                        &format!("feedback/polish-toast-stack-{position:?}-{}", dir_name(dir)),
                    );
                }
            }
        }
    });
}

fn gate_harness(t: Tokens, busy: bool) -> Harness<'static, ()> {
    let mut h = testing::builder(t)
        .with_size(vec2(420.0, 380.0))
        .build_ui(move |ui| {
            gate_overlay_with(
                ui,
                &t,
                "gate",
                Gate::new("Sign in", "Connect to open shared projects.", "Connect")
                    .busy(busy)
                    .icon(ph::CHECK),
            );
        });
    h.run_steps(4);
    h
}

/// V121: the busy gate button is as tall as the ready one, and its label is readable.
#[test]
fn the_busy_gate_button_matches_the_ready_one() {
    testing::steps(|case| {
        let t = case.tokens;
        let ready = gate_harness(t, false);
        let mut busy = gate_harness(t, true);
        close(
            busy.get_by_label("Connect").rect().height(),
            ready.get_by_label("Connect").rect().height(),
            0.5,
            "busy and ready button heights",
        );
        let label = drawn_colour(&busy, "Connect");
        assert!(
            label.a() == 255 && testing::contrast(label, t.colors.primary) >= 3.0,
            "busy label {label:?} on the primary fill"
        );
        case.snapshot(&mut busy, "feedback/polish-gate-busy");
    });
}

/// V127: the loading spinner is `s3` wide and centred on the message capitals.
#[test]
fn the_toast_spinner_is_small_and_centred_on_the_text() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut stack = ToastStack::default();
        let _ = stack.promise("save", "Hello");
        let mut h = toast_harness(t, stack, theme::Direction::Ltr);
        h.run_steps(4);
        let spinner = h.get_by_label("Loading").rect();
        close(spinner.width(), t.spacing.s3, 0.5, "spinner diameter");
        close(
            centre_y(spinner),
            centre_y(testing::ink_rect(&h, "H")),
            0.75,
            "spinner and capitals",
        );
        case.snapshot(&mut h, "feedback/polish-toast-loading");
    });
}

/// V128: the focus ring of a compact toast's button lies inside the toast.
#[test]
fn a_compact_toast_holds_its_focus_ring() {
    testing::steps(|case| {
        let t = case.tokens;
        let mut stack = ToastStack::default();
        stack.push_action_line("k", "Boards 10 → 25", ToastKind::Info, "Undo", "tag");
        let mut h = toast_harness(t, stack, theme::Direction::Ltr);
        h.run_steps(3);
        h.get_by_label("Undo").focus();
        h.key_press(egui::Key::Tab);
        h.key_press_modifiers(egui::Modifiers::SHIFT, egui::Key::Tab);
        h.run_steps(3);
        let card = toast_card(&h, "polish");
        let rings = testing::ring_rects(&h);
        assert!(!rings.is_empty(), "no ring painted");
        for (ring, _) in rings {
            // The ring keeps half a point of the toast's own surface around it.
            assert!(
                card.shrink(t.spacing.half).contains_rect(ring),
                "ring {ring:?} crowds the toast edge {card:?}"
            );
        }
        case.snapshot(&mut h, "feedback/polish-toast-line-focus");
    });
}

/// V129: the action row lines up with the message, in both directions.
#[test]
fn a_toast_action_lines_up_with_its_message() {
    testing::steps(|case| {
        let t = case.tokens;
        for dir in DIRECTIONS {
            let mut stack = ToastStack::default();
            stack.push_with_action("Boards set to 25", ToastKind::Info, "Undo", "tag");
            let mut h = toast_harness(t, stack, dir);
            h.run_steps(4);
            let message = testing::text_span(&h, "Boards set to 25");
            let action = h.get_by_label("Undo").rect();
            if dir == theme::Direction::Rtl {
                close(
                    action.right(),
                    message.1,
                    1.0,
                    "RTL action and message right edges",
                );
            } else {
                close(
                    action.left(),
                    message.0,
                    1.0,
                    "LTR action and message left edges",
                );
            }
            case.snapshot(
                &mut h,
                &format!("feedback/polish-toast-action-{}", dir_name(dir)),
            );
        }
    });
}

/// V130: a notice's icon and close button centre on its text, and the close glyph keeps the
/// icon's padding.
#[test]
fn a_notice_centres_its_icon_and_close_button() {
    testing::steps(|case| {
        let t = case.tokens;
        for dir in DIRECTIONS {
            let mut h = testing::builder(t)
                .with_size(vec2(360.0, 80.0))
                .build_ui(move |ui| {
                    theme::set_direction(ui.ctx(), dir);
                    inline_notice(ui, &t, ph::INFO, "Hello there", true);
                });
            h.run_steps(3);
            let cap = testing::ink_rect(&h, "H");
            let icon = testing::ink_rect(&h, ph::INFO);
            let cross = testing::ink_rect(&h, ph::X);
            close(centre_y(icon), centre_y(cap), 0.75, "notice icon");
            close(centre_y(cross), centre_y(cap), 0.75, "notice ×");
            let card = h.get_by_role(Role::Status).rect();
            let (start, end) = if dir == theme::Direction::Rtl {
                (card.right() - icon.right(), cross.left() - card.left())
            } else {
                (icon.left() - card.left(), card.right() - cross.right())
            };
            close(start, end, 1.0, "start and end padding");
            case.snapshot(&mut h, &format!("feedback/polish-notice-{}", dir_name(dir)));
        }
    });
}

#[test]
fn compact_toast_height_ignores_elided_lines() {
    testing::steps(|case| {
        let render = |text: &str| {
            let mut stack = ToastStack::default();
            stack.push_action_line("k", text, ToastKind::Info, "Undo", "tag");
            let mut h = toast_harness(case.tokens, stack, theme::Direction::Ltr);
            h.run_steps(4);
            h
        };
        let expected = toast_card(&render("Saved"), "polish").height();
        let mut h = render(&"Saved\n".repeat(20));
        assert_eq!(toast_card(&h, "polish").height(), expected);
        case.snapshot(&mut h, "feedback/compact-toast-elided-lines");
    });
}

/// The height of a docked status card, from its response rect.
fn status_card_height(t: Tokens, title_only: bool) -> f32 {
    let mut h = testing::builder(t)
        .with_size(vec2(360.0, 140.0))
        .build_ui(move |ui| {
            if title_only {
                let _ = status_card_title(ui, &t, BannerKind::Info, ph::INFO, "Synced", None);
            } else {
                let _ = status_card(ui, &t, BannerKind::Info, ph::INFO, "Synced", None, |_| {});
            }
        });
    h.run_steps(3);
    h.get_by_role(Role::Status).rect().height()
}

/// A title-only status card is the title row plus the frame's own margins, and shorter than the
/// same card with an empty body.
#[test]
fn title_only_status_card_has_no_gap_under_the_title() {
    for mut t in [Tokens::dark(), Tokens::light()] {
        t.motion.reduced = true;
        let only = status_card_height(t, true);
        let with_body = status_card_height(t, false);
        let expected = t.sizes.control_sm + 2.0 * t.spacing.s2_5.floor() + 2.0 * t.sizes.stroke;
        close(only, expected, 0.5, "title-only card height");
        assert!(only < with_body, "{only} is not below {with_body}");
    }
}

/// A title-only card is dismissed by its close button and by Escape with focus on it.
#[test]
fn title_only_status_card_dismisses_by_click_and_escape() {
    for mut t in [Tokens::dark(), Tokens::light()] {
        t.motion.reduced = true;
        let mut h = testing::builder(t)
            .with_size(vec2(360.0, 140.0))
            .build_ui_state(
                move |ui, shown: &mut bool| {
                    if *shown
                        && status_card_title(ui, &t, BannerKind::Info, ph::INFO, "Synced", None)
                            .dismissed
                    {
                        *shown = false;
                    }
                },
                true,
            );
        h.run_steps(3);
        h.get_by_label("Dismiss status").focus();
        h.run_steps(3);
        h.key_press(egui::Key::Escape);
        h.run_steps(3);
        assert!(!*h.state(), "Escape dismissed the card");

        let mut h = testing::builder(t)
            .with_size(vec2(360.0, 140.0))
            .build_ui_state(
                move |ui, shown: &mut bool| {
                    if *shown
                        && status_card_title(ui, &t, BannerKind::Info, ph::INFO, "Synced", None)
                            .dismissed
                    {
                        *shown = false;
                    }
                },
                true,
            );
        h.run_steps(3);
        h.get_by_label("Dismiss status").click();
        h.run_steps(3);
        assert!(!*h.state(), "the close button dismissed the card");
    }
}
