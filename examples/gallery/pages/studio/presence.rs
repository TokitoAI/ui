//! Presence parts: the avatar in each of its states, the stack with its people list, the header with people in it, and the note beside a field.
use super::super::super::c;
use super::{last_choice, with_state};
use eframe::egui;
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
}
