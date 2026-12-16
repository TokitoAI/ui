use crate::theme::{weighted_galley, W_SEMIBOLD};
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
    t.avatar_palette[(h as usize) % t.avatar_palette.len()]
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
    crate::a11y::describe(&response, egui::Role::Image, initials_of);
    paint_avatar(ui, t, rect, colour_seed, initials_of, picture);
    response
}

/// A decoded picture the caller has uploaded as an egui texture, for an
/// avatar to show. It borrows nothing: the caller keeps the
/// [`TextureHandle`] alive for as long as it hands this out.
#[derive(Clone, Copy, Debug, PartialEq)]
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
        color: Color32::WHITE,
    });
    for ring in [r - feather, r + feather] {
        for i in 0..PICTURE_SEGMENTS {
            let a = i as f32 / PICTURE_SEGMENTS as f32 * std::f32::consts::TAU;
            let pos = rect.center() + vec2(a.cos(), a.sin()) * ring;
            mesh.vertices.push(Vertex {
                pos,
                uv: uv_at(pos),
                color: if ring < r {
                    Color32::WHITE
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
            Stroke::new(t.stroke / ppp, t.border.gamma_multiply(0.6)),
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
        W_SEMIBOLD,
        t.avatar_foreground,
    );
    ui.painter()
        .galley(rect.center() - g.size() / 2.0, g, t.avatar_foreground);
}
