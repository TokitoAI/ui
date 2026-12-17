//! The low-credits line above the chat composer.
use super::*;
use crate::theme::text_format;
use crate::Tokens;
use egui::text::LayoutJob;
use egui::{pos2, vec2, Response, Sense, Ui};

/// The quiet line above the chat composer when credits run low: a 12 pt ring,
/// `lead` in the level colour, then `rest` in `subtle_foreground` ("58 credits left this
/// week" + "· resets Mon 5:30 AM"). One line, never wrapped.
///
/// `ring` supplies the level and fill; its diameter and label are replaced
/// (12 pt, none). The note is not interactive and is read as one label,
/// `lead` then `rest`.
///
/// ```
/// # use tokito_ui::{studio::{usage_note, UsageRing}, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// let ring = UsageRing::for_window(88, false, false);
/// usage_note(ui, &t, ring, "58 credits left this week", "· resets Mon 5:30 AM");
/// # });
/// ```
pub fn usage_note(
    ui: &mut Ui,
    t: &Tokens,
    ring: UsageRing<'_>,
    lead: &str,
    rest: &str,
) -> Response {
    let ring = UsageRing {
        diameter: t.spacing.s3,
        label: None,
        ..ring
    };
    let ink = ring.level.ink(t);
    let mut job = LayoutJob::default();
    job.append(
        lead,
        0.0,
        text_format(t.typography.small, ink, t.typography.weight_regular),
    );
    if !rest.is_empty() {
        job.append(
            rest,
            t.spacing.s1,
            text_format(
                t.typography.small,
                t.colors.subtle_foreground,
                t.typography.weight_regular,
            ),
        );
    }
    let g = ui.fonts_mut(|f| f.layout_job(job));
    let w = t.spacing.s1 + t.spacing.s3 + t.spacing.s1_5 + g.size().x + t.spacing.s1;
    let h = g.size().y.max(t.spacing.s3);
    let (rect, response) = ui.allocate_exact_size(vec2(w, h), Sense::hover());
    let said = format!("{lead} {rest}");
    response.widget_info(|| crate::a11y::labelled(egui::Role::Label, true, said.trim()));
    let rtl = crate::theme::is_rtl(ui.ctx());
    let mut run = crate::theme::Run::new(rtl, rect, t.spacing.s1);
    run.advance(t.spacing.s1_5);
    paint_ring(ui, t, pos2(run.x(), rect.center().y), &ring);
    let mut run = crate::theme::Run::new(rtl, rect, t.spacing.s1);
    run.advance(t.spacing.s3);
    run.advance(t.spacing.s1_5);
    ui.painter().galley(
        pos2(run.left(g.size().x), rect.center().y - g.size().y / 2.0),
        g,
        ink,
    );
    response
}
