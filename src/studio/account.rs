//! Account slots, sign-in controls and account menus.
pub use crate::components::avatar::*;
use crate::components::{hover_t, popup_menu, text_input};
use crate::menu::{menu_label, menu_row, menu_separator, MenuRow};
use crate::theme::{text_format, weighted_galley, W_MEDIUM, W_REGULAR, W_SEMIBOLD};
use crate::{icons, Tokens};
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect, Response, Sense, Stroke, Ui};
use std::hash::Hash;
// ---------------------------------------------------------------------------
// account slot (header chip + menu)
// ---------------------------------------------------------------------------

/// One organization row in the account menu.
#[derive(Clone, Copy, Debug)]
pub struct AccountOrg<'a> {
    pub id: &'a str,
    /// Display name. A personal org should be passed as `"Personal"`.
    pub name: &'a str,
    /// The org the person is acting in; gets the check mark.
    pub active: bool,
}

/// What the account chip and menu show about a signed-in person.
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
#[must_use]
pub struct AccountInfo<'a> {
    /// Display name; empty when the person has not set one.
    pub name: &'a str,
    pub email: &'a str,
    pub orgs: &'a [AccountOrg<'a>],
    /// The person's picture, already decoded and uploaded by the caller.
    /// `None` shows the initials.
    pub picture: Option<AvatarPicture>,
}

impl<'a> AccountInfo<'a> {
    /// Use initials until a picture has been uploaded.
    pub fn new(name: &'a str, email: &'a str, orgs: &'a [AccountOrg<'a>]) -> Self {
        Self {
            name,
            email,
            orgs,
            picture: None,
        }
    }
}

impl AccountInfo<'_> {
    /// The name to show: the display name, else the email's local part.
    pub fn label(&self) -> String {
        let name = self.name.trim();
        if !name.is_empty() {
            return name.to_string();
        }
        self.email
            .split('@')
            .next()
            .unwrap_or("")
            .trim()
            .to_string()
    }

    /// What the avatar's initials come from: the display name when there is
    /// one, else the email.
    pub(crate) fn initials_source(&self) -> &str {
        let name = self.name.trim();
        if name.is_empty() {
            self.seed()
        } else {
            name
        }
    }

    /// What the avatar's colour comes from. The email, so the
    /// avatar does not change when the display name is edited; the name only
    /// when there is no email.
    pub(crate) fn seed(&self) -> &str {
        if self.email.trim().is_empty() {
            self.name
        } else {
            self.email
        }
    }

    fn active_org(&self) -> Option<&AccountOrg<'_>> {
        self.orgs.iter().find(|o| o.active)
    }
}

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
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum AccountAction {
    SignIn,
    OpenAccount,
    OpenSettings,
    SignOut,
}

const CHIP_H: f32 = 30.0;
const CHIP_AV: f32 = 22.0;
/// Height of the signed-out "Sign in" button and gear.
const SLOT_BTN_H: f32 = 30.0;

/// The settings shortcut as the menu prints it.
pub fn settings_shortcut_hint() -> &'static str {
    if cfg!(target_os = "macos") {
        "⌘,"
    } else {
        "Ctrl+,"
    }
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

