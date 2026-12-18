//! Text helpers shared by the data components.
use egui::{Color32, Ui};

/// Lay `text` out on one line, eliding with `…` past `max_width`.
pub(crate) fn elided(
    ui: &Ui,
    text: &str,
    font: egui::FontId,
    color: Color32,
    max_width: f32,
) -> std::sync::Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::single_section(
        text.to_owned(),
        egui::text::TextFormat {
            font_id: font,
            color,
            ..Default::default()
        },
    );
    job.wrap = egui::text::TextWrapping {
        max_width: max_width.max(0.0),
        max_rows: 1,
        break_anywhere: true,
        overflow_character: Some('…'),
    };
    let galley = ui.fonts_mut(|f| f.layout_job(job.clone()));
    if !galley.elided {
        return galley;
    }
    // egui keeps whatever fit before the cut, so a cut after a space leaves
    // "word …". Re-lay the visible text without the trailing space.
    let shown: String = galley
        .rows
        .iter()
        .flat_map(|row| row.glyphs.iter().map(|g| g.chr))
        .collect();
    let kept = shown.strip_suffix('…').unwrap_or(&shown);
    let trimmed = kept.trim_end();
    if trimmed.len() == kept.len() {
        return galley;
    }
    let format = job.sections[0].format.clone();
    let again = egui::text::LayoutJob::single_section(format!("{trimmed}…"), format);
    ui.fonts_mut(|f| f.layout_job(again))
}
