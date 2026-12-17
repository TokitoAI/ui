//! A full-width clickable row for menus and lists.
//!
//! [`list_row`] paints one row from a text layout, with a hover and selected
//! fill. Reach for it to build a simple list or menu by hand when egui's own
//! selectable label would centre its text. For a row with a description or
//! trailing actions use an [`Item`](crate::components::Item).

use crate::tokens::Tokens;
use egui::{pos2, vec2, Color32, Response, Sense, Ui};

/// A full-width, inline-start-aligned, hover-highlighted clickable list row.
///
/// `egui`'s `SelectableLabel` / `Button` centre their text and `add_sized`
/// centres the widget — both produce floating, centred labels that read as
/// broken in a menu or list. This paints the row manually: a background fill
/// on hover / selection and the `job` galley pinned to the inline-start edge.
/// Build `job` with [`icons::icon_text`](crate::icons::icon_text).
///
/// The row fills the available width. `selected` paints the `primary_soft` fill.
///
/// # Keyboard
///
/// An enabled row is a Tab stop with a focus ring, and Enter or Space counts as a
/// click on the returned response.
///
/// # Accessibility
///
/// The row is a `Role::Button` named by the plain text of `job`, and reports
/// whether it is selected. A disabled row is reported disabled.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// let job = tokito_ui::icons::icon_text(
///     tokito_ui::icons::ph::FOLDER,
///     t.sizes.icon_base,
///     "Default",
///     t.typography.label,
///     t.colors.foreground,
/// );
/// let resp = tokito_ui::components::list_row(ui, &t, job, true);
/// let _ = resp.clicked();
/// # });
/// ```
pub fn list_row(ui: &mut Ui, t: &Tokens, job: egui::text::LayoutJob, selected: bool) -> Response {
    let enabled = ui.is_enabled();
    let label_text = crate::a11y::name(&job.text);
    let galley = ui.fonts_mut(|f| f.layout_job(job));
    let height = (galley.size().y + t.spacing.s2).max(t.spacing.s6);
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(
        crate::focus::target(t, vec2(ui.available_width(), height)),
        sense,
    );
    crate::focus::ring(ui, &response);
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::Role::Button, enabled, selected, label_text.clone())
    });
    if !enabled {
        crate::a11y::disabled(&response);
    }
    let pressed = enabled && response.is_pointer_button_down_on();
    let hv = if enabled {
        crate::motion::hover(ui, response.id, response.hovered())
    } else {
        0.0
    };
    let bg = if !enabled {
        if selected {
            t.colors.primary_soft.gamma_multiply(t.opacity.disabled)
        } else {
            Color32::TRANSPARENT
        }
    } else if selected {
        t.colors.primary_soft
    } else if pressed {
        t.colors.row_selected
    } else {
        t.colors.card_hover.gamma_multiply(hv)
    };
    if bg.a() > 0 {
        ui.painter().rect_filled(rect, t.radius.rounding_sm(), bg);
    }
    let ink = if enabled {
        t.colors.foreground
    } else {
        t.colors.disabled_foreground
    };
    let x = if crate::theme::is_rtl(ui.ctx()) {
        rect.right() - t.spacing.s2_5 - galley.size().x
    } else {
        rect.left() + t.spacing.s2_5
    };
    let pos = pos2(x, rect.center().y - galley.size().y / 2.0);
    ui.painter().galley(pos, galley, ink);
    if enabled && response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response
}
