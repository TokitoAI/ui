use crate::avatar_helpers::{has_texture_mesh, paint_frame, test_ctx, test_texture};
use egui::Ui;
use egui_kittest::{kittest::Queryable, Harness};
use tokito_ui::studio::*;
use tokito_ui::{components::*, icons, testing, theme, Tokens};
#[test]
fn code_normalization_strips_separators_and_caps_length() {
    testing::steps(|case| {
        assert_eq!(normalize_code("4821 0733"), "48210733");
        assert_eq!(normalize_code("4821-0733"), "48210733");
        assert_eq!(normalize_code(" 48 21 07 33 99"), "48210733");
        assert_eq!(normalize_code("12ab34"), "1234");
        assert_eq!(normalize_code(""), "");
        case.render(
            "studio/code_normalization_strips_separators_and_caps_length",
            [360.0, 100.0],
            |ui, t| {
                let _ = code_input(ui, t, "code", &mut normalize_code("4821 0733"), 240.0);
            },
        );
    });
}

#[test]
fn non_ascii_digits_are_detected_and_dropped() {
    testing::steps(|case| {
        assert!(has_non_ascii_digits("٤٨٢١"));
        assert!(has_non_ascii_digits("４８２１"));
        assert!(!has_non_ascii_digits("4821 0733"));
        assert_eq!(normalize_code("٤٨٢١4821"), "4821");
        case.render(
            "studio/non_ascii_digits_are_detected_and_dropped",
            [360.0, 100.0],
            |ui, t| {
                let _ = code_input(ui, t, "code", &mut normalize_code("4821 0733"), 240.0);
            },
        );
    });
}

#[test]
fn chip_layout_sheds_org_then_name_and_never_exceeds_the_cap() {
    testing::steps(|case| {
        let av = 22.0;
        // Plenty of room: everything, at its natural width.
        let full = chip_layout(&case.tokens, 400.0, av, 70.0, 56.0);
        assert!(full.show_name && full.show_org);
        assert!(full.width <= case.tokens.studio.chip_max_width);
        // A very long name is elided inside the cap, org kept.
        let long = chip_layout(&case.tokens, 400.0, av, 600.0, 56.0);
        assert!(long.show_name && long.show_org);
        assert_eq!(long.width, case.tokens.studio.chip_max_width);
        assert!(long.name_w < 600.0);
        // Narrower: the org goes first.
        let no_org = chip_layout(&case.tokens, 130.0, av, 70.0, 56.0);
        assert!(no_org.show_name && !no_org.show_org);
        assert!(no_org.width <= 130.0);
        // Narrower still: the avatar alone.
        let avatar = chip_layout(&case.tokens, 50.0, av, 70.0, 56.0);
        assert!(!avatar.show_name && !avatar.show_org);
        assert!(avatar.width <= 50.0 + 0.01);
        case.render(
            "studio/chip_layout_sheds_org_then_name_and_never_exceeds_the_cap",
            [280.0, 160.0],
            |ui, t| {
                for width in [220.0, 120.0, 60.0] {
                    account_chip_limited(
                        ui,
                        t,
                        &AccountInfo::new("Ada Lovelace", "ada@example.com", &[]),
                        width,
                    );
                }
            },
        );
    });
}

#[test]
fn attention_chip_uses_the_custom_dimensions() {
    testing::steps(|case| {
        let mut t = case.tokens;
        t.studio.chip_height = 44.0;
        t.studio.chip_avatar_size = 32.0;
        t.studio.chip_dot_radius = 5.0;
        t.studio.chip_dot_inset = 4.0;
        let mut h = testing::builder(t).with_size([300.0, 90.0]).build_ui(|ui| {
            let person = AccountInfo::new("Ada Lovelace", "ada@example.com", &[]);
            account_chip_attention(ui, &t, &person, 240.0, false, true);
        });
        h.run_steps(3);
        let chip = h.get_by_label("Ada Lovelace").rect();
        assert_eq!(chip.height(), 44.0);
        let mut dots = Vec::new();
        testing::visit_shapes(h.output(), |shape| {
            if let egui::Shape::Circle(dot) = shape {
                if dot.fill == t.colors.destructive {
                    dots.push((dot.radius, dot.center));
                }
            }
        });
        let expected = egui::pos2(
            chip.left() + t.studio.chip_padding_left + 28.0,
            chip.center().y - 12.0,
        );
        assert_eq!(dots, [(5.0, expected)]);
        case.snapshot(&mut h, "studio/custom-attention-chip");
    });
}

