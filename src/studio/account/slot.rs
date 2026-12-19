//! The header's top-right account slot, and the shortcut hints the account
//! menu prints.
//!
//! [`account_slot`] is the entry point: a gear, a "Sign in" button or the
//! signed-in chip, all returning one [`AccountAction`]. [`account_slot_with`]
//! adds the billing extras (usage ring, plan line, attention dot).
use super::*;
use crate::theme::weighted_galley;
use crate::{icons, Tokens};
use egui::{Color32, Response, Ui};
use std::hash::Hash;

/// What sits at the top-right of a header.
///
/// ```
/// # use tokito_ui::studio::{AccountInfo, AccountSlot};
/// let info = AccountInfo::new("Ada", "ada@example.com", &[]);
/// let _signed_in = AccountSlot::SignedIn(info);
/// let _signed_out = AccountSlot::SignedOut;
/// ```
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
pub enum AccountSlot<'a> {
    /// A settings gear, for a host that has no account.
    Gear,
    /// A "Sign in" button.
    SignedOut,
    /// The avatar + org chip, opening the account menu.
    SignedIn(AccountInfo<'a>),
}

/// A choice made in the account slot.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum AccountAction {
    /// The "Sign in" button was pressed.
    SignIn,
    /// Account was chosen in the menu.
    OpenAccount,
    /// Settings was chosen in the menu, or the settings gear was pressed.
    OpenSettings,
    /// Sign out was chosen in the menu.
    SignOut,
    /// Switch to the org with this id: a click on its row, or ⌃1–9 in the
    /// open menu.
    SelectOrg(String),
    /// "Hide my cursor" was chosen: `true` hides your cursor from teammates,
    /// `false` shows it again. Only sent when [`AccountExtras::presence`] is set.
    HideMyCursor(bool),
    /// "Ask everyone to follow me" was chosen. Only sent when
    /// [`AccountExtras::presence`] is set and asking is allowed.
    AskToFollow,
}

/// The settings shortcut as the menu prints it: "⌘," on macOS, "Ctrl+,"
/// elsewhere. It is only a label: the host binds the key.
///
/// ```
/// # use tokito_ui::studio::settings_shortcut_hint;
/// assert!(!settings_shortcut_hint().is_empty());
/// ```
pub fn settings_shortcut_hint() -> &'static str {
    if cfg!(target_os = "macos") {
        "⌘,"
    } else {
        "Ctrl+,"
    }
}

/// The hint beside the "Organizations" label: the shortcut that opens the
/// menu at the org list: "⌘⇧O" on macOS, "Ctrl+Shift+O" elsewhere. It is only
/// a label: the host binds the key and calls [`open_account_menu`].
///
/// ```
/// # use tokito_ui::studio::org_menu_shortcut_hint;
/// assert!(!org_menu_shortcut_hint().is_empty());
/// ```
pub fn org_menu_shortcut_hint() -> &'static str {
    if cfg!(target_os = "macos") {
        "⌘⇧O"
    } else {
        "Ctrl+Shift+O"
    }
}

/// The hint on the `n`th org row (1-based): the shortcut that picks it while
/// the menu is open: "⌃n" on macOS, "Ctrl+n" elsewhere.
///
/// ```
/// # use tokito_ui::studio::org_row_shortcut_hint;
/// assert!(org_row_shortcut_hint(2).ends_with('2'));
/// ```
pub fn org_row_shortcut_hint(n: usize) -> String {
    if cfg!(target_os = "macos") {
        format!("⌃{n}")
    } else {
        format!("Ctrl+{n}")
    }
}

/// Open the account menu `id_source` from code. It pairs with the app's
/// ⌘⇧O (see [`org_menu_shortcut_hint`]). `id_source` is the one given to
/// [`account_slot`].
///
/// ```
/// # use tokito_ui::studio::open_account_menu;
/// # egui::__run_test_ui(|ui| {
/// // The host's Ctrl+Shift+O handler:
/// open_account_menu(ui.ctx(), "header_account");
/// # });
/// ```
pub fn open_account_menu(ctx: &egui::Context, id_source: impl Hash + std::fmt::Debug) {
    crate::components::overlays::set_open(ctx, egui::Id::unique(&id_source), true);
}

