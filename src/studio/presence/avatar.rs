//! One person or the AI in a design: an avatar with a colour ring and its state.
use crate::components::AvatarPicture;
use crate::studio::labels::{fill, StudioLabels};
use crate::tokens::Tokens;
use crate::{focus, icons};
use egui::accesskit::Role;
use egui::{vec2, Align2, Color32, CursorIcon, Rect, Response, Sense, Shape, Stroke, Ui};

/// Who a [`PresenceMember`] is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum PresenceKind {
    /// A person: initials or their picture, a solid ring in their colour.
    #[default]
    Person,
    /// The AI: a sparkle in `presence.ai`, a dashed ring. It never takes a person colour.
    Ai,
}

/// How present a member is. The host decides from its own timers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum PresenceActivity {
    /// Working now: full opacity.
    #[default]
    Active,
    /// No input for a while: `presence.idle_opacity`.
    Idle,
    /// Offline from your view: `presence.away_opacity` and a cloud-slash badge.
    Away,
}

/// One member of a presence stack. The host builds these each frame from its
/// presence model; the widgets keep none of that state.
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
#[must_use]
pub struct PresenceMember<'a> {
    /// A stable key for this member (the participant id). Actions name it.
    pub key: u64,
    /// The display name. It gives the initials and the accessible name.
    pub name: &'a str,
    /// The person's colour, one of `presence.slots`. Ignored for the AI.
    pub colour: Color32,
    /// Person or AI.
    pub kind: PresenceKind,
    /// Active, idle or away.
    pub activity: PresenceActivity,
    /// Where they are, in the words they see: "editing the schematic, sheet 2 (Power)".
    pub where_text: Option<&'a str>,
    /// Their picture, when the host has one. A person only.
    pub picture: Option<AvatarPicture>,
    /// They are following you: an eye badge.
    pub follows_you: bool,
    /// You are following them: their menu row and eye offer Stop following,
    /// and a double-click no longer starts following.
    pub followed: bool,
    /// They are mid-edit (dragging, rotating, typing): a dot in their colour.
    pub editing: bool,
    /// They hid their cursor: Follow is offered disabled.
    pub view_private: bool,
    /// Another device of yours ("You · on your phone"): shown in the people
    /// list only, never as an avatar, and has no Jump or Follow.
    pub own_device: bool,
    /// They left; the host keeps the member for `motion.base` with this set,
    /// and the avatar fades out and takes no input.
    pub leaving: bool,
}

impl<'a> PresenceMember<'a> {
    /// A person: kind Person, Active, everything else off.
    pub fn person(key: u64, name: &'a str, colour: Color32) -> Self {
        Self {
            key,
            name,
            colour,
            kind: PresenceKind::Person,
            activity: PresenceActivity::Active,
            where_text: None,
            picture: None,
            follows_you: false,
            followed: false,
            editing: false,
            view_private: false,
            own_device: false,
            leaving: false,
        }
    }

    /// The AI participant: kind Ai, no person colour.
    pub fn ai(key: u64, name: &'a str) -> Self {
        Self {
            kind: PresenceKind::Ai,
            ..Self::person(key, name, Color32::PLACEHOLDER)
        }
    }

    /// Set how present the member is.
    pub fn activity(mut self, activity: PresenceActivity) -> Self {
        self.activity = activity;
        self
    }

    /// Set where the member is, in the words they see.
    pub fn where_text(mut self, where_text: Option<&'a str>) -> Self {
        self.where_text = where_text;
        self
    }

    /// Set the member's picture (a person only).
    pub fn picture(mut self, picture: Option<AvatarPicture>) -> Self {
        self.picture = picture;
        self
    }

    /// Set whether the member is following you.
    pub fn follows_you(mut self, follows_you: bool) -> Self {
        self.follows_you = follows_you;
        self
    }

    /// Set whether you are following the member.
    pub fn followed(mut self, followed: bool) -> Self {
        self.followed = followed;
        self
    }

    /// Set whether the member is mid-edit.
    pub fn editing(mut self, editing: bool) -> Self {
        self.editing = editing;
        self
    }

    /// Set whether the member hid their cursor.
    pub fn view_private(mut self, view_private: bool) -> Self {
        self.view_private = view_private;
        self
    }

    /// Set whether this is another device of yours.
    pub fn own_device(mut self, own_device: bool) -> Self {
        self.own_device = own_device;
        self
    }