#[test]
fn a_picture_does_not_move_or_resize_anything() {
    testing::steps(|case| {
        let palette = case.tokens;
        let (ctx, t) = test_ctx(palette);
        let tex = test_texture(&ctx, 96, 96);
        let pic = AvatarPicture::of(&tex);
        let (_, without) = paint_frame(&ctx, |ui| {
            avatar_with_picture(ui, &t, "a@x.dev", "Ada", None, 40.0).rect
        });
        let (_, with) = paint_frame(&ctx, |ui| {
            avatar_with_picture(ui, &t, "a@x.dev", "Ada", Some(pic), 40.0).rect
        });
        assert_eq!(without.size(), with.size());
        let chip = |picture| {
            let info = {
                let mut options = AccountInfo::new("Ada Lovelace", "a@x.dev", &[]);
                options.picture = picture;
                options
            };
            paint_frame(&ctx, |ui| account_chip(ui, &t, &info).rect).1
        };
        assert_eq!(chip(None).size(), chip(Some(pic)).size());
        let nav = |picture| {
            let info = {
                let mut options = AccountInfo::new("Ada Lovelace", "a@x.dev", &[]);
                options.picture = picture;
                options
            };
            paint_frame(&ctx, |ui| nav_account_item(ui, &t, Some(&info), false).rect).1
        };
        assert_eq!(nav(None).size(), nav(Some(pic)).size());
        case.render(
            "studio/a_picture_does_not_move_or_resize_anything",
            [360.0, 100.0],
            {
                // The handle must outlive the frame it is painted in, or the
                // texture is freed before the renderer draws it.
                let kept: std::cell::RefCell<Option<egui::TextureHandle>> =
                    std::cell::RefCell::new(None);
                move |ui, t| {
                    let mut kept = kept.borrow_mut();
                    let tex = kept.get_or_insert_with(|| test_texture(ui.ctx(), 32, 16));
                    let picture = Some(AvatarPicture::of(tex));
                    avatar_with_picture(ui, t, "ada@example.com", "Ada Lovelace", picture, 40.0);
                }
            },
        );
    });
}

#[test]
fn the_chip_and_the_sidebar_row_draw_the_picture() {
    testing::steps(|case| {
        let palette = case.tokens;
        let (ctx, t) = test_ctx(palette);
        let tex = test_texture(&ctx, 96, 96);
        let info = {
            let mut options = AccountInfo::new("Ada Lovelace", "a@x.dev", &[]);
            options.picture = Some(AvatarPicture::of(&tex));
            options
        };
        let (chip, _) = paint_frame(&ctx, |ui| account_chip(ui, &t, &info).rect);
        assert!(has_texture_mesh(&chip, tex.id()));
        let (nav, _) = paint_frame(&ctx, |ui| nav_account_item(ui, &t, Some(&info), false).rect);
        assert!(has_texture_mesh(&nav, tex.id()));
        // The handle must outlive the frame it is painted in, or the texture
        // is freed before the renderer draws it.
        let kept: std::rc::Rc<std::cell::RefCell<Option<egui::TextureHandle>>> =
            std::rc::Rc::new(std::cell::RefCell::new(None));
        let held = kept.clone();
        let t = case.tokens;
        let mut h = testing::builder(t)
            .with_size([360.0, 100.0])
            .build_ui(move |ui| {
                let mut kept = held.borrow_mut();
                let tex = kept.get_or_insert_with(|| test_texture(ui.ctx(), 32, 16));
                let mut info = AccountInfo::new("Ada Lovelace", "a@x.dev", &[]);
                info.picture = Some(AvatarPicture::of(tex));
                let _ = account_chip(ui, &t, &info);
                let _ = nav_account_item(ui, &t, Some(&info), false);
            });
        h.run_steps(3);
        let mut shapes = Vec::new();
        testing::visit_shapes(h.output(), |shape| shapes.push(shape.clone()));
        let id = kept
            .borrow()
            .as_ref()
            .expect("the frame made a texture")
            .id();
        assert!(
            has_texture_mesh(&shapes, id),
            "the avatar paints its picture, not an empty ring"
        );
        case.snapshot(
            &mut h,
            "studio/the_chip_and_the_sidebar_row_draw_the_picture",
        );
    });
}