/// Draw the header's account slot and return what was chosen this frame.
///
/// `id_source` keys the menu's open state; it must be stable and unique.
/// The pieces draw right to left, as a header lays them out.
///
/// ```
/// # use tokito_ui::{studio::{account_slot, AccountAction, AccountInfo, AccountSlot}, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// let info = AccountInfo::new("Ada Lovelace", "ada@example.com", &[]);
/// let slot = AccountSlot::SignedIn(info);
/// if let Some(AccountAction::OpenSettings) = account_slot(ui, &t, "header_account", &slot) {
///     // Show settings.
/// }
/// # });
/// ```
///
/// # Keyboard
///
/// Every part is a focusable button: Tab reaches it and a focused one is
/// activated like any egui click target (Enter or Space). The signed-in chip
/// opens the menu with its own keys; see [`account_menu`].
///
/// # Accessibility
///
/// The gear is a button named by the `settings` label; the signed-out state
/// adds the same gear beside the "Sign in" button, which is a text button named
/// by its label. The chip is a button named by the person's
/// name; see [`account_chip`].
pub fn account_slot(
    ui: &mut Ui,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    slot: &AccountSlot<'_>,
) -> Option<AccountAction> {
    account_slot_limited(ui, t, id_source, slot, f32::INFINITY)
}

/// [`account_slot`] whose chip is no wider than `max_w`, however much room is
/// left. A header budgets the slot's width ahead of drawing, so the chip must
/// not grow into room another part is about to take.
///
/// ```
/// # use tokito_ui::{studio::{account_slot_limited, AccountInfo, AccountSlot}, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// let info = AccountInfo::new("Ada Lovelace", "ada@example.com", &[]);
/// let slot = AccountSlot::SignedIn(info);
/// account_slot_limited(ui, &t, "header_account", &slot, 160.0);
/// # });
/// ```
pub fn account_slot_limited(
    ui: &mut Ui,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    slot: &AccountSlot<'_>,
    max_w: f32,
) -> Option<AccountAction> {
    account_slot_with(ui, t, id_source, slot, max_w, &AccountExtras::default()).action
}

/// The account menu's plan line: the plan icon, "{Plan} plan", and a status
/// hint ("412 credits left", "Activating…", "Payment failed"). It sits under
/// the active org row, since the plan belongs to the org. Build it with
/// [`AccountPlanLine::new`].
///
/// ```
/// # use tokito_ui::studio::{AccountPlanLine, Plan, PlanIcon};
/// let line = AccountPlanLine::new(PlanIcon::Bundled(Plan::Pro), "Pro plan", "412 credits left");
/// assert_eq!(line.label, "Pro plan");
/// ```
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
#[must_use]
pub struct AccountPlanLine<'a> {
    /// The plan's icon, 16 pt, in the row's leading slot.
    pub icon: crate::brand::PlanIcon,
    /// The row's text, for example "Pro plan".
    pub label: &'a str,
    /// The right-aligned status text, for example "412 credits left".
    pub hint: &'a str,
    /// The hint's colour. `None` uses `subtle_foreground`; a caller passes the
    /// usage level's colour from 75 % and `destructive` for a failed payment.
    pub hint_ink: Option<Color32>,
    /// Show a 12 pt spinner before the hint (for "Activating…").
    pub hint_spinner: bool,
}

impl<'a> AccountPlanLine<'a> {
    /// A plan line with the standard hint colour.
    pub fn new(icon: crate::brand::PlanIcon, label: &'a str, hint: &'a str) -> Self {
        Self {
            icon,
            label,
            hint,
            hint_ink: None,
            hint_spinner: false,
        }
    }
}

/// The account menu's presence rows, "Hide my cursor" and "Ask everyone to
/// follow me", for a design that other people are in. Set it as
/// [`AccountExtras::presence`]; without it the menu has no such rows.
///
/// ```
/// # use tokito_ui::studio::{AccountExtras, AccountPresence};
/// let mut extras = AccountExtras::default();
/// extras.presence = Some(AccountPresence::new(false, true));
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
#[must_use]
pub struct AccountPresence {
    /// Your cursor is hidden from teammates: the "Hide my cursor" row is
    /// checked, and choosing it reports `HideMyCursor(false)`.
    pub hide_cursor: bool,
    /// "Ask everyone to follow me" can be used now. When false the row is
    /// shown disabled.
    pub can_ask_to_follow: bool,
}

impl AccountPresence {
    /// The rows in these states.
    pub fn new(hide_cursor: bool, can_ask_to_follow: bool) -> Self {
        Self {
            hide_cursor,
            can_ask_to_follow,
        }
    }

