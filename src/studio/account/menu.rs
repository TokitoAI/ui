use super::*;
use crate::components::popup_menu;
use crate::menu::{menu_label, menu_row, menu_separator, MenuRow};
use crate::{icons, Tokens};
use egui::{Response, Ui};
use std::hash::Hash;

/// The account menu under `trigger`: identity, organization(s), Account,
/// Settings, Sign out. Returns the choice made this frame.
pub fn account_menu(
    trigger: &Response,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    info: &AccountInfo<'_>,
) -> Option<AccountAction> {
    account_menu_with(trigger, t, id_source, info, None).0
}

/// [`account_menu`] with the org's plan line under the active org row.
/// Returns the action and whether the plan line was clicked.
pub fn account_menu_with(
    trigger: &Response,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    info: &AccountInfo<'_>,
    plan_line: Option<AccountPlanLine<'_>>,
) -> (Option<AccountAction>, bool) {
    let mut action = None;
    let mut billing = false;
    let labels = crate::studio::labels::StudioLabels::get(&trigger.ctx);
    popup_menu(trigger, t, id_source, |ui| {
        identity_header(ui, t, info);
        menu_separator(ui, t);
        menu_label(
            ui,
            t,
            if info.orgs.len() > 1 {
                &labels.organizations
            } else {
                &labels.organization
            },
        );
        for org in info.orgs {
            // Display only until the app can act in another org.
            menu_row(
                ui,
                t,
                MenuRow {
                    mark: Some(org.name),
                    label: org.name,
                    checked: org.active,
                    interactive: false,
                    ..Default::default()
                },
            );
        }
        if let Some(line) = plan_line {
            billing = menu_row(
                ui,
                t,
                MenuRow {
                    plan: Some(line.icon),
                    label: line.label,
                    hint: line.hint,
                    hint_ink: Some(line.hint_ink.unwrap_or(t.colors.subtle_foreground)),
                    hint_spinner: line.hint_spinner,
                    ..Default::default()
                },
            )
            .clicked();
        }
        menu_separator(ui, t);
        if menu_item_with_hint(ui, t, icons::ph::USER_CIRCLE, &labels.account, "") {
            action = Some(AccountAction::OpenAccount);
        }
        if menu_item_with_hint(
            ui,
            t,
            icons::ph::GEAR_SIX,
            &labels.settings,
            settings_shortcut_hint(),
        ) {
            action = Some(AccountAction::OpenSettings);
        }
        menu_separator(ui, t);
        if menu_item_with_hint(ui, t, icons::ph::SIGN_OUT, &labels.sign_out, "") {
            action = Some(AccountAction::SignOut);
        }
    });
    (action, billing)
}

/// A [`crate::components::menu_item`] with a right-aligned muted `hint`
/// (a keyboard shortcut). An empty hint paints nothing extra.
pub fn menu_item_with_hint(ui: &mut Ui, t: &Tokens, glyph: &str, label: &str, hint: &str) -> bool {
    menu_row(
        ui,
        t,
        MenuRow {
            icon: Some(glyph),
            label,
            hint,
            ..Default::default()
        },
    )
    .clicked()
}
