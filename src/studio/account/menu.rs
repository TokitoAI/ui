//! The account menu that opens under the chip.
//!
//! [`account_menu`] lists the identity, the person's orgs, Account, Settings
//! and Sign out. Call it with the chip's [`Response`] right after drawing the
//! chip; [`account_slot`](super::account_slot) does both for a header.
use super::*;
use crate::components::{popup_menu, CheckState};
use crate::menu::{menu_label_with_hint, menu_row, menu_separator, MenuRow, RowToggle};
use crate::{icons, Tokens};
use egui::{Response, Ui};
use std::hash::Hash;

/// The account menu under `trigger`: identity, organization(s), Account,
/// Settings, Sign out. Returns the choice made this frame.
///
/// `trigger` is the chip (or any button) the menu opens under; clicking it
/// toggles the menu. `id_source` keys the open state and must be stable and
/// unique.
///
/// ```
/// # use tokito_ui::{studio::{account_chip, account_menu, AccountAction, AccountInfo, AccountOrg}, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// let orgs = [
///     AccountOrg::new("personal", "Personal", true),
///     AccountOrg::new("acme", "Acme", false).caption("Admin · Pro"),
/// ];
/// let info = AccountInfo::new("Ada Lovelace", "ada@example.com", &orgs);
/// let chip = account_chip(ui, &t, &info);
/// match account_menu(&chip, &t, "account_menu", &info) {
///     Some(AccountAction::SelectOrg(id)) => println!("switch to {id}"),
///     Some(AccountAction::SignOut) => println!("sign out"),
///     _ => {}
/// }
/// # });
/// ```
///
/// # Keyboard
///
/// Escape closes the menu. While it is open, Ctrl+1 to Ctrl+9 pick the
/// matching org row (the hint beside each row shows it), except the active
/// or a switching one. This requires multiple orgs and switching enabled.
/// Interactive rows take
/// part in the menu's Tab order.
///
/// # Accessibility
///
/// The trigger is marked as having a menu popup and reports whether it is
/// expanded. The identity header is a label named "name, email" (the email
/// alone when there is no name).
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
///
/// ```
/// # use tokito_ui::{studio::{account_chip, account_menu_with, AccountInfo, AccountPlanLine, Plan, PlanIcon}, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// let info = AccountInfo::new("Ada Lovelace", "ada@example.com", &[]);
/// let chip = account_chip(ui, &t, &info);
/// let line = AccountPlanLine::new(PlanIcon::Bundled(Plan::Pro), "Pro plan", "412 credits left");
/// let (_action, open_billing) = account_menu_with(&chip, &t, "account_menu", &info, Some(line));
/// if open_billing {
///     // Show Plan & billing.
/// }
/// # });
/// ```
pub fn account_menu_with(
    trigger: &Response,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    info: &AccountInfo<'_>,
    plan_line: Option<AccountPlanLine<'_>>,
) -> (Option<AccountAction>, bool) {
    account_menu_inner(trigger, t, id_source, info, plan_line, None)
}