/// Gap between the usage ring and the chip.
const RING_GAP: f32 = 6.0;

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
    match slot {
        AccountSlot::Gear => {
            out.action =
                crate::components::icon_button(ui, t, icons::ph::GEAR_SIX, t.space_6, t.text_2)
                    .on_hover_text("Settings")
                    .clicked()
                    .then_some(AccountAction::OpenSettings);
        }
        AccountSlot::SignedOut => {
            // Right-to-left callers draw "Sign in" first, so it sits at the
            // edge where the signed-in chip appears; the gear is inside it.
            if crate::components::text_button_sized(
                ui,
                t,
                crate::components::ButtonKind::Primary,
                crate::components::ButtonSize::Sm,
                "Sign in",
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
            let ring_w = extras
                .usage
                .map(|r| crate::studio::billing::usage_ring_button_width(ui, &r) + RING_GAP);
            let name_only = chip_name_only_width(ui, info);
            let show_ring = ring_w.is_some_and(|w| max_w >= w + name_only);
            let chip_max = if show_ring {
                max_w - ring_w.unwrap_or(0.0)
            } else {
                max_w
            };
            let open = egui::Popup::is_id_open(ui.ctx(), egui::Id::unique(&id_source));
            let chip = account_chip_attention(ui, t, info, chip_max, open, extras.attention);
            if show_ring {
                if let Some(ring) = extras.usage {
                    let sp = ui.spacing().item_spacing.x;
                    ui.add_space((RING_GAP - sp).max(0.0));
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
fn chip_name_only_width(ui: &Ui, info: &AccountInfo<'_>) -> f32 {
    let name = weighted_galley(ui, &info.label(), 13.0, W_MEDIUM, Color32::PLACEHOLDER);
    chip_layout(CHIP_MAX_W, CHIP_AV, name.size().x, 0.0).width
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
            full + crate::studio::billing::usage_ring_button_width(ui, &ring) + RING_GAP,
            least,
        ),
        _ => (full, least),
    }
}

fn slot_widths_bare(ui: &Ui, t: &Tokens, slot: &AccountSlot<'_>, spacing: f32) -> (f32, f32) {
    match slot {
        AccountSlot::Gear => (t.space_6, t.space_6),
        AccountSlot::SignedOut => {
            let text = weighted_galley(
                ui,
                "Sign in",
                t.typography.label,
                W_SEMIBOLD,
                Color32::PLACEHOLDER,
            );
            let button = text.size().x + t.space_3 * 2.0;
            let w = button + spacing + SLOT_BTN_H;
            (w, w)
        }
        AccountSlot::SignedIn(info) => {
            let name = weighted_galley(
                ui,
                &info.label(),
                t.typography.label,
                W_MEDIUM,
                Color32::PLACEHOLDER,
            );
            let org = info.active_org().map(|o| {
                weighted_galley(
                    ui,
                    &format!("· {}", o.name),
                    t.typography.compact,
                    W_REGULAR,
                    Color32::PLACEHOLDER,
                )
            });
            let full = chip_layout(
                CHIP_MAX_W,
                CHIP_AV,
                name.size().x,
                org.as_ref().map_or(0.0, |g| g.size().x),
            )
            .width;
            (full, CHIP_PAD_L * 2.0 + CHIP_AV)
        }
    }
}

/// The settings gear shown when there is no account menu to hold Settings:
/// a 30 pt ghost button.
fn settings_gear(ui: &mut Ui, t: &Tokens) -> Response {
    let r = crate::components::ghost_icon_button(ui, t, icons::ph::GEAR_SIX, SLOT_BTN_H, t.text_2)
        .on_hover_text(format!("Settings ({})", settings_shortcut_hint()));
    r.widget_info(|| crate::a11y::labeled(egui::Role::Button, true, "Settings"));
    r
}

/// The widest an [`account_chip`] gets.
pub const CHIP_MAX_W: f32 = 220.0;
const CHIP_MIN_NAME_W: f32 = 48.0;
const CHIP_PAD_L: f32 = 4.0;
const CHIP_PAD_R: f32 = 9.0;
const CHIP_GAP: f32 = 7.0;
const CHIP_ORG_GAP: f32 = 4.0;

/// What an [`account_chip`] shows at a given width.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChipLayout {
    pub show_name: bool,
    pub show_org: bool,
    /// Width given to the name (elided with "…" when narrower than the text).
    pub name_w: f32,
    /// Total chip width.
    pub width: f32,
}

/// Pick what fits in `max_w`: the whole chip, then the name shortened, then
/// the name without "· org", then the avatar alone. Pure, so it is testable.
pub fn chip_layout(max_w: f32, avatar: f32, name_w: f32, org_w: f32) -> ChipLayout {
    let base = CHIP_PAD_L + CHIP_PAD_R + avatar;
    let max_w = max_w.min(CHIP_MAX_W);
    let with_name = base + CHIP_GAP;
    if with_name + name_w + CHIP_ORG_GAP + org_w <= max_w {
        return ChipLayout {
            show_name: true,
            show_org: true,
            name_w,
            width: with_name + name_w + CHIP_ORG_GAP + org_w,
        };
    }
    let name_with_org = max_w - with_name - CHIP_ORG_GAP - org_w;
    if name_with_org >= CHIP_MIN_NAME_W {
        return ChipLayout {
            show_name: true,
            show_org: true,
            name_w: name_with_org,
            width: max_w,
        };
    }
    let name_only = max_w - with_name;
    if name_only >= CHIP_MIN_NAME_W {
        let w = name_only.min(name_w);
        return ChipLayout {
            show_name: true,
            show_org: false,
            name_w: w,
            width: with_name + w,
        };
    }
    ChipLayout {
        show_name: false,
        show_org: false,
        name_w: 0.0,
        width: CHIP_PAD_L * 2.0 + avatar,
    }
}

/// One line of `text` no wider than `max_w`, ending in "…" when cut.
pub(crate) fn elided_galley(
    ui: &Ui,
    text: &str,
    font: egui::FontId,
    color: Color32,
    max_w: f32,
) -> std::sync::Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::simple_singleline(text.to_owned(), font, color);
    job.wrap.max_width = max_w.max(1.0);
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    ui.fonts_mut(|f| f.layout_job(job))
}

/// [`elided_galley`] with a text weight.
fn elided_weighted(
    ui: &Ui,
    text: &str,
    size: f32,
    w: f32,
    color: Color32,
    max_w: f32,
) -> std::sync::Arc<egui::Galley> {
    let mut job =
        egui::text::LayoutJob::single_section(text.to_owned(), text_format(size, color, w));
    job.wrap.max_width = max_w.max(1.0);
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    ui.fonts_mut(|f| f.layout_job(job))
}

/// The signed-in trigger: avatar, the person's name, and "· " plus the active
/// org name, at most [`CHIP_MAX_W`] wide. As room shrinks it first cuts the
/// name with "…", then drops the org, then the name, down to the avatar alone
/// (see [`chip_layout`]).
pub fn account_chip(ui: &mut Ui, t: &Tokens, info: &AccountInfo<'_>) -> Response {
    account_chip_open(ui, t, info, f32::INFINITY, false)
}

/// [`account_chip`] no wider than `max_w`.
pub fn account_chip_limited(
    ui: &mut Ui,
    t: &Tokens,
    info: &AccountInfo<'_>,
    max_w: f32,
) -> Response {
    account_chip_open(ui, t, info, max_w, false)
}

/// [`account_chip_limited`] that keeps its hover fill while `open` (its menu
/// is showing). The chip is a ghost button: no border, a `row_hover` fill on
/// hover and while open.
pub fn account_chip_open(
    ui: &mut Ui,
    t: &Tokens,
    info: &AccountInfo<'_>,
    max_w: f32,
    open: bool,
) -> Response {
    account_chip_attention(ui, t, info, max_w, open, false)
}

/// [`account_chip_open`] with a 7 pt `danger` dot on the avatar's top right,
/// ringed 2 pt in `bg_chrome`, while `attention` (a failed payment). The dot
/// only points at the account; the plan row says what is wrong.
pub fn account_chip_attention(
    ui: &mut Ui,
    t: &Tokens,
    info: &AccountInfo<'_>,
    max_w: f32,
    open: bool,
    attention: bool,
) -> Response {
    let label = info.label();
    let org = info.active_org().map(|o| format!("· {}", o.name));
    let name_g = weighted_galley(ui, &label, t.typography.label, W_MEDIUM, t.text);
    let org_g = org.map(|s| weighted_galley(ui, &s, t.typography.compact, W_REGULAR, t.text_2));
    let layout = chip_layout(
        ui.available_width().min(max_w),
        CHIP_AV,
        name_g.size().x,
        org_g.as_ref().map_or(0.0, |g| g.size().x),
    );
    let (rect, response) = ui.allocate_exact_size(
        crate::focus::target(t, vec2(layout.width, CHIP_H)),
        Sense::click(),
    );
    crate::focus::ring(ui, t, &response);
    response.widget_info(|| crate::a11y::labeled(egui::Role::Button, ui.is_enabled(), &label));
    let hv = hover_t(ui, response.id, response.hovered() || open);
    if hv > 0.001 {
        ui.painter()
            .rect_filled(rect, t.rounding_sm(), t.row_hover.gamma_multiply(hv));
    }
    let av_rect = Rect::from_center_size(
        pos2(rect.left() + CHIP_PAD_L + CHIP_AV / 2.0, rect.center().y),
        vec2(CHIP_AV, CHIP_AV),
    );
    paint_avatar(
        ui,
        t,
        av_rect,
        info.seed(),
        info.initials_source(),
        info.picture,
    );
    if attention {
        let c = pos2(av_rect.right() - 2.5, av_rect.top() + 2.5);
        ui.painter()
            .circle_filled(c, 3.5 + t.space_half, t.bg_chrome);
        ui.painter().circle_filled(c, 3.5, t.danger);
    }
    let mut x = av_rect.right() + CHIP_GAP;
    if layout.show_name {
        let g = elided_weighted(
            ui,
            &label,
            t.typography.label,
            W_MEDIUM,
            t.text,
            layout.name_w,
        );
        let w = g.size().x;
        ui.painter()
            .galley(pos2(x, rect.center().y - g.size().y / 2.0), g, t.text);
        x += w;
    }
    if layout.show_org {
        if let Some(g) = org_g {
            x += CHIP_ORG_GAP;
            ui.painter()
                .galley(pos2(x, rect.center().y - g.size().y / 2.0), g, t.text_2);
        }
    }
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response
}

/// A person's lines of text beside an avatar, vertically centred on it:
/// `(text, size, weight, colour)` per line, each elided to the room left.
fn paint_identity(
    ui: &Ui,
    t: &Tokens,
    rect: Rect,
    pad_x: f32,
    avatar_d: f32,
    gap: f32,
    seed: &str,
    initials_of: &str,
    picture: Option<AvatarPicture>,
    lines: &[(&str, f32, f32, Color32)],
    line_gap: f32,
) {
    let av = Rect::from_center_size(
        pos2(rect.left() + pad_x + avatar_d / 2.0, rect.center().y),
        vec2(avatar_d, avatar_d),
    );
    paint_avatar(ui, t, av, seed, initials_of, picture);
    paint_identity_text(ui, rect, av.right() + gap, pad_x, lines, line_gap);
}

fn paint_identity_text(
    ui: &Ui,
    rect: Rect,
    x: f32,
    pad_right: f32,
    lines: &[(&str, f32, f32, Color32)],
    line_gap: f32,
) {
    let max_w = rect.right() - pad_right - x;
    let galleys: Vec<_> = lines
        .iter()
        .map(|(text, size, w, color)| (elided_weighted(ui, text, *size, *w, *color, max_w), *color))
        .collect();
    let total: f32 = galleys.iter().map(|(g, _)| g.size().y).sum::<f32>()
        + line_gap * galleys.len().saturating_sub(1) as f32;
    let mut y = rect.center().y - total / 2.0;
    for (g, color) in galleys {
        let h = g.size().y;
        ui.painter().galley(pos2(x, y), g, color);
        y += h + line_gap;
    }
}

/// The top of the account menu: a 32 pt avatar beside the name over the
/// email, the text stack centred on the avatar. With no display name the
/// email stands alone on one centred line. 52 pt tall.
fn identity_header(ui: &mut Ui, t: &Tokens, info: &AccountInfo<'_>) {
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), t.header_height), Sense::hover());
    let name = info.name.trim();
    response.widget_info(|| {
        crate::a11y::labeled(
            egui::Role::Label,
            true,
            if name.is_empty() {
                info.email.to_owned()
            } else {
                format!("{name}, {}", info.email)
            },
        )
    });
    if name.is_empty() {
        paint_identity(
            ui,
            t,
            rect,
            t.space_2,
            t.space_6,
            t.space_2_5,
            info.seed(),
            info.initials_source(),
            info.picture,
            &[(info.email, t.typography.label, W_MEDIUM, t.text)],
            0.0,
        );
    } else {
        paint_identity(
            ui,
            t,
            rect,
            t.space_2,
            t.space_6,
            t.space_2_5,
            info.seed(),
            info.initials_source(),
            info.picture,
            &[
                (name, t.typography.label, W_SEMIBOLD, t.text),
                (info.email, t.space_3, W_REGULAR, t.text_2),
            ],
            2.0,
        );
    }
}