    /// Set whether the member is leaving (fading out).
    pub fn leaving(mut self, leaving: bool) -> Self {
        self.leaving = leaving;
        self
    }
}

/// The text colour that reads best on `fill`: `presence.ink_light` or
/// `presence.ink_dark`, whichever has the higher contrast. Ties go to
/// `presence.ink_dark`. Name tags and the tests use it.
///
/// ```
/// let t = tokito_ui::Tokens::dark();
/// let p = t.studio.presence;
/// assert_eq!(tokito_ui::studio::presence_ink(&t, egui::Color32::BLACK), p.ink_light);
/// assert_eq!(tokito_ui::studio::presence_ink(&t, egui::Color32::WHITE), p.ink_dark);
/// ```
pub fn presence_ink(t: &Tokens, fill: Color32) -> Color32 {
    let p = &t.studio.presence;
    if crate::a11y::contrast_ratio(p.ink_light, fill)
        > crate::a11y::contrast_ratio(p.ink_dark, fill)
    {
        p.ink_light
    } else {
        p.ink_dark
    }
}

/// The ring colour of `member`: its colour, or `presence.ai` for the AI.
///
/// ```
/// use tokito_ui::studio::{presence_colour, PresenceMember};
/// let t = tokito_ui::Tokens::dark();
/// let ai = PresenceMember::ai(1, "Tokito AI");
/// assert_eq!(presence_colour(&t, &ai), t.studio.presence.ai);
/// ```
pub fn presence_colour(t: &Tokens, member: &PresenceMember<'_>) -> Color32 {
    match member.kind {
        PresenceKind::Ai => t.studio.presence.ai,
        PresenceKind::Person => member.colour,
    }
}

/// The accessible name of an avatar: the name, then where they are, then each
/// state word (idle, away, editing, following you), comma separated. The
/// "editing" word is left out only when the where-text already contains it
/// (compared without case), so a place such as "on sheet two" keeps it.
pub(crate) fn presence_accessible_name(labels: &StudioLabels, m: &PresenceMember<'_>) -> String {
    let mut s = match m.where_text {
        Some(w) => fill(&labels.presence_member, &[("name", m.name), ("where", w)]),
        None => m.name.to_owned(),
    };
    let words = [
        (m.activity == PresenceActivity::Idle, &labels.presence_idle),
        (m.activity == PresenceActivity::Away, &labels.presence_away),
        (editing_word_needed(labels, m), &labels.presence_editing),
        (m.follows_you, &labels.presence_following_you),
    ];
    for (on, word) in words {
        if on {
            s.push_str(", ");
            s.push_str(word);
        }
    }
    s
}

/// Whether a name says "editing": they are editing and the where-text does not
/// already contain the editing word (compared without case).
pub(crate) fn editing_word_needed(labels: &StudioLabels, m: &PresenceMember<'_>) -> bool {
    m.editing
        && !m.where_text.is_some_and(|w| {
            w.to_lowercase()
                .contains(&labels.presence_editing.to_lowercase())
        })
}

/// Diameter of the state badge (away, follows you) on an avatar of diameter
/// `d`: a third of it, at least 7 pt (30 pt gives 10, 20 pt gives 7).
pub(crate) fn presence_badge_size(d: f32) -> f32 {
    (d / 3.0).round().max(7.0)
}

