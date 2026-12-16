use crate::theme::weighted_galley;
use crate::Tokens;
use egui::epaint::{Mesh, Vertex};
use egui::{
    pos2, vec2, Color32, Pos2, Rect, Response, Sense, Shape, Stroke, TextureHandle, TextureId, Ui,
};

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

/// The fill an [`avatar`] uses for `seed`: one of eight colours picked by a
/// stable hash, so the same person is the same colour on every launch. The
/// same palette serves both themes (the initials are white on a disc).
pub fn avatar_color(t: &Tokens, seed: &str) -> Color32 {
    // FNV-1a over the lower-cased seed.
    let mut h: u32 = 0x811c_9dc5;
    for b in seed.trim().to_lowercase().bytes() {
        h ^= u32::from(b);
        h = h.wrapping_mul(0x0100_0193);
    }
    t.colors.avatar_palette[(h as usize) % t.colors.avatar_palette.len()]
}

/// A round avatar showing the initials of `seed` (a display name or email)
/// on a colour derived from it. For a person's picture see
/// [`avatar_with_picture`].
pub fn avatar(ui: &mut Ui, t: &Tokens, seed: &str, diameter: f32) -> Response {
    avatar_named(ui, t, seed, seed, diameter)
}

/// An [`avatar`] whose colour comes from `colour_seed` (an email, which does
/// not change when the name is edited) and whose initials come from
/// `initials_of` (a display name, or the email when there is none).
pub fn avatar_named(
    ui: &mut Ui,
    t: &Tokens,
    colour_seed: &str,
    initials_of: &str,
    diameter: f32,
) -> Response {
    avatar_with_picture(ui, t, colour_seed, initials_of, None, diameter)
}

/// An [`avatar_named`] that shows `picture` clipped to the circle when there
/// is one, and the initials otherwise (while the caller is still loading it,
/// when loading failed, or when the person has none). The size and the hit
/// target are the same either way, so a picture arriving moves nothing.
///
/// The library does no fetching: the caller owns loading and decoding and
/// hands over the uploaded texture.
pub fn avatar_with_picture(
    ui: &mut Ui,
    t: &Tokens,
    colour_seed: &str,
    initials_of: &str,
    picture: Option<AvatarPicture>,
    diameter: f32,
) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(diameter, diameter), Sense::hover());
    let name = if initials_of.trim().is_empty() {
        colour_seed
    } else {
        initials_of
    };
    crate::a11y::describe(&response, egui::Role::Image, name);
    paint_avatar(ui, t, rect, colour_seed, initials_of, picture);
    response
}

/// A decoded picture the caller has uploaded as an egui texture, for an
/// avatar to show. It borrows nothing: the caller keeps the
/// [`TextureHandle`] alive for as long as it hands this out.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
#[must_use]
pub struct AvatarPicture {
    pub id: TextureId,
    /// The texture's size in pixels; its aspect decides the centred square
    /// crop.
    pub size: egui::Vec2,
}

impl AvatarPicture {
    pub fn of(texture: &TextureHandle) -> Self {
        let [w, h] = texture.resolution();
        Self {
            id: texture.id(),
            size: vec2(w as f32, h as f32),
        }
    }
}

/// Segments of the circle a picture is clipped to.
pub(crate) const PICTURE_SEGMENTS: usize = 64;

