use crate::tokens::Tokens;
use egui::{pos2, vec2, Response, Sense, Ui};

/// A full-width, **left-aligned**, hover-highlighted clickable list row.
///
/// `egui`'s `SelectableLabel` / `Button` centre their text and `add_sized`
/// centres the widget — both produce floating, centred labels that read as
/// broken in a menu or list. This paints the row manually: a background fill
/// on hover / selection and the `job` galley pinned to the left edge. Build
/// `job` with [`icons::icon_text`](crate::icons::icon_text).
pub fn list_row(ui: &mut Ui, t: &Tokens, job: egui::text::LayoutJob, selected: bool) -> Response {
    let height = t.spacing.s6;
    let (rect, response) = ui.allocate_exact_size(
        crate::focus::target(t, vec2(ui.available_width(), height)),
        Sense::click(),
    );
    crate::focus::ring(ui, &response);
    response.widget_info(|| {
        egui::WidgetInfo::selected(
            egui::Role::Button,
            ui.is_enabled(),
            selected,
            crate::a11y::name(&job.text),
        )
    });
    let hv = crate::motion::hover(ui, response.id, response.hovered());
    let bg = if selected {
        t.colors.primary_soft
    } else {
        t.colors.card_hover.gamma_multiply(hv)
    };
    if bg.a() > 0 {
        ui.painter().rect_filled(rect, t.radius.rounding_sm(), bg);
    }
    let galley = ui.fonts_mut(|f| f.layout_job(job));
    let pos = pos2(
        rect.left() + t.spacing.s2_5,
        rect.center().y - galley.size().y / 2.0,
    );
    ui.painter().galley(pos, galley, t.colors.foreground);
    response
}
