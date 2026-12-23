//! A settings page: its title, sections and footnotes.
use crate::theme::{text_format, weighted_galley};
use crate::Tokens;
use egui::{pos2, vec2, Color32, Rect, Response, Sense, Ui};
use std::sync::Arc;

/// Regular text for a wrapping paragraph (a row description, a gate's body):
/// `size` on a 1.4 line, so two or three lines don't read cramped.
pub(crate) fn para_format(t: &Tokens, size: f32, color: Color32) -> egui::text::TextFormat {
    egui::text::TextFormat {
        line_height: Some((size * 1.4).round()),
        ..text_format(size, color, t.typography.weight_regular)
    }
}

/// A one-line-or-wrapped galley of `text` for the given format.
pub(super) fn fit_galley(
    ui: &Ui,
    text: &str,
    fmt: egui::text::TextFormat,
    max_w: f32,
    max_rows: usize,
) -> Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::single_section(text.to_owned(), fmt);
    job.wrap.max_width = max_w.max(1.0);
    job.wrap.max_rows = max_rows;
    job.wrap.break_anywhere = max_rows == 1;
    job.halign = start_align(ui);
    ui.fonts_mut(|f| f.layout_job(job))
}

/// The row alignment of a paragraph: its rows end at the position the galley is
/// painted at in a right-to-left layout and start there otherwise, so paint it
/// at [`start_edge`].
pub(super) fn start_align(ui: &Ui) -> egui::Align {
    if crate::theme::is_rtl(ui.ctx()) {
        egui::Align::RIGHT
    } else {
        egui::Align::LEFT
    }
}

/// The x to paint a galley made by [`fit_galley`] at, `inset` from the start
/// edge of `within`.
pub(super) fn start_edge(ui: &Ui, within: Rect, inset: f32) -> f32 {
    crate::theme::start_x(crate::theme::is_rtl(ui.ctx()), within, inset, 0.0)
}

/// The left edge of a `width` wide single line, `inset` from the start edge of `within`.
pub(super) fn start_of(ui: &Ui, within: Rect, inset: f32, width: f32) -> f32 {
    crate::theme::start_x(crate::theme::is_rtl(ui.ctx()), within, inset, width)
}

/// The left edge of a `width` wide single line, `inset` from the end edge of `within`.
pub(super) fn end_of(ui: &Ui, within: Rect, inset: f32, width: f32) -> f32 {
    crate::theme::end_x(crate::theme::is_rtl(ui.ctx()), within, inset, width)
}

/// A settings page: the title ("Account", 18 / 600, 20 below) and `add_contents`
/// with vertical item spacing zeroed, so the primitives below set every gap.
/// Returns what `add_contents` returns. The title is a level 1 heading.
///
/// ```
/// # use tokito_ui::{studio::{settings_page, settings_section_first}, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// settings_page(ui, &t, "Account", |ui| {
///     settings_section_first(ui, &t, "Profile");
/// });
/// # });
/// ```
pub fn settings_page<R>(
    ui: &mut Ui,
    t: &Tokens,
    title: &str,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> R {
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        let g = weighted_galley(
            ui,
            title,
            t.sizes.icon_button,
            t.typography.weight_semibold,
            t.colors.foreground,
        );
        let (rect, response) =
            ui.allocate_exact_size(vec2(ui.available_width(), g.size().y), Sense::hover());
        crate::a11y::heading(&response, title, 1);
        let x = start_of(ui, rect, 0.0, g.size().x);
        ui.painter()
            .galley(pos2(x, rect.top()), g, t.colors.foreground);
        ui.add_space(t.spacing.s4_5);
        add_contents(ui)
    })
    .inner
}

/// A section label, 13 / 600, with 8 below and **24 above**. Use
/// [`settings_section_first`] for the first section under the page title. The
/// label is a level 2 heading.
///
/// ```
/// # use tokito_ui::{studio::settings_section, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// settings_section(ui, &t, "Billing");
/// # });
/// ```
pub fn settings_section(ui: &mut Ui, t: &Tokens, title: &str) {
    ui.add_space(t.spacing.s5);
    settings_section_first(ui, t, title);
}

/// [`settings_section`] with nothing above it.
///
/// ```
/// # use tokito_ui::{studio::settings_section_first, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// settings_section_first(ui, &t, "Profile");
/// # });
/// ```
pub fn settings_section_first(ui: &mut Ui, t: &Tokens, title: &str) {
    let g = weighted_galley(
        ui,
        title,
        t.typography.label,
        t.typography.weight_semibold,
        t.colors.foreground,
    );
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), g.size().y), Sense::hover());
    crate::a11y::heading(&response, title, 2);
    let x = start_of(ui, rect, 0.0, g.size().x);
    ui.painter()
        .galley(pos2(x, rect.top()), g, t.colors.foreground);
    ui.add_space(t.spacing.s2);
}