/// Paints one avatar into `rect` (a square): neutral disc, initials, picture
/// or sparkle, the colour ring (dashed for the AI) and at most one badge.
/// `fade` is 0..=1 and multiplies the whole avatar; the activity opacity
/// applies to the disc and ring but not the badge.
pub(crate) fn paint_presence_avatar(
    ui: &Ui,
    t: &Tokens,
    rect: Rect,
    m: &PresenceMember<'_>,
    fade: f32,
) {
    let pt = &t.studio.presence;
    let d = rect.width();
    let c = rect.center();
    let ring = pt.ring;
    let colour = presence_colour(t, m);
    let alpha = match m.activity {
        PresenceActivity::Active => 1.0,
        PresenceActivity::Idle => pt.idle_opacity,
        PresenceActivity::Away => pt.away_opacity,
    };
    let mut p = ui.painter().clone();
    p.multiply_opacity(fade * alpha);

    p.circle_filled(c, d / 2.0, t.colors.muted);
    match (m.kind, m.picture) {
        (PresenceKind::Person, Some(pic)) => {
            let ppp = ui.ctx().pixels_per_point().max(1.0);
            p.add(Shape::mesh(
                crate::components::actions::avatar::picture_mesh(rect, pic, 0.5 / ppp),
            ));
        }
        (PresenceKind::Person, None) => {
            let g = crate::theme::weighted_galley(
                ui,
                &crate::components::initials(m.name),
                d * 0.40,
                t.typography.weight_semibold,
                t.colors.foreground,
            );
            p.galley(c - g.size() / 2.0, g, t.colors.foreground);
        }
        (PresenceKind::Ai, _) => {
            p.text(
                c,
                Align2::CENTER_CENTER,
                icons::ph::SPARKLE,
                icons::font(d * 0.5),
                pt.ai,
            );
        }
    }

    let r = d / 2.0 - ring / 2.0;
    match m.kind {
        PresenceKind::Person => {
            p.circle_stroke(c, r, Stroke::new(ring, colour));
        }
        PresenceKind::Ai => {
            let pts: Vec<egui::Pos2> = (0..=48)
                .map(|i| {
                    let a = i as f32 / 48.0 * std::f32::consts::TAU;
                    c + vec2(a.cos(), a.sin()) * r
                })
                .collect();
            let dash = std::f32::consts::TAU * r / 24.0;
            p.extend(Shape::dashed_line(
                &pts,
                Stroke::new(ring, pt.ai),
                dash,
                dash,
            ));
        }
    }

    // The badge fades with the avatar but not with its activity, so it stays
    // readable on idle and away people.
    let mut b = ui.painter().clone();
    b.multiply_opacity(fade);
    let badge = presence_badge_size(d);
    let inset = vec2(badge / 2.0 - 1.0, badge / 2.0 - 1.0);
    let bc = if crate::theme::is_rtl(ui.ctx()) {
        rect.left_bottom() + vec2(inset.x, -inset.y)
    } else {
        rect.right_bottom() - inset
    };
    let glyph = if m.activity == PresenceActivity::Away {
        Some(icons::ph::CLOUD_SLASH)
    } else if m.follows_you {
        Some(icons::ph::EYE)
    } else {
        None
    };
    if let Some(g) = glyph {
        b.circle_filled(bc, badge / 2.0, t.colors.popover);
        b.circle_stroke(
            bc,
            badge / 2.0,
            Stroke::new(t.sizes.stroke, t.colors.border),
        );
        b.text(
            bc,
            Align2::CENTER_CENTER,
            g,
            icons::font(badge * 0.8),
            t.colors.muted_foreground,
        );
    } else if m.editing {
        b.circle_filled(bc, pt.edit_dot / 2.0 + 1.5, t.colors.popover);
        b.circle_filled(bc, pt.edit_dot / 2.0, colour);
    }
}

/// One presence avatar, `diameter` wide, that takes clicks. A pure view: a
/// stack attaches the tooltip and menu. Reports a `Role::Button` named with
/// the member's name, where they are and their state words, and shows the
/// pointing-hand cursor. `leaving` is honoured only by [`presence_stack`](super::presence_stack)
/// (it fades the avatar and takes no input); this draws a leaving member as a
/// normal avatar.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use tokito_ui::studio::{presence_avatar, PresenceMember};
/// let t = tokito_ui::Tokens::dark();
/// let m = PresenceMember::person(1, "Afnan Khan", t.studio.presence.slots[1]);
/// let _ = presence_avatar(ui, &t, &m, t.studio.presence.avatar);
/// # });
/// ```
pub fn presence_avatar(
    ui: &mut Ui,
    t: &Tokens,
    member: &PresenceMember<'_>,
    diameter: f32,
) -> Response {
    let (rect, r) = ui.allocate_exact_size(vec2(diameter, diameter), Sense::click());
    let name = presence_accessible_name(&StudioLabels::get(ui.ctx()), member);
    crate::a11y::describe(&r, Role::Button, &name);
    if ui.is_rect_visible(rect) {
        paint_presence_avatar(ui, t, rect, member, 1.0);
        focus::ring_circle(ui, &r, rect.center(), diameter * 0.5);
    }
    r.on_hover_cursor(CursorIcon::PointingHand)
}