    /// Whether your cursor is hidden.
    pub fn hide_cursor(mut self, hide_cursor: bool) -> Self {
        self.hide_cursor = hide_cursor;
        self
    }

    /// Whether "Ask everyone to follow me" is available.
    pub fn can_ask_to_follow(mut self, can_ask_to_follow: bool) -> Self {
        self.can_ask_to_follow = can_ask_to_follow;
        self
    }
}

/// What a signed-in account slot shows besides the chip.
#[derive(Clone, Copy, Debug, Default)]
#[non_exhaustive]
#[must_use]
pub struct AccountExtras<'a> {
    /// A plan line in the account menu; clicking it reports
    /// [`SlotOutcome::open_billing`].
    pub plan_line: Option<AccountPlanLine<'a>>,
    /// A 7 pt `destructive` dot on the chip's avatar (a failed payment).
    pub attention: bool,
    /// The header usage ring, 6 pt left of the chip. A narrow header sheds it
    /// once the chip has dropped its org text.
    pub usage: Option<crate::studio::billing::UsageRing<'a>>,
    /// The ring's popover is open: the ring keeps its hover fill.
    pub usage_open: bool,
    /// The presence rows in the account menu, after the plan line. `None`
    /// shows none.
    pub presence: Option<AccountPresence>,
}

/// What happened in an [`account_slot_with`] this frame.
#[derive(Clone, Debug, Default)]
#[must_use]
pub struct SlotOutcome {
    /// What was chosen in the slot this frame, if anything.
    pub action: Option<AccountAction>,
    /// The menu's plan line was clicked: open Plan & billing.
    pub open_billing: bool,
    /// The usage ring's response, when it was drawn: attach its tooltip and
    /// its [`popover`](crate::components::popover) to it.
    pub usage: Option<Response>,
}

/// [`account_slot_limited`] with the billing extras: the usage ring left of the
/// chip, the plan line in the menu and the attention dot. Draws right to left
/// (the chip at the edge), as the header lays it out.
///
/// ```
/// # use tokito_ui::{studio::{account_slot_with, AccountExtras, AccountInfo, AccountPlanLine, AccountSlot, Plan, PlanIcon}, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// let info = AccountInfo::new("Ada Lovelace", "ada@example.com", &[]);
/// let slot = AccountSlot::SignedIn(info);
/// let mut extras = AccountExtras::default();
/// extras.plan_line = Some(AccountPlanLine::new(
///     PlanIcon::Bundled(Plan::Pro),
///     "Pro plan",
///     "412 credits left",
/// ));
/// let out = account_slot_with(ui, &t, "header_account", &slot, f32::INFINITY, &extras);
/// if out.open_billing {
///     // Show Plan & billing.
/// }
/// # });
/// ```
pub fn account_slot_with(
    ui: &mut Ui,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    slot: &AccountSlot<'_>,
    max_w: f32,
    extras: &AccountExtras<'_>,
) -> SlotOutcome {
    let mut out = SlotOutcome::default();
    let labels = crate::studio::labels::StudioLabels::get(ui.ctx());
    match slot {
        AccountSlot::Gear => {
            let gear = crate::components::icon_button(
                ui,
                t,
                icons::ph::GEAR_SIX,
                t.spacing.s6,
                t.colors.subtle_foreground,
            )
            .on_hover_text(&labels.settings);
            // The glyph names itself in English: use the label.
            crate::a11y::button(&gear, &labels.settings);
            out.action = gear.clicked().then_some(AccountAction::OpenSettings);
        }
        AccountSlot::SignedOut => {
            // Right-to-left callers draw "Sign in" first, so it sits at the
            // edge where the signed-in chip appears; the gear is inside it.
            if crate::components::text_button_sized(
                ui,
                t,
                crate::components::ButtonKind::Primary,
                crate::components::ButtonSize::Sm,
                &labels.sign_in,
            )
            .clicked()
            {
                out.action = Some(AccountAction::SignIn);
            }
            if settings_gear(ui, t).clicked() {
                out.action = Some(AccountAction::OpenSettings);
            }
        }
        AccountSlot::SignedIn(info) => {
            let ring_w = extras.usage.map(|r| {
                crate::studio::billing::usage_ring_button_width(ui, t, &r) + t.studio.usage_ring_gap
            });
            let name_only = chip_name_only_width(ui, t, info);
            let show_ring = ring_w.is_some_and(|w| max_w >= w + name_only);
            let chip_max = if show_ring {
                max_w - ring_w.unwrap_or(0.0)
            } else {
                max_w
            };
            let open = crate::components::overlays::is_open(ui.ctx(), egui::Id::unique(&id_source));
            let chip = account_chip_attention(ui, t, info, chip_max, open, extras.attention);
            if show_ring {
                if let Some(ring) = extras.usage {
                    let sp = ui.spacing().item_spacing.x;
                    ui.add_space((t.studio.usage_ring_gap - sp).max(0.0));
                    out.usage = Some(crate::studio::billing::usage_ring_button(
                        ui,
                        t,
                        ring,
                        extras.usage_open,
                    ));
                }
            }
            let (action, billing) = menu::account_menu_inner(
                &chip,
                t,
                id_source,
                info,
                extras.plan_line,
                extras.presence,
            );
            out.action = action;
            out.open_billing = billing;
        }
    }
    out
}

