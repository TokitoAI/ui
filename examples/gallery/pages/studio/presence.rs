//! Presence parts: the avatar in each of its states and the note beside a field.
use super::super::super::c;
use eframe::egui;
use tokito_ui::studio::*;
use tokito_ui::Tokens;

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
    ui.label("The note beside a field");
    let _ = presence_note(ui, t, s[1], "Afnan Khan is editing this too");
    ui.add_space(t.spacing.s2);
}