/// [`settings_section`] with a quiet note on the right of the label row, 12
/// in `subtle_foreground` ("Charged monthly in INR"). The label is a level 2
/// heading and the note a separate label.
///
/// ```
/// # use tokito_ui::{studio::settings_section_note, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// settings_section_note(ui, &t, "Billing", "Charged monthly in INR");
/// # });
/// ```
pub fn settings_section_note(ui: &mut Ui, t: &Tokens, title: &str, note: &str) {
    ui.add_space(t.spacing.s5);
    let g = weighted_galley(
        ui,
        title,
        t.typography.label,
        t.typography.weight_semibold,
        t.colors.foreground,
    );
    let ng = weighted_galley(
        ui,
        note,
        t.typography.small,
        t.typography.weight_regular,
        t.colors.subtle_foreground,
    );
    let h = g.size().y.max(ng.size().y).max(t.sizes.icon_button);
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), h), Sense::hover());
    crate::a11y::heading(&response, title, 2);
    ui.painter().galley(
        pos2(
            start_of(ui, rect, 0.0, g.size().x),
            rect.center().y - g.size().y / 2.0,
        ),
        g,
        t.colors.foreground,
    );
    let nr = Rect::from_min_size(
        pos2(
            end_of(ui, rect, 0.0, ng.size().x),
            rect.center().y - ng.size().y / 2.0,
        ),
        ng.size(),
    );
    ui.interact(nr, response.id.with("note"), Sense::hover())
        .widget_info(|| crate::a11y::labelled(egui::Role::Label, true, note));
    ui.painter().galley(nr.min, ng, t.colors.subtle_foreground);
    ui.add_space(t.spacing.s2);
}

/// [`settings_section`] with a small info icon right after the label ("Credits ⓘ").
/// Hovering the icon, or focusing it from the keyboard, shows `info` as a tooltip.
/// The label is a level 2 heading; the icon is a button named `info`, so a screen
/// reader reads the explanation once. Keep `info` to one short sentence.
///
/// ```
/// # use tokito_ui::{studio::settings_section_info, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// settings_section_info(ui, &t, "Credits", "Credits pay for Tokito AI runs.");
/// # });
/// ```
pub fn settings_section_info(ui: &mut Ui, t: &Tokens, title: &str, info: &str) -> Response {
    ui.add_space(t.spacing.s5);
    settings_section_info_first(ui, t, title, info)
}

/// [`settings_section_info`] with nothing above it.
///
/// ```
/// # use tokito_ui::{studio::settings_section_info_first, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// settings_section_info_first(ui, &t, "Credits", "Credits pay for Tokito AI runs.");
/// # });
/// ```
pub fn settings_section_info_first(ui: &mut Ui, t: &Tokens, title: &str, info: &str) -> Response {
    let g = weighted_galley(
        ui,
        title,
        t.typography.label,
        t.typography.weight_semibold,
        t.colors.foreground,
    );
    let side = t.sizes.icon_button;
    let h = g.size().y.max(side);
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), h), Sense::hover());
    crate::a11y::heading(&response, title, 2);
    let x = start_of(ui, rect, 0.0, g.size().x);
    ui.painter().galley(
        pos2(x, rect.center().y - g.size().y / 2.0),
        g.clone(),
        t.colors.foreground,
    );
    let left = if crate::theme::is_rtl(ui.ctx()) {
        x - t.spacing.s1 - side
    } else {
        x + g.size().x + t.spacing.s1
    };
    let icon_rect = Rect::from_min_size(pos2(left, rect.center().y - side / 2.0), vec2(side, side));
    let button = ui
        .scope_builder(egui::UiBuilder::new().max_rect(icon_rect), |ui| {
            crate::components::Button::icon(crate::icons::ph::INFO)
                .frame(crate::components::ButtonFrame::OnHover)
                .height(side)
                .ink(t.colors.subtle_foreground)
                .glyph_size(t.sizes.icon_sm)
                .name(info)
                .show(ui, t)
        })
        .inner;
    let button = crate::components::TooltipExt::tooltip(button, t, info);
    ui.add_space(t.spacing.s2);
    button
}

/// A small note under a card: 12 in `subtle_foreground`, wrapping, 8 above. It
/// is read as a label, not a heading.
///
/// ```
/// # use tokito_ui::{studio::settings_footnote, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// settings_footnote(ui, &t, "Credits reset every Monday.");
/// # });
/// ```
pub fn settings_footnote(ui: &mut Ui, t: &Tokens, text: &str) {
    ui.add_space(t.spacing.s2);
    let g = fit_galley(
        ui,
        text,
        text_format(
            t.typography.small,
            t.colors.subtle_foreground,
            t.typography.weight_regular,
        ),
        ui.available_width(),
        usize::MAX,
    );
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), g.size().y), Sense::hover());
    // A note is text, not a heading: it would crowd the page's outline.
    crate::a11y::describe(&response, egui::Role::Label, text);
    ui.painter().galley(
        pos2(start_edge(ui, rect, 0.0), rect.top()),
        g,
        t.colors.subtle_foreground,
    );
}
