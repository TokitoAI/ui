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
        ui.set_min_height(t.control_tall);
        let (chip, _) = ui.allocate_exact_size(vec2(t.space_6, t.space_6), Sense::hover());
        let painter = ui.painter();
        painter.rect_filled(chip, t.rounding_sm(), t.bg);
        painter.rect_stroke(
            chip,
            t.rounding_sm(),
            Stroke::new(t.stroke, t.border),
            egui::StrokeKind::Inside,
        );
        painter.text(
            chip.center(),
            egui::Align2::CENTER_CENTER,
            glyph,
            icons::font(t.icon_md),
            t.text_2,
        );
        ui.add_space(t.space_3);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            button = Some(crate::components::text_button(
                ui,
                t,
                crate::components::ButtonKind::Secondary,
                action,
                t.control_sm,
            ));
            ui.add_space(t.space_3);
            ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                ui.add_space(t.space_1);
                let room = ui.available_width();
                let font = TextStyle::Body.resolve(ui.style());
                let title = crate::components::elided(ui, title, font, t.text, room);
                let (rect, _) = ui.allocate_exact_size(title.size(), Sense::hover());
                ui.painter().galley(rect.min, title, t.text);
                let small = TextStyle::Small.resolve(ui.style());
                let detail = crate::components::elided(ui, detail, small, t.text_3, room);
                let (rect, _) = ui.allocate_exact_size(detail.size(), Sense::hover());
                ui.painter().galley(rect.min, detail, t.text_3);
            });
        });
    });
    button.expect("the row always draws its button")
}

/// Mark `rect` as where a dragged item will land: an `accent_soft` wash and
/// an `accent` ring. Paint it over the target's own drawing while
/// `Response::dnd_hover_payload` reports a payload.
pub fn drop_highlight(ui: &Ui, t: &Tokens, rect: Rect) {
    let painter = ui.painter();
    painter.rect_filled(rect, t.rounding_sm(), t.accent_soft);
    painter.rect_stroke(
        rect,
        t.rounding_sm(),
        Stroke::new(1.5, t.accent),
        egui::StrokeKind::Inside,
    );
}

#[cfg(all(test, feature = "testing"))]
mod tests {
    use super::*;
    use crate::components::{
        breadcrumb, inline_notice, tree_row, TreeRowView, TREE_INDENT, TREE_ROW_HEIGHT,
    };
    use egui::pos2;
    use egui_kittest::kittest::Queryable;
    use egui_kittest::Harness;

    struct State {
        selected: usize,
        toggled: usize,
        caret: Rect,
        row: Rect,
        crumbs: Vec<Rect>,
        crumb_clicks: Vec<usize>,
        notice: Rect,
        dismissed: bool,
        card_clicks: usize,
        card: Rect,
        target: Rect,
        dropped: Option<u32>,
        restored: usize,
    }

    impl Default for State {
        fn default() -> Self {
            Self {
                selected: 0,
                toggled: 0,
                caret: Rect::NOTHING,
                row: Rect::NOTHING,
                crumbs: Vec::new(),
                crumb_clicks: Vec::new(),
                notice: Rect::NOTHING,
                dismissed: false,
                card_clicks: 0,
                card: Rect::NOTHING,
                target: Rect::NOTHING,
                dropped: None,
                restored: 0,
            }
        }
    }

