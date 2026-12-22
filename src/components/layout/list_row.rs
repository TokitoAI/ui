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
/// centres the widget, both produce floating, centred labels that read as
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
    let (icon, job) = split_leading_icon(job);
    let galley = ui.fonts_mut(|f| f.layout_job(job));
    let icon = icon.map(|job| ui.fonts_mut(|f| f.layout_job(job)));
    let content_h = icon
        .as_ref()
        .map_or(galley.size().y, |i| galley.size().y.max(i.size().y));
    let height = (content_h + t.spacing.s2).max(t.spacing.s6);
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
        t.colors.row_hover.gamma_multiply(hv)
    };
    if bg.a() > 0 {
        ui.painter().rect_filled(rect, t.radius.rounding_sm(), bg);
    }
    let ink = if enabled {
        t.colors.foreground
    } else {
        t.colors.disabled_foreground
    };
    let rtl = crate::theme::is_rtl(ui.ctx());
    let start = if rtl {
        rect.right() - t.spacing.s2_5
    } else {
        rect.left() + t.spacing.s2_5
    };
    let place = |from: f32, width: f32| if rtl { from - width } else { from };
    let mut cursor = start;
    if let Some(icon) = icon {
        let pos = pos2(
            place(cursor, icon.size().x),
            rect.center().y - icon.size().y / 2.0,
        );
        let advance = icon.size().x + t.spacing.s2;
        ui.painter().galley(pos, icon, ink);
        cursor += if rtl { -advance } else { advance };
    }
    let pos = pos2(
        place(cursor, galley.size().x),
        rect.center().y - galley.size().y / 2.0,
    );
    ui.painter().galley(pos, galley, ink);
    if enabled && response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response
}

/// A list row that is not a control: the same geometry as [`list_row`], with
/// no hover fill, no focus stop, no pointing cursor and no click.
///
/// Use it for a list item that leads nowhere, next to [`list_row`] items, so
/// both line up. The text wraps to the row's width and the row grows with it.
/// Build `job` with [`icons::icon_text`](crate::icons::icon_text).
///
/// # Accessibility
///
/// The row is a `Role::Label` named by the plain text of `job`.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// let job = tokito_ui::icons::icon_text(
///     tokito_ui::icons::ph::WARNING,
///     t.sizes.icon_base,
///     "Nothing to open here",
///     t.typography.label,
///     t.colors.foreground,
/// );
/// let _ = tokito_ui::components::list_row_static(ui, &t, job);
/// # });
/// ```
pub fn list_row_static(ui: &mut Ui, t: &Tokens, job: egui::text::LayoutJob) -> Response {
    let enabled = ui.is_enabled();
    let label_text = crate::a11y::name(&job.text);
    let (icon, mut job) = split_leading_icon(job);
    let icon = icon.map(|job| ui.fonts_mut(|f| f.layout_job(job)));
    let icon_advance = icon.as_ref().map_or(0.0, |i| i.size().x + t.spacing.s2);
    let width = ui.available_width() - 2.0 * t.spacing.s2_5 - icon_advance;
    job.wrap.max_width = width.max(0.0);
    let galley = ui.fonts_mut(|f| f.layout_job(job));
    let content_h = icon
        .as_ref()
        .map_or(galley.size().y, |i| galley.size().y.max(i.size().y));
    let height = (content_h + t.spacing.s2).max(t.spacing.s6);
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    response
        .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, enabled, label_text.clone()));
    let ink = if enabled {
        t.colors.foreground
    } else {
        t.colors.disabled_foreground
    };
    let rtl = crate::theme::is_rtl(ui.ctx());
    let start = if rtl {
        rect.right() - t.spacing.s2_5
    } else {
        rect.left() + t.spacing.s2_5
    };
    let place = |from: f32, width: f32| if rtl { from - width } else { from };
    let top = rect.top() + t.spacing.s2 / 2.0;
    let mut cursor = start;
    if let Some(icon) = icon {
        let first_row_h = galley
            .rows
            .first()
            .map_or(galley.size().y, |r| r.rect().height());
        let pos = pos2(
            place(cursor, icon.size().x),
            top + (first_row_h - icon.size().y) / 2.0,
        );
        let advance = icon.size().x + t.spacing.s2;
        ui.painter().galley(pos, icon, ink);
        cursor += if rtl { -advance } else { advance };
    }
    let pos = pos2(place(cursor, galley.size().x), top);
    ui.painter().galley(pos, galley, ink);
    response
}

/// Splits the icon that [`icons::icon_text`](crate::icons::icon_text) puts first off `job`, so the
/// row can place it at the start edge in either direction. The text left behind starts flush.
fn split_leading_icon(
    job: egui::text::LayoutJob,
) -> (Option<egui::text::LayoutJob>, egui::text::LayoutJob) {
    use egui::text::{ByteIndex, LayoutSection};
    let leads_with_icon = job.sections.len() > 1
        && job.sections[0].format.font_id.family == crate::icons::font(0.0).family;
    if !leads_with_icon {
        return (None, job);
    }
    let cut = job.sections[0].byte_range.end.0;
    let mut icon = egui::text::LayoutJob {
        text: job.text[..cut].to_owned(),
        ..Default::default()
    };
    icon.sections.push(LayoutSection::new(
        ByteIndex(0)..ByteIndex(cut),
        job.sections[0].format.clone(),
    ));
    let mut rest = egui::text::LayoutJob {
        text: job.text[cut..].to_owned(),
        ..job
    };
    rest.sections = rest
        .sections
        .drain(1..)
        .map(|section| LayoutSection {
            byte_range: ByteIndex(section.byte_range.start.0 - cut)
                ..ByteIndex(section.byte_range.end.0 - cut),
            ..section
        })
        .collect();
    if let Some(first) = rest.sections.first_mut() {
        first.leading_space = 0.0;
    }
    (Some(icon), rest)
}
