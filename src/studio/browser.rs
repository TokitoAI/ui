use crate::icons;
use crate::tokens::Tokens;
use egui::{vec2, Rect, Response, Sense, Stroke, TextStyle, Ui};
use std::hash::Hash;

/// Make `add_contents` (a card, a row) draggable, carrying `payload`, while
/// clicks still reach what it draws (the card, its menu button).
///
/// `Ui::dnd_drag_source` registers its drag area on top of the body, and
/// egui gives a click on a drag-only area to nobody, so a draggable card
/// could no longer be clicked open. Here the drag area sits underneath the
/// body (at the body's rect from the last frame), so egui reports the click
/// to the body and the drag to this area. The body only lifts off and
/// follows the pointer once the press has moved far enough to be a drag.
pub fn drag_source<Payload, R>(
    ui: &mut Ui,
    id_source: impl Hash + std::fmt::Debug,
    payload: Payload,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> egui::InnerResponse<R>
where
    Payload: std::any::Any + Send + Sync,
{
    let id = egui::Id::unique(id_source);
    let last: Option<Rect> = ui.ctx().data(|d| d.get_temp(id));
    if let Some(rect) = last {
        ui.interact(rect, id, Sense::DRAG);
    }
    let lifted = ui.ctx().is_being_dragged(id) && ui.input(|i| i.pointer.is_decidedly_dragging());
    if !lifted {
        let inner = ui.scope(add_contents);
        let rect = inner.response.rect;
        ui.ctx().data_mut(|d| d.insert_temp(id, rect));
        // The layout moved since last frame (a tile arrived, the window
        // resized): a press on the old spot belongs to whatever is there
        // now, so this one must not start dragging.
        if last != Some(rect)
            && ui.ctx().is_being_dragged(id)
            && ui
                .input(|i| i.pointer.press_origin())
                .is_some_and(|origin| !rect.contains(origin))
        {
            ui.ctx().stop_dragging();
        }
        return inner;
    }
    egui::DragAndDrop::set_payload(ui.ctx(), payload);
    let layer = egui::LayerId::new(crate::tokens::Layers::MODAL, id);
    let inner = ui.scope_builder(egui::UiBuilder::new().layer_id(layer), add_contents);
    if let Some(pointer) = ui.ctx().pointer_interact_pos() {
        let delta = pointer - inner.response.rect.center();
        ui.ctx()
            .transform_layer_shapes(layer, egui::emath::TSTransform::from_translation(delta));
    }
    inner
}

/// One row of a list with a single action: a glyph chip, a title, a quiet
/// detail line under it, and a secondary button on the right (a Trash row:
/// "Bench supply", "Moved to the trash 2 days ago", Restore). Returns the
/// button's response.
pub fn action_row(
    ui: &mut Ui,
    t: &Tokens,
    glyph: &str,
    title: &str,
    detail: &str,
    action: &str,
) -> Response {
    let mut button = None;
    ui.horizontal(|ui| {
        ui.set_min_height(t.sizes.control_tall);
        let (chip, _) = ui.allocate_exact_size(vec2(t.spacing.s6, t.spacing.s6), Sense::hover());
        let painter = ui.painter();
        painter.rect_filled(chip, t.radius.rounding_sm(), t.colors.background);
        painter.rect_stroke(
            chip,
            t.radius.rounding_sm(),
            Stroke::new(t.sizes.stroke, t.colors.border),
            egui::StrokeKind::Inside,
        );
        painter.text(
            chip.center(),
            egui::Align2::CENTER_CENTER,
            glyph,
            icons::font(t.sizes.icon_md),
            t.colors.subtle_foreground,
        );
        ui.add_space(t.spacing.s3);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            button = Some(crate::components::text_button(
                ui,
                t,
                crate::components::ButtonKind::Secondary,
                action,
                t.sizes.control_sm,
            ));
            ui.add_space(t.spacing.s3);
            ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                ui.add_space(t.spacing.s1);
                let room = ui.available_width();
                let font = TextStyle::Body.resolve(ui.style());
                let title = crate::components::elided(ui, title, font, t.colors.foreground, room);
                let (rect, _) = ui.allocate_exact_size(title.size(), Sense::hover());
                ui.painter().galley(rect.min, title, t.colors.foreground);
                let small = TextStyle::Small.resolve(ui.style());
                let detail =
                    crate::components::elided(ui, detail, small, t.colors.muted_foreground, room);
                let (rect, _) = ui.allocate_exact_size(detail.size(), Sense::hover());
                ui.painter()
                    .galley(rect.min, detail, t.colors.muted_foreground);
            });
        });
    });
    button.expect("the row always draws its button")
}

/// Mark `rect` as where a dragged item will land: an `primary_soft` wash and
/// an `primary` ring. Paint it over the target's own drawing while
/// `Response::dnd_hover_payload` reports a payload.
pub fn drop_highlight(ui: &Ui, t: &Tokens, rect: Rect) {
    let painter = ui.painter();
    painter.rect_filled(rect, t.radius.rounding_sm(), t.colors.primary_soft);
    painter.rect_stroke(
        rect,
        t.radius.rounding_sm(),
        Stroke::new(t.sizes.stroke_medium, t.colors.primary),
        egui::StrokeKind::Inside,
    );
}