/// The account entry at the top of a settings sidebar: a 46 pt row with a
/// 26 pt avatar, the name (the email's local part when there is none) over
/// the email. `selected` takes the quiet `row_selected` fill. `None` is the
/// signed-out form: a neutral user glyph, "Not signed in" and "Sign in to sync".
pub fn nav_account_item(
    ui: &mut Ui,
    t: &Tokens,
    info: Option<&AccountInfo<'_>>,
    selected: bool,
) -> Response {
    let (rect, response) = ui.allocate_exact_size(
        crate::focus::target(t, vec2(ui.available_width(), 46.0)),
        Sense::click(),
    );
    crate::focus::ring(ui, t, &response);
    let label = info.map_or_else(|| "Not signed in".to_owned(), AccountInfo::label);
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::Role::Button, ui.is_enabled(), selected, &label)
    });
    let hv = hover_t(ui, response.id, response.hovered());
    let bg = if selected {
        t.row_selected
    } else {
        t.row_hover.gamma_multiply(hv)
    };
    if bg.a() > 0 {
        ui.painter().rect_filled(rect, t.rounding_sm(), bg);
    }
    match info {
        Some(info) => paint_identity(
            ui,
            t,
            rect,
            t.space_2,
            t.space_5 + t.space_half,
            t.space_2 + t.stroke,
            info.seed(),
            info.initials_source(),
            info.picture,
            &[
                (&label, t.typography.label, W_MEDIUM, t.text),
                (info.email, t.typography.detail, W_REGULAR, t.text_2),
            ],
            1.0,
        ),
        None => {
            let disc = Rect::from_center_size(
                pos2(
                    rect.left() + t.space_2 + t.typography.label,
                    rect.center().y,
                ),
                vec2(t.space_5 + t.space_half, t.space_5 + t.space_half),
            );
            ui.painter()
                .circle_filled(disc.center(), t.typography.label, t.card_hover);
            ui.painter().text(
                disc.center(),
                Align2::CENTER_CENTER,
                icons::ph::USER,
                icons::font(t.typography.lead),
                t.text_2,
            );
            paint_identity_text(
                ui,
                rect,
                disc.right() + (t.space_2 + t.stroke),
                t.space_2,
                &[
                    ("Not signed in", t.typography.label, W_MEDIUM, t.text),
                    ("Sign in to sync", t.typography.detail, W_REGULAR, t.text_2),
                ],
                1.0,
            );
        }
    }
    if response.hovered() && !selected {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response
}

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
    popup_menu(trigger, t, id_source, |ui| {
        identity_header(ui, t, info);
        menu_separator(ui, t);
        menu_label(
            ui,
            t,
            if info.orgs.len() > 1 {
                "Organizations"
            } else {
                "Organization"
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
                    hint_ink: Some(line.hint_ink.unwrap_or(t.text_2)),
                    hint_spinner: line.hint_spinner,
                    ..Default::default()
                },
            )
            .clicked();
        }
        menu_separator(ui, t);
        if menu_item_with_hint(ui, t, icons::ph::USER_CIRCLE, "Account", "") {
            action = Some(AccountAction::OpenAccount);
        }
        if menu_item_with_hint(
            ui,
            t,
            icons::ph::GEAR_SIX,
            "Settings",
            settings_shortcut_hint(),
        ) {
            action = Some(AccountAction::OpenSettings);
        }
        menu_separator(ui, t);
        if menu_item_with_hint(ui, t, icons::ph::SIGN_OUT, "Sign out", "") {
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

// ---------------------------------------------------------------------------
// sign-in dialog pieces
// ---------------------------------------------------------------------------

/// Which brand mark a [`provider_button`] carries.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ProviderMark {
    /// The official multicolour Google "G".
    Google,
    /// The GitHub mark (Octicons), white on dark themes and near-black on light.
    Github,
}

/// Paint a provider's mark, `size` pt, centred on `center`.
pub(crate) fn paint_provider_mark(
    ui: &Ui,
    t: &Tokens,
    mark: ProviderMark,
    center: Pos2,
    size: f32,
) {
    match mark {
        ProviderMark::Google => {
            let tex = mark_texture(ui.ctx(), "google_mark", GOOGLE_MARK_PNG);
            ui.painter().image(
                tex.id(),
                Rect::from_center_size(center, vec2(size, size)),
                Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                Color32::WHITE,
            );
        }
        ProviderMark::Github => {
            let (name, png) = if t.dark {
                ("github_mark_white", GITHUB_MARK_WHITE_PNG)
            } else {
                ("github_mark_dark", GITHUB_MARK_DARK_PNG)
            };
            let tex = mark_texture(ui.ctx(), name, png);
            ui.painter().image(
                tex.id(),
                Rect::from_center_size(center, vec2(size, size)),
                Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                Color32::WHITE,
            );
        }
    }
}

const GOOGLE_MARK_PNG: &[u8] = include_bytes!("../assets/google-g.png");
/// The GitHub mark (Octicons `mark-github`, MIT, GitHub Inc.), white for dark
/// themes and near-black for light ones.
const GITHUB_MARK_WHITE_PNG: &[u8] = include_bytes!("../assets/github-mark-white.png");
const GITHUB_MARK_DARK_PNG: &[u8] = include_bytes!("../assets/github-mark-dark.png");

#[derive(Clone)]
struct CachedMark(egui::TextureHandle);

/// A bundled PNG as a cached texture, keyed by `name`.
fn mark_texture(ctx: &egui::Context, name: &'static str, png: &[u8]) -> egui::TextureHandle {
    let id = egui::Id::unique(("tokito_ui::mark", name));
    if let Some(cached) = ctx.data(|d| d.get_temp::<CachedMark>(id).map(|c| c.0)) {
        return cached;
    }
    let image = image::load_from_memory(png)
        .expect("tokito_ui: a bundled mark is not a valid PNG")
        .to_rgba8();
    let size = [image.width() as usize, image.height() as usize];
    let color = egui::ColorImage::from_rgba_unmultiplied(size, image.as_raw());
    let handle = ctx.load_texture(name, color, egui::TextureOptions::LINEAR);
    ctx.data_mut(|d| d.insert_temp(id, CachedMark(handle.clone())));
    handle
}

/// A full-width "Continue with …" button: the provider's mark and `label`,
/// centred, on the standard card fill and border with the same hover ease
/// as a secondary [`crate::components::text_button`]. With `enabled` false it
/// is dimmed, inert, and reported disabled to assistive tech.
pub fn provider_button(
    ui: &mut Ui,
    t: &Tokens,
    mark: ProviderMark,
    label: &str,
    width: f32,
    height: f32,
    enabled: bool,
) -> Response {
    ui.add_enabled_ui(enabled, |ui| {
        provider_button_inner(ui, t, mark, label, width, height)
    })
    .inner
}

fn provider_button_inner(
    ui: &mut Ui,
    t: &Tokens,
    mark: ProviderMark,
    label: &str,
    width: f32,
    height: f32,
) -> Response {
    let resp = crate::components::card(ui, t, vec2(width, height), |_| {});
    resp.widget_info(|| crate::a11y::labeled(egui::Role::Button, ui.is_enabled(), label));
    const ICON: f32 = 15.0;
    const GAP: f32 = 9.0;
    let galley = ui.painter().layout_no_wrap(
        label.to_owned(),
        egui::FontId::proportional(t.typography.label),
        t.text,
    );
    let total = ICON + GAP + galley.size().x;
    let left = resp.rect.center().x - total / 2.0;
    let cy = resp.rect.center().y;
    paint_provider_mark(ui, t, mark, pos2(left + ICON / 2.0, cy), ICON);
    ui.painter().galley(
        pos2(left + ICON + GAP, cy - galley.size().y / 2.0),
        galley,
        t.text,
    );
    resp
}

/// A thin rule with `label` ("or") centred in a fixed gap, `width` wide.
pub fn or_divider(ui: &mut Ui, t: &Tokens, label: &str, width: f32) {
    const GAP: f32 = 34.0;
    let (rect, _) = ui.allocate_exact_size(vec2(width, t.typography.lead), Sense::hover());
    let painter = ui.painter();
    let y = rect.center().y;
    let seg = (width - GAP) / 2.0;
    painter.hline(
        rect.left()..=(rect.left() + seg),
        y,
        Stroke::new(t.stroke, t.border),
    );
    painter.hline(
        (rect.right() - seg)..=rect.right(),
        y,
        Stroke::new(t.stroke, t.border),
    );
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        egui::FontId::proportional(t.typography.caption),
        t.text_3,
    );
}

