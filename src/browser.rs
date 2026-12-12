//! File-browser pieces: a nested [`tree_row`], a [`breadcrumb`] trail, the
//! [`drop_highlight`] that marks where a drag will land, and a calm
//! [`inline_notice`]. Re-exported from [`crate::components`].
//!
//! Drag and drop itself is egui's (`Ui::dnd_drag_source`,
//! `Response::dnd_hover_payload`); these primitives only draw the rows and
//! the feedback, so every browser in the app looks the same.

use crate::components::hover_t;
use crate::icons;
use crate::lerp_color;
use crate::tokens::Tokens;
use egui::{pos2, vec2, Align2, Rect, Response, Sense, Stroke, TextStyle, Ui};
use std::hash::Hash;

/// Height of one [`tree_row`].
pub const TREE_ROW_HEIGHT: f32 = 30.0;
/// Indent per nesting level of a [`tree_row`].
pub const TREE_INDENT: f32 = 14.0;
/// Deepest level a [`tree_row`] still indents; deeper rows line up with it,
/// so a deep tree never pushes its labels out of a narrow sidebar.
const MAX_INDENT_LEVELS: usize = 8;

/// What one [`tree_row`] shows.
#[derive(Clone, Copy, Debug)]
pub struct TreeRowView<'a> {
    /// 0 for a top-level row.
    pub depth: usize,
    pub glyph: &'a str,
    pub label: &'a str,
    /// `Some(open)` draws a disclosure caret; `None` (a leaf) leaves its
    /// space empty so labels stay aligned.
    pub expanded: Option<bool>,
    pub selected: bool,
}

/// A [`tree_row`]'s clicks: the row itself, and the caret apart from it.
pub struct TreeRowResponse {
    pub response: Response,
    /// The caret was clicked: open or close the row, don't select it.
    pub toggled: bool,
}

/// One row of a nested tree (a sidebar of folders): indent, caret, glyph and
/// an elided label. Hover eases in `card_hover`; selected uses
/// `accent_soft`, like [`crate::components::list_row`].
pub fn tree_row(
    ui: &mut Ui,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    view: &TreeRowView<'_>,
) -> TreeRowResponse {
    let id = ui.make_persistent_id(id_source);
    let (rect, _) =
        ui.allocate_exact_size(vec2(ui.available_width(), TREE_ROW_HEIGHT), Sense::hover());
    let response = ui.interact(rect, id, Sense::click());
    let indent = t.space_2 + TREE_INDENT * view.depth.min(MAX_INDENT_LEVELS) as f32;
    let caret_rect = Rect::from_min_size(
        pos2(rect.left() + indent, rect.top()),
        vec2(16.0, rect.height()),
    );
    // Registered after the row, so it wins the click where they overlap.
    let caret = view
        .expanded
        .map(|_| ui.interact(caret_rect, id.with("caret"), Sense::click()));
    let hv = hover_t(ui, id, response.hovered());
    let bg = if view.selected {
        t.accent_soft
    } else {
        t.card_hover.gamma_multiply(hv)
    };
    let painter = ui.painter_at(rect);
    if bg.a() > 0 {
        painter.rect_filled(rect, t.rounding_sm(), bg);
    }
    if let (Some(open), Some(caret)) = (view.expanded, &caret) {
        let ink = lerp_color(t.text_3, t.text, hover_t(ui, caret.id, caret.hovered()));
        painter.text(
            caret_rect.center(),
            Align2::CENTER_CENTER,
            if open {
                icons::ph::CARET_DOWN
            } else {
                icons::ph::CARET_RIGHT
            },
            icons::font(11.0),
            ink,
        );
    }
    let ink = if view.selected {
        t.text
    } else {
        lerp_color(t.text_2, t.text, hv)
    };
    let glyph_x = caret_rect.right() + 2.0;
    painter.text(
        pos2(glyph_x + 7.0, rect.center().y),
        Align2::CENTER_CENTER,
        view.glyph,
        icons::font(14.0),
        ink,
    );
    let label_x = glyph_x + 14.0 + t.space_2;
    let galley = crate::components::elided(
        ui,
        view.label,
        TextStyle::Body.resolve(ui.style()),
        ink,
        rect.right() - t.space_2 - label_x,
    );
    painter.galley(
        pos2(label_x, rect.center().y - galley.size().y / 2.0),
        galley,
        ink,
    );
    let toggled = caret.as_ref().is_some_and(Response::clicked);
    if toggled || response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    TreeRowResponse {
        response: response.on_hover_text(view.label),
        toggled,
    }
}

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
    let id = egui::Id::new(id_source);
    let last: Option<Rect> = ui.ctx().data(|d| d.get_temp(id));
    if let Some(rect) = last {
        ui.interact(rect, id, Sense::drag());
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
    let layer = egui::LayerId::new(egui::Order::Tooltip, id);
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
        ui.set_min_height(44.0);
        let (chip, _) = ui.allocate_exact_size(vec2(32.0, 32.0), Sense::hover());
        let painter = ui.painter();
        painter.rect_filled(chip, t.rounding_sm(), t.bg);
        painter.rect_stroke(
            chip,
            t.rounding_sm(),
            Stroke::new(1.0, t.border),
            egui::StrokeKind::Inside,
        );
        painter.text(
            chip.center(),
            Align2::CENTER_CENTER,
            glyph,
            icons::font(16.0),
            t.text_2,
        );
        ui.add_space(t.space_3);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            button = Some(crate::components::text_button(
                ui,
                t,
                crate::components::ButtonKind::Secondary,
                action,
                30.0,
            ));
            ui.add_space(t.space_3);
            ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                ui.add_space(4.0);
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

/// A trail like "Projects › Hardware › Power". Every segment but the last is
/// a link back up; the last is where you are. Returns one [`Response`] per
/// segment, in order, so each can also take a drop.
pub fn breadcrumb(
    ui: &mut Ui,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    segments: &[&str],
) -> Vec<Response> {
    let id = ui.make_persistent_id(id_source);
    let font = TextStyle::Body.resolve(ui.style());
    let mut responses = Vec::with_capacity(segments.len());
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = t.space_1;
        for (index, segment) in segments.iter().enumerate() {
            let last = index + 1 == segments.len();
            if index > 0 {
                ui.label(icons::icon(icons::ph::CARET_RIGHT, 11.0, t.text_3));
            }
            // A long name never pushes the trail off: each segment gets at
            // most a share of the row.
            let room = (ui.available_width() / (segments.len() - index) as f32).max(40.0);
            let galley = crate::components::elided(ui, segment, font.clone(), t.text, room);
            let pad = vec2(t.space_1, 2.0);
            let (rect, _) = ui.allocate_exact_size(galley.size() + pad * 2.0, Sense::hover());
            let response = ui.interact(rect, id.with(index), Sense::click());
            let hv = if last {
                0.0
            } else {
                hover_t(ui, response.id, response.hovered())
            };
            if hv > 0.0 {
                ui.painter()
                    .rect_filled(rect, t.rounding_xs(), t.card_hover.gamma_multiply(hv));
            }
            let ink = if last {
                t.text
            } else {
                lerp_color(t.text_2, t.text, hv)
            };
            ui.painter().galley(rect.min + pad, galley, ink);
            if !last && response.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            responses.push(response.on_hover_text(*segment));
        }
    });
    responses
}

