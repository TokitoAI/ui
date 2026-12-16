use crate::lerp_color;
use crate::tokens::Tokens;
use egui::{Align, Layout, Response, Sense, Stroke, Ui, UiBuilder, Vec2};

/// An animated, clickable card of fixed `size`. Give each card an accessible
/// `label` that identifies its destination.
///
/// On hover it eases fill `card` → `card_hover` and border `border` →
/// `border_strong`. `add_contents` runs inside the card with a uniform `spacing.s4`
/// inner margin, clipped to the card bounds.
///
/// Returns the card's [`Response`]. If `add_contents` adds its own interactive
/// widgets (a kebab menu, say), egui resolves the click to the top-most
/// widget — but the card response may still report `clicked()`; check the
/// inner widget's response first when both can fire.
pub fn card(
    ui: &mut Ui,
    t: &Tokens,
    label: &str,
    size: Vec2,
    add_contents: impl FnOnce(&mut Ui),
) -> Response {
    let (rect, response) = ui.allocate_exact_size(crate::focus::target(t, size), Sense::click());
    crate::focus::ring(ui, &response);
    crate::a11y::describe(&response, egui::Role::Button, label);
    let hv = crate::motion::hover(ui, response.id, response.hovered());

    let fill = lerp_color(t.colors.card, t.colors.card_hover, hv);
    let border = lerp_color(t.colors.border, t.colors.border_strong, hv);
    let painter = ui.painter();
    painter.rect_filled(rect, t.radius.rounding_md(), fill);
    painter.rect_stroke(
        rect.shrink(t.sizes.stroke * 0.5),
        t.radius.rounding_md(),
        Stroke::new(t.sizes.stroke, border),
        egui::StrokeKind::Outside,
    );

    let mut content = ui.new_child(
        UiBuilder::new()
            .max_rect(rect.shrink(t.spacing.s4))
            .layout(Layout::top_down(Align::Min)),
    );
    content.set_clip_rect(rect.intersect(ui.clip_rect()));
    // Card captions are navigation labels, not selectable document text.
    // Selectable egui labels otherwise take the click from this card.
    // Real child buttons/menus retain their own independent click targets.
    content.style_mut().interaction.selectable_labels = false;
    add_contents(&mut content);
    response
}

/// A bordered, rounded card with **no** inner padding, clipping its
/// children to the rounded rect — for full-bleed content (a caption strip +
/// a nested unframed [`data_table`](crate::components::data_table)). Padded content belongs in
/// [`content_card`].
pub fn flush_card<R>(ui: &mut Ui, t: &Tokens, add_contents: impl FnOnce(&mut Ui) -> R) -> R {
    egui::Frame::new()
        .fill(t.colors.popover)
        .corner_radius(t.radius.rounding_md())
        .stroke(Stroke::new(t.sizes.stroke, t.colors.border))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 0.0;
            add_contents(ui)
        })
        .inner
}

/// A bordered, padded panel for grouping content — the typical "section in a
/// settings page" or "block in a side panel" container.
///
/// Unlike [`card`], `content_card` is **not** click-able and **not** fixed
/// size: it grows to fit `add_contents`. Width is whatever the parent layout
/// gives it. Padding is `space_4` on all sides.
pub fn content_card(ui: &mut Ui, t: &Tokens, add_contents: impl FnOnce(&mut Ui)) {
    egui::Frame::new()
        .fill(t.colors.card)
        .corner_radius(t.radius.rounding_md())
        .inner_margin(egui::Margin::same((t.spacing.s4) as i8))
        .stroke(Stroke::new(t.sizes.stroke, t.colors.border))
        .show(ui, |ui| {
            add_contents(ui);
        });
}
