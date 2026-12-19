//! The name pill for a cursor, a selection or an edit glow.
use crate::studio::presence::presence_ink;
use crate::tokens::Tokens;
use egui::text::{LayoutJob, TextFormat, TextWrapping};
use egui::{Color32, FontId, Painter, Pos2, Rect};

/// A name pill for a cursor, a selection or an edit glow, painted straight on
/// `painter` because canvas overlays have no layout. Its top-left corner is at
/// `anchor`. The fill is `fill`; the text is [`presence_ink`] for it, in
/// `typography.caption` (11 pt); padding is 6 × 3 pt; corners are
/// `radius.rounding_sm()`. Text longer than `presence.tag_max_width` is cut
/// with "…". Returns the pill's rect, for hit tests. It adds nothing to the
/// accessibility tree: the host names what the canvas shows.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// let fill = t.studio.presence.slots[1];
/// let rect = tokito_ui::studio::name_tag(ui.painter(), &t, egui::pos2(10.0, 10.0), "Afnan", fill);
/// assert!(rect.width() > 12.0);
/// # });
/// ```
pub fn name_tag(painter: &Painter, t: &Tokens, anchor: Pos2, text: &str, fill: Color32) -> Rect {
    let ink = presence_ink(t, fill);
    let mut job = LayoutJob::single_section(
        text.to_owned(),
        TextFormat::simple(FontId::proportional(t.typography.caption), ink),
    );
    job.wrap = TextWrapping {
        max_width: t.studio.presence.tag_max_width,
        max_rows: 1,
        break_anywhere: true,
        overflow_character: Some('\u{2026}'),
    };
    let galley = painter.layout_job(job);
    let pad = egui::vec2(t.spacing.s1_5, t.spacing.pill_padding.y);
    let rect = Rect::from_min_size(anchor, galley.size() + pad * 2.0);
    painter.rect_filled(rect, t.radius.rounding_sm(), fill);
    painter.galley(rect.min + pad, galley, ink);
    rect
}
