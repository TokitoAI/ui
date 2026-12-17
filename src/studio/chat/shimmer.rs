//! Streaming-text shimmer and a one-line text helper shared by the chat kit.
use crate::tokens::Tokens;
use egui::{Color32, FontId, Pos2, Rect, Ui};
use std::sync::Arc;

/// Lay `text` out on one line, cut with an ellipsis at `max_width`.
pub(crate) fn one_line(ui: &Ui, text: &str, font: FontId, max_width: f32) -> Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::single_section(
        text.to_owned(),
        egui::text::TextFormat {
            font_id: font,
            color: Color32::PLACEHOLDER,
            ..Default::default()
        },
    );
    job.wrap = egui::text::TextWrapping {
        max_width: max_width.max(0.0),
        max_rows: 1,
        break_anywhere: true,
        overflow_character: Some('…'),
    };
    ui.fonts_mut(|f| f.layout_job(job))
}

/// Lay `text` out wrapped to `max_width`.
pub(crate) fn wrapped(ui: &Ui, text: &str, font: FontId, max_width: f32) -> Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::single_section(
        text.to_owned(),
        egui::text::TextFormat {
            font_id: font,
            color: Color32::PLACEHOLDER,
            ..Default::default()
        },
    );
    job.wrap.max_width = max_width.max(1.0);
    ui.fonts_mut(|f| f.layout_job(job))
}

/// Paint `galley` at `pos` in `ink`. With `shimmer`, a brighter band sweeps
/// across the text; under reduced motion the text is static and no frames are
/// scheduled.
pub(crate) fn paint_text(
    ui: &Ui,
    t: &Tokens,
    pos: Pos2,
    galley: &Arc<egui::Galley>,
    ink: Color32,
    shimmer: bool,
) {
    ui.painter().galley(pos, galley.clone(), ink);
    if !shimmer || crate::motion::reduced(ui.ctx()) {
        return;
    }
    let rect = Rect::from_min_size(pos, galley.size());
    let period = t.studio.kit.shimmer_period.max(0.1);
    let phase = (crate::motion::time(ui) / period).fract();
    let band = (rect.width() * t.studio.kit.shimmer_band).max(1.0);
    // The highlight sweeps in the reading direction.
    let (from, to) = if crate::theme::is_rtl(ui.ctx()) {
        (rect.right() + band, rect.left() - band)
    } else {
        (rect.left() - band, rect.right() + band)
    };
    let center = egui::lerp(from..=to, phase);
    let highlight = t.colors.foreground;
    for (scale, alpha) in [(1.0, t.opacity.skeleton_pulse), (0.5, 1.0)] {
        let half = band * 0.5 * scale;
        let clip = Rect::from_x_y_ranges((center - half)..=(center + half), rect.y_range());
        ui.painter()
            .with_clip_rect(clip.intersect(ui.clip_rect()))
            .galley(pos, galley.clone(), highlight.gamma_multiply(alpha));
    }
}
