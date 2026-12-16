use crate::theme::{text_format, weighted_galley};
use crate::Tokens;
use egui::{pos2, vec2, Color32, Rect, Sense, Ui};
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
    ui.fonts_mut(|f| f.layout_job(job))
}

/// A settings page: the title ("Account", 18 / 600, 20 below) and `add_contents`
/// with vertical item spacing zeroed, so the primitives below set every gap.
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
        response.widget_info(|| crate::a11y::labelled(egui::Role::Label, true, title));
        ui.painter().galley(rect.min, g, t.colors.foreground);
        ui.add_space(t.spacing.s4_5);
        add_contents(ui)
    })
    .inner
}

/// A section label, 13 / 600, with 8 below and **24 above**. Use
/// [`settings_section_first`] for the first section under the page title.
pub fn settings_section(ui: &mut Ui, t: &Tokens, title: &str) {
    ui.add_space(t.spacing.s5);
    settings_section_first(ui, t, title);
}

/// [`settings_section`] with nothing above it.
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
    response.widget_info(|| crate::a11y::labelled(egui::Role::Label, true, title));
    ui.painter().galley(rect.min, g, t.colors.foreground);
    ui.add_space(t.spacing.s2);
}

/// [`settings_section`] with a quiet note on the right of the label row, 12
/// in `text_2` ("Charged monthly in INR").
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
    response.widget_info(|| crate::a11y::labelled(egui::Role::Label, true, title));
    ui.painter().galley(
        pos2(rect.left(), rect.center().y - g.size().y / 2.0),
        g,
        t.colors.foreground,
    );
    let nr = Rect::from_min_size(
        pos2(
            rect.right() - ng.size().x,
            rect.center().y - ng.size().y / 2.0,
        ),
        ng.size(),
    );
    ui.interact(nr, response.id.with("note"), Sense::hover())
        .widget_info(|| crate::a11y::labelled(egui::Role::Label, true, note));
    ui.painter().galley(nr.min, ng, t.colors.subtle_foreground);
    ui.add_space(t.spacing.s2);
}

/// A small note under a card: 12 in `text_2`, wrapping, 8 above.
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
        ui.available_width() - t.spacing.s1,
        usize::MAX,
    );
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), g.size().y), Sense::hover());
    response.widget_info(|| crate::a11y::labelled(egui::Role::Label, true, text));
    ui.painter().galley(
        rect.min + vec2(t.spacing.half, 0.0),
        g,
        t.colors.subtle_foreground,
    );
}
