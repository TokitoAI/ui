//! Avatars: initials or a picture on a coloured disc, and overlapping groups.
//!
//! [`avatar`] is the shortest path for a person's name or email. [`Avatar`]
//! and [`AvatarGroup`] are the builder forms, and [`avatar_color`] and
//! [`initials`] expose the two rules the avatars use, so other surfaces can
//! match them. The library never loads images: the caller uploads the texture
//! and hands it over as an [`AvatarPicture`].
use crate::theme::weighted_galley;
use crate::Tokens;
use egui::epaint::{Mesh, Vertex};
use egui::{
    pos2, vec2, Color32, CornerRadius, Pos2, Rect, Response, Sense, Shape, Stroke, TextureHandle,
    TextureId, Ui,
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
///
/// ```
/// use tokito_ui::components::initials;
/// assert_eq!(initials("Joel Libni"), "JL");
/// assert_eq!(initials("ada.l@x.dev"), "AL");
/// assert_eq!(initials("Ada"), "A");
/// assert_eq!(initials("  "), "?");
/// ```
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
///
/// The seed is trimmed and lower-cased first, so `"Ada@X.dev "` and
/// `"ada@x.dev"` get the same colour. The colour is drawn from
/// `colors.avatar_palette`.
///
/// ```
/// use tokito_ui::{components::avatar_color, Tokens};
/// let t = Tokens::dark();
/// assert_eq!(avatar_color(&t, "Ada@X.dev "), avatar_color(&t, "ada@x.dev"));
/// ```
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
///
/// # Accessibility
///
/// The avatar is not focusable. It reports an image named by `seed` (the full
/// name or email, not the initials).
///
/// ```
/// # use tokito_ui::{components::avatar, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// avatar(ui, &t, "Joel Libni", t.sizes.control_md);
/// # });
/// ```
pub fn avatar(ui: &mut Ui, t: &Tokens, seed: &str, diameter: f32) -> Response {
    avatar_named(ui, t, seed, seed, diameter)
}

/// An [`avatar`] whose colour comes from `colour_seed` (an email, which does
/// not change when the name is edited) and whose initials come from
/// `initials_of` (a display name, or the email when there is none).
///
/// It reports an image named by `initials_of`, or by `colour_seed` when that is blank.
///
/// ```
/// # use tokito_ui::{components::avatar_named, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// avatar_named(ui, &t, "joel@example.com", "Joel Libni", t.sizes.control_md);
/// # });
/// ```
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
///
/// It reports an image named by `initials_of`, or by `colour_seed` when that
/// is blank, whether or not a picture is shown.
///
/// ```
/// # use tokito_ui::{components::{avatar_with_picture, AvatarPicture}, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// // Upload once and keep the handle; here a 2x2 grey image stands in for a photo.
/// let image = egui::ColorImage::filled([2, 2], egui::Color32::GRAY);
/// let texture = ui.ctx().load_texture("joel", image, egui::TextureOptions::LINEAR);
/// let picture = Some(AvatarPicture::of(&texture));
/// avatar_with_picture(ui, &t, "joel@example.com", "Joel Libni", picture, t.sizes.control_md);
/// # });
/// ```
pub fn avatar_with_picture(
    ui: &mut Ui,
    t: &Tokens,
    colour_seed: &str,
    initials_of: &str,
    picture: Option<AvatarPicture>,
    diameter: f32,
) -> Response {
    avatar_shaped(ui, t, colour_seed, initials_of, picture, diameter, false)
}

fn avatar_shaped(
    ui: &mut Ui,
    t: &Tokens,
    colour_seed: &str,
    initials_of: &str,
    picture: Option<AvatarPicture>,
    diameter: f32,
    square: bool,
) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(diameter, diameter), Sense::hover());
    let name = if initials_of.trim().is_empty() {
        colour_seed
    } else {
        initials_of
    };
    crate::a11y::describe(&response, egui::Role::Image, name);
    if square {
        let fill = avatar_color(t, colour_seed);
        paint_avatar_coloured(ui, t, rect, fill, initials_of, picture, true);
    } else {
        paint_avatar(ui, t, rect, colour_seed, initials_of, picture);
    }
    response
}

/// A decoded picture the caller has uploaded as an egui texture, for an
/// avatar to show. It borrows nothing: the caller keeps the
/// [`TextureHandle`] alive for as long as it hands this out.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
#[must_use]
pub struct AvatarPicture {
    /// The uploaded texture to draw, from [`TextureHandle::id`].
    pub id: TextureId,
    /// The texture's size in pixels; its aspect decides the centred square
    /// crop.
    pub size: egui::Vec2,
}

