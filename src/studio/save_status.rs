use crate::components::*;
use crate::icons;
use crate::tokens::Tokens;
use egui::{pos2, vec2, Rect, Response, Sense, Ui};
use std::hash::Hash;

// ---------------------------------------------------------------------------
// save_status
// ---------------------------------------------------------------------------

/// Whether a [`SaveStatusView`] wants the person's attention.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum SaveTone {
    /// Calm: nothing to do.
    #[default]
    Neutral,
    /// Something needs a look: a small `warning` dot leads the glyph. The
    /// text itself stays calm — it never turns red or amber.
    Attention,
}

/// What [`save_status`] shows. The app derives one of these from its sync
/// state; the widget holds none of that state itself.
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
#[must_use]
pub struct SaveStatusView<'a> {
    /// A Phosphor glyph (`icons::ph::CLOUD_CHECK`, …).
    pub glyph: &'a str,
    /// A short label beside the glyph, or `None` for the glyph alone.
    pub label: Option<&'a str>,
    /// Whether to flag the status with an attention dot.
    pub tone: SaveTone,
    /// Spin the glyph (1 revolution per second) while work is in flight.
    pub busy: bool,
}

impl<'a> SaveStatusView<'a> {
    /// Describe the current sync state for the header.
    pub fn new(glyph: &'a str, label: Option<&'a str>, tone: SaveTone, busy: bool) -> Self {
        Self {
            glyph,
            label,
            tone,
            busy,
        }
    }
}

/// Per-widget animation memory for [`save_status`], kept in egui's temp data.
#[derive(Clone, Debug, PartialEq)]
struct SaveStatusAnim {
    /// The label currently targeted.
    shown: Option<String>,
    /// The label fading out.
    prev: Option<String>,
    /// Label-slot width when the current fade started.
    from_w: f32,
    /// `ui.input(|i| i.time)` when the current fade started.
    start: f64,
    /// Label-slot width drawn last frame.
    last_w: f32,
    /// Gap between glyph and label when the current fade started.
    from_gap: f32,
    /// Gap drawn last frame.
    last_gap: f32,
    /// Opacity the outgoing label had when the current fade started (it
    /// fades out from there, not from full).
    prev_alpha: f32,
    /// Opacity the incoming label was drawn at last frame.
    last_alpha: f32,
}

impl SaveStatusAnim {
    /// A settled state showing `label` with no fade in flight.
    fn settled(label: Option<&str>, width: f32, gap: f32) -> Self {
        Self {
            shown: label.map(str::to_owned),
            prev: label.map(str::to_owned),
            from_w: width,
            start: f64::NEG_INFINITY,
            last_w: width,
            from_gap: gap,
            last_gap: gap,
            prev_alpha: 1.0,
            last_alpha: 1.0,
        }
    }

    /// Advance to `now` showing `label`: when the label changed, start a new
    /// fade from whatever width, gap and opacity were last drawn. Returns the eased progress
    /// `0.0..=1.0` of the fade.
    fn advance(&mut self, t: &Tokens, label: Option<&str>, now: f64) -> f32 {
        if self.shown.as_deref() != label {
            self.prev = self.shown.take();
            self.shown = label.map(str::to_owned);
            self.from_w = self.last_w;
            self.from_gap = self.last_gap;
            self.prev_alpha = self.last_alpha;
            self.start = now;
        }
        let duration = if self.prev.is_none() || self.shown.is_none() {
            t.motion.base
        } else {
            t.motion.slow
        };
        if duration <= 0.0 {
            return 1.0;
        }
        t.motion
            .easing
            .sample(((now - self.start) / f64::from(duration)) as f32)
    }
}

/// The header's save status: a glyph, an optional short label and an
/// optional attention dot, in calm `text_2` ink.
///
/// A pure view — the app derives a [`SaveStatusView`] from its own state
/// (with whatever debounce it wants) and passes it in each frame; nothing
/// here times or decides anything. When the label changes it cross-fades
/// over 300 ms while the widget's width eases to fit, so the neighbours
/// don't jump; a `None` label collapses to the glyph alone over 200 ms.
/// Pass stable text: a label that changes every frame never finishes
/// fading in. A `tone` change (the attention dot) is not eased.
/// Hover paints a `card_hover` pill. `busy` spins the glyph.
///
/// The returned [`Response`] is the trigger: `response.clicked()` is the
/// "popover requested" signal — pair it with [`popover`]. `id_source` must
/// be stable and unique (it keys the fade state).
pub fn save_status(
    ui: &mut Ui,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    view: &SaveStatusView<'_>,
) -> Response {
    save_status_with(ui, t, id_source, view, view.label, f32::INFINITY)
}

