//! Account surfaces: the avatar, the header account slot (chip + menu), and
//! the pieces of the one-entry sign-in dialog (provider button, "or" divider,
//! one-time-code input).
//!
//! Everything is a free function taking `&Tokens` with an explicit
//! `id_source`, like the rest of [`crate::components`]; it is re-exported from
//! there so callers write `c::avatar`, `c::account_slot`, ….

use crate::components::{caption_label, hover_t, list_row, popup_menu, text_input};
use crate::{icons, lerp_color, Tokens};
use egui::{pos2, vec2, Align2, Color32, Rect, Response, RichText, Sense, Stroke, Ui};
use std::hash::Hash;

// ---------------------------------------------------------------------------
// avatar
// ---------------------------------------------------------------------------

/// Up to two upper-case initials for a display name or an email address.
///
/// A name with several words gives the first letters of its first and last
/// word (`"Joel Libni"` → `"JL"`); a single word gives its first letter. An
/// email uses its local part, split on `.`, `_`, `-`, `+` (`"ada.l@x.dev"` →
/// `"AL"`). Anything with no letters or digits gives `"?"`.
pub fn initials(name_or_email: &str) -> String {
    let s = name_or_email.trim();
    let base = if s.contains('@') {
        s.split('@').next().unwrap_or("")
    } else {
        s
    };
    let words: Vec<&str> = base
        .split(|c: char| c.is_whitespace() || matches!(c, '.' | '_' | '-' | '+'))
        .filter(|w| w.chars().any(|c| c.is_alphanumeric()))
        .collect();
    let first = |w: &str| w.chars().find(|c| c.is_alphanumeric());
    let out: String = match words.as_slice() {
        [] => return "?".to_string(),
        [only] => first(only).into_iter().collect(),
        [a, .., z] => first(a).into_iter().chain(first(z)).collect(),
    };
    out.to_uppercase()
}

/// The fill an [`avatar`] uses for `seed`: one of eight hues picked by a
/// stable hash, so the same person is the same colour on every launch.
pub fn avatar_color(t: &Tokens, seed: &str) -> Color32 {
    // FNV-1a over the lower-cased seed.
    let mut h: u32 = 0x811c_9dc5;
    for b in seed.trim().to_lowercase().bytes() {
        h ^= u32::from(b);
        h = h.wrapping_mul(0x0100_0193);
    }
    let hue = (h % 8) as f32 / 8.0;
    let (sat, val) = if t.dark { (0.42, 0.62) } else { (0.50, 0.70) };
    egui::ecolor::Hsva::new(hue, sat, val, 1.0).into()
}

/// A round avatar showing the initials of `seed` (a display name or email)
/// on a colour derived from it. There is no picture variant yet; a later
/// change can add one without changing callers that don't have a picture.
pub fn avatar(ui: &mut Ui, t: &Tokens, seed: &str, diameter: f32) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(diameter, diameter), Sense::hover());
    paint_avatar(ui, t, rect, seed);
    response
}

fn paint_avatar(ui: &Ui, t: &Tokens, rect: Rect, seed: &str) {
    let d = rect.width();
    ui.painter()
        .circle_filled(rect.center(), d * 0.5, avatar_color(t, seed));
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        initials(seed),
        egui::FontId::proportional(d * 0.42),
        Color32::WHITE,
    );
}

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
pub struct AccountInfo<'a> {
    /// Display name; empty when the person has not set one.
    pub name: &'a str,
    pub email: &'a str,
    pub orgs: &'a [AccountOrg<'a>],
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

    fn seed(&self) -> &str {
        if self.name.trim().is_empty() {
            self.email
        } else {
            self.name
        }
    }

    fn active_org(&self) -> Option<&AccountOrg<'_>> {
        self.orgs.iter().find(|o| o.active)
    }
}

/// What sits at the top-right of a header.
#[derive(Clone, Copy, Debug)]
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
pub enum AccountAction {
    SignIn,
    OpenAccount,
    OpenSettings,
    SignOut,
}

const CHIP_H: f32 = 34.0;
const MENU_W: f32 = 264.0;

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
    match slot {
        AccountSlot::Gear => {
            crate::components::icon_button(ui, t, icons::ph::GEAR_SIX, 32.0, t.text_2)
                .on_hover_text("Settings")
                .clicked()
                .then_some(AccountAction::OpenSettings)
        }
        AccountSlot::SignedOut => {
            // Right-to-left callers see the gear last, so it sits at the edge.
            let mut action = None;
            if settings_gear(ui, t).clicked() {
                action = Some(AccountAction::OpenSettings);
            }
            if crate::components::icon_text_button(
                ui,
                t,
                crate::components::ButtonKind::Secondary,
                icons::ph::SIGN_IN,
                "Sign in",
                CHIP_H,
            )
            .clicked()
            {
                action = Some(AccountAction::SignIn);
            }
            action
        }
        AccountSlot::SignedIn(info) => {
            let chip = account_chip_limited(ui, t, info, max_w);
            account_menu(&chip, t, id_source, info)
        }
    }
}