/// The picture as a disc: a triangle fan with its edge feathered over one
/// physical pixel (`feather` is half of it in points: an outer ring of
/// transparent vertices), so the rim is smooth at any scale. The texture is
/// cropped to a centred square.
pub(crate) fn picture_mesh(rect: Rect, pic: AvatarPicture, feather: f32) -> Mesh {
    let (tw, th) = (pic.size.x.max(1.0), pic.size.y.max(1.0));
    let (half_u, half_v) = if tw > th {
        (th / tw / 2.0, 0.5)
    } else {
        (0.5, tw / th / 2.0)
    };
    let uv_at = |p: Pos2| {
        let n = (p - rect.center()) / rect.width();
        pos2(0.5 + n.x * 2.0 * half_u, 0.5 + n.y * 2.0 * half_v)
    };
    let r = rect.width() * 0.5;
    let mut mesh = Mesh::with_texture(pic.id);
    mesh.vertices.push(Vertex {
        pos: rect.center(),
        uv: uv_at(rect.center()),
        color: crate::tokens::TEXTURE_TINT,
    });
    for ring in [r - feather, r + feather] {
        for i in 0..PICTURE_SEGMENTS {
            let a = i as f32 / PICTURE_SEGMENTS as f32 * std::f32::consts::TAU;
            let pos = rect.center() + vec2(a.cos(), a.sin()) * ring;
            mesh.vertices.push(Vertex {
                pos,
                uv: uv_at(pos),
                color: if ring < r {
                    crate::tokens::TEXTURE_TINT
                } else {
                    Color32::TRANSPARENT
                },
            });
        }
    }
    let n = PICTURE_SEGMENTS as u32;
    for i in 0..n {
        let j = (i + 1) % n;
        let (in_i, in_j) = (1 + i, 1 + j);
        let (out_i, out_j) = (1 + n + i, 1 + n + j);
        mesh.indices.extend_from_slice(&[0, in_i, in_j]);
        mesh.indices
            .extend_from_slice(&[in_i, out_i, out_j, in_i, out_j, in_j]);
    }
    mesh
}

pub(crate) fn paint_avatar(
    ui: &Ui,
    t: &Tokens,
    rect: Rect,
    colour_seed: &str,
    initials_of: &str,
    picture: Option<AvatarPicture>,
) {
    if let Some(pic) = picture {
        let ppp = ui.ctx().pixels_per_point().max(1.0);
        ui.painter()
            .add(Shape::mesh(picture_mesh(rect, pic, 0.5 / ppp)));
        // A hairline so a pale picture does not dissolve into a light surface.
        ui.painter().circle_stroke(
            rect.center(),
            rect.width() * 0.5 - 0.5 / ppp,
            Stroke::new(
                t.sizes.stroke / ppp,
                t.colors.border.gamma_multiply(t.opacity.avatar_border),
            ),
        );
        return;
    }
    let d = rect.width();
    ui.painter()
        .circle_filled(rect.center(), d * 0.5, avatar_color(t, colour_seed));
    let g = weighted_galley(
        ui,
        &initials(initials_of),
        d * 0.40,
        t.typography.weight_semibold,
        t.colors.avatar_foreground,
    );
    ui.painter().galley(
        rect.center() - g.size() / 2.0,
        g,
        t.colors.avatar_foreground,
    );
}

/// One member of an [`avatar_group`]. Pictures are supplied by the caller.
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
#[must_use]
pub struct AvatarMember<'a> {
    pub name: &'a str,
    pub colour_seed: &'a str,
    pub picture: Option<AvatarPicture>,
}

impl<'a> AvatarMember<'a> {
    pub fn new(name: &'a str) -> Self {
        Self {
            name,
            colour_seed: name,
            picture: None,
        }
    }

    pub fn seed(mut self, seed: &'a str) -> Self {
        self.colour_seed = seed;
        self
    }

    pub fn picture(mut self, picture: Option<AvatarPicture>) -> Self {
        self.picture = picture;
        self
    }
}