#[test]
fn info_label_prefers_name_then_email_local_part() {
    testing::steps(|case| {
        let mut info = AccountInfo::new("Joel Libni", "joel@x.dev", &[]);
        assert_eq!(info.label(), "Joel Libni");
        info.name = "  ";
        assert_eq!(info.label(), "joel");
        case.render(
            "studio/info_label_prefers_name_then_email_local_part",
            [360.0, 100.0],
            |ui, t| {
                tokito_ui::studio::account_chip(ui, t, &info);
            },
        );
    });
}

struct SlotApp {
    signed_in: bool,
    last: Option<AccountAction>,
}

impl eframe::App for SlotApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let t = theme::tokens(ui.ctx());

        let orgs = [AccountOrg::new("o1", "Personal", true)];
        let slot = if self.signed_in {
            AccountSlot::SignedIn(AccountInfo::new("Joel Libni", "joel@x.dev", &orgs))
        } else {
            AccountSlot::SignedOut
        };
        // The app's own page, and room round the slot for its focus ring.
        ui.painter()
            .rect_filled(ui.max_rect(), 0.0, t.colors.background);
        let margin = egui::Margin::same(tokito_ui::focus::reach(&t).ceil() as i8 + 2);
        egui::Frame::new().inner_margin(margin).show(ui, |ui| {
            if let Some(a) = account_slot(ui, &t, "acct", &slot) {
                self.last = Some(a);
            }
        });
    }
}

fn harness(palette: Tokens, signed_in: bool) -> Harness<'static, SlotApp> {
    testing::builder(palette).build_eframe(move |_| SlotApp {
        signed_in,
        last: None,
    })
}

#[test]
fn signed_out_slot_emits_sign_in() {
    testing::steps(|case| {
        let palette = case.tokens;
        let mut h = harness(palette, false);
        h.run();
        case.snapshot(&mut h, "studio/signed_out_slot_emits_sign_in-1-rest");
        h.get_by_label("Sign in").click();
        h.run();
        assert_eq!(h.state().last, Some(AccountAction::SignIn));
        case.snapshot(&mut h, "studio/signed_out_slot_emits_sign_in");
    });
}

#[test]
fn signed_in_chip_opens_the_menu_and_sign_out_is_reported() {
    testing::steps(|case| {
        let palette = case.tokens;
        let mut h = harness(palette, true);
        h.run();
        case.snapshot(
            &mut h,
            "studio/signed_in_chip_opens_the_menu_and_sign_out_is_reported-1-rest",
        );
        h.get_by_label("Joel Libni").click();
        h.run();
        case.snapshot(
            &mut h,
            "studio/signed_in_chip_opens_the_menu_and_sign_out_is_reported-2-click",
        );
        // The menu lists the person, the active org and the actions.
        assert!(h.query_by_label_contains("joel@x.dev").is_some());
        assert!(h.query_by_label_contains("Personal").is_some());
        assert!(h.query_by_label_contains("Account").is_some());
        h.get_by_label_contains("Sign out").click();
        h.run();
        assert_eq!(h.state().last, Some(AccountAction::SignOut));
        case.snapshot(
            &mut h,
            "studio/signed_in_chip_opens_the_menu_and_sign_out_is_reported",
        );
    });
}