/// One calm line about something that didn't happen, such as "Can't move a
/// folder inside itself.": a glyph and `text_2` copy on a quiet `card` fill,
/// never red. With `dismissible`, a ✕ closes it: returns true when clicked.
pub fn inline_notice(ui: &mut Ui, t: &Tokens, glyph: &str, text: &str, dismissible: bool) -> bool {
    let mut dismissed = false;
    egui::Frame::new()
        .fill(t.card)
        .stroke(Stroke::new(1.0, t.border_soft))
        .corner_radius(t.rounding_sm())
        .inner_margin(egui::Margin::symmetric(t.space_3 as i8, t.space_2 as i8))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = t.space_2;
                ui.label(icons::icon(glyph, 14.0, t.text_3));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if dismissible {
                        dismissed =
                            crate::components::icon_button(ui, t, icons::ph::X, 22.0, t.text_3)
                                .on_hover_text("Dismiss")
                                .clicked();
                    }
                    ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(text)
                                    .text_style(TextStyle::Small)
                                    .color(t.text_2),
                            )
                            .wrap(),
                        );
                    });
                });
            });
        });
    dismissed
}

#[cfg(test)]
mod tests {
    use super::*;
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
        Harness::builder()
            .with_size(vec2(360.0, 400.0))
            .build_ui_state(
                move |ui: &mut Ui, state: &mut State| {
                    let t = Tokens::dark();
                    // Fonts bind from the next frame on.
                    if std::mem::take(&mut first) {
                        let mut fonts = egui::FontDefinitions::default();
                        crate::theme::add_phosphor(&mut fonts);
                        ui.ctx().set_fonts(fonts);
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
        let mut h = harness();
        h.run_steps(2);
        let card = h.state().card.center();
        click(&mut h, card);
        assert_eq!(h.state().card_clicks, 1);
        assert_eq!(h.state().dropped, None);
        let target = h.state().target.center();
        h.hover_at(card);
        h.run_steps(1);
        h.drag_at(card);
        h.run_steps(1);
        for step in 1..=6 {
            h.hover_at(card + (target - card) * (step as f32 / 6.0));
            h.run_steps(1);
        }
        h.drop_at(target);
        h.run_steps(2);
        assert_eq!(h.state().dropped, Some(7));
        assert_eq!(h.state().card_clicks, 1, "a drag is not a click");
    }

    #[test]
    fn the_action_row_button_clicks() {
        let mut h = harness();
        h.run_steps(2);
        let restore = h.get_by_label("Restore").rect().center();
        click(&mut h, restore);
        assert_eq!(h.state().restored, 1);
    }

    #[test]
    fn the_caret_toggles_and_the_rest_of_the_row_selects() {
        let mut h = harness();
        h.run_steps(2);
        let caret = h.state().caret.center();
        let label = h.state().row.right_center() - vec2(40.0, 0.0);
        click(&mut h, caret);
        assert_eq!((h.state().toggled, h.state().selected), (1, 0));
        click(&mut h, label);
        assert_eq!((h.state().toggled, h.state().selected), (1, 1));
    }

    #[test]
    fn breadcrumb_segments_click_separately_and_the_notice_dismisses() {
        let mut h = harness();
        h.run_steps(2);
        assert_eq!(h.state().crumbs.len(), 3);
        let hardware = h.state().crumbs[1].center();
        click(&mut h, hardware);
        assert_eq!(h.state().crumb_clicks, vec![1]);
        // The ✕ sits at the notice's right edge, inside its margin.
        let notice = h.state().notice;
        let dismiss = pos2(
            notice.right() - Tokens::dark().space_3 - 11.0,
            notice.center().y,
        );
        click(&mut h, dismiss);
        assert!(h.state().dismissed);
    }
}