impl AvatarPicture {
    /// Describe an uploaded texture, reading its id and pixel size from `texture`.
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
    paint_avatar_coloured(
        ui,
        t,
        rect,
        avatar_color(t, colour_seed),
        initials_of,
        picture,
        false,
    );
}

/// The corner radius of a rounded-square mark `side` points wide: the org
/// mark tile's rule, shared with the square [`Avatar`].
pub(crate) fn square_radius(t: &Tokens, side: f32) -> CornerRadius {
    CornerRadius::same((side * t.sizes.org_mark_radius_ratio).round() as u8)
}

/// A picture as a textured rounded square, cropped to a centred square, with
/// a hairline edge so a pale picture does not dissolve into a light surface.
pub(crate) fn paint_square_picture(ui: &Ui, t: &Tokens, rect: Rect, pic: AvatarPicture) {
    let (tw, th) = (pic.size.x.max(1.0), pic.size.y.max(1.0));
    let (half_u, half_v) = if tw > th {
        (th / tw / 2.0, 0.5)
    } else {
        (0.5, tw / th / 2.0)
    };
    let uv = Rect::from_min_max(
        pos2(0.5 - half_u, 0.5 - half_v),
        pos2(0.5 + half_u, 0.5 + half_v),
    );
    let radius = square_radius(t, rect.width());
    ui.painter().add(
        egui::epaint::RectShape::filled(rect, radius, crate::tokens::TEXTURE_TINT)
            .with_texture(pic.id, uv),
    );
    let ppp = ui.ctx().pixels_per_point().max(1.0);
    ui.painter().rect_stroke(
        rect,
        radius,
        Stroke::new(
            t.sizes.stroke / ppp,
            t.colors.border.gamma_multiply(t.opacity.avatar_border),
        ),
        egui::StrokeKind::Inside,
    );
}

/// [`paint_avatar`] with the fill chosen by the caller, as a disc or, when
/// `square`, a rounded square.
fn paint_avatar_coloured(
    ui: &Ui,
    t: &Tokens,
    rect: Rect,
    fill: Color32,
    initials_of: &str,
    picture: Option<AvatarPicture>,
    square: bool,
) {
    if let (Some(pic), true) = (picture, square) {
        paint_square_picture(ui, t, rect, pic);
        return;
    }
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
    if square {
        ui.painter().rect_filled(rect, square_radius(t, d), fill);
    } else {
        ui.painter().circle_filled(rect.center(), d * 0.5, fill);
    }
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

/// The colour for `seed`, moved on one palette entry when it equals the `previous` disc's.
fn distinct_colour(t: &Tokens, seed: &str, previous: Option<Color32>) -> Color32 {
    let base = avatar_color(t, seed);
    if previous != Some(base) {
        return base;
    }
    let palette = &t.colors.avatar_palette;
    let at = palette.iter().position(|c| *c == base).unwrap_or(0);
    palette[(at + 1) % palette.len()]
}

/// One member of an [`avatar_group`]. Pictures are supplied by the caller.
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
#[must_use]
pub struct AvatarMember<'a> {
    /// The display name: it gives the initials and the accessible name.
    pub name: &'a str,
    /// The text that picks the disc colour, see [`avatar_color`]. [`AvatarMember::new`] sets it to the name.
    pub colour_seed: &'a str,
    /// The picture to show instead of the initials, when there is one.
    pub picture: Option<AvatarPicture>,
}

impl<'a> AvatarMember<'a> {
    /// A member called `name`, coloured by the name, with no picture.
    pub fn new(name: &'a str) -> Self {
        Self {
            name,
            colour_seed: name,
            picture: None,
        }
    }

    /// Colour the disc from `seed` instead of the name, such as an email that
    /// does not change when the name is edited.
    pub fn seed(mut self, seed: &'a str) -> Self {
        self.colour_seed = seed;
        self
    }

    /// Show `picture` instead of the initials. `None` keeps the initials.
    pub fn picture(mut self, picture: Option<AvatarPicture>) -> Self {
        self.picture = picture;
        self
    }
}