/// Whether the chip is painted with its hover fill: a `row_hover` rectangle
/// over `chip`. The menu's rows sit below the chip, so none overlaps it.
fn chip_has_fill(h: &Harness<'_, SlotApp>, chip: egui::Rect, t: &Tokens) -> bool {
    let mut found = false;
    testing::visit_shapes(h.output(), |shape| {
        if let egui::Shape::Rect(r) = shape {
            found |= r.fill == t.colors.row_hover && r.rect.intersects(chip);
        }
    });
    found
}

/// The chip keeps its hover fill while its menu is open, even with the
/// pointer elsewhere: it reads the overlay engine, not egui's popup memory.
#[test]
fn the_chip_draws_its_open_state_while_the_menu_is_open() {
    testing::steps(|case| {
        let palette = case.tokens;
        let mut h = harness(palette, true);
        let away = egui::pos2(790.0, 590.0);
        h.run();
        let chip = h.get_by_label("Joel Libni").rect();
        h.hover_at(away);
        h.run();
        assert!(!chip_has_fill(&h, chip, &palette), "closed chip is at rest");
        h.get_by_label("Joel Libni").click();
        h.run();
        h.hover_at(away);
        h.run();
        assert!(h.query_by_label_contains("joel@x.dev").is_some());
        assert!(
            chip_has_fill(&h, chip, &palette),
            "an open menu holds the chip's fill"
        );
        case.snapshot(&mut h, "studio/the_chip_draws_its_open_state-open");
    });
}

struct HeaderApp {
    slot_signed_in: bool,
    name: String,
    editing: bool,
    last: Option<AccountAction>,
}

impl eframe::App for HeaderApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let t = theme::tokens(ui.ctx());

        let orgs = [AccountOrg::new("o1", "Personal", true)];
        let slot = if self.slot_signed_in {
            AccountSlot::SignedIn(AccountInfo::new(
                "Bartholomew Featherstonehaugh-Worthington",
                "b@x.dev",
                &orgs,
            ))
        } else {
            AccountSlot::SignedOut
        };
        let a = tokito_ui::studio::studio_header(
            ui,
            &t,
            &mut self.name,
            &mut self.editing,
            None,
            "hdr",
            &slot,
        );
        if a.account.is_some() {
            self.last = a.account;
        }
    }
}

fn header_harness(palette: Tokens, signed_in: bool, width: f32) -> Harness<'static, HeaderApp> {
    testing::builder(palette)
        .with_size(egui::vec2(width, 64.0))
        .build_eframe(move |_| HeaderApp {
            slot_signed_in: signed_in,
            name: "A very long project name for a schematic that keeps going".into(),
            editing: false,
            last: None,
        })
}

/// Signed out, Settings stays reachable by mouse from the header: a gear
/// beside "Sign in" (the projects bar uses the same `account_slot`).
#[test]
fn signed_out_header_offers_sign_in_and_a_settings_gear() {
    testing::steps(|case| {
        let palette = case.tokens;
        let mut h = header_harness(palette, false, 900.0);
        h.run();
        case.snapshot(
            &mut h,
            "studio/signed_out_header_offers_sign_in_and_a_settings_gear-1-rest",
        );
        h.get_by_label("Settings").click();
        h.run();
        case.snapshot(
            &mut h,
            "studio/signed_out_header_offers_sign_in_and_a_settings_gear-2-click",
        );
        assert_eq!(h.state().last, Some(AccountAction::OpenSettings));
        h.get_by_label("Sign in").click();
        h.run();
        assert_eq!(h.state().last, Some(AccountAction::SignIn));
        case.snapshot(
            &mut h,
            "studio/signed_out_header_offers_sign_in_and_a_settings_gear",
        );
    });
}

#[test]
fn signed_out_slot_has_both_buttons_on_the_projects_bar_too() {
    testing::steps(|case| {
        let palette = case.tokens;
        let mut h = harness(palette, false);
        h.run();
        assert!(h.query_by_label("Sign in").is_some());
        assert!(h.query_by_label("Settings").is_some());
        case.snapshot(
            &mut h,
            "studio/signed_out_slot_has_both_buttons_on_the_projects_bar_too",
        );
    });
}