/// How many digits a sign-in code has.
pub const CODE_LEN: usize = 8;

/// Reduce whatever was typed or pasted to a sign-in code: ASCII digits only
/// (spaces, hyphens and any other separators dropped), at most [`CODE_LEN`].
pub fn normalize_code(raw: &str) -> String {
    raw.chars()
        .filter(char::is_ascii_digit)
        .take(CODE_LEN)
        .collect()
}

/// Whether `raw` has digits that are not `0`-`9` (Arabic-Indic, full-width…).
pub fn has_non_ascii_digits(raw: &str) -> bool {
    raw.chars().any(|c| c.is_numeric() && !c.is_ascii_digit())
}

/// What [`code_input`] saw this frame.
#[must_use]
pub struct CodeInputResponse {
    pub response: Response,
    /// The text changed (typed or pasted) this frame.
    pub changed: bool,
    /// All [`CODE_LEN`] digits are present.
    pub complete: bool,
    /// Enter was pressed in the field.
    pub submitted: bool,
    /// Digits from another script (say "٤٨٢١") were typed or pasted and
    /// dropped; the caller should say "Use the digits 0–9.".
    pub non_ascii_digits: bool,
}

/// One field for a one-time code. A pasted code with spaces or hyphens is
/// normalised in place (see [`normalize_code`]); the caller decides what to
/// do when it becomes `complete` (the dialog verifies it at once).
pub fn code_input(
    ui: &mut Ui,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    value: &mut String,
    width: f32,
) -> CodeInputResponse {
    let before = value.clone();
    let response = text_input(ui, t, id_source, value, "1234 5678", width);
    let non_ascii_digits = has_non_ascii_digits(value);
    let normalized = normalize_code(value);
    if normalized != *value {
        *value = normalized;
    }
    let submitted = response.lost_focus()
        && !crate::keyboard::composing(ui.ctx())
        && ui.input(|i| i.key_pressed(egui::Key::Enter));
    CodeInputResponse {
        changed: *value != before,
        complete: value.chars().count() == CODE_LEN,
        submitted,
        non_ascii_digits,
        response,
    }
}