/// The widths a header must keep for `slot`: `(full, least)`. The signed-out
/// button pair and the gear cannot shrink; the chip can, down to its avatar.
pub(crate) fn slot_widths(ui: &Ui, t: &Tokens, slot: &AccountSlot<'_>, spacing: f32) -> (f32, f32) {
    match slot {
        AccountSlot::Gear => (32.0, 32.0),
        AccountSlot::SignedOut => {
            let text = ui.painter().layout_no_wrap(
                "Sign in".to_owned(),
                egui::TextStyle::Button.resolve(ui.style()),
                Color32::PLACEHOLDER,
            );
            let button = CHIP_H * 0.46 + t.space_2 + text.size().x + t.space_4 * 2.0;
            let w = button + spacing + 32.0;
            (w, w)
        }
        AccountSlot::SignedIn(info) => {
            let av = CHIP_H - 12.0;
            let name = ui.painter().layout_no_wrap(
                info.label(),
                egui::FontId::proportional(13.0),
                Color32::PLACEHOLDER,
            );
            let org = info.active_org().map(|o| {
                ui.painter().layout_no_wrap(
                    format!("· {}", o.name),
                    egui::FontId::proportional(12.5),
                    Color32::PLACEHOLDER,
                )
            });
            let full = chip_layout(
                CHIP_MAX_W,
                av,
                name.size().x,
                org.as_ref().map_or(0.0, |g| g.size().x),
            )
            .width;
            (full, CHIP_PAD * 2.0 + av)
        }
    }
}

/// The settings gear shown when there is no account menu to hold Settings.
fn settings_gear(ui: &mut Ui, t: &Tokens) -> Response {
    let r = crate::components::icon_button(ui, t, icons::ph::GEAR_SIX, 32.0, t.text_2)
        .on_hover_text("Settings");
    r.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, "Settings"));
    r
}

/// The widest an [`account_chip`] gets.
pub const CHIP_MAX_W: f32 = 220.0;
const CHIP_MIN_NAME_W: f32 = 48.0;
const CHIP_PAD: f32 = 6.0;
const CHIP_GAP: f32 = 8.0;
const CHIP_ORG_GAP: f32 = 6.0;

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
    let base = CHIP_PAD * 2.0 + avatar;
    let max_w = max_w.min(CHIP_MAX_W);
    let with_name = base + CHIP_GAP + 4.0;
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
        width: base,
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

/// The signed-in trigger: avatar, the person's name, and "· " plus the active
/// org name, at most [`CHIP_MAX_W`] wide. As room shrinks it first cuts the
/// name with "…", then drops the org, then the name, down to the avatar alone
/// (see [`chip_layout`]).
pub fn account_chip(ui: &mut Ui, t: &Tokens, info: &AccountInfo<'_>) -> Response {
    account_chip_limited(ui, t, info, f32::INFINITY)
}

/// [`account_chip`] no wider than `max_w`.
pub fn account_chip_limited(
    ui: &mut Ui,
    t: &Tokens,
    info: &AccountInfo<'_>,
    max_w: f32,
) -> Response {
    let label = info.label();
    let org = info.active_org().map(|o| format!("· {}", o.name));
    let name_g =
        ui.painter()
            .layout_no_wrap(label.clone(), egui::FontId::proportional(13.0), t.text);
    let org_g = org.map(|s| {
        ui.painter()
            .layout_no_wrap(s, egui::FontId::proportional(12.5), t.text_3)
    });
    let av = CHIP_H - 12.0;
    let layout = chip_layout(
        ui.available_width().min(max_w),
        av,
        name_g.size().x,
        org_g.as_ref().map_or(0.0, |g| g.size().x),
    );
    let (rect, response) = ui.allocate_exact_size(vec2(layout.width, CHIP_H), Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), &label)
    });
    let hv = hover_t(ui, response.id, response.hovered());
    ui.painter()
        .rect_filled(rect, t.rounding_sm(), t.card_hover.gamma_multiply(hv));
    ui.painter().rect_stroke(
        rect.shrink(0.5),
        t.rounding_sm(),
        Stroke::new(1.0, lerp_color(t.border_soft, t.border_strong, hv)),
        egui::StrokeKind::Outside,
    );
    let av_rect = Rect::from_center_size(
        pos2(rect.left() + CHIP_PAD + av / 2.0, rect.center().y),
        vec2(av, av),
    );
    paint_avatar(ui, t, av_rect, info.seed());
    let mut x = av_rect.right() + CHIP_GAP;
    if layout.show_name {
        let g = elided_galley(
            ui,
            &label,
            egui::FontId::proportional(13.0),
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
                .galley(pos2(x, rect.center().y - g.size().y / 2.0), g, t.text_3);
        }
    }
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response
}

