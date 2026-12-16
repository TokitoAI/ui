use crate::tokens::Tokens;
use egui::{pos2, vec2, Align, Layout, Rect, Response, Sense, Ui, UiBuilder};

/// One full-width toolbar row, `height` tall, every control on one vertical
/// centre line: `add_left` lays out left-to-right from the left edge
/// (filter chips, a filter field), `add_right` right-to-left from the right
/// edge — the first control added is the right-most (the primary action).
/// Both groups space their controls by `t.spacing.s2`.
///
/// The right group is laid out first and keeps its full width; the left
/// group gets what is left (minus a `t.spacing.s4` gap) and is clipped to it,
/// so a field sized from `ui.available_width()` there is what shrinks when
/// the row narrows. Give every control the same `height` (34 matches
/// [`search_field`](crate::components::search_field), [`NumberInputStyle::Field`](crate::components::NumberInputStyle::Field) and 34 px buttons).
pub fn toolbar(
    ui: &mut Ui,
    t: &Tokens,
    height: f32,
    add_left: impl FnOnce(&mut Ui),
    add_right: impl FnOnce(&mut Ui),
) -> Response {
    let (row, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    let clip = row.intersect(ui.clip_rect());
    let mut right = ui.new_child(
        UiBuilder::new()
            .max_rect(row)
            .layout(Layout::right_to_left(Align::Center)),
    );
    right.set_clip_rect(clip);
    right.spacing_mut().item_spacing.x = t.spacing.s2;
    add_right(&mut right);
    let right_left = if right.min_rect().width() > 0.0 {
        right.min_rect().left() - t.spacing.s4
    } else {
        row.right()
    };
    let left_rect = Rect::from_min_max(row.min, pos2(right_left.max(row.left()), row.bottom()));
    let mut left = ui.new_child(
        UiBuilder::new()
            .max_rect(left_rect)
            .layout(Layout::left_to_right(Align::Center)),
    );
    left.set_clip_rect(left_rect.intersect(clip));
    left.spacing_mut().item_spacing.x = t.spacing.s2;
    add_left(&mut left);
    response
}