/// Total width of a save status with the given label slot width and gap.
pub(crate) fn save_status_width(t: &Tokens, tone: SaveTone, gap: f32, label_w: f32) -> f32 {
    let dot_w = if tone == SaveTone::Attention {
        t.space_1_5 + t.space_2
    } else {
        0.0
    };
    t.space_2 + dot_w + t.icon_base + gap + label_w + t.space_2
}

/// Width of the label text at the save status's font.
pub(crate) fn save_status_label_width(ui: &Ui, t: &Tokens, label: &str) -> f32 {
    ui.painter()
        .layout_no_wrap(
            label.to_owned(),
            egui::FontId::proportional(t.typography.compact),
            t.text_2,
        )
        .size()
        .x
}

/// The width a save status settles at for `view`.
pub(crate) fn save_status_target_width(ui: &Ui, t: &Tokens, view: &SaveStatusView<'_>) -> f32 {
    let label_w = view
        .label
        .map_or(0.0, |l| save_status_label_width(ui, t, l));
    let gap = if view.label.is_some() { t.space_2 } else { 0.0 };
    save_status_width(t, view.tone, gap, label_w)
}

/// The width the save status with `id_source` drew last frame (mid-fade it is
/// wider or narrower than its settled width), if it has drawn at all.
pub(crate) fn save_status_drawn_width(
    ui: &Ui,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    tone: SaveTone,
) -> Option<f32> {
    let id = ui.make_persistent_id(id_source);
    ui.data(|d| d.get_temp::<SaveStatusAnim>(id))
        .map(|a| save_status_width(t, tone, a.last_gap, a.last_w))
}