/// The account menu under `trigger`: identity, organizations, Account,
/// Settings, Sign out. Returns the choice made this frame.
pub fn account_menu(
    trigger: &Response,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    info: &AccountInfo<'_>,
) -> Option<AccountAction> {
    let mut action = None;
    popup_menu(trigger, id_source, |ui| {
        ui.set_min_width(MENU_W);
        // Identity block.
        ui.horizontal(|ui| {
            ui.add_space(t.space_2);
            avatar(ui, t, info.seed(), 36.0);
            ui.add_space(t.space_2);
            ui.vertical(|ui| {
                let name = info.name.trim();
                if name.is_empty() {
                    ui.label(RichText::new(info.email).size(13.0).strong().color(t.text));
                } else {
                    ui.label(RichText::new(name).size(13.0).strong().color(t.text));
                    ui.label(RichText::new(info.email).size(12.0).color(t.text_3));
                }
            });
        });
        ui.add_space(t.space_2);
        ui.separator();

        ui.add_space(t.space_1);
        ui.horizontal(|ui| {
            ui.add_space(t.space_2);
            caption_label(ui, t, "Organizations");
        });
        for org in info.orgs {
            org_row(ui, t, org);
        }
        ui.add_space(t.space_1);
        ui.separator();
        ui.add_space(t.space_1);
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
        ui.add_space(t.space_1);
        ui.separator();
        ui.add_space(t.space_1);
        if menu_item_with_hint(ui, t, icons::ph::SIGN_OUT, "Sign out", "") {
            action = Some(AccountAction::SignOut);
        }
    });
    action
}

/// One organization in the account menu: display only, with a check mark on
/// the active one. Switching orgs is not offered until the app can act in
/// another org.
fn org_row(ui: &mut Ui, t: &Tokens, org: &AccountOrg<'_>) {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::hover());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Label, true, org.name));
    let job = icons::icon_text(icons::ph::BUILDINGS, 14.0, org.name, 12.5, t.text);
    let galley = ui.fonts_mut(|f| f.layout_job(job));
    ui.painter().galley(
        pos2(rect.left() + 10.0, rect.center().y - galley.size().y / 2.0),
        galley,
        t.text,
    );
    if org.active {
        ui.painter().text(
            pos2(rect.right() - 12.0, rect.center().y),
            Align2::RIGHT_CENTER,
            icons::ph::CHECK,
            icons::font(14.0),
            t.accent,
        );
    }
}

/// A [`crate::components::menu_item`] with a right-aligned muted `hint`
/// (a keyboard shortcut). An empty hint paints nothing extra.
pub fn menu_item_with_hint(ui: &mut Ui, t: &Tokens, glyph: &str, label: &str, hint: &str) -> bool {
    let job = icons::icon_text(glyph, 14.0, label, 12.5, t.text);
    let row = list_row(ui, t, job, false);
    if !hint.is_empty() {
        ui.painter().text(
            pos2(row.rect.right() - 12.0, row.rect.center().y),
            Align2::RIGHT_CENTER,
            hint,
            egui::FontId::proportional(12.0),
            t.text_3,
        );
    }
    row.clicked()
}

// ---------------------------------------------------------------------------
// sign-in dialog pieces
// ---------------------------------------------------------------------------

/// Which brand mark a [`provider_button`] carries.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProviderMark {
    /// The official multicolour Google "G".
    Google,
    /// The GitHub mark, in theme ink.
    Github,
}

const GOOGLE_MARK_PNG: &[u8] = include_bytes!("assets/google-g.png");

#[derive(Clone)]
struct CachedGoogleMark(egui::TextureHandle);