/// Overlapping member pictures or initials, with a named overflow disc.
/// This is a read-only group, with no extra keyboard stops.
///
/// ```
/// # fn members(ui: &mut egui::Ui, t: &tokito_ui::Tokens) {
/// use tokito_ui::components::{avatar_group, AvatarMember};
/// let people = ["Alex", "Sam", "Jo"].map(AvatarMember::new);
/// let _ = avatar_group(ui, t, "Authors", &people, 2, t.sizes.control_md);
/// # }
/// ```
#[must_use]
pub fn avatar_group(
    ui: &mut Ui,
    t: &Tokens,
    label: &str,
    members: &[AvatarMember<'_>],
    max_visible: usize,
    diameter: f32,
) -> Response {
    let visible = members.len().min(max_visible);
    let hidden = members.len() - visible;
    let count = visible + usize::from(hidden > 0);
    let side = diameter.max(t.sizes.target_size.max(Tokens::MIN_TARGET));
    let step = (side - t.spacing.s2).max(side * 0.5);
    let size = if count == 0 {
        egui::Vec2::ZERO
    } else {
        vec2(side + step * (count - 1) as f32, side)
    };
    let (rect, group) = ui.allocate_exact_size(size, Sense::hover());
    crate::a11y::describe(&group, egui::Role::Group, label);
    let child = ui.new_child(crate::a11y::parent(
        egui::UiBuilder::new().max_rect(rect),
        group.id,
    ));
    let rtl = crate::theme::is_rtl(ui.ctx());
    let shown = &members[..visible];
    for i in 0..count {
        let offset = if rtl { count - 1 - i } else { i };
        let disc = Rect::from_min_size(
            rect.min + vec2(step * offset as f32, 0.0),
            egui::Vec2::splat(side),
        );
        let image = child.interact(disc, group.id.with(i), Sense::hover());
        ui.painter().circle_filled(
            disc.center(),
            side * 0.5 + t.sizes.stroke,
            t.colors.background,
        );
        if let Some(member) = shown.get(i) {
            let name = if member.name.trim().is_empty() {
                member.colour_seed
            } else {
                member.name
            };
            crate::a11y::describe(&image, egui::Role::Image, name);
            paint_avatar(ui, t, disc, member.colour_seed, name, member.picture);
        } else {
            crate::a11y::describe(&image, egui::Role::Image, &format!("{hidden} more"));
            ui.painter()
                .circle_filled(disc.center(), side * 0.5, t.colors.muted);
            ui.painter().text(
                disc.center(),
                egui::Align2::CENTER_CENTER,
                format!("+{hidden}"),
                egui::FontId::proportional(t.typography.small),
                t.colors.foreground,
            );
        }
    }
    group
}

/// A named picture or initials disc. Wraps [`avatar_named`] and [`avatar_with_picture`].
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct Avatar<'a> {
    seed: &'a str,
    initials: &'a str,
    picture: Option<AvatarPicture>,
    diameter: f32,
}

impl<'a> Avatar<'a> {
    pub fn new(seed: &'a str) -> Self {
        Self {
            seed,
            initials: seed,
            picture: None,
            diameter: 0.0,
        }
    }

    pub fn initials(mut self, initials: &'a str) -> Self {
        self.initials = initials;
        self
    }

    pub fn picture(mut self, picture: Option<AvatarPicture>) -> Self {
        self.picture = picture;
        self
    }

    pub fn diameter(mut self, diameter: f32) -> Self {
        self.diameter = diameter;
        self
    }

    #[must_use]
    pub fn show(self, ui: &mut Ui, t: &Tokens) -> Response {
        let diameter = if self.diameter > 0.0 {
            self.diameter
        } else {
            t.sizes.control_md
        };
        avatar_with_picture(ui, t, self.seed, self.initials, self.picture, diameter)
    }
}

/// Overlapping avatars. Wraps [`avatar_group`].
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct AvatarGroup<'a> {
    label: &'a str,
    members: &'a [AvatarMember<'a>],
    max_visible: usize,
    diameter: f32,
}

impl<'a> AvatarGroup<'a> {
    pub fn new(label: &'a str, members: &'a [AvatarMember<'a>]) -> Self {
        Self {
            label,
            members,
            max_visible: members.len(),
            diameter: 0.0,
        }
    }

    pub fn max_visible(mut self, max_visible: usize) -> Self {
        self.max_visible = max_visible;
        self
    }

    pub fn diameter(mut self, diameter: f32) -> Self {
        self.diameter = diameter;
        self
    }

    #[must_use]
    pub fn show(self, ui: &mut Ui, t: &Tokens) -> Response {
        let diameter = if self.diameter > 0.0 {
            self.diameter
        } else {
            t.sizes.control_md
        };
        avatar_group(ui, t, self.label, self.members, self.max_visible, diameter)
    }
}
