//! A full-width clickable row for menus and lists.
//!
//! [`list_row`] paints one row from a text layout, with a hover and selected
//! fill. Reach for it to build a simple list or menu by hand when egui's own
//! selectable label would centre its text. For a row with a description or
//! trailing actions use an [`Item`](crate::components::Item).

use crate::tokens::Tokens;
use egui::{pos2, vec2, Color32, Response, Sense, Ui};
use std::sync::Arc;

/// A full-width, inline-start-aligned, hover-highlighted clickable list row.
///
/// `egui`'s `SelectableLabel` / `Button` centre their text and `add_sized`
/// centres the widget, both produce floating, centred labels that read as
/// broken in a menu or list. This paints the row manually: a background fill
/// on hover / selection and the `job` galley pinned to the inline-start edge.
/// Build `job` with [`icons::icon_text`](crate::icons::icon_text).
///
/// The row fills the available width. The text wraps to the row's width and the row grows with
/// it. `selected` paints the `primary_soft` fill.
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
    let (icon, galley, content_h) = measure_row(ui, t, job);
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
    paint_row_content(ui, t, rect, icon, galley, ink);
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
/// Reported as `Role::Label`; assistive technology reads its plain text as the label's value, as it does for egui's own `Label`.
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
    let (icon, galley, content_h) = measure_row(ui, t, job);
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
    paint_row_content(ui, t, rect, icon, galley, ink);
    response
}

/// How far [list_row_detail] text sits from the row's left edge: the row's inset, its icon and
/// the gap after it. Indent anything else that belongs under a row's text by this much.
pub fn list_row_detail_indent(t: &Tokens) -> f32 {
    t.spacing.s2_5 + t.sizes.icon_base + t.spacing.s2
}

/// The explanation under a list row, aligned with the row's text.
///
/// It is muted detail text whose left edge (right edge in RTL) is the text column of a row with a
/// leading icon, and it wraps before the row's right padding. Rows meant to align with it should
/// build their icon at `t.sizes.icon_base`. Reported as `Role::Label`.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// let job = tokito_ui::icons::icon_text(
///     tokito_ui::icons::ph::WARNING,
///     t.sizes.icon_base,
///     "Outline is open",
///     t.typography.label,
///     t.colors.foreground,
/// );
/// let _ = tokito_ui::components::list_row_static(ui, &t, job);
/// let _ = tokito_ui::components::list_row_detail(ui, &t, "The board edge does not close.");
/// # });
/// ```
pub fn list_row_detail(ui: &mut Ui, t: &Tokens, text: &str) -> Response {
    let indent = list_row_detail_indent(t);
    let rtl = crate::theme::is_rtl(ui.ctx());
    let format = crate::theme::text_format(
        t.typography.detail,
        t.colors.muted_foreground,
        t.typography.weight_regular,
    );
    let mut job = egui::text::LayoutJob::single_section(text.to_owned(), format);
    job.wrap.max_width = (ui.available_width() - indent - t.spacing.s2_5).max(0.0);
    if rtl {
        job.halign = egui::Align::Max;
    }
    let galley = ui.fonts_mut(|f| f.layout_job(job));
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), galley.size().y), Sense::hover());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, text.to_owned()));
    let x = if rtl {
        rect.right() - indent - galley.rect.max.x
    } else {
        rect.left() + indent - galley.rect.min.x
    };
    ui.painter()
        .galley(pos2(x, rect.top()), galley, t.colors.muted_foreground);
    response
}

/// Splits the icon off `job`, wraps the text to the row's width and lays both out. Returns the
/// icon galley, the text galley and the content block's height. Shared by every row so they wrap
/// alike.
fn measure_row(
    ui: &Ui,
    t: &Tokens,
    job: egui::text::LayoutJob,
) -> (Option<Arc<egui::Galley>>, Arc<egui::Galley>, f32) {
    let (icon, mut job) = split_leading_icon(job);
    let icon = icon.map(|job| ui.fonts_mut(|f| f.layout_job(job)));
    let icon_advance = icon.as_ref().map_or(0.0, |i| i.size().x + t.spacing.s2);
    let width = ui.available_width() - 2.0 * t.spacing.s2_5 - icon_advance;
    job.wrap.max_width = width.max(0.0);
    if crate::theme::is_rtl(ui.ctx()) {
        // Every wrapped row ends at the start edge, not only the longest.
        job.halign = egui::Align::Max;
    }
    let galley = ui.fonts_mut(|f| f.layout_job(job));
    let content_h = row_content_h(&galley, icon.as_ref().map_or(0.0, |i| i.size().y));
    (icon, galley, content_h)
}

/// The first text row's height: the whole galley for a single line, the first row's rect when it wraps.
fn first_row_h(galley: &egui::Galley) -> f32 {
    if galley.rows.len() <= 1 {
        galley.size().y
    } else {
        galley.rows[0].rect().height()
    }
}

/// Height of the content block: the text, grown so the first text row is as tall as the icon,
/// and never shorter than the icon.
fn row_content_h(galley: &egui::Galley, icon_h: f32) -> f32 {
    let first_row_h = first_row_h(galley);
    let line_h = first_row_h.max(icon_h);
    (galley.size().y + (line_h - first_row_h)).max(icon_h)
}

/// Paints the optional leading icon and the text galley inside `rect`: the content block is centred
/// vertically, the icon sits beside the first text row, and both start at the inline-start padding.
fn paint_row_content(
    ui: &Ui,
    t: &Tokens,
    rect: egui::Rect,
    icon: Option<Arc<egui::Galley>>,
    galley: Arc<egui::Galley>,
    ink: Color32,
) {
    let first_row_h = first_row_h(&galley);
    let icon_h = icon.as_ref().map_or(0.0, |i| i.size().y);
    let line_h = first_row_h.max(icon_h);
    let content_h = row_content_h(&galley, icon_h);
    let block_top = rect.center().y - content_h / 2.0;
    let icon_y = block_top + (line_h - icon_h) / 2.0;
    let text_y = block_top + (line_h - first_row_h) / 2.0;
    let rtl = crate::theme::is_rtl(ui.ctx());
    let start = if rtl {
        rect.right() - t.spacing.s2_5
    } else {
        rect.left() + t.spacing.s2_5
    };
    let place = |from: f32, width: f32| if rtl { from - width } else { from };
    let mut cursor = start;
    if let Some(icon) = icon {
        let pos = pos2(place(cursor, icon.size().x), icon_y);
        let advance = icon.size().x + t.spacing.s2;
        ui.painter().galley(pos, icon, ink);
        cursor += if rtl { -advance } else { advance };
    }
    // A galley's rect spans `min.x..max.x` around its paint position: `0..width` by default, and
    // `-width..0` under `halign = Max`. Putting `rect.max.x` at the cursor in RTL (and `rect.min.x`
    // in LTR) is exact for both.
    let x = if rtl {
        cursor - galley.rect.max.x
    } else {
        cursor - galley.rect.min.x
    };
    ui.painter().galley(pos2(x, text_y), galley, ink);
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