/// The chip's width with its name but no org text: the width under which a
/// header sheds the usage ring.
fn chip_name_only_width(ui: &Ui, t: &Tokens, info: &AccountInfo<'_>) -> f32 {
    let name = weighted_galley(
        ui,
        &info.label(),
        t.typography.label,
        t.typography.weight_medium,
        Color32::PLACEHOLDER,
    );
    chip_layout(
        t,
        t.studio.chip_max_width,
        t.studio.chip_avatar_size,
        name.size().x,
        0.0,
    )
    .width
}

/// The widths a header must keep for `slot`: `(full, least)`. The signed-out
/// button pair and the gear cannot shrink; the chip can, down to its avatar.
/// With the usage ring it adds to the full width only, since the ring is shed
/// before the chip shrinks to its avatar.
pub(crate) fn slot_widths_with(
    ui: &Ui,
    t: &Tokens,
    slot: &AccountSlot<'_>,
    spacing: f32,
    extras: &AccountExtras<'_>,
) -> (f32, f32) {
    let (full, least) = slot_widths_bare(ui, t, slot, spacing);
    match (slot, extras.usage) {
        (AccountSlot::SignedIn(_), Some(ring)) => (
            full + crate::studio::billing::usage_ring_button_width(ui, t, &ring)
                + t.studio.usage_ring_gap,
            least,
        ),
        _ => (full, least),
    }
}

fn slot_widths_bare(ui: &Ui, t: &Tokens, slot: &AccountSlot<'_>, spacing: f32) -> (f32, f32) {
    match slot {
        AccountSlot::Gear => (t.spacing.s6, t.spacing.s6),
        AccountSlot::SignedOut => {
            let sign_in = crate::studio::labels::StudioLabels::get(ui.ctx())
                .sign_in
                .clone();
            let text = weighted_galley(
                ui,
                &sign_in,
                t.typography.label,
                t.typography.weight_semibold,
                Color32::PLACEHOLDER,
            );
            let button = text.size().x + t.spacing.s3 * 2.0;
            let w = button + spacing + t.studio.slot_button_height;
            (w, w)
        }
        AccountSlot::SignedIn(info) => {
            let name = weighted_galley(
                ui,
                &info.label(),
                t.typography.label,
                t.typography.weight_medium,
                Color32::PLACEHOLDER,
            );
            let org = info.active_org().map(|o| {
                weighted_galley(
                    ui,
                    &super::chip::org_text(crate::theme::is_rtl(ui.ctx()), o.name),
                    t.typography.compact,
                    t.typography.weight_regular,
                    Color32::PLACEHOLDER,
                )
            });
            let full = chip_layout(
                t,
                t.studio.chip_max_width,
                t.studio.chip_avatar_size,
                name.size().x,
                org.as_ref().map_or(0.0, |g| g.size().x),
            )
            .width;
            (
                full,
                t.studio.chip_padding_left * 2.0 + t.studio.chip_avatar_size,
            )
        }
    }
}

/// The settings gear shown when there is no account menu to hold Settings:
/// a 30 pt ghost button.
fn settings_gear(ui: &mut Ui, t: &Tokens) -> Response {
    let settings = crate::studio::labels::StudioLabels::get(ui.ctx())
        .settings
        .clone();
    let r = crate::components::ghost_icon_button(
        ui,
        t,
        icons::ph::GEAR_SIX,
        t.studio.slot_button_height,
        t.colors.subtle_foreground,
    )
    .on_hover_text(format!("{} ({})", settings, settings_shortcut_hint()));
    r.widget_info(|| crate::a11y::labelled(egui::Role::Button, true, &settings));
    r
}