fn google_mark_texture(ctx: &egui::Context) -> egui::TextureHandle {
    let id = egui::Id::new("tokito_ui::google_mark");
    if let Some(cached) = ctx.data(|d| d.get_temp::<CachedGoogleMark>(id).map(|c| c.0)) {
        return cached;
    }
    let image = image::load_from_memory(GOOGLE_MARK_PNG)
        .expect("tokito_ui: google-g.png is invalid PNG")
        .to_rgba8();
    let size = [image.width() as usize, image.height() as usize];
    let color = egui::ColorImage::from_rgba_unmultiplied(size, image.as_raw());
    let handle = ctx.load_texture("google_mark", color, egui::TextureOptions::LINEAR);
    ctx.data_mut(|d| d.insert_temp(id, CachedGoogleMark(handle.clone())));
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
    resp.widget_info(|| {
        egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), label)
    });
    const ICON: f32 = 15.0;
    const GAP: f32 = 9.0;
    let galley =
        ui.painter()
            .layout_no_wrap(label.to_owned(), egui::FontId::proportional(13.0), t.text);
    let total = ICON + GAP + galley.size().x;
    let left = resp.rect.center().x - total / 2.0;
    let cy = resp.rect.center().y;
    match mark {
        ProviderMark::Google => {
            let tex = google_mark_texture(ui.ctx());
            ui.painter().image(
                tex.id(),
                Rect::from_center_size(pos2(left + ICON / 2.0, cy), vec2(ICON, ICON)),
                Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                Color32::WHITE,
            );
        }
        ProviderMark::Github => {
            ui.painter().text(
                pos2(left + ICON / 2.0, cy),
                Align2::CENTER_CENTER,
                icons::ph::GITHUB_LOGO,
                icons::font(ICON + 1.0),
                t.text,
            );
        }
    }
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
    let (rect, _) = ui.allocate_exact_size(vec2(width, 15.0), Sense::hover());
    let painter = ui.painter();
    let y = rect.center().y;
    let seg = (width - GAP) / 2.0;
    painter.hline(
        rect.left()..=(rect.left() + seg),
        y,
        Stroke::new(1.0, t.border),
    );
    painter.hline(
        (rect.right() - seg)..=rect.right(),
        y,
        Stroke::new(1.0, t.border),
    );
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        egui::FontId::proportional(11.0),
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
    let submitted = response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
    CodeInputResponse {
        changed: *value != before,
        complete: value.chars().count() == CODE_LEN,
        submitted,
        non_ascii_digits,
        response,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::{kittest::Queryable, Harness};

    #[test]
    fn initials_from_names_and_emails() {
        assert_eq!(initials("Joel Libni"), "JL");
        assert_eq!(initials("  ada  "), "A");
        assert_eq!(initials("Ada B. Lovelace"), "AL");
        assert_eq!(initials("ada.lovelace@x.dev"), "AL");
        assert_eq!(initials("joel@x.dev"), "J");
        assert_eq!(initials("émile zola"), "ÉZ");
        assert_eq!(initials(""), "?");
        assert_eq!(initials("  "), "?");
        assert_eq!(initials("@x.dev"), "?");
    }

    #[test]
    fn avatar_color_is_stable_and_case_insensitive() {
        let t = Tokens::dark();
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
    }

    #[test]
    fn code_normalization_strips_separators_and_caps_length() {
        assert_eq!(normalize_code("4821 0733"), "48210733");
        assert_eq!(normalize_code("4821-0733"), "48210733");
        assert_eq!(normalize_code(" 48 21 07 33 99"), "48210733");
        assert_eq!(normalize_code("12ab34"), "1234");
        assert_eq!(normalize_code(""), "");
    }

    #[test]
    fn non_ascii_digits_are_detected_and_dropped() {
        assert!(has_non_ascii_digits("٤٨٢١"));
        assert!(has_non_ascii_digits("４８２１"));
        assert!(!has_non_ascii_digits("4821 0733"));
        assert_eq!(normalize_code("٤٨٢١4821"), "4821");
    }

    #[test]
    fn chip_layout_sheds_org_then_name_and_never_exceeds_the_cap() {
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
    }

    #[test]
    fn info_label_prefers_name_then_email_local_part() {
        let mut info = AccountInfo {
            name: "Joel Libni",
            email: "joel@x.dev",
            orgs: &[],
        };
        assert_eq!(info.label(), "Joel Libni");
        info.name = "  ";
        assert_eq!(info.label(), "joel");
    }

    struct SlotApp {
        signed_in: bool,
        last: Option<AccountAction>,
    }

    impl eframe::App for SlotApp {
        fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
            let t = Tokens::dark();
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
        Harness::builder().build_eframe(move |cc| {
            let mut fonts = egui::FontDefinitions::default();
            crate::theme::add_phosphor(&mut fonts);
            cc.egui_ctx.set_fonts(fonts);
            SlotApp {
                signed_in,
                last: None,
            }
        })
    }

    #[test]
    fn signed_out_slot_emits_sign_in() {
        let mut h = harness(false);
        h.run();
        h.get_by_label("Sign in").click();
        h.run();
        assert_eq!(h.state().last, Some(AccountAction::SignIn));
    }

    #[test]
    fn signed_in_chip_opens_the_menu_and_sign_out_is_reported() {
        let mut h = harness(true);
        h.run();
        h.get_by_label("Joel Libni").click();
        h.run();
        // The menu lists the person, the active org and the actions.
        assert!(h.query_by_label_contains("joel@x.dev").is_some());
        assert!(h.query_by_label_contains("Personal").is_some());
        assert!(h.query_by_label_contains("Account").is_some());
        h.get_by_label_contains("Sign out").click();
        h.run();
        assert_eq!(h.state().last, Some(AccountAction::SignOut));
    }

    struct HeaderApp {
        slot_signed_in: bool,
        name: String,
        editing: bool,
        last: Option<AccountAction>,
    }

    impl eframe::App for HeaderApp {
        fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
            let t = Tokens::dark();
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
                })
            } else {
                AccountSlot::SignedOut
            };
            let a = crate::components::app_header(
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
        Harness::builder()
            .with_size(egui::vec2(width, 64.0))
            .build_eframe(move |cc| {
                let mut fonts = egui::FontDefinitions::default();
                crate::theme::add_phosphor(&mut fonts);
                cc.egui_ctx.set_fonts(fonts);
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
        let mut h = header_harness(false, 900.0);
        h.run();
        h.get_by_label("Settings").click();
        h.run();
        assert_eq!(h.state().last, Some(AccountAction::OpenSettings));
        h.get_by_label("Sign in").click();
        h.run();
        assert_eq!(h.state().last, Some(AccountAction::SignIn));
    }

    #[test]
    fn signed_out_slot_has_both_buttons_on_the_projects_bar_too() {
        let mut h = harness(false);
        h.run();
        assert!(h.query_by_label("Sign in").is_some());
        assert!(h.query_by_label("Settings").is_some());
    }

    /// At 480 px wide the long project name and the long account name must
    /// not overlap, and the chip stays inside the header.
    #[test]
    fn narrow_header_keeps_project_name_and_account_chip_apart() {
        let mut h = header_harness(true, 480.0);
        h.run();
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
    }

    #[test]
    fn org_rows_are_display_only() {
        let mut h = harness(true);
        h.run();
        h.get_by_label("Joel Libni").click();
        h.run();
        h.get_by_label("Personal").click();
        h.run();
        assert_eq!(h.state().last, None, "an org row does nothing");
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
            let t = Tokens::dark();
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
                })
            } else {
                AccountSlot::SignedOut
            };
            let view = crate::components::SaveStatusView {
                glyph: icons::ph::CLOUD_SLASH,
                label: Some(self.label),
                tone: crate::components::SaveTone::Attention,
                busy: false,
            };
            let a = crate::components::app_header(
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
        let mut h = Harness::builder()
            .with_size(egui::vec2(width, 64.0))
            .with_step_dt(dt)
            .build_eframe(move |cc| {
                let mut fonts = egui::FontDefinitions::default();
                crate::theme::add_phosphor(&mut fonts);
                cc.egui_ctx.set_fonts(fonts);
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
        for width in [300.0_f32, 360.0, 380.0, 480.0, 520.0, 640.0, 700.0, 820.0] {
            for signed_in in [true, false] {
                for with_status in [true, false] {
                    let h = status_harness(width, signed_in, with_status, 1.0 / 60.0);
                    let parts = header_parts(&h, signed_in);
                    assert_clear(
                        &parts,
                        width,
                        &format!("{width}px signed_in={signed_in} status={with_status}"),
                    );
                }
            }
        }
    }

    /// Shrink order: at 580 px signed in with a long label the chip gives way
    /// first (it is narrower than at 900 px) and the status keeps its full
    /// settled width.
    #[test]
    fn the_chip_shrinks_before_the_status_label_does() {
        let wide = status_harness(900.0, true, true, 1.0 / 60.0);
        let narrow = status_harness(580.0, true, true, 1.0 / 60.0);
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
    }

    /// When the label shortens (long to "Saved"), the status fades to its new
    /// width over ~300 ms. On every frame of the fade the parts stay clear of
    /// each other, and the chip never gets narrower (no flicker).
    #[test]
    fn a_shortening_status_label_never_overlaps_the_slot_during_the_fade() {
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
            }
        }
    }

    /// A sharp resize in the middle of a fade (the status still wide, the room
    /// suddenly small) never overlaps the slot or leaves the window, on any
    /// frame.
    #[test]
    fn a_resize_in_the_middle_of_a_fade_keeps_everything_clear_and_inside() {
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
            }
        }
    }
}