/// [`save_status`] with the accessible label given separately, for a header
/// that shows a shortened label but keeps the full text for assistive tech.
pub(crate) fn save_status_with(
    ui: &mut Ui,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    view: &SaveStatusView<'_>,
    a11y_label: Option<&str>,
    max_w: f32,
) -> Response {
    let id = ui.make_persistent_id(id_source);
    let now = ui.input(|i| i.time);
    let font = egui::FontId::proportional(t.typography.compact);
    let ink = t.text_2;

    let measure = ui.painter().clone();
    let galley_of = |text: &str, alpha: f32| {
        measure.layout_no_wrap(text.to_owned(), font.clone(), ink.gamma_multiply(alpha))
    };
    let target_w = view.label.map_or(0.0, |l| galley_of(l, 1.0).size().x);
    let target_gap = if view.label.is_some() { t.space_2 } else { 0.0 };
    let mut anim = ui
        .data(|d| d.get_temp::<SaveStatusAnim>(id))
        .unwrap_or_else(|| SaveStatusAnim::settled(view.label, target_w, target_gap));
    if t.motion.reduced || crate::motion::reduced(ui.ctx()) {
        anim = SaveStatusAnim::settled(view.label, target_w, target_gap);
    }
    let e = anim.advance(t, view.label, now);
    // The fade starts from the width actually on screen, not the old target,
    // so a change mid-fade doesn't jump.
    let label_w = anim.from_w + (target_w - anim.from_w) * e;
    anim.last_w = label_w;
    let gap = anim.from_gap + (target_gap - anim.from_gap) * e;
    anim.last_gap = gap;
    anim.last_alpha = if anim.shown.is_some() { e } else { 0.0 };

    // Never wider than the room it was given (a sharp resize mid-fade).
    let width = save_status_width(t, view.tone, gap, label_w).min(max_w);
    // The click target gets an id from `id_source`, not the next automatic
    // one, so it doesn't shift when widgets before it come and go.
    let (rect, _) = ui.allocate_exact_size(vec2(width, t.control_compact), Sense::hover());
    let response = ui.interact(rect, id.with("hit"), Sense::click());
    crate::focus::ring(ui, t, &response);
    response.widget_info(|| {
        crate::a11y::labeled(
            egui::Role::Button,
            true,
            a11y_label
                .filter(|s| !s.is_empty())
                .unwrap_or("Save status"),
        )
    });
    if view.busy {
        crate::a11y::busy(&response);
    }
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }

    if ui.is_rect_visible(rect) {
        let hv = hover_t(ui, response.id, response.hovered());
        let painter = ui.painter();
        if hv > 0.0 {
            painter.rect_filled(rect, t.rounding_sm(), t.card_hover.gamma_multiply(hv));
        }
        let cy = rect.center().y;
        let mut x = rect.left() + t.space_2;
        if view.tone == SaveTone::Attention {
            painter.circle_filled(
                pos2(x + t.space_1_5 / 2.0, cy),
                t.space_1_5 / 2.0,
                t.warning,
            );
            x += t.space_1_5 + t.space_2;
        }
        let glyph = painter.layout_no_wrap(view.glyph.to_owned(), icons::font(t.icon_base), ink);
        let at = pos2(x + t.icon_base / 2.0, cy) - glyph.size() / 2.0;
        let mut shape = egui::epaint::TextShape::new(at, glyph, ink);
        if view.busy && !t.motion.reduced && !crate::motion::reduced(ui.ctx()) {
            let angle = crate::motion::spin(ui, 1.0);
            shape = shape.with_angle_and_anchor(angle, egui::Align2::CENTER_CENTER);
        }
        painter.add(shape);
        x += t.icon_base + gap;

        // Label slot, clipped to its eased width; old fades out as new fades in.
        let slot = Rect::from_min_max(
            pos2(x, rect.top()),
            pos2((x + label_w).min(rect.right() - t.space_2), rect.bottom()),
        );
        let clipped = painter.with_clip_rect(slot);
        if let Some(prev) = anim.prev.as_deref() {
            if e < 1.0 {
                let g = galley_of(prev, anim.prev_alpha * (1.0 - e));
                clipped.galley(pos2(x, cy - g.size().y / 2.0), g, ink);
            }
        }
        if let Some(cur) = anim.shown.as_deref() {
            let g = galley_of(cur, e);
            clipped.galley(pos2(x, cy - g.size().y / 2.0), g, ink);
        }
    }

    if e < 1.0 {
        ui.ctx().request_repaint();
    }
    ui.data_mut(|d| d.insert_temp(id, anim));
    response
}

#[cfg(all(test, feature = "testing"))]
mod save_status_tests {
    use super::*;
    use crate::icons::ph;
    use egui_kittest::{kittest::Queryable, Harness};

    fn install_phosphor(ctx: &egui::Context) {
        ctx.set_fonts(crate::testing::fonts());
    }

    #[test]
    fn a_label_change_fades_over_300ms_and_settles() {
        crate::testing::both(|| {
            let mut a = SaveStatusAnim::settled(Some("Saved"), 40.0, 8.0);
            assert_eq!(
                a.advance(&crate::testing::test_tokens(), Some("Saved"), 10.0),
                1.0,
                "settled starts done"
            );
            let start = a.advance(&crate::testing::test_tokens(), Some("Saving"), 11.0);
            assert_eq!(start, 0.0);
            assert_eq!(a.from_w, a.last_w);
            let mid = a.advance(&crate::testing::test_tokens(), Some("Saving"), 11.15);
            assert!(mid > 0.3 && mid < 0.7, "mid-fade progress was {mid}");
            assert_eq!(
                a.advance(&crate::testing::test_tokens(), Some("Saving"), 11.3),
                1.0
            );
            assert_eq!(a.prev.as_deref(), Some("Saved"));
            crate::testing::picture(
                "studio/a_label_change_fades_over_300ms_and_settles",
                [360.0, 100.0],
                |ui, t| {
                    save_status(
                        ui,
                        t,
                        "status",
                        &view(a.shown.as_deref(), SaveTone::Neutral),
                    );
                },
            );
        });
    }

