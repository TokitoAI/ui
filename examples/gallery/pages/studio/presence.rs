//! Presence and canvas parts: the avatar in each of its states, the stack with its people list, the header with people in it, the note beside a field, name tags, a canvas hint, the follow pill and the canvas bar.
use super::super::super::c;
use super::{last_choice, with_state};
use eframe::egui;
use std::time::Duration;
use tokito_ui::components::{ActionSize, Button};
use tokito_ui::studio::*;
use tokito_ui::{icons, Tokens};

pub(super) fn show(ui: &mut egui::Ui, t: &Tokens) {
    c::section_header(ui, t, "Presence", None);
    ui.add_space(t.spacing.s2_5);
    let s = t.studio.presence.slots;
    let members = [
        PresenceMember::ai(1, "Tokito AI").where_text(Some("placing decoupling caps")),
        PresenceMember::person(2, "Afnan Khan", s[1])
            .where_text(Some("editing the schematic, sheet 2 (Power)"))
            .follows_you(true),
        PresenceMember::person(3, "Ada Lovelace", s[0]).activity(PresenceActivity::Idle),
        PresenceMember::person(4, "Grace Hopper", s[2]).editing(true),
        PresenceMember::person(5, "Alan Turing", s[3]).activity(PresenceActivity::Away),
    ];
    ui.label("Avatars: the AI, following you, idle, editing and away");
    ui.horizontal(|ui| {
        for m in &members {
            let _ = presence_avatar(ui, t, m, t.studio.presence.avatar);
        }
    });
    ui.add_space(t.spacing.s2);
    ui.label("The stack: click jumps, double-click follows, +3 opens the people list");
    let mut crowd = vec![
        PresenceMember::ai(1, "Tokito AI").where_text(Some("placing decoupling caps")),
        PresenceMember::person(2, "Afnan Khan", s[1])
            .where_text(Some("editing the schematic, sheet 2 (Power)"))
            .follows_you(true),
        PresenceMember::person(3, "Ada Lovelace", s[0]).activity(PresenceActivity::Idle),
        PresenceMember::person(4, "Grace Hopper", s[2]).editing(true),
        PresenceMember::person(5, "Alan Turing", s[3]).activity(PresenceActivity::Away),
        PresenceMember::person(6, "Edsger Dijkstra", s[4]).view_private(true),
        PresenceMember::person(7, "Barbara Liskov", s[5]),
    ];
    crowd.push(
        PresenceMember::person(8, "Joel Libni", s[0])
            .own_device(true)
            .where_text(Some("on your phone")),
    );
    let out = presence_stack(
        ui,
        t,
        "gallery_presence",
        &PresenceStack::new(&crowd).cursors_hidden(true),
    );
    last_choice(ui, "presence", out.action.map(|a| format!("{a:?}")));
    ui.add_space(t.spacing.s2);
    ui.label("The header with people in it: the stack sits left of the account slot");
    let orgs = [AccountOrg::new("personal", "Personal", true)];
    let status = SaveStatusView::new(
        icons::ph::CLOUD_CHECK,
        Some("Saved"),
        SaveTone::Neutral,
        false,
    );
    with_state(ui, "presence_header", |ui, h: &mut (String, bool)| {
        if h.0.is_empty() {
            h.0 = "Power supply".to_owned();
        }
        let out = studio_header_with_presence(
            ui,
            t,
            &mut h.0,
            &mut h.1,
            Some(&status),
            "gallery_presence_header",
            &AccountSlot::SignedIn(AccountInfo::new("Joel Libni", "joel@example.com", &orgs)),
            &AccountExtras::default(),
            &PresenceStack::new(&crowd),
        );
        last_choice(
            ui,
            "presence_header",
            out.presence.map(|a| format!("{a:?}")),
        );
    });
    ui.add_space(t.spacing.s2);
    ui.label("The note beside a field");
    let _ = presence_note(ui, t, s[1], "Afnan Khan is editing this too");
    ui.add_space(t.spacing.s2);
    canvas_parts(ui, t);
}

