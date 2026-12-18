//! The sections of the page, top to bottom. Each is a full-width band holding a centred container.
use egui::{vec2, Align, Id, Layout, Rect, Shape, Ui, UiBuilder};
use tokito_ui::lerp_color;

use crate::layout::Cx;

pub mod accessibility;
pub mod blocks;
pub mod compare;
pub mod components;
pub mod cta;
pub mod faq;
pub mod footer;
pub mod header;
pub mod hero;
pub mod install;
pub mod stats;
pub mod testing;
pub mod theming;
pub mod why;

/// The id under which the app leaves the section it wants in view.
pub fn scroll_target_id() -> Id {
    Id::unique("tokito-ui-site-scroll-target")
}

/// How a band is painted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    /// The page colour.
    Page,
    /// A little lighter than the page, to set a section apart.
    Raised,
}

/// Draws one section: a full-width band with a hairline on top and the container inside. `under` gives
/// shapes to paint behind the content, from the band's rectangle. Returns the band's rectangle.
pub fn band(
    ui: &mut Ui,
    cx: &Cx,
    id: &'static str,
    tone: Tone,
    under: Option<&dyn Fn(Rect) -> Shape>,
    add: impl FnOnce(&mut Ui),
) -> Rect {
    let t = cx.t;
    let full = ui.available_width();
    let origin = ui.cursor().min;
    let room = Rect::from_min_size(origin, vec2(full, f32::INFINITY));
    // The band draws in a child of its own and the page only counts its width as `full`: a demo that is
    // too wide is clipped here and cannot widen the bands below it.
    let mut band_ui = ui.new_child(UiBuilder::new().id_salt(("section", id)).max_rect(room));
    band_ui.set_clip_rect(ui.clip_rect().intersect(room));
    let (background, decoration) = {
        let ui = &mut band_ui;
        ui.set_width(full);
        ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
        let background = ui.painter().add(Shape::Noop);
        let decoration = ui.painter().add(Shape::Noop);
        ui.add_space(cx.l.pad);
        let width = cx.l.width.min(full - 2.0 * cx.l.gutter).max(1.0);
        let inner_origin = ui.cursor().min + vec2((full - width) / 2.0, 0.0);
        let inner = Rect::from_min_size(inner_origin, vec2(width, f32::INFINITY));
        ui.scope_builder(
            UiBuilder::new()
                .max_rect(inner)
                .layout(Layout::top_down(Align::Min)),
            |ui| {
                ui.set_width(width);
                ui.spacing_mut().item_spacing = vec2(t.spacing.s2, t.spacing.s2);
                add(ui);
            },
        );
        ui.add_space(cx.l.pad);
        (background, decoration)
    };
    let rect = Rect::from_min_size(origin, vec2(full, band_ui.min_rect().height()));
    ui.advance_cursor_after_rect(rect);
    let fill = match tone {
        Tone::Page => t.colors.background,
        Tone::Raised => lerp_color(t.colors.background, t.colors.card, 0.5),
    };
    let painter = ui.painter();
    painter.set(background, Shape::rect_filled(rect, 0.0, fill));
    if id != "top" {
        painter.add(Shape::line_segment(
            [rect.left_top(), rect.right_top()],
            (t.sizes.stroke, t.colors.border),
        ));
    }
    if let Some(under) = under {
        painter.set(decoration, under(rect));
    }
    let wanted = ui.data(|d| d.get_temp::<String>(scroll_target_id()));
    if wanted.as_deref() == Some(id) {
        ui.scroll_to_rect(rect, Some(Align::Min));
        ui.data_mut(|d| d.remove_temp::<String>(scroll_target_id()));
    }
    rect
}

/// Limits `ui` to at most `width` points, and never to more than the room it has.
pub fn cap(ui: &mut Ui, width: f32) {
    ui.set_max_width(width.min(ui.available_width()));
}

/// Draws `add` in the room that is left and clips what does not fit. Only that room counts for what is
/// drawn after it, so one wide widget cannot widen everything below it.
pub fn contained<R>(ui: &mut Ui, add: impl FnOnce(&mut Ui) -> R) -> R {
    let room = Rect::from_min_size(ui.cursor().min, vec2(ui.available_width(), f32::INFINITY));
    let mut child = ui.new_child(
        UiBuilder::new()
            .max_rect(room)
            .layout(Layout::top_down(Align::Min)),
    );
    child.set_clip_rect(ui.clip_rect().intersect(room));
    let out = add(&mut child);
    ui.advance_cursor_after_rect(Rect::from_min_size(
        room.min,
        vec2(room.width(), child.min_rect().height()),
    ));
    out
}

/// Lays out `widths` side by side, `gap` apart, each a column that starts at the top.
pub fn columns(ui: &mut Ui, gap: f32, widths: &[f32], mut add: impl FnMut(usize, &mut Ui)) {
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        for (i, width) in widths.iter().enumerate() {
            let height = ui.available_height();
            ui.allocate_ui_with_layout(vec2(*width, height), Layout::top_down(Align::Min), |ui| {
                ui.set_width(*width);
                add(i, ui);
            });
        }
    });
}

/// A row of items, centred in the width. It measures itself and settles in a second frame.
pub fn centered_row(ui: &mut Ui, key: &str, add: impl FnOnce(&mut Ui)) {
    let id = ui.scope_id().with(("centered-row", key));
    let width = ui.data(|d| d.get_temp::<f32>(id)).unwrap_or(0.0);
    let pad = ((ui.available_width() - width) / 2.0).max(0.0);
    let response = ui.horizontal(|ui| {
        ui.add_space(pad);
        add(ui);
    });
    let used = response.response.rect.width() - pad;
    if (used - width).abs() > 0.5 {
        ui.data_mut(|d| d.insert_temp(id, used));
        ui.ctx().request_repaint();
    }
}

/// A column at most `width` wide, centred in the space. Its children are centred too.
pub fn narrow<R>(ui: &mut Ui, width: f32, add: impl FnOnce(&mut Ui) -> R) -> R {
    let width = width.min(ui.available_width());
    let origin = ui.cursor().min + vec2((ui.available_width() - width) / 2.0, 0.0);
    let rect = Rect::from_min_size(origin, vec2(width, f32::INFINITY));
    ui.scope_builder(
        UiBuilder::new()
            .max_rect(rect)
            .layout(Layout::top_down(Align::Center)),
        |ui| {
            ui.set_width(width);
            add(ui)
        },
    )
    .inner
}

/// A button that copies `text` and says so for two seconds.
pub fn copy_button(ui: &mut Ui, cx: &Cx, id: &str, text: &str) {
    use tokito_ui::{components as c, icons::ph};
    let key = ui.scope_id().with(("copied", id));
    let now = ui.input(|i| i.time);
    let at = ui.data(|d| d.get_temp::<f64>(key));
    let copied = at.is_some_and(|at| now - at < 2.0);
    let (glyph, name) = if copied {
        (ph::CHECK, "Copied")
    } else {
        (ph::COPY, "Copy")
    };
    let response = c::Button::icon(glyph)
        .variant(c::ActionVariant::Ghost)
        .size(c::ActionSize::Icon)
        .name(name)
        .show(ui, cx.t);
    if response.clicked() {
        ui.ctx().copy_text(text.to_owned());
        ui.data_mut(|d| d.insert_temp(key, now));
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_secs(2));
    }
}