#[cfg(all(test, feature = "testing"))]
mod tests {
    use super::*;
    use egui::{Shape, TextureHandle, TextureId};
    use egui_kittest::{kittest::Queryable, Harness};

    #[test]
    fn initials_from_names_and_emails() {
        crate::testing::both(|| {
            assert_eq!(initials("Joel Libni"), "JL");
            assert_eq!(initials("  ada  "), "A");
            assert_eq!(initials("Ada B. Lovelace"), "AL");
            assert_eq!(initials("ada.lovelace@x.dev"), "AL");
            assert_eq!(initials("joel@x.dev"), "J");
            assert_eq!(initials("émile zola"), "ÉZ");
            assert_eq!(initials(""), "?");
            assert_eq!(initials("  "), "?");
            assert_eq!(initials("@x.dev"), "?");
            crate::testing::picture(
                "studio/initials_from_names_and_emails",
                [360.0, 100.0],
                |ui, t| {
                    ui.horizontal(|ui| {
                        for seed in ["Ada Lovelace", "Joel Libni", "joel@x.dev", "AL", "Tokito"] {
                            crate::account::avatar(ui, t, seed, 40.0);
                        }
                    });
                },
            );
        });
    }

    #[test]
    fn avatar_color_is_stable_and_case_insensitive() {
        crate::testing::both(|| {
            let t = crate::testing::test_tokens();
            assert_eq!(
                avatar_color(&t, "Joel@X.dev"),
                avatar_color(&t, " joel@x.dev ")
            );
            let colours: std::collections::HashSet<_> =
                ["a", "b", "c", "d", "e", "f", "g", "h", "i", "j"]
                    .iter()
                    .map(|s| avatar_color(&t, s))
                    .collect();
            assert!(colours.len() > 3, "seeds spread over several hues");
            crate::testing::picture(
                "studio/avatar_color_is_stable_and_case_insensitive",
                [360.0, 100.0],
                |ui, t| {
                    ui.horizontal(|ui| {
                        for seed in ["Ada Lovelace", "Joel Libni", "joel@x.dev", "AL", "Tokito"] {
                            crate::account::avatar(ui, t, seed, 40.0);
                        }
                    });
                },
            );
        });
    }