/// At 480 px wide the long project name and the long account name must
/// not overlap, and the chip stays inside the header.
#[test]
fn narrow_header_keeps_project_name_and_account_chip_apart() {
    testing::steps(|case| {
        let palette = case.tokens;
        let mut h = header_harness(palette, true, 480.0);
        h.run();
        case.snapshot(
            &mut h,
            "studio/narrow_header_keeps_project_name_and_account_chip_apart-1-rest",
        );
        h.run();
        let name = h
            .get_by_label("A very long project name for a schematic that keeps going")
            .rect();
        let chip = h
            .get_by_label("Bartholomew Featherstonehaugh-Worthington")
            .rect();
        assert!(
            !name.intersects(chip),
            "project name {name:?} overlaps account chip {chip:?}"
        );
        assert!(
            chip.width() <= case.tokens.studio.chip_max_width + 0.5,
            "chip {chip:?}"
        );
        assert!(chip.right() <= 480.0, "chip {chip:?} leaves the window");
    });
}

#[test]
fn org_rows_are_display_only() {
    testing::steps(|case| {
        let palette = case.tokens;
        let mut h = harness(palette, true);
        h.run();
        case.snapshot(&mut h, "studio/org_rows_are_display_only-1-rest");
        h.get_by_label("Joel Libni").click();
        h.run();
        case.snapshot(&mut h, "studio/org_rows_are_display_only-2-click");
        h.get_by_label("Personal").click();
        h.run();
        assert_eq!(h.state().last, None, "an org row does nothing");
        case.snapshot_same(
            &mut h,
            "studio/org_rows_are_display_only",
            "an org row neither hovers nor clicks, so the click changes nothing",
        );
    });
}

/// A header with a save status whose label the test can change.
struct StatusHeader {
    signed_in: bool,
    with_status: bool,
    label: &'static str,
    name: String,
    editing: bool,
    status_rect: Option<egui::Rect>,
}

const LONG_STATUS: &str = "Offline, your work is safe";

const LONG_NAME: &str = "A very long project name for a schematic that keeps going";

const LONG_CHIP: &str = "Bartholomew Featherstonehaugh-Worthington";

impl eframe::App for StatusHeader {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let t = theme::tokens(ui.ctx());

        let orgs = [AccountOrg::new("o1", "Personal", true)];
        let slot = if self.signed_in {
            AccountSlot::SignedIn(AccountInfo::new(LONG_CHIP, "b@x.dev", &orgs))
        } else {
            AccountSlot::SignedOut
        };
        let view = tokito_ui::studio::SaveStatusView::new(
            icons::ph::CLOUD_SLASH,
            Some(self.label),
            tokito_ui::studio::SaveTone::Attention,
            false,
        );
        let a = tokito_ui::studio::studio_header(
            ui,
            &t,
            &mut self.name,
            &mut self.editing,
            self.with_status.then_some(&view),
            "hdr",
            &slot,
        );
        self.status_rect = a.status_response.map(|r| r.rect);
    }
}

fn status_harness(
    palette: Tokens,
    width: f32,
    signed_in: bool,
    with_status: bool,
) -> Harness<'static, StatusHeader> {
    let mut h = testing::builder(palette)
        .with_size(egui::vec2(width, 64.0))
        .build_eframe(move |_| StatusHeader {
            signed_in,
            with_status,
            label: LONG_STATUS,
            name: LONG_NAME.into(),
            editing: false,
            status_rect: None,
        });
    testing::enable_motion(&h);
    for _ in 0..8 {
        h.step();
    }
    h
}

/// The rects of what is on screen, by part. The project name and the
/// status may legitimately be absent when there is no room.
fn header_parts(h: &Harness<'_, StatusHeader>, signed_in: bool) -> Vec<(&'static str, egui::Rect)> {
    let mut parts = vec![];
    if let Some(n) = h.query_by_label(LONG_NAME) {
        parts.push(("name", n.rect()));
    }
    if let Some(r) = h.state().status_rect {
        parts.push(("status", r));
    }
    if signed_in {
        parts.push(("chip", h.get_by_label(LONG_CHIP).rect()));
    } else {
        parts.push(("sign in", h.get_by_label("Sign in").rect()));
        parts.push(("gear", h.get_by_label("Settings").rect()));
    }
    parts
}