/// Overlapping member pictures or initials, with a named overflow disc.
/// This is a read-only group, with no extra keyboard stops.
///
/// `max_visible` members are drawn; any others collapse into one "+N" disc.
/// Each disc is at least `sizes.target_size` wide (24 pt by default) and
/// overlaps the next by `sizes.avatar_overlap_ratio` of its diameter, and a disc that would
/// match the colour of the one before it takes the next palette colour. An empty list allocates no space.
///
/// # Accessibility
///
/// The group reports a group named `label`. Each disc inside it is an image
/// named by the member (by its colour seed when the name is blank),
/// and the overflow disc is named "N more".
///
/// ```
/// # use tokito_ui::{components::{avatar_group, AvatarMember}, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// let people = ["Alex", "Sam", "Jo"].map(AvatarMember::new);
/// avatar_group(ui, &t, "Authors", &people, 2, t.sizes.control_md);
/// # });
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
    let step = side * (1.0 - t.sizes.avatar_overlap_ratio);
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
    let mut previous_fill = None;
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
            let fill = distinct_colour(t, member.colour_seed, previous_fill);
            previous_fill = Some(fill);
            paint_avatar_coloured(ui, t, disc, fill, name, member.picture, false);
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
///
/// The disc is `sizes.control_md` wide (34 pt by default) until
/// [`Avatar::diameter`] says otherwise. It reports an image named by the
/// initials text, which is the seed unless [`Avatar::initials`] sets it.
///
/// ```
/// # use tokito_ui::{components::Avatar, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// Avatar::new("joel@example.com").initials("Joel Libni").diameter(40.0).show(ui, &t);
/// # });
/// ```
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct Avatar<'a> {
    seed: &'a str,
    initials: &'a str,
    picture: Option<AvatarPicture>,
    diameter: f32,
    square: bool,
}

impl<'a> Avatar<'a> {
    /// An avatar whose colour and initials both come from `seed`, with no picture.
    pub fn new(seed: &'a str) -> Self {
        Self {
            seed,
            initials: seed,
            picture: None,
            diameter: 0.0,
            square: false,
        }
    }

    /// Take the initials (and the accessible name) from `initials`, a display
    /// name, while the colour keeps coming from the seed.
    pub fn initials(mut self, initials: &'a str) -> Self {
        self.initials = initials;
        self
    }

    /// Show `picture` clipped to the disc (a square if [`Avatar::square`]). `None` shows the initials.
    pub fn picture(mut self, picture: Option<AvatarPicture>) -> Self {
        self.picture = picture;
        self
    }

    /// Set the disc's width and height in points. Zero or less means `sizes.control_md`.
    pub fn diameter(mut self, diameter: f32) -> Self {
        self.diameter = diameter;
        self
    }

    /// Paint a rounded square instead of a disc, for the initials and the
    /// picture alike. The corner radius matches the account menu's org mark
    /// tile. Off by default.
    pub fn square(mut self, square: bool) -> Self {
        self.square = square;
        self
    }

    /// Allocate the avatar and paint it. The [`Response`] senses hover only.
    #[must_use]
    pub fn show(self, ui: &mut Ui, t: &Tokens) -> Response {
        let diameter = if self.diameter > 0.0 {
            self.diameter
        } else {
            t.sizes.control_md
        };
        avatar_shaped(
            ui,
            t,
            self.seed,
            self.initials,
            self.picture,
            diameter,
            self.square,
        )
    }
}

/// Overlapping avatars. Wraps [`avatar_group`].
///
/// ```
/// # use tokito_ui::{components::{AvatarGroup, AvatarMember}, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// let people = ["Alex", "Sam", "Jo", "Kim"].map(AvatarMember::new);
/// AvatarGroup::new("Reviewers", &people).max_visible(3).show(ui, &t);
/// # });
/// ```
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct AvatarGroup<'a> {
    label: &'a str,
    members: &'a [AvatarMember<'a>],
    max_visible: usize,
    diameter: f32,
}

impl<'a> AvatarGroup<'a> {
    /// A group named `label` for assistive technology, showing every member.
    pub fn new(label: &'a str, members: &'a [AvatarMember<'a>]) -> Self {
        Self {
            label,
            members,
            max_visible: members.len(),
            diameter: 0.0,
        }
    }

    /// Draw at most this many members; the rest collapse into one "+N" disc.
    pub fn max_visible(mut self, max_visible: usize) -> Self {
        self.max_visible = max_visible;
        self
    }

    /// Set each disc's width and height in points. Zero or less means
    /// `sizes.control_md`; [`avatar_group`] raises it to the minimum target size.
    pub fn diameter(mut self, diameter: f32) -> Self {
        self.diameter = diameter;
        self
    }

    /// Allocate the group and paint it. The [`Response`] senses hover only.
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