    #[test]
    fn reversing_a_collapse_keeps_gap_and_opacity_continuous() {
        crate::testing::both(|| {
            let mut a = SaveStatusAnim::settled(Some("Saved"), 40.0, 8.0);
            a.advance(&crate::testing::test_tokens(), None, 1.0);
            // Halfway through the collapse, as the widget would have drawn it.
            a.last_gap = 4.0;
            a.last_alpha = 0.0;
            a.advance(&crate::testing::test_tokens(), Some("Saved"), 1.1);
            assert_eq!(a.from_gap, 4.0, "the gap restarted instead of continuing");
            a.last_alpha = 0.4;
            a.advance(&crate::testing::test_tokens(), Some("Other"), 1.2);
            assert_eq!(a.prev_alpha, 0.4, "the outgoing label popped to full");
            crate::testing::picture(
                "studio/reversing_a_collapse_keeps_gap_and_opacity_continuous",
                [360.0, 100.0],
                |ui, t| {
                    save_status(
                        ui,
                        t,
                        "status",
                        &view(a.shown.as_deref(), SaveTone::Neutral),
                    );
                },
            );
        });
    }

    #[test]
    fn collapsing_the_label_is_faster_than_a_cross_fade() {
        crate::testing::both(|| {
            let mut a = SaveStatusAnim::settled(Some("Saved"), 40.0, 8.0);
            a.advance(&crate::testing::test_tokens(), None, 1.0);
            assert_eq!(
                a.advance(&crate::testing::test_tokens(), None, 1.2),
                1.0,
                "collapse takes 200 ms"
            );
            let mut b = SaveStatusAnim::settled(Some("Saved"), 40.0, 8.0);
            b.advance(&crate::testing::test_tokens(), Some("Saving"), 1.0);
            assert!(b.advance(&crate::testing::test_tokens(), Some("Saving"), 1.2) < 1.0);
            crate::testing::picture(
                "studio/collapsing_the_label_is_faster_than_a_cross_fade",
                [360.0, 100.0],
                |ui, t| {
                    save_status(
                        ui,
                        t,
                        "status",
                        &view(a.shown.as_deref(), SaveTone::Neutral),
                    );
                },
            );
        });
    }

    #[test]
    fn a_change_mid_fade_starts_from_the_width_on_screen() {
        crate::testing::both(|| {
            let mut a = SaveStatusAnim::settled(Some("Saved"), 40.0, 8.0);
            a.advance(&crate::testing::test_tokens(), Some("Saving"), 1.0);
            a.last_w = 55.0;
            a.advance(&crate::testing::test_tokens(), Some("Offline"), 1.1);
            assert_eq!(a.from_w, 55.0);
            assert_eq!(a.prev.as_deref(), Some("Saving"));
            crate::testing::picture(
                "studio/a_change_mid_fade_starts_from_the_width_on_screen",
                [360.0, 100.0],
                |ui, t| {
                    save_status(
                        ui,
                        t,
                        "status",
                        &view(a.shown.as_deref(), SaveTone::Neutral),
                    );
                },
            );
        });
    }

