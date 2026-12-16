use crate::theme::text_format;
use crate::Tokens;
use egui::text::LayoutJob;
use egui::{Response, Sense, Ui};

/// A price in a settings row's control slot: `main` at 13 / 500 in `text`,
/// then `sub` at 12 in `text_2` ("₹2,478 a month" + "· incl. GST"). Either
/// may be empty.
pub fn price_value(ui: &mut Ui, t: &Tokens, main: &str, sub: &str) -> Response {
    let mut job = LayoutJob::default();
    job.append(
        main,
        0.0,
        text_format(
            t.typography.label,
            t.colors.foreground,
            t.typography.weight_medium,
        ),
    );
    if !sub.is_empty() {
        let gap = if main.is_empty() { 0.0 } else { t.spacing.s1 };
        job.append(
            sub,
            gap,
            text_format(
                t.typography.small,
                t.colors.subtle_foreground,
                t.typography.weight_regular,
            ),
        );
    }
    let g = ui.fonts_mut(|f| f.layout_job(job));
    let (rect, response) = ui.allocate_exact_size(g.size(), Sense::hover());
    let said = format!("{main} {sub}");
    response.widget_info(|| crate::a11y::labelled(egui::Role::Label, true, said.trim()));
    ui.painter().galley(rect.min, g, t.colors.foreground);
    response
}
