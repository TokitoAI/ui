//! The hero's backdrop: a dot grid that fades out and soft discs of the accent colour.
use egui::{epaint::CircleShape, pos2, vec2, Mesh, Rect, Shape};
use tokito_ui::lerp_color;

use crate::layout::Cx;

/// The space between dots, in points.
const PITCH: f32 = 24.0;
/// How many rings the glow's gradient has.
const RINGS: usize = 14;
/// How many corners each ring has.
const CORNERS: usize = 56;

/// The soft glow: a radial gradient from the accent's soft colour to nothing, as one mesh.
fn glow_mesh(cx: &Cx, centre: egui::Pos2, radius: egui::Vec2) -> Shape {
    let colour = cx.t.colors.primary.gamma_multiply(0.16);
    let mut mesh = Mesh::default();
    mesh.colored_vertex(centre, colour);
    for ring in 1..=RINGS {
        let k = ring as f32 / RINGS as f32;
        let alpha = (1.0 - k).powi(2);
        for corner in 0..CORNERS {
            let angle = corner as f32 / CORNERS as f32 * std::f32::consts::TAU;
            let pos = centre + vec2(angle.cos() * radius.x * k, angle.sin() * radius.y * k);
            mesh.colored_vertex(pos, colour.gamma_multiply(alpha));
        }
    }
    let at = |ring: usize, corner: usize| (1 + (ring - 1) * CORNERS + corner % CORNERS) as u32;
    for corner in 0..CORNERS {
        mesh.add_triangle(0, at(1, corner), at(1, corner + 1));
    }
    for ring in 1..RINGS {
        for corner in 0..CORNERS {
            mesh.add_triangle(
                at(ring, corner),
                at(ring + 1, corner),
                at(ring + 1, corner + 1),
            );
            mesh.add_triangle(
                at(ring, corner),
                at(ring + 1, corner + 1),
                at(ring, corner + 1),
            );
        }
    }
    Shape::mesh(mesh)
}

/// The shapes of the backdrop for `rect`, to be put behind what is drawn. `glow` is the centre of the glow.
pub fn hero_backdrop(cx: &Cx, rect: Rect, glow: egui::Pos2) -> Shape {
    let t = cx.t;
    let mut shapes = Vec::new();
    let reach = (rect.width() * 0.5).min(640.0);
    shapes.push(glow_mesh(cx, glow, vec2(reach, reach * 0.62)));
    let dot = lerp_color(t.colors.background, t.colors.border, 0.35);
    let radius = rect.width().min(rect.height() * 1.4) * 0.5;
    let center = pos2(rect.center().x, rect.top() + rect.height() * 0.45);
    let first_x = (rect.left() / PITCH).ceil() * PITCH;
    let first_y = (rect.top() / PITCH).ceil() * PITCH;
    let mut y = first_y;
    while y < rect.bottom() {
        let mut x = first_x;
        while x < rect.right() {
            let d = ((x - center.x) / (radius * 1.35)).powi(2) + ((y - center.y) / radius).powi(2);
            let fade = (1.0 - d.sqrt()).clamp(0.0, 1.0);
            if fade > 0.02 {
                shapes.push(Shape::Circle(CircleShape::filled(
                    pos2(x, y),
                    1.0,
                    dot.gamma_multiply(fade),
                )));
            }
            x += PITCH;
        }
        y += PITCH;
    }
    Shape::Vec(shapes)
}
