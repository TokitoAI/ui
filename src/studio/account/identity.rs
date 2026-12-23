//! What the account chip and menu know about a person: [`AccountInfo`] and
//! [`AccountOrg`], plus the painting both share.
use super::*;
use crate::components::actions::avatar::*;

use crate::Tokens;
use egui::{pos2, vec2, Color32, Rect, Sense, Ui};

/// One organization row in the account menu. Build it with [`AccountOrg::new`]
/// and the chained setters: the struct is `#[non_exhaustive]`, so a field can
/// be added without breaking a caller.
///
/// ```compile_fail,E0639
/// # use tokito_ui::studio::AccountOrg;
/// let _ = AccountOrg {
///     id: "o",
///     name: "Personal",
///     active: true,
///     caption: String::new(),
///     switching: false,
/// };
/// ```
///
/// ```
/// # use tokito_ui::studio::AccountOrg;
/// let org = AccountOrg::new("o", "Personal", true);
/// assert!(org.active && !org.switching && org.caption.is_empty());
///
/// let pro = AccountOrg::new("p", "Acme", false)
///     .caption("Admin · Pro")
///     .switching(true);
/// assert_eq!(pro.caption, "Admin · Pro");
/// assert!(pro.switching);
/// ```
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct AccountOrg<'a> {
    /// The org's stable id, handed back in [`AccountAction::SelectOrg`].
    pub id: &'a str,
    /// Display name. A personal org should be passed as `"Personal"`.
    pub name: &'a str,
    /// The org the person is acting in; gets the check mark.
    pub active: bool,
    /// A muted second line under the name, composed by the caller ("Admin ·
    /// Pro"). Empty shows none.
    pub caption: String,
    /// A switch to this org is in flight: the row reads "Switching…" and
    /// cannot be picked.
    pub switching: bool,
    /// The org's logo, already decoded and uploaded by the caller. `None`
    /// shows the initial.
    pub logo: Option<AvatarPicture>,
}

impl<'a> AccountOrg<'a> {
    /// An org row with no caption and no switch in flight. `active` marks the
    /// org the person is acting in.
    pub fn new(id: &'a str, name: &'a str, active: bool) -> Self {
        Self {
            id,
            name,
            active,
            caption: String::new(),
            switching: false,
            logo: None,
        }
    }

    /// The org's logo in the row's mark tile instead of the initial.
    #[must_use]
    pub fn logo(mut self, picture: Option<AvatarPicture>) -> Self {
        self.logo = picture;
        self
    }

    /// A muted second line under the name.
    #[must_use]
    pub fn caption(mut self, caption: impl Into<String>) -> Self {
        self.caption = caption.into();
        self
    }

    /// Mark a switch to this org as in flight.
    #[must_use]
    pub fn switching(mut self, yes: bool) -> Self {
        self.switching = yes;
        self
    }
}

/// What the account chip and menu show about a signed-in person. Build it with
/// [`AccountInfo::new`].
///
/// ```
/// # use tokito_ui::studio::{AccountInfo, AccountOrg};
/// let orgs = [AccountOrg::new("personal", "Personal", true)];
/// let info = AccountInfo::new("", "ada@example.com", &orgs);
/// assert_eq!(info.label(), "ada");
/// ```
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
#[must_use]
pub struct AccountInfo<'a> {
    /// Display name; empty when the person has not set one.
    pub name: &'a str,
    /// The email address: shown under the name in the menu, it seeds the
    /// avatar colour and stands in for the name when that is empty.
    pub email: &'a str,
    /// The person's orgs in menu order. The one marked active is named on the
    /// chip. By default multiple memberships allow switching.
    pub orgs: &'a [AccountOrg<'a>],
    /// Whether to offer organization switching when there are multiple memberships.
    pub allow_org_switching: bool,
    /// The person's picture, already decoded and uploaded by the caller.
    /// `None` shows the initials.
    pub picture: Option<AvatarPicture>,
    /// Whether the menu offers "Create organization".
    pub can_create_org: bool,
}