fn assert_clear(parts: &[(&'static str, egui::Rect)], width: f32, ctx: &str) {
    let window = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(width, 64.0));
    for (label, r) in parts {
        assert!(
            window.contains_rect(*r),
            "{label} {r:?} leaves the window: {ctx}"
        );
    }
    for (i, (la, a)) in parts.iter().enumerate() {
        for (lb, b) in parts.iter().skip(i + 1) {
            assert!(!a.intersects(*b), "{la} {a:?} overlaps {lb} {b:?}: {ctx}");
        }
    }
}

/// At every width, signed in or out, with or without a save status, the
/// parts that are shown never overlap and stay inside the window. The
/// signed-out Sign in and gear are never overlapped, even at 300 px.
#[test]
fn the_header_never_overlaps_or_leaves_the_window_at_any_width() {
    testing::steps(|case| {
        let palette = case.tokens;
        for width in [300.0_f32, 360.0, 380.0, 480.0, 520.0, 640.0, 700.0, 820.0] {
            for signed_in in [true, false] {
                for with_status in [true, false] {
                    let mut h = status_harness(palette, width, signed_in, with_status);
                    let parts = header_parts(&h, signed_in);
                    assert_clear(
                        &parts,
                        width,
                        &format!("{width}px signed_in={signed_in} status={with_status}"),
                    );
                    let name =
                        format!("studio/header-{width}-signed-in-{signed_in}-status-{with_status}");
                    if width == 300.0 && !signed_in && !with_status {
                        case.snapshot_same(
                            &mut h,
                            &name,
                            "at 300 px signed out the status is the first part to give way, so the header is the same with or without it",
                        );
                    } else {
                        case.snapshot(&mut h, &name);
                    }
                }
            }
        }
    });
}

/// Shrink order: at 580 px signed in with a long label the chip gives way
/// first (it is narrower than at 900 px) and the status keeps its full
/// settled width.
#[test]
fn the_chip_shrinks_before_the_status_label_does() {
    testing::steps(|case| {
        let palette = case.tokens;
        let mut wide = status_harness(palette, 900.0, true, true);
        let mut narrow = status_harness(palette, 580.0, true, true);
        let status_wide = wide.state().status_rect.unwrap().width();
        let status_narrow = narrow.state().status_rect.unwrap().width();
        let chip_wide = wide.get_by_label(LONG_CHIP).rect().width();
        let chip_narrow = narrow.get_by_label(LONG_CHIP).rect().width();
        assert!(
            (status_wide - status_narrow).abs() < 0.5,
            "the status keeps its full width: {status_wide} vs {status_narrow}"
        );
        assert!(
            chip_narrow < chip_wide - 20.0,
            "the chip is narrower: {chip_narrow} vs {chip_wide}"
        );
        // The full text stays the accessible label.
        // (the live region that announces it carries the text too).
        assert!(narrow
            .query_by_role_and_label(egui::accesskit::Role::Button, LONG_STATUS)
            .is_some());
        case.snapshot(
            &mut narrow,
            "studio/the_chip_shrinks_before_the_status_label_does-2",
        );
        case.snapshot(
            &mut wide,
            "studio/the_chip_shrinks_before_the_status_label_does-1",
        );
    });
}

/// When the label shortens (long to "Saved"), the status fades to its new
/// width over ~300 ms. On every frame of the fade the parts stay clear of
/// each other, and the chip never gets narrower (no flicker).
#[test]
fn a_shortening_status_label_never_overlaps_the_slot_during_the_fade() {
    testing::steps(|case| {
        let palette = case.tokens;
        for width in [520.0_f32, 560.0, 600.0, 640.0, 700.0] {
            for signed_in in [true, false] {
                let mut h = status_harness(palette, width, signed_in, true);
                h.state_mut().label = "Saved";
                let mut last_chip: Option<f32> = None;
                for frame in 0..20 {
                    h.step();
                    let parts = header_parts(&h, signed_in);
                    assert_clear(
                        &parts,
                        width,
                        &format!("{width}px signed_in={signed_in} fade frame {frame}"),
                    );
                    if signed_in {
                        let chip = parts.iter().find(|p| p.0 == "chip").unwrap().1.width();
                        if let Some(prev) = last_chip {
                            assert!(
                                chip >= prev - 0.01,
                                "the chip shrank during the fade ({prev} to {chip}) at {width}px"
                            );
                        }
                        last_chip = Some(chip);
                    }
                }
                case.snapshot(
                    &mut h,
                    &format!("studio/header-fade-{width}-signed-in-{signed_in}"),
                );
            }
        }
    });
}

/// A sharp resize in the middle of a fade (the status still wide, the room
/// suddenly small) never overlaps the slot or leaves the window, on any
/// frame.
#[test]
fn a_resize_in_the_middle_of_a_fade_keeps_everything_clear_and_inside() {
    testing::steps(|case| {
        let palette = case.tokens;
        for (from, to) in [(820.0_f32, 300.0_f32), (640.0, 420.0)] {
            for signed_in in [true, false] {
                let mut h = status_harness(palette, from, signed_in, true);
                h.state_mut().label = "Saved";
                h.step();
                h.step(); // the fade is under way
                h.set_size(egui::vec2(to, 64.0));
                for frame in 0..16 {
                    h.step();
                    let parts = header_parts(&h, signed_in);
                    assert_clear(
                        &parts,
                        to,
                        &format!("{from} to {to}px signed_in={signed_in} frame {frame}"),
                    );
                }
                case.snapshot(
                    &mut h,
                    &format!("studio/header-resize-{from}-{to}-signed-in-{signed_in}"),
                );
            }
        }
    });
}

#[test]
fn account_menu_links_only_to_visible_nodes_on_first_click_and_reopen() {
    use egui::{Event, Key, PointerButton, Pos2, RawInput};
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let t = Tokens::dark();
    theme::apply(&ctx, &t);
    let mut pos = Pos2::ZERO;
    for frame in 0..16 {
        let mut input = RawInput {
            time: Some(f64::from(frame) / 30.0),
            ..Default::default()
        };
        input.events.push(Event::PointerMoved(pos));
        if matches!(frame, 2 | 3) {
            input.events.push(Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed: frame == 2,
                modifiers: Default::default(),
            });
        }
        if matches!(frame, 6 | 7 | 12 | 13) {
            input.events.push(Event::Key {
                key: if frame < 12 { Key::Escape } else { Key::Enter },
                physical_key: None,
                pressed: matches!(frame, 6 | 12),
                repeat: false,
                modifiers: Default::default(),
            });
        }
        let mut trigger = None;
        let mut out = ctx.run_ui(input, |ui| {
            let orgs = [
                AccountOrg::new("1", "First", true),
                AccountOrg::new("2", "Second", false),
            ];
            let info = AccountInfo::new("Ada", "ada@example.com", &orgs);
            let chip = account_chip(ui, &t, &info);
            pos = chip.rect.center();
            trigger = Some(chip.id.accesskit_id());
            let _ = account_menu_with(&chip, &t, "account", &info, None);
        });
        out.textures_delta.clear();
        let tree = out.platform_output.accesskit_update.unwrap();
        let (_, chip) = tree
            .nodes
            .iter()
            .find(|(id, _)| Some(*id) == trigger)
            .unwrap();
        for target in chip.controls() {
            assert!(
                tree.nodes.iter().any(|(id, _)| id == target),
                "missing menu on frame {frame}"
            );
        }
        match frame {
            5 | 15 => assert_eq!(chip.controls().len(), 1),
            0 | 11 => assert!(chip.controls().is_empty()),
            _ => {}
        }
    }
}
