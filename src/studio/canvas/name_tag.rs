//! The name pill for a cursor, a selection or an edit glow.
use crate::studio::presence::presence_ink;
use crate::tokens::Tokens;
use egui::text::{Galley, LayoutJob, TextFormat, TextWrapping};
use egui::{Color32, FontId, Painter, Pos2, Rect, Vec2};
use std::sync::Arc;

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
    let galley = tag_galley(painter.ctx(), t, text, ink);
    let pad = tag_pad(t);
    let rect = Rect::from_min_size(anchor, galley.size() + pad * 2.0);
    painter.rect_filled(rect, t.radius.rounding_sm(), fill);
    painter.galley(rect.min + pad, galley, ink);
    rect
}

/// The size [`name_tag`] gives a pill for `text`, without painting it. Use
/// it to place a tag before drawing, such as above an item or kept inside a
/// canvas. `fill` is the tag's fill: the text colour comes from it, as in
/// `name_tag`, so both calls share egui's galley cache.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// let fill = t.studio.presence.slots[1];
/// let size = tokito_ui::studio::name_tag_size(ui.ctx(), &t, "Afnan", fill);
/// let rect = tokito_ui::studio::name_tag(ui.painter(), &t, egui::pos2(0.0, 0.0), "Afnan", fill);
/// assert_eq!(rect.size(), size);
/// # });
/// ```
pub fn name_tag_size(ctx: &egui::Context, t: &Tokens, text: &str, fill: Color32) -> Vec2 {
    tag_galley(ctx, t, text, presence_ink(t, fill)).size() + tag_pad(t) * 2.0
}

fn tag_galley(ctx: &egui::Context, t: &Tokens, text: &str, ink: Color32) -> Arc<Galley> {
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
    ctx.fonts_mut(|f| f.layout_job(job))
}

fn tag_pad(t: &Tokens) -> Vec2 {
    egui::vec2(t.spacing.s1_5, t.spacing.pill_padding.y)
}
