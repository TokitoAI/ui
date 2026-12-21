//! Settings pieces: the shell and its sidebar, page, section, card, row,
//! badge, facts, value, pill, inline field and the licence notices.
use super::super::super::c;
use super::with_state;
use eframe::egui;
use tokito_ui::components::ScrollAreaExt as _;
use tokito_ui::studio::notices::THIRD_PARTY_NOTICES;
use tokito_ui::studio::*;
use tokito_ui::Tokens;

#[derive(Clone, Default)]
struct Profile {
    name: String,
    saving: bool,
}

pub(super) fn show(ui: &mut egui::Ui, t: &Tokens) {
    c::section_header(ui, t, "Settings", None);
    ui.add_space(t.spacing.s2_5);

    let orgs = [AccountOrg::new("personal", "Personal", true)];
    let info = AccountInfo::new("Joel Libni", "joel@example.com", &orgs);
    ui.label("Shell: sidebar and a scrolling page");
    egui::Frame::new()
        .stroke(egui::Stroke::new(t.sizes.stroke, t.colors.border))
        .corner_radius(t.radius.rounding_md())
        .show(ui, |ui| {
            settings_shell(
                ui,
                t,
                t.spacing.s8 * 7.0,
                t.spacing.s8 * 16.0,
                "gallery_settings_page",
                |ui| {
                    nav_group_label(ui, t, "Account", true);
                    let _ = nav_account_item(ui, t, Some(&info), true);
                    nav_group_label(ui, t, "Organization · Personal", false);
                    let _ = c::nav_item(ui, t, "Plan & billing", false);
                    nav_group_label(ui, t, "App", false);
                    let _ = c::nav_item(ui, t, "Notices", false);
                },
                |ui| page(ui, t),
            );
        });
    ui.add_space(t.spacing.s2);

    ui.label("Licence notices");
    ui.scope(|ui| {
        egui::ScrollArea::vertical()
            .id_salt("gallery_notices")
            .max_height(t.spacing.s8 * 8.0)
            .show_themed(ui, t, |ui| notices_view(ui, t, THIRD_PARTY_NOTICES));
    });
}

fn page(ui: &mut egui::Ui, t: &Tokens) {
    settings_page(ui, t, "Account", |ui| {
        settings_section_first(ui, t, "Profile");
        settings_card(ui, t, |ui| {
            with_state(ui, "profile", |ui, profile: &mut Profile| {
                if profile.name.is_empty() {
                    profile.name = "Joel Libni".to_owned();
                }
                let mut row = SettingsRow::default();
                row.label = "Display name";
                row.description = Some("Shown on your chip and in comments.");
                if profile.name.trim().is_empty() {
                    row.error = Some("A name cannot be empty");
                }
                let _ = settings_row(ui, t, row, |ui| {
                    let status = if profile.name.trim().is_empty() {
                        FieldStatus::Invalid("A name cannot be empty")
                    } else if profile.saving {
                        FieldStatus::Saving
                    } else {
                        FieldStatus::Idle
                    };
                    let edit = inline_text_field(
                        ui,
                        t,
                        "gallery_display_name",
                        &mut profile.name,
                        "Your name",
                        t.spacing.s8 * 5.0,
                        status,
                    );
                    profile.saving = edit.has_focus() && edit.changed();
                });
            });
            let mut status = SettingsRow::default();
            status.label = "Email";
            status.badge = Some(RowBadge::new(c::BannerKind::Success, "Verified"));
            let _ = settings_row(ui, t, status, |ui| {
                let _ = settings_value(ui, t, "joel@example.com");
            });
            let mut waiting = SettingsRow::default();
            waiting.label = "Plan";
            let mut activating = RowBadge::new(c::BannerKind::Info, "Activating");
            activating.spinner = true;
            waiting.badge = Some(activating);
            let _ = settings_row(ui, t, waiting, |ui| {
                let _ = pill(ui, t, "Free plan");
                let _ = row_badge(ui, t, RowBadge::new(c::BannerKind::Warning, "Ends Dec 28"));
            });
        });
        settings_footnote(ui, t, "Changes save when you leave the field.");

        settings_section(ui, t, "Identifiers");
        settings_card(ui, t, |ui| {
            settings_facts(
                ui,
                t,
                &[
                    Fact::new("Member since", "Dec 2026"),
                    Fact::mono("Account id", "9f3c2a71-4be0-4c1d-8a55-0d7e6c1b2f34"),
                ],
            );
        });

        settings_section_note(ui, t, "Billing", "Charged monthly in INR");
        settings_section_info(ui, t, "Credits", "Credits pay for Tokito AI runs.");
        settings_card(ui, t, |ui| {
            let mut row = SettingsRow::default();
            row.label = "Payment method";
            row.clickable = true;
            let _ = settings_row(ui, t, row, |ui| {
                let _ = settings_value(ui, t, "Visa ending 4242");
            });
        });
        // The same heading with nothing above it; the gap comes from the caller.
        ui.add_space(t.spacing.s5);
        settings_section_info_first(ui, t, "Usage", "Usage counts runs this month.");
    });
}