impl<'a> AccountInfo<'a> {
    /// Use initials until a picture has been uploaded.
    pub fn new(name: &'a str, email: &'a str, orgs: &'a [AccountOrg<'a>]) -> Self {
        Self {
            name,
            email,
            orgs,
            allow_org_switching: true,
            picture: None,
            can_create_org: false,
        }
    }

    /// Offer a "Create organization" row under the org list.
    pub fn can_create_org(mut self, yes: bool) -> Self {
        self.can_create_org = yes;
        self
    }

    /// Set to false to show all memberships and the active check mark without
    /// selection actions, shortcut hints or Ctrl+digit handling.
    pub fn allow_org_switching(mut self, allow: bool) -> Self {
        self.allow_org_switching = allow;
        self
    }
}

impl AccountInfo<'_> {
    /// The name to show: the display name, else the email's local part.
    ///
    /// ```
    /// # use tokito_ui::studio::AccountInfo;
    /// assert_eq!(AccountInfo::new("Ada", "ada@example.com", &[]).label(), "Ada");
    /// assert_eq!(AccountInfo::new("  ", "ada@example.com", &[]).label(), "ada");
    /// ```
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

    pub(super) fn active_org(&self) -> Option<&AccountOrg<'_>> {
        self.orgs.iter().find(|o| o.active)
    }
}

/// A person's lines of text beside an avatar, vertically centred on it:
/// `(text, size, weight, colour)` per line, each elided to the room left.
pub(super) fn paint_identity(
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
    let rtl = crate::theme::is_rtl(ui.ctx());
    let run = crate::theme::Run::new(rtl, rect, pad_x);
    let av = Rect::from_center_size(
        pos2(run.centre(avatar_d), rect.center().y),
        vec2(avatar_d, avatar_d),
    );
    paint_avatar(ui, t, av, seed, initials_of, picture);
    let text_x = if rtl {
        av.left() - gap
    } else {
        av.right() + gap
    };
    paint_identity_text(ui, rect, text_x, pad_x, lines, line_gap);
}

/// Lines of text that start at `start_x` (their left edge, or their right edge
/// in a right-to-left layout) and end at most `pad_end` from the end edge of `rect`.
pub(super) fn paint_identity_text(
    ui: &Ui,
    rect: Rect,
    start_x: f32,
    pad_end: f32,
    lines: &[(&str, f32, f32, Color32)],
    line_gap: f32,
) {
    let rtl = crate::theme::is_rtl(ui.ctx());
    let max_w = if rtl {
        start_x - rect.left() - pad_end
    } else {
        rect.right() - pad_end - start_x
    };
    let galleys: Vec<_> = lines
        .iter()
        .map(|(text, size, w, color)| (elided_weighted(ui, text, *size, *w, *color, max_w), *color))
        .collect();
    let total: f32 = galleys.iter().map(|(g, _)| g.size().y).sum::<f32>()
        + line_gap * galleys.len().saturating_sub(1) as f32;
    let mut y = rect.center().y - total / 2.0;
    for (g, color) in galleys {
        let h = g.size().y;
        let x = if rtl { start_x - g.size().x } else { start_x };
        ui.painter().galley(pos2(x, y), g, color);
        y += h + line_gap;
    }
}

/// The top of the account menu: a 32 pt avatar beside the name over the
/// email, the text stack centred on the avatar. With no display name the
/// email stands alone on one centred line. 52 pt tall.
pub(super) fn identity_header(ui: &mut Ui, t: &Tokens, info: &AccountInfo<'_>) {
    let (rect, response) = ui.allocate_exact_size(
        vec2(ui.available_width(), t.sizes.header_height),
        Sense::hover(),
    );
    let name = info.name.trim();
    response.widget_info(|| {
        crate::a11y::labelled(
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
            t.spacing.s2,
            t.spacing.s6,
            t.spacing.s2_5,
            info.seed(),
            info.initials_source(),
            info.picture,
            &[(
                info.email,
                t.typography.label,
                t.typography.weight_medium,
                t.colors.foreground,
            )],
            0.0,
        );
    } else {
        paint_identity(
            ui,
            t,
            rect,
            t.spacing.s2,
            t.spacing.s6,
            t.spacing.s2_5,
            info.seed(),
            info.initials_source(),
            info.picture,
            &[
                (
                    name,
                    t.typography.label,
                    t.typography.weight_semibold,
                    t.colors.foreground,
                ),
                (
                    info.email,
                    t.spacing.s3,
                    t.typography.weight_regular,
                    t.colors.subtle_foreground,
                ),
            ],
            2.0,
        );
    }
}