    fn view<'a>(label: Option<&'a str>, tone: SaveTone) -> SaveStatusView<'a> {
        SaveStatusView {
            glyph: ph::CLOUD_CHECK,
            label,
            tone,
            busy: false,
        }
    }

    struct App {
        label: Option<&'static str>,
        tone: SaveTone,
        width: f32,
        clicks: u32,
        popover_clicks: u32,
    }

    fn harness(label: Option<&'static str>, tone: SaveTone) -> Harness<'static, App> {
        crate::testing::case_builder()
            .with_size(vec2(600.0, 300.0))
            .build_eframe(move |cc| {
                cc.egui_ctx.set_fonts(crate::testing::fonts());
                App {
                    label,
                    tone,
                    width: 0.0,
                    clicks: 0,
                    popover_clicks: 0,
                }
            })
    }

    impl eframe::App for App {
        fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
            let t = crate::testing::test_tokens();
            crate::theme::apply(ui.ctx(), &t);
            ui.horizontal(|ui| {
                let r = save_status(ui, &t, "s", &view(self.label, self.tone));
                self.width = r.rect.width();
                if r.clicked() {
                    self.clicks += 1;
                }
                popover(&r, "pop", 200.0, |ui| {
                    if text_button(ui, &t, ButtonKind::Secondary, "Retry now", 28.0).clicked() {
                        self.popover_clicks += 1;
                    }
                });
            });
        }
    }

    #[test]
    fn width_eases_to_the_new_label_and_the_dot_adds_room() {
        crate::testing::both(|| {
            let mut h = harness(Some("Saved"), SaveTone::Neutral);
            h.run_steps(3);
            crate::testing::capture(
                &mut h,
                "studio/width_eases_to_the_new_label_and_the_dot_adds_room-1-rest",
            );
            let saved = h.state().width;
            h.state_mut().label = Some("Offline, your work is safe");
            h.step();
            let first = h.state().width;
            assert!(
                (first - saved).abs() < 0.5,
                "width jumped from {saved} to {first}"
            );
            h.run();
            crate::testing::capture(
                &mut h,
                "studio/width_eases_to_the_new_label_and_the_dot_adds_room-2-state",
            );
            let wide = h.state().width;
            assert!(wide > saved + 40.0, "{wide} vs {saved}");
            h.state_mut().label = None;
            h.run();
            crate::testing::capture(
                &mut h,
                "studio/width_eases_to_the_new_label_and_the_dot_adds_room-3-state",
            );
            let glyph_only = h.state().width;
            assert!(glyph_only < saved, "{glyph_only} vs {saved}");
            h.state_mut().tone = SaveTone::Attention;
            h.run_steps(2);
            assert!((h.state().width - glyph_only - 14.0).abs() < 0.5);
            crate::testing::capture(
                &mut h,
                "studio/width_eases_to_the_new_label_and_the_dot_adds_room",
            );
        });
    }

    #[test]
    fn clicking_requests_the_popover_which_stays_open_for_inner_clicks() {
        crate::testing::both(|| {
            let mut h = harness(Some("Saved"), SaveTone::Neutral);
            h.run_steps(3);
            crate::testing::capture(
                &mut h,
                "studio/clicking_requests_the_popover_which_stays_open_for_inner_clicks-1-rest",
            );
            h.get_by_label("Saved").click();
            h.run_steps(3);
            crate::testing::capture(
                &mut h,
                "studio/clicking_requests_the_popover_which_stays_open_for_inner_clicks-2-click",
            );
            assert_eq!(h.state().clicks, 1);
            h.get_by_label("Retry now").click();
            h.run_steps(3);
            crate::testing::capture(
                &mut h,
                "studio/clicking_requests_the_popover_which_stays_open_for_inner_clicks-3-click",
            );
            assert_eq!(h.state().popover_clicks, 1);
            assert!(
                h.query_by_label("Retry now").is_some(),
                "popover closed on an inner click"
            );
            h.get_by_label("Retry now").click();
            h.run_steps(3);
            crate::testing::capture(
                &mut h,
                "studio/clicking_requests_the_popover_which_stays_open_for_inner_clicks-4-click",
            );
            assert_eq!(h.state().popover_clicks, 2);
            // The trigger toggles it closed.
            h.get_by_label("Saved").click();
            h.run_steps(3);
            assert!(h.query_by_label("Retry now").is_none());
            crate::testing::capture(
                &mut h,
                "studio/clicking_requests_the_popover_which_stays_open_for_inner_clicks",
            );
        });
    }

    #[cfg(feature = "studio")]
    #[test]
    fn app_header_hands_back_the_status_response() {
        crate::testing::both(|| {
            let t = crate::testing::test_tokens();
            let mut name = String::from("Board");
            let mut editing = false;
            let mut got = false;
            let mut fonts_ready = false;
            let mut h = crate::testing::case_builder()
                .with_size(vec2(800.0, 200.0))
                .build_ui(|ui| {
                    if !fonts_ready {
                        // Fonts apply from the next frame.
                        install_phosphor(ui.ctx());
                        fonts_ready = true;
                        ui.ctx().request_repaint();
                        return;
                    }
                    crate::theme::apply(ui.ctx(), &t);
                    let v = view(Some("Saved"), SaveTone::Neutral);
                    let a = crate::studio::app_header(
                        ui,
                        &t,
                        &mut name,
                        &mut editing,
                        Some(&v),
                        "acct",
                        &crate::studio::AccountSlot::Gear,
                    );
                    got = a.status_response.is_some();
                    let none = crate::studio::app_header(
                        ui,
                        &t,
                        &mut name,
                        &mut editing,
                        None,
                        "acct",
                        &crate::studio::AccountSlot::Gear,
                    );
                    assert!(none.status_response.is_none());
                });
            h.run_steps(3);
            crate::testing::capture(&mut h, "studio/app_header_hands_back_the_status_response");
            drop(h);
            assert!(got);
        });
    }
}
