//! [`segmented`]: a row of mutually exclusive options.
//!
//! Use it for a small view or mode switch (two to five short labels) where all
//! options should stay visible. For a longer list use
//! [`native_select`](fn@crate::components::native_select).
use crate::tokens::Tokens;
use egui::{pos2, vec2, Rect, Response, Sense, Stroke, TextStyle, Ui, UiBuilder, Vec2};

/// A horizontal segmented control, a row of mutually-exclusive options.
///
/// `*selected` is the index of the active segment; clicking a segment sets it.
/// Segments split `width` evenly. Returns the row [`Response`]; `.changed()`
/// fires on a new selection. The control is disabled when the surrounding UI
/// is; there is no per-segment disabling.
///
/// # Keyboard
///
/// The row is one Tab stop, on the selected segment. Left and Right (swapped in
/// a right-to-left theme) move focus to the neighbouring segment and select
/// it, wrapping at the ends. Home, End, PageUp and PageDown jump, and typing
/// the start of a label selects the next segment that matches. Space or Enter
/// selects the focused segment.
///
/// # Accessibility
///
/// The row is a `RadioGroup` named by `label`. Each segment is a `RadioButton`
/// named by its text and reports whether it is selected.
///
/// ```
/// # use tokito_ui::{components::*, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// let mut view = 0;
/// segmented(
///     ui,
///     &t,
///     "View",
///     &["Front", "Back"],
///     &mut view,
///     t.sizes.menu_min_width,
/// );
/// # });
/// ```
pub fn segmented(
    ui: &mut Ui,
    t: &Tokens,
    label: &str,
    options: &[&str],
    selected: &mut usize,
    width: f32,
) -> Response {
    let enabled = ui.is_enabled();
    let n = options.len().max(1);
    let min = crate::focus::target(t, Vec2::ZERO);
    let (rect, mut response) = ui.allocate_exact_size(
        vec2(width.max(n as f32 * min.x), t.sizes.control_md.max(min.y)),
        Sense::hover(),
    );
    crate::a11y::describe(&response, egui::Role::RadioGroup, label);
    let opacity = if enabled { 1.0 } else { t.opacity.disabled };
    ui.painter().rect(
        rect,
        t.radius.rounding_sm(),
        t.colors.card.gamma_multiply(opacity),
        Stroke::new(t.sizes.stroke, t.colors.border.gamma_multiply(opacity)),
        egui::StrokeKind::Inside,
    );
    let segment = rect.width() / n as f32;
    let rtl = crate::theme::is_rtl(ui.ctx());
    let group = response.id;
    let focused = ui.memory(|m| m.focused());
    let current = options
        .iter()
        .enumerate()
        .position(|(i, _)| Some(group.with(i)) == focused);
    if let Some(i) = current.filter(|_| enabled) {
        if let Some(next) = crate::keyboard::Roving::new(crate::keyboard::Axis::Horizontal)
            .navigate_labels(ui.ctx(), group, options, i)
        {
            ui.memory_mut(|m| m.request_focus(group.with(next)));
            if next != *selected {
                *selected = next;
                response.mark_changed();
            }
        }
    }
    let child = ui.new_child(crate::a11y::parent(UiBuilder::new().max_rect(rect), group));
    for (i, label) in options.iter().enumerate() {
        let pos = if rtl { n - 1 - i } else { i };
        let seg = Rect::from_min_size(
            pos2(rect.left() + segment * pos as f32, rect.top()),
            vec2(segment, rect.height()),
        );
        let id = group.with(i);
        // Only the selected segment is a Tab stop. The others take clicks without being focusable,
        // so Tab never hands focus to them: asking egui to ignore focus afterwards drops it.
        let sense = match (enabled, i == (*selected).min(n - 1)) {
            (false, _) => Sense::hover(),
            (true, true) => Sense::click(),
            (true, false) => Sense::CLICK,
        };
        let r = child.interact(seg, id, sense);
        if enabled && r.clicked() && i != *selected {
            *selected = i;
            response.mark_changed();
        }
        let active = i == *selected;
        crate::a11y::radio(&r, label, active);
        let fill = if active {
            t.colors.primary.gamma_multiply(opacity)
        } else {
            t.colors
                .card_hover
                .gamma_multiply(crate::motion::hover(ui, id, enabled && r.hovered()))
        };
        ui.painter().rect_filled(
            seg.shrink(t.sizes.stroke + t.spacing.half),
            t.radius.rounding_sm(),
            fill,
        );
        let ink = if !enabled {
            t.colors.disabled_foreground
        } else if active {
            t.colors.primary_foreground
        } else {
            t.colors.subtle_foreground
        };
        ui.painter_at(seg).text(
            seg.center(),
            egui::Align2::CENTER_CENTER,
            *label,
            TextStyle::Button.resolve(ui.style()),
            ink,
        );
        crate::focus::ring_at(ui, &r, seg.shrink(t.sizes.ring_offset + t.sizes.ring_width));
    }
    response
}
