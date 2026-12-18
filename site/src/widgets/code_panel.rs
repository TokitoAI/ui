//! A code block with a Copy button.
use egui::Ui;
use tokito_ui::components as c;

use crate::layout::Cx;

/// Draws `source` as `language`, with `filename` in the header, wrapped, at most `code_height` tall. Copy goes to the clipboard.
pub fn code_panel(
    ui: &mut Ui,
    cx: &Cx,
    id: &str,
    name: &str,
    filename: &str,
    language: &str,
    source: &str,
) {
    let height = cx.m.code_height;
    let layer = ui.layer_id();
    let start = ui.ctx().graphics_mut(|g| g.entry(layer).next_idx());
    let out = c::code_block(
        ui,
        cx.t,
        id,
        c::CodeBlock::new(name, source)
            .filename(filename)
            .language(language)
            .wrap(true)
            .max_height(height),
    );
    if language == "rust" {
        show_filename_only(ui, start, filename);
    }
    if out.copy_requested {
        ui.ctx().copy_text(source.to_owned());
    }
}

// CodeBlock uses the same language for highlighting, accessibility and its
// header. Replace only the header it painted, keeping the original text style.
fn show_filename_only(ui: &Ui, start: egui::layers::ShapeIdx, filename: &str) {
    let header = format!("{filename}  rust");
    let layer = ui.layer_id();
    let found = ui.ctx().graphics(|g| {
        g.get(layer)?
            .all_entries()
            .enumerate()
            .skip(start.0)
            .find_map(|(i, entry)| {
                let egui::Shape::Text(text) = &entry.shape else {
                    return None;
                };
                (text.galley.text() == header)
                    .then(|| (egui::layers::ShapeIdx(i), entry.clip_rect, text.clone()))
            })
    });
    if let Some((index, clip, mut text)) = found {
        let format = text.galley.job.sections[0].format.clone();
        let mut job = egui::text::LayoutJob::single_section(filename.to_owned(), format);
        job.wrap = text.galley.job.wrap;
        text.galley = ui.painter().layout_job(job);
        ui.painter().with_clip_rect(clip).set(index, text);
    }
}