/// [`account_menu_with`] plus the presence rows between the plan line and
/// Account. [`account_slot_with`](super::account_slot_with) calls it with
/// [`AccountExtras::presence`].
pub(super) fn account_menu_inner(
    trigger: &Response,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    info: &AccountInfo<'_>,
    plan_line: Option<AccountPlanLine<'_>>,
    presence: Option<AccountPresence>,
) -> (Option<AccountAction>, bool) {
    let mut action = None;
    let mut billing = false;
    let labels = crate::studio::labels::StudioLabels::get(&trigger.ctx);
    popup_menu(trigger, t, id_source, |ui| {
        identity_header(ui, t, info);
        menu_separator(ui, t);
        let many = info.orgs.len() > 1;
        let can_switch = many && info.allow_org_switching;
        menu_label_with_hint(
            ui,
            t,
            if many {
                &labels.organizations
            } else {
                &labels.organization
            },
            if can_switch {
                org_menu_shortcut_hint()
            } else {
                ""
            },
        );
        // ⌃1–9 picks an org while the menu is open.
        if can_switch {
            for (idx, key) in ORG_DIGITS.iter().enumerate() {
                if let Some(org) = org_for_digit(info.orgs, idx) {
                    if ui.input_mut(|i| i.consume_key(egui::Modifiers::CTRL, *key)) {
                        action = Some(AccountAction::SelectOrg(org.id.to_owned()));
                        ui.close();
                    }
                }
            }
        }
        for (idx, org) in info.orgs.iter().enumerate() {
            let pickable = can_switch && !org.active && !org.switching;
            let shortcut = if pickable {
                org_row_shortcut_hint(idx + 1)
            } else {
                String::new()
            };
            // MenuRow paints the spinner s3 from the hint, but budgets s1_5
            // for that space and s2_5 before the spinner. Reserve s3 on both
            // sides for a switching org, leaving the name to elide first.
            let mut row_tokens = *t;
            if org.switching {
                row_tokens.spacing.s1_5 = t.spacing.s3 * 2.0 - t.spacing.s2_5;
            }
            let row = menu_row(
                ui,
                &row_tokens,
                MenuRow {
                    mark: Some(org.name),
                    label: org.name,
                    caption: &org.caption,
                    hint: if org.switching {
                        &labels.switching
                    } else {
                        &shortcut
                    },
                    hint_ink: org.switching.then_some(t.colors.subtle_foreground),
                    hint_spinner: org.switching,
                    checked: org.active,
                    interactive: pickable,
                    disabled: org.switching,
                    ..Default::default()
                },
            );
            if pickable && row.clicked() {
                action = Some(AccountAction::SelectOrg(org.id.to_owned()));
            }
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
        if let Some(p) = presence {
            menu_separator(ui, t);
            let hide = menu_row(
                ui,
                t,
                MenuRow {
                    icon: Some(icons::ph::EYE_SLASH),
                    label: &labels.hide_my_cursor,
                    caption: &labels.hide_my_cursor_caption,
                    toggle: Some(RowToggle::Checkbox(if p.hide_cursor {
                        CheckState::On
                    } else {
                        CheckState::Off
                    })),
                    ..Default::default()
                },
            );
            if hide.clicked() {
                action = Some(AccountAction::HideMyCursor(!p.hide_cursor));
            }
            let ask = ui
                .add_enabled_ui(p.can_ask_to_follow, |ui| {
                    menu_item_with_hint(ui, t, icons::ph::BROADCAST, &labels.ask_to_follow, "")
                })
                .inner;
            if ask {
                action = Some(AccountAction::AskToFollow);
            }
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
/// (a keyboard shortcut). An empty hint paints nothing extra. Returns `true`
/// on the frame the row is clicked, which also closes the menu.
///
/// Call it inside a popup, such as the closure of
/// [`popup_menu`](crate::components::popup_menu).
///
/// ```
/// # use tokito_ui::{icons, studio::{menu_item_with_hint, settings_shortcut_hint}, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// if menu_item_with_hint(ui, &t, icons::ph::GEAR_SIX, "Settings", settings_shortcut_hint()) {
///     // Open settings.
/// }
/// # });
/// ```
pub fn menu_item_with_hint(ui: &mut Ui, t: &Tokens, glyph: &str, label: &str, hint: &str) -> bool {
    // "Sign out" has an arrow that leaves to the right and no mirrored twin in
    // the icon font. The row reserves the icon's slot and the glyph is painted
    // reflected over it.
    let mirrored = glyph == icons::ph::SIGN_OUT && crate::theme::is_rtl(ui.ctx());
    let response = menu_row(
        ui,
        t,
        MenuRow {
            icon: if mirrored { None } else { Some(glyph) },
            indent: mirrored,
            label,
            hint,
            ..Default::default()
        },
    );
    if mirrored {
        let side = t.sizes.icon_md;
        let centre = egui::pos2(
            response.rect.right() - t.spacing.s2 - side * 0.5,
            response.rect.center().y,
        );
        crate::studio::mirrored::paint_mirrored(
            ui.painter(),
            centre,
            glyph,
            icons::font(side),
            t.colors.subtle_foreground,
        );
    }
    response.clicked()
}

const ORG_DIGITS: [egui::Key; 9] = [
    egui::Key::Num1,
    egui::Key::Num2,
    egui::Key::Num3,
    egui::Key::Num4,
    egui::Key::Num5,
    egui::Key::Num6,
    egui::Key::Num7,
    egui::Key::Num8,
    egui::Key::Num9,
];

/// The org a ⌃1–9 press picks: the `n`th row (0-based), unless it is the
/// active or a switching one, or there is only one org.
fn org_for_digit<'a, 'b>(orgs: &'b [AccountOrg<'a>], idx: usize) -> Option<&'b AccountOrg<'a>> {
    if orgs.len() < 2 {
        return None;
    }
    orgs.get(idx).filter(|o| !o.active && !o.switching)
}
