use super::*;
use crate::theme::weighted_galley;
use crate::{icons, Tokens};
use egui::{Color32, Response, Ui};
use std::hash::Hash;

/// What sits at the top-right of a header.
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
    SignIn,
    OpenAccount,
    OpenSettings,
    SignOut,
    /// Switch to the org with this id: a click on its row, or ⌃1–9 in the
    /// open menu.
    SelectOrg(String),
}

/// The settings shortcut as the menu prints it.
pub fn settings_shortcut_hint() -> &'static str {
    if cfg!(target_os = "macos") {
        "⌘,"
    } else {
        "Ctrl+,"
    }
}

/// The hint beside the "Organizations" label: the shortcut that opens the
/// menu at the org list.
pub fn org_menu_shortcut_hint() -> &'static str {
    if cfg!(target_os = "macos") {
        "⌘⇧O"
    } else {
        "Ctrl+Shift+O"
    }
}

/// The hint on the `n`th org row (1-based): the shortcut that picks it while
/// the menu is open.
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
pub fn open_account_menu(ctx: &egui::Context, id_source: impl Hash + std::fmt::Debug) {
    crate::components::overlays::set_open(ctx, egui::Id::unique(&id_source), true);
}

/// Draw the header's account slot and return what was chosen this frame.
///
/// `id_source` keys the menu's open state; it must be stable and unique.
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
/// the active org row, since the plan belongs to the org.
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
#[must_use]
pub struct AccountPlanLine<'a> {
    pub icon: crate::brand::PlanIcon,
    pub label: &'a str,
    pub hint: &'a str,
    /// `text_2` by default; the usage level's colour from 75 %, `danger` for
    /// a failed payment.
    pub hint_ink: Option<Color32>,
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

/// What a signed-in account slot shows besides the chip.
#[derive(Clone, Copy, Debug, Default)]
#[non_exhaustive]
#[must_use]
pub struct AccountExtras<'a> {
    /// A plan line in the account menu; clicking it reports
    /// [`SlotOutcome::open_billing`].
    pub plan_line: Option<AccountPlanLine<'a>>,
    /// A 7 pt `danger` dot on the chip's avatar (a failed payment).
    pub attention: bool,
    /// The header usage ring, 6 pt left of the chip. A narrow header sheds it
    /// once the chip has dropped its org text.
    pub usage: Option<crate::studio::billing::UsageRing<'a>>,
    /// The ring's popover is open: the ring keeps its hover fill.
    pub usage_open: bool,
}

/// What happened in an [`account_slot_with`] this frame.
#[derive(Clone, Debug, Default)]
#[must_use]
pub struct SlotOutcome {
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
            let (action, billing) = account_menu_with(&chip, t, id_source, info, extras.plan_line);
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
                    &format!("· {}", o.name),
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
