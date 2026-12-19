//! Account pieces: the chip, its menu, the header slot, the settings entry,
//! the provider buttons and the one-time code field.
use super::super::super::c;
use super::{last_choice, with_state};
use eframe::egui;
use tokito_ui::studio::*;
use tokito_ui::Tokens;

pub(super) fn show(ui: &mut egui::Ui, t: &Tokens) {
    c::section_header(ui, t, "Account", None);
    ui.add_space(t.spacing.s2_5);

    let orgs = [
        AccountOrg::new("personal", "Personal", true).caption("Owner · Free"),
        AccountOrg::new("acme", "Acme Robotics", false).caption("Admin · Pro"),
    ];
    let info = AccountInfo::new("Joel Libni", "joel@example.com", &orgs);
    let narrow = t.spacing.s8 * 3.0;

    ui.label("Chip: full, limited, open, attention");
    ui.horizontal(|ui| {
        let _ = account_chip(ui, t, &info);
        let _ = account_chip_limited(ui, t, &info, narrow);
        let _ = account_chip_open(ui, t, &info, f32::INFINITY, true);
        let _ = account_chip_attention(ui, t, &info, f32::INFINITY, false, true);
    });
    ui.add_space(t.spacing.s2);

    ui.label("Read-only memberships and a switcher with a plan line");
    ui.horizontal(|ui| {
        let memberships = info.allow_org_switching(false);
        let plain = account_chip(ui, t, &memberships);
        if let Some(action) = account_menu(&plain, t, "gallery_account_menu", &memberships) {
            last_choice(ui, "account_menu", Some(format!("{action:?}")));
        }
        let planned = account_chip(ui, t, &info);
        let line = AccountPlanLine::new(PlanIcon::Mark, "Free plan", "412 credits left");
        let (action, billing) =
            account_menu_with(&planned, t, "gallery_account_menu_plan", &info, Some(line));
        if let Some(action) = action {
            last_choice(ui, "account_menu", Some(format!("{action:?}")));
        }
        if billing {
            last_choice(ui, "account_menu", Some("Plan & billing".to_owned()));
        }
    });
    last_choice(ui, "account_menu", None);
    ui.add_space(t.spacing.s2);

    ui.label("A menu row with a shortcut hint");
    c::select(
        ui,
        t,
        "gallery_hint_select",
        "Settings",
        t.spacing.s8 * 4.0,
        |ui| {
            if menu_item_with_hint(
                ui,
                t,
                tokito_ui::icons::ph::GEAR_SIX,
                "Settings",
                settings_shortcut_hint(),
            ) {
                ui.close();
            }
        },
    );
    ui.add_space(t.spacing.s2);

    ui.label("Header slot: gear, signed out, signed in, limited, with extras");
    ui.horizontal(|ui| {
        for (id, slot) in [
            ("gallery_slot_gear", AccountSlot::Gear),
            ("gallery_slot_out", AccountSlot::SignedOut),
            ("gallery_slot_in", AccountSlot::SignedIn(info)),
        ] {
            if let Some(action) = account_slot(ui, t, id, &slot) {
                last_choice(ui, "account_slot", Some(format!("{action:?}")));
            }
        }
        let _ = account_slot_limited(
            ui,
            t,
            "gallery_slot_limited",
            &AccountSlot::SignedIn(info),
            narrow,
        );
    });
    ui.horizontal(|ui| {
        let mut plan = AccountPlanLine::new(PlanIcon::Mark, "Free plan", "58 credits left");
        plan.hint_ink = Some(t.colors.warning);
        let mut usage = UsageRing::for_window(80, false, false);
        usage.label = Some("58 left");
        let mut extras = AccountExtras::default();
        extras.plan_line = Some(plan);
        extras.usage = Some(usage);
        extras.attention = true;
        let out = account_slot_with(
            ui,
            t,
            "gallery_slot_extras",
            &AccountSlot::SignedIn(info),
            f32::INFINITY,
            &extras,
        );
        if let Some(action) = out.action {
            last_choice(ui, "account_slot", Some(format!("{action:?}")));
        }
        if out.open_billing {
            last_choice(ui, "account_slot", Some("Plan & billing".to_owned()));
        }
        if ui.button("Open the menu from code").clicked() {
            open_account_menu(ui.ctx(), "gallery_slot_extras");
        }
    });
    last_choice(ui, "account_slot", None);
    ui.add_space(t.spacing.s2);

    ui.label(
        "Presence rows in the menu: Hide my cursor toggles, Ask to follow is greyed while hidden",
    );
    with_state(ui, "account_presence", |ui, hide: &mut bool| {
        let mut extras = AccountExtras::default();
        extras.presence = Some(AccountPresence::new(*hide, !*hide));
        let out = account_slot_with(
            ui,
            t,
            "gallery_slot_presence",
            &AccountSlot::SignedIn(info),
            f32::INFINITY,
            &extras,
        );
        if let Some(action) = out.action {
            if let AccountAction::HideMyCursor(hidden) = action {
                *hide = hidden;
            }
            last_choice(ui, "account_presence", Some(format!("{action:?}")));
        }
    });
    last_choice(ui, "account_presence", None);
    ui.add_space(t.spacing.s2);

    ui.label("Settings sidebar entry: signed in, selected, signed out");
    ui.scope(|ui| {
        ui.set_max_width(t.spacing.s8 * 6.0);
        let _ = nav_account_item(ui, t, Some(&info), false);
        let _ = nav_account_item(ui, t, Some(&info), true);
        let _ = nav_account_item(ui, t, None, false);
    });
    ui.add_space(t.spacing.s2);

    ui.label("Sign-in: provider buttons, divider, one-time code");
    let width = t.spacing.s8 * 8.0;
    ui.scope(|ui| {
        ui.set_max_width(width);
        let height = t.sizes.control_tall;
        let _ = provider_button(
            ui,
            t,
            ProviderMark::Google,
            "Continue with Google",
            width,
            height,
            true,
        );
        let _ = provider_button(
            ui,
            t,
            ProviderMark::Github,
            "Continue with GitHub",
            width,
            height,
            false,
        );
        or_divider(ui, t, "or", width);
        with_state(ui, "code", |ui, code: &mut String| {
            let out = code_input(ui, t, "gallery_code", code, width);
            let state = if out.complete {
                "Code complete"
            } else {
                "Type or paste an 8 digit code"
            };
            ui.weak(state);
        });
    });
}
