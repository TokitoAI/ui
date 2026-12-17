//! A code block with a Copy button.
use egui::Ui;
use tokito_ui::components as c;

use crate::layout::Cx;

/// Draws `source` as `language`, with `filename` in the header, wrapped, at most 340 points tall (260 on a phone). Copy goes to the clipboard.
pub fn code_panel(
    ui: &mut Ui,
    cx: &Cx,
    id: &str,
    name: &str,
    filename: &str,
    language: &str,
    source: &str,
) {
    let height = cx.l.pick(260.0, 340.0, 340.0);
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
    if out.copy_requested {
        ui.ctx().copy_text(source.to_owned());
    }
}