    fn harness() -> Harness<'static, State> {
        let mut first = true;
        crate::testing::case_builder()
            .with_size(vec2(360.0, 400.0))
            .build_ui_state(
                move |ui: &mut Ui, state: &mut State| {
                    let t = crate::testing::test_tokens();
                    // Fonts bind from the next frame on.
                    if std::mem::take(&mut first) {
                        ui.ctx().set_fonts(crate::testing::fonts());
                        crate::theme::apply(ui.ctx(), &t);
                        return;
                    }
                    let row = tree_row(
                        ui,
                        &t,
                        "row",
                        &TreeRowView {
                            depth: 2,
                            glyph: icons::ph::FOLDER_SIMPLE,
                            label: "Power supplies",
                            expanded: Some(false),
                            selected: false,
                        },
                    );
                    state.row = row.response.rect;
                    state.caret = Rect::from_min_size(
                        pos2(
                            row.response.rect.left() + t.space_2 + TREE_INDENT * 2.0,
                            row.response.rect.top(),
                        ),
                        vec2(16.0, TREE_ROW_HEIGHT),
                    );
                    if row.toggled {
                        state.toggled += 1;
                    } else if row.response.clicked() {
                        state.selected += 1;
                    }
                    let crumbs = breadcrumb(ui, &t, "crumbs", &["Projects", "Hardware", "Power"]);
                    state.crumbs = crumbs.iter().map(|r| r.rect).collect();
                    for (index, crumb) in crumbs.iter().enumerate() {
                        if crumb.clicked() {
                            state.crumb_clicks.push(index);
                        }
                    }
                    let top = ui.cursor().top();
                    if inline_notice(
                        ui,
                        &t,
                        icons::ph::INFO,
                        "Can't move a folder inside itself.",
                        true,
                    ) {
                        state.dismissed = true;
                    }
                    state.notice = Rect::from_x_y_ranges(
                        ui.max_rect().x_range(),
                        top..=ui.min_rect().bottom(),
                    );
                    if action_row(
                        ui,
                        &t,
                        icons::ph::TRASH,
                        "Bench supply",
                        "Moved to the trash just now",
                        "Restore",
                    )
                    .clicked()
                    {
                        state.restored += 1;
                    }
                    ui.horizontal(|ui| {
                        let card = drag_source(ui, "card", 7u32, |ui| {
                            crate::components::card(ui, &t, vec2(80.0, 40.0), |_| {})
                        });
                        state.card = card.response.rect;
                        if card.inner.clicked() {
                            state.card_clicks += 1;
                        }
                        let (target, response) =
                            ui.allocate_exact_size(vec2(80.0, 40.0), Sense::hover());
                        state.target = target;
                        if let Some(value) = response.dnd_release_payload::<u32>() {
                            state.dropped = Some(*value);
                        }
                    });
                },
                State::default(),
            )
    }

    fn click(h: &mut Harness<'static, State>, at: egui::Pos2) {
        h.hover_at(at);
        h.run_steps(1);
        h.drag_at(at);
        h.run_steps(1);
        h.drop_at(at);
        h.run_steps(2);
    }

    #[test]
    fn a_draggable_card_still_clicks_and_drops_its_payload() {
        crate::testing::both(|| {
            let mut h = harness();
            h.run_steps(2);
            crate::testing::capture(
                &mut h,
                "studio/a_draggable_card_still_clicks_and_drops_its_payload-1-rest",
            );
            let card = h.state().card.center();
            click(&mut h, card);
            assert_eq!(h.state().card_clicks, 1);
            assert_eq!(h.state().dropped, None);
            let target = h.state().target.center();
            h.hover_at(card);
            h.run_steps(1);
            crate::testing::capture(
                &mut h,
                "studio/a_draggable_card_still_clicks_and_drops_its_payload-2-hover",
            );
            h.drag_at(card);
            h.run_steps(1);
            crate::testing::capture(
                &mut h,
                "studio/a_draggable_card_still_clicks_and_drops_its_payload-3-drag",
            );
            for step in 1..=6 {
                h.hover_at(card + (target - card) * (step as f32 / 6.0));
                h.run_steps(1);
            }
            h.drop_at(target);
            h.run_steps(2);
            assert_eq!(h.state().dropped, Some(7));
            assert_eq!(h.state().card_clicks, 1, "a drag is not a click");
            crate::testing::capture(
                &mut h,
                "studio/a_draggable_card_still_clicks_and_drops_its_payload",
            );
        });
    }

    #[test]
    fn the_action_row_button_clicks() {
        crate::testing::both(|| {
            let mut h = harness();
            h.run_steps(2);
            let restore = h.get_by_label("Restore").rect().center();
            click(&mut h, restore);
            assert_eq!(h.state().restored, 1);
            crate::testing::capture(&mut h, "studio/the_action_row_button_clicks");
        });
    }

    #[test]
    fn the_caret_toggles_and_the_rest_of_the_row_selects() {
        crate::testing::both(|| {
            let mut h = harness();
            h.run_steps(2);
            let caret = h.state().caret.center();
            let label = h.state().row.right_center() - vec2(40.0, 0.0);
            click(&mut h, caret);
            assert_eq!((h.state().toggled, h.state().selected), (1, 0));
            click(&mut h, label);
            assert_eq!((h.state().toggled, h.state().selected), (1, 1));
            crate::testing::capture(
                &mut h,
                "studio/the_caret_toggles_and_the_rest_of_the_row_selects",
            );
        });
    }

    #[test]
    fn breadcrumb_segments_click_separately_and_the_notice_dismisses() {
        crate::testing::both(|| {
            let mut h = harness();
            h.run_steps(2);
            assert_eq!(h.state().crumbs.len(), 3);
            let hardware = h.state().crumbs[1].center();
            click(&mut h, hardware);
            assert_eq!(h.state().crumb_clicks, vec![1]);
            // The ✕ sits at the notice's right edge, inside its margin.
            let notice = h.state().notice;
            let dismiss = pos2(
                notice.right() - crate::testing::test_tokens().space_3 - 11.0,
                notice.center().y,
            );
            click(&mut h, dismiss);
            assert!(h.state().dismissed);
            crate::testing::capture(
                &mut h,
                "studio/breadcrumb_segments_click_separately_and_the_notice_dismisses",
            );
        });
    }
}