/// Name tags, a canvas hint, the follow pill and the canvas bar.
fn canvas_parts(ui: &mut egui::Ui, t: &Tokens) {
    let p = t.studio.presence;
    ui.label("Name tags: a person, the AI and initials, painted on the canvas");
    let (rect, _) = ui.allocate_exact_size(egui::vec2(360.0, 120.0), egui::Sense::hover());
    ui.painter()
        .rect_filled(rect, 0.0, t.studio.schematic.canvas_bg);
    let _ = name_tag(
        ui.painter(),
        t,
        rect.min + egui::vec2(12.0, 12.0),
        "Afnan",
        p.slots[1],
    );
    let _ = name_tag(
        ui.painter(),
        t,
        rect.min + egui::vec2(12.0, 44.0),
        "Tokito AI \u{b7} Placing C12",
        p.ai,
    );
    let _ = name_tag(
        ui.painter(),
        t,
        rect.min + egui::vec2(12.0, 76.0),
        "AL",
        p.slots[3],
    );
    ui.add_space(t.spacing.s2);

    ui.label("A canvas hint: closes on its timer, a press elsewhere, Escape or its action");
    let (hint_area, _) = ui.allocate_exact_size(egui::vec2(360.0, 90.0), egui::Sense::hover());
    ui.painter()
        .rect_filled(hint_area, 0.0, t.studio.schematic.canvas_bg);
    let anchor = egui::Rect::from_min_size(
        hint_area.center() + egui::vec2(-20.0, 8.0),
        egui::vec2(40.0, 20.0),
    );
    with_state(ui, "canvas_hint", |ui, show: &mut bool| {
        if ui.button("Show a hint").clicked() {
            *show = true;
        }
        if *show {
            let view = CanvasHintView::new("Afnan moved this")
                .action(Some("Put it back"))
                .ttl(Some(Duration::from_secs(5)));
            if canvas_hint(ui.ctx(), t, "gallery_hint", anchor, &view).dismissed {
                *show = false;
            }
        }
    });
    ui.add_space(t.spacing.s2);

    ui.label("The follow pill: following, stopped, left and an invite");
    let names = ["Following", "Stopped", "Left", "Invite"];
    let variant = with_state(ui, "follow_variant", |ui, chosen: &mut usize| {
        let _ = c::segmented(ui, t, "Follow variant", &names, chosen, 360.0);
        *chosen
    });
    let variant = match variant {
        0 => FollowVariant::Following,
        1 => FollowVariant::Stopped { back: true },
        2 => FollowVariant::Left,
        _ => FollowVariant::Invite,
    };
    let (demo, _) = ui.allocate_exact_size(egui::vec2(480.0, 200.0), egui::Sense::hover());
    ui.painter()
        .rect_filled(demo, 0.0, t.studio.schematic.canvas_bg);
    let out = follow_frame(
        ui.ctx(),
        t,
        "gallery_follow",
        demo,
        &FollowView::new("Afnan", p.slots[1], variant),
    );
    let said = [
        (out.stop, "stop"),
        (out.follow_again, "follow again"),
        (out.back, "back"),
        (out.accept, "accept"),
        (out.decline, "decline"),
    ]
    .into_iter()
    .find_map(|(hit, name)| hit.then(|| name.to_owned()));
    last_choice(ui, "follow", said);
    ui.add_space(t.spacing.s2);

    ui.label("The canvas bar: a mode the canvas is in");
    let _ = canvas_top_bar(
        ui,
        t,
        "gallery_top_bar",
        "Version preview",
        |ui| {
            ui.label("Viewing Tuesday, 2:14 PM");
        },
        |ui| {
            let _ = Button::new("Back to current")
                .size(ActionSize::Sm)
                .show(ui, t);
            let _ = Button::new("Restore").size(ActionSize::Sm).show(ui, t);
        },
    );
    ui.add_space(t.spacing.s2);
}