    #[test]
    fn code_normalization_strips_separators_and_caps_length() {
        crate::testing::both(|| {
            assert_eq!(normalize_code("4821 0733"), "48210733");
            assert_eq!(normalize_code("4821-0733"), "48210733");
            assert_eq!(normalize_code(" 48 21 07 33 99"), "48210733");
            assert_eq!(normalize_code("12ab34"), "1234");
            assert_eq!(normalize_code(""), "");
            crate::testing::picture(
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
        crate::testing::both(|| {
            assert!(has_non_ascii_digits("٤٨٢١"));
            assert!(has_non_ascii_digits("４８２１"));
            assert!(!has_non_ascii_digits("4821 0733"));
            assert_eq!(normalize_code("٤٨٢١4821"), "4821");
            crate::testing::picture(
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
        crate::testing::both(|| {
            let av = 22.0;
            // Plenty of room: everything, at its natural width.
            let full = chip_layout(400.0, av, 70.0, 56.0);
            assert!(full.show_name && full.show_org);
            assert!(full.width <= CHIP_MAX_W);
            // A very long name is elided inside the cap, org kept.
            let long = chip_layout(400.0, av, 600.0, 56.0);
            assert!(long.show_name && long.show_org);
            assert_eq!(long.width, CHIP_MAX_W);
            assert!(long.name_w < 600.0);
            // Narrower: the org goes first.
            let no_org = chip_layout(130.0, av, 70.0, 56.0);
            assert!(no_org.show_name && !no_org.show_org);
            assert!(no_org.width <= 130.0);
            // Narrower still: the avatar alone.
            let avatar = chip_layout(50.0, av, 70.0, 56.0);
            assert!(!avatar.show_name && !avatar.show_org);
            assert!(avatar.width <= 50.0 + 0.01);
            crate::testing::picture(
                "studio/chip_layout_sheds_org_then_name_and_never_exceeds_the_cap",
                [280.0, 160.0],
                |ui, t| {
                    for width in [220.0, 120.0, 60.0] {
                        account_chip_limited(
                            ui,
                            t,
                            &AccountInfo {
                                name: "Ada Lovelace",
                                email: "ada@example.com",
                                orgs: &[],
                                picture: None,
                            },
                            width,
                        );
                    }
                },
            );
        });
    }

    // ---- pictures ------------------------------------------------------

    /// Every shape one frame of `add` paints, flattened, plus the rect it was
    /// given back.
    fn paint_frame(
        ctx: &egui::Context,
        mut add: impl FnMut(&mut Ui) -> Rect,
    ) -> (Vec<Shape>, Rect) {
        fn flatten(shape: &Shape, out: &mut Vec<Shape>) {
            match shape {
                Shape::Vec(v) => v.iter().for_each(|s| flatten(s, out)),
                other => out.push(other.clone()),
            }
        }
        let mut rect = Rect::NOTHING;
        let output = crate::testing::measure(ctx, egui::RawInput::default(), |ui| {
            rect = add(ui);
        });
        let mut shapes = Vec::new();
        for clipped in &output.shapes {
            flatten(&clipped.shape, &mut shapes);
        }
        (shapes, rect)
    }

    fn has_texture_mesh(shapes: &[Shape], id: TextureId) -> bool {
        shapes
            .iter()
            .any(|s| matches!(s, Shape::Mesh(m) if m.texture_id == id))
    }

    fn has_text(shapes: &[Shape]) -> bool {
        shapes.iter().any(|s| matches!(s, Shape::Text(_)))
    }

    fn test_ctx() -> (egui::Context, Tokens) {
        let ctx = egui::Context::default();
        let t = crate::testing::test_tokens();
        crate::theme::apply(&ctx, &t);
        (ctx, t)
    }

    fn test_texture(ctx: &egui::Context, w: usize, h: usize) -> TextureHandle {
        ctx.load_texture(
            "test-avatar",
            egui::ColorImage::filled([w, h], Color32::from_rgb(200, 30, 30)),
            egui::TextureOptions::LINEAR,
        )
    }

    #[test]
    fn avatar_shows_initials_with_no_picture() {
        crate::testing::both(|| {
            let (ctx, t) = test_ctx();
            let tex = test_texture(&ctx, 8, 8);
            let (shapes, _) = paint_frame(&ctx, |ui| {
                avatar_with_picture(ui, &t, "a@x.dev", "Ada Lovelace", None, 40.0).rect
            });
            assert!(has_text(&shapes), "initials are drawn");
            assert!(!has_texture_mesh(&shapes, tex.id()));
            crate::testing::picture(
                "studio/avatar_shows_initials_with_no_picture",
                [360.0, 100.0],
                |ui, t| {
                    ui.horizontal(|ui| {
                        for seed in ["Ada Lovelace", "Joel Libni", "joel@x.dev", "AL", "Tokito"] {
                            crate::account::avatar(ui, t, seed, 40.0);
                        }
                    });
                },
            );
        });
    }

    #[test]
    fn avatar_draws_the_picture_instead_of_initials_once_loaded() {
        crate::testing::both(|| {
            let (ctx, t) = test_ctx();
            let tex = test_texture(&ctx, 8, 8);
            let pic = AvatarPicture::of(&tex);
            let (shapes, _) = paint_frame(&ctx, |ui| {
                avatar_with_picture(ui, &t, "a@x.dev", "Ada Lovelace", Some(pic), 40.0).rect
            });
            assert!(has_texture_mesh(&shapes, tex.id()), "picture is drawn");
            assert!(!has_text(&shapes), "no initials over a picture");
            crate::testing::picture(
                "studio/avatar_draws_the_picture_instead_of_initials_once_loaded",
                [360.0, 100.0],
                |ui, t| {
                    let tex = test_texture(ui.ctx(), 32, 16);
                    let picture = Some(AvatarPicture::of(&tex));
                    avatar_with_picture(ui, t, "ada@example.com", "Ada Lovelace", picture, 40.0);
                },
            );
        });
    }

    #[test]
    fn a_picture_does_not_move_or_resize_anything() {
        crate::testing::both(|| {
            let (ctx, t) = test_ctx();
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
                let info = AccountInfo {
                    name: "Ada Lovelace",
                    email: "a@x.dev",
                    orgs: &[],
                    picture,
                };
                paint_frame(&ctx, |ui| account_chip(ui, &t, &info).rect).1
            };
            assert_eq!(chip(None).size(), chip(Some(pic)).size());
            let nav = |picture| {
                let info = AccountInfo {
                    name: "Ada Lovelace",
                    email: "a@x.dev",
                    orgs: &[],
                    picture,
                };
                paint_frame(&ctx, |ui| nav_account_item(ui, &t, Some(&info), false).rect).1
            };
            assert_eq!(nav(None).size(), nav(Some(pic)).size());
            crate::testing::picture(
                "studio/a_picture_does_not_move_or_resize_anything",
                [360.0, 100.0],
                |ui, t| {
                    let tex = test_texture(ui.ctx(), 32, 16);
                    let picture = Some(AvatarPicture::of(&tex));
                    avatar_with_picture(ui, t, "ada@example.com", "Ada Lovelace", picture, 40.0);
                },
            );
        });
    }

    #[test]
    fn the_chip_and_the_sidebar_row_draw_the_picture() {
        crate::testing::both(|| {
            let (ctx, t) = test_ctx();
            let tex = test_texture(&ctx, 96, 96);
            let info = AccountInfo {
                name: "Ada Lovelace",
                email: "a@x.dev",
                orgs: &[],
                picture: Some(AvatarPicture::of(&tex)),
            };
            let (chip, _) = paint_frame(&ctx, |ui| account_chip(ui, &t, &info).rect);
            assert!(has_texture_mesh(&chip, tex.id()));
            let (nav, _) =
                paint_frame(&ctx, |ui| nav_account_item(ui, &t, Some(&info), false).rect);
            assert!(has_texture_mesh(&nav, tex.id()));
            crate::testing::picture(
                "studio/the_chip_and_the_sidebar_row_draw_the_picture",
                [360.0, 100.0],
                |ui, t| {
                    let tex = test_texture(ui.ctx(), 32, 16);
                    let picture = Some(AvatarPicture::of(&tex));
                    avatar_with_picture(ui, t, "ada@example.com", "Ada Lovelace", picture, 40.0);
                },
            );
        });
    }

    #[test]
    fn a_wide_picture_is_cropped_to_a_centred_square() {
        crate::testing::both(|| {
            let (ctx, _) = test_ctx();
            let tex = test_texture(&ctx, 200, 100);
            let mesh = picture_mesh(
                Rect::from_min_size(pos2(0.0, 0.0), vec2(40.0, 40.0)),
                AvatarPicture::of(&tex),
                0.5,
            );
            for v in &mesh.vertices {
                assert!(v.uv.x >= 0.23 && v.uv.x <= 0.77, "u {}", v.uv.x);
                assert!(v.uv.y >= -0.03 && v.uv.y <= 1.03, "v {}", v.uv.y);
            }
            // The rim is feathered: the outermost ring is transparent.
            assert!(mesh
                .vertices
                .iter()
                .any(|v| v.color == Color32::TRANSPARENT));
            // Everything stays within half a pixel of the circle.
            for v in &mesh.vertices {
                assert!((v.pos - pos2(20.0, 20.0)).length() <= 20.51);
            }
            crate::testing::picture(
                "studio/a_wide_picture_is_cropped_to_a_centred_square",
                [360.0, 100.0],
                |ui, t| {
                    let tex = test_texture(ui.ctx(), 32, 16);
                    let picture = Some(AvatarPicture::of(&tex));
                    avatar_with_picture(ui, t, "ada@example.com", "Ada Lovelace", picture, 40.0);
                },
            );
        });
    }

    #[test]
    fn the_feather_is_half_a_physical_pixel_at_any_scale() {
        crate::testing::both(|| {
            let (ctx, _) = test_ctx();
            let tex = test_texture(&ctx, 8, 8);
            let rect = Rect::from_min_size(pos2(0.0, 0.0), vec2(40.0, 40.0));
            for ppp in [1.0_f32, 2.0, 3.0] {
                let mesh = picture_mesh(rect, AvatarPicture::of(&tex), 0.5 / ppp);
                let far = mesh
                    .vertices
                    .iter()
                    .map(|v| (v.pos - pos2(20.0, 20.0)).length())
                    .fold(0.0_f32, f32::max);
                assert!((far - (20.0 + 0.5 / ppp)).abs() < 0.01, "ppp {ppp}: {far}");
            }
            crate::testing::picture(
                "studio/the_feather_is_half_a_physical_pixel_at_any_scale",
                [360.0, 100.0],
                |ui, t| {
                    let tex = test_texture(ui.ctx(), 32, 16);
                    let picture = Some(AvatarPicture::of(&tex));
                    avatar_with_picture(ui, t, "ada@example.com", "Ada Lovelace", picture, 40.0);
                },
            );
        });
    }

    #[test]
    fn a_picture_is_feathered_and_ringed_at_the_scale_it_is_painted_at() {
        crate::testing::both(|| {
            let (ctx, t) = test_ctx();
            ctx.set_pixels_per_point(2.0);
            let tex = test_texture(&ctx, 8, 8);
            let pic = AvatarPicture::of(&tex);
            let (shapes, rect) = paint_frame(&ctx, |ui| {
                avatar_with_picture(ui, &t, "a@x.dev", "Ada", Some(pic), 40.0).rect
            });
            let mesh = shapes
                .iter()
                .find_map(|s| match s {
                    Shape::Mesh(m) if m.texture_id == tex.id() => Some(m.clone()),
                    _ => None,
                })
                .expect("the picture mesh");
            let far = mesh
                .vertices
                .iter()
                .map(|v| (v.pos - rect.center()).length())
                .fold(0.0_f32, f32::max);
            assert!(
                (far - 20.25).abs() < 0.01,
                "feather reaches r + 0.25, got {far}"
            );
            let ring = shapes.iter().find_map(|s| match s {
                Shape::Circle(c) if c.stroke.width > 0.0 => Some(*c),
                _ => None,
            });
            let ring = ring.expect("a hairline ring is painted over a picture");
            assert!((ring.stroke.width - 0.5).abs() < 1e-4, "1 physical px");
            assert!((ring.radius - 19.75).abs() < 1e-3);
            // Initials: a filled disc and text, and no ring.
            let (plain, _) = paint_frame(&ctx, |ui| {
                avatar_with_picture(ui, &t, "a@x.dev", "Ada", None, 40.0).rect
            });
            assert!(
                !plain
                    .iter()
                    .any(|s| matches!(s, Shape::Circle(c) if c.stroke.width > 0.0)),
                "no ring without a picture"
            );
            crate::testing::picture(
                "studio/a_picture_is_feathered_and_ringed_at_the_scale_it_is_painted_at",
                [360.0, 100.0],
                |ui, t| {
                    let tex = test_texture(ui.ctx(), 32, 16);
                    let picture = Some(AvatarPicture::of(&tex));
                    avatar_with_picture(ui, t, "ada@example.com", "Ada Lovelace", picture, 40.0);
                },
            );
        });
    }

    #[test]
    fn info_label_prefers_name_then_email_local_part() {
        crate::testing::both(|| {
            let mut info = AccountInfo {
                name: "Joel Libni",
                email: "joel@x.dev",
                orgs: &[],
                picture: None,
            };
            assert_eq!(info.label(), "Joel Libni");
            info.name = "  ";
            assert_eq!(info.label(), "joel");
            crate::testing::picture(
                "studio/info_label_prefers_name_then_email_local_part",
                [360.0, 100.0],
                |ui, t| {
                    crate::studio::account_chip(ui, t, &info);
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
            let t = crate::testing::test_tokens();
            crate::theme::apply(ui.ctx(), &t);
            let orgs = [AccountOrg {
                id: "o1",
                name: "Personal",
                active: true,
            }];
            let slot = if self.signed_in {
                AccountSlot::SignedIn(AccountInfo {
                    name: "Joel Libni",
                    email: "joel@x.dev",
                    orgs: &orgs,
                    picture: None,
                })
            } else {
                AccountSlot::SignedOut
            };
            if let Some(a) = account_slot(ui, &t, "acct", &slot) {
                self.last = Some(a);
            }
        }
    }

    fn harness(signed_in: bool) -> Harness<'static, SlotApp> {
        crate::testing::case_builder().build_eframe(move |cc| {
            cc.egui_ctx.set_fonts(crate::testing::fonts());
            SlotApp {
                signed_in,
                last: None,
            }
        })
    }

    #[test]
    fn signed_out_slot_emits_sign_in() {
        crate::testing::both(|| {
            let mut h = harness(false);
            h.run();
            crate::testing::capture(&mut h, "studio/signed_out_slot_emits_sign_in-1-rest");
            h.get_by_label("Sign in").click();
            h.run();
            assert_eq!(h.state().last, Some(AccountAction::SignIn));
            crate::testing::capture(&mut h, "studio/signed_out_slot_emits_sign_in");
        });
    }

    #[test]
    fn signed_in_chip_opens_the_menu_and_sign_out_is_reported() {
        crate::testing::both(|| {
            let mut h = harness(true);
            h.run();
            crate::testing::capture(
                &mut h,
                "studio/signed_in_chip_opens_the_menu_and_sign_out_is_reported-1-rest",
            );
            h.get_by_label("Joel Libni").click();
            h.run();
            crate::testing::capture(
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
            crate::testing::capture(
                &mut h,
                "studio/signed_in_chip_opens_the_menu_and_sign_out_is_reported",
            );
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
            let t = crate::testing::test_tokens();
            crate::theme::apply(ui.ctx(), &t);
            let orgs = [AccountOrg {
                id: "o1",
                name: "Personal",
                active: true,
            }];
            let slot = if self.slot_signed_in {
                AccountSlot::SignedIn(AccountInfo {
                    name: "Bartholomew Featherstonehaugh-Worthington",
                    email: "b@x.dev",
                    orgs: &orgs,
                    picture: None,
                })
            } else {
                AccountSlot::SignedOut
            };
            let a = crate::studio::app_header(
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

    fn header_harness(signed_in: bool, width: f32) -> Harness<'static, HeaderApp> {
        crate::testing::case_builder()
            .with_size(egui::vec2(width, 64.0))
            .build_eframe(move |cc| {
                cc.egui_ctx.set_fonts(crate::testing::fonts());
                HeaderApp {
                    slot_signed_in: signed_in,
                    name: "A very long project name for a schematic that keeps going".into(),
                    editing: false,
                    last: None,
                }
            })
    }

    /// Signed out, Settings stays reachable by mouse from the header: a gear
    /// beside "Sign in" (the projects bar uses the same `account_slot`).
    #[test]
    fn signed_out_header_offers_sign_in_and_a_settings_gear() {
        crate::testing::both(|| {
            let mut h = header_harness(false, 900.0);
            h.run();
            crate::testing::capture(
                &mut h,
                "studio/signed_out_header_offers_sign_in_and_a_settings_gear-1-rest",
            );
            h.get_by_label("Settings").click();
            h.run();
            crate::testing::capture(
                &mut h,
                "studio/signed_out_header_offers_sign_in_and_a_settings_gear-2-click",
            );
            assert_eq!(h.state().last, Some(AccountAction::OpenSettings));
            h.get_by_label("Sign in").click();
            h.run();
            assert_eq!(h.state().last, Some(AccountAction::SignIn));
            crate::testing::capture(
                &mut h,
                "studio/signed_out_header_offers_sign_in_and_a_settings_gear",
            );
        });
    }

    #[test]
    fn signed_out_slot_has_both_buttons_on_the_projects_bar_too() {
        crate::testing::both(|| {
            let mut h = harness(false);
            h.run();
            assert!(h.query_by_label("Sign in").is_some());
            assert!(h.query_by_label("Settings").is_some());
            crate::testing::capture(
                &mut h,
                "studio/signed_out_slot_has_both_buttons_on_the_projects_bar_too",
            );
        });
    }

    /// At 480 px wide the long project name and the long account name must
    /// not overlap, and the chip stays inside the header.
    #[test]
    fn narrow_header_keeps_project_name_and_account_chip_apart() {
        crate::testing::both(|| {
            let mut h = header_harness(true, 480.0);
            h.run();
            crate::testing::capture(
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
            assert!(chip.width() <= CHIP_MAX_W + 0.5, "chip {chip:?}");
            assert!(chip.right() <= 480.0, "chip {chip:?} leaves the window");
            crate::testing::capture(
                &mut h,
                "studio/narrow_header_keeps_project_name_and_account_chip_apart",
            );
        });
    }

    #[test]
    fn org_rows_are_display_only() {
        crate::testing::both(|| {
            let mut h = harness(true);
            h.run();
            crate::testing::capture(&mut h, "studio/org_rows_are_display_only-1-rest");
            h.get_by_label("Joel Libni").click();
            h.run();
            crate::testing::capture(&mut h, "studio/org_rows_are_display_only-2-click");
            h.get_by_label("Personal").click();
            h.run();
            assert_eq!(h.state().last, None, "an org row does nothing");
            crate::testing::capture(&mut h, "studio/org_rows_are_display_only");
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
            let t = crate::testing::test_tokens();
            crate::theme::apply(ui.ctx(), &t);
            let orgs = [AccountOrg {
                id: "o1",
                name: "Personal",
                active: true,
            }];
            let slot = if self.signed_in {
                AccountSlot::SignedIn(AccountInfo {
                    name: LONG_CHIP,
                    email: "b@x.dev",
                    orgs: &orgs,
                    picture: None,
                })
            } else {
                AccountSlot::SignedOut
            };
            let view = crate::studio::SaveStatusView {
                glyph: icons::ph::CLOUD_SLASH,
                label: Some(self.label),
                tone: crate::studio::SaveTone::Attention,
                busy: false,
            };
            let a = crate::studio::app_header(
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
        width: f32,
        signed_in: bool,
        with_status: bool,
        dt: f32,
    ) -> Harness<'static, StatusHeader> {
        let mut h = crate::testing::case_builder()
            .with_size(egui::vec2(width, 64.0))
            .with_step_dt(dt)
            .build_eframe(move |cc| {
                cc.egui_ctx.set_fonts(crate::testing::fonts());
                StatusHeader {
                    signed_in,
                    with_status,
                    label: LONG_STATUS,
                    name: LONG_NAME.into(),
                    editing: false,
                    status_rect: None,
                }
            });
        for _ in 0..8 {
            h.step();
        }
        h
    }

    /// The rects of what is on screen, by part. The project name and the
    /// status may legitimately be absent when there is no room.
    fn header_parts(
        h: &Harness<'_, StatusHeader>,
        signed_in: bool,
    ) -> Vec<(&'static str, egui::Rect)> {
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
        crate::testing::both(|| {
            for width in [300.0_f32, 360.0, 380.0, 480.0, 520.0, 640.0, 700.0, 820.0] {
                for signed_in in [true, false] {
                    for with_status in [true, false] {
                        let mut h = status_harness(width, signed_in, with_status, 1.0 / 60.0);
                        let parts = header_parts(&h, signed_in);
                        assert_clear(
                            &parts,
                            width,
                            &format!("{width}px signed_in={signed_in} status={with_status}"),
                        );
                        crate::testing::capture(
                            &mut h,
                            &format!(
                                "studio/header-{width}-signed-in-{signed_in}-status-{with_status}"
                            ),
                        );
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
        crate::testing::both(|| {
            let mut wide = status_harness(900.0, true, true, 1.0 / 60.0);
            let mut narrow = status_harness(580.0, true, true, 1.0 / 60.0);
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
            assert!(narrow.query_by_label(LONG_STATUS).is_some());
            crate::testing::capture(
                &mut narrow,
                "studio/the_chip_shrinks_before_the_status_label_does-2",
            );
            crate::testing::capture(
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
        crate::testing::both(|| {
            for width in [520.0_f32, 560.0, 600.0, 640.0, 700.0] {
                for signed_in in [true, false] {
                    let mut h = status_harness(width, signed_in, true, 1.0 / 60.0);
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
                    crate::testing::capture(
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
        crate::testing::both(|| {
            for (from, to) in [(820.0_f32, 300.0_f32), (640.0, 420.0)] {
                for signed_in in [true, false] {
                    let mut h = status_harness(from, signed_in, true, 1.0 / 60.0);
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
                    crate::testing::capture(
                        &mut h,
                        &format!("studio/header-resize-{from}-{to}-signed-in-{signed_in}"),
                    );
                }
            }
        });
    }
}
