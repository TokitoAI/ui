//! The header save status: a glyph, an optional label and an attention dot.
//!
//! Reach for [`save_status`] to show sync state ("Saved", "Offline") beside a
//! project name. The widget is a pure view of a [`SaveStatusView`] the host
//! builds each frame; it keeps only the fade animation. A click on it is the
//! host's cue to open a popover with details.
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
    /// text itself stays calm, it never turns red or amber.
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
    /// Spin the glyph while work is in flight, at `studio.status_spin_rate`
    /// (1 revolution per second by default). It does not spin under reduced
    /// motion.
    pub busy: bool,
    /// The popover this button opens is showing. Assistive technology hears
    /// the button as expanded.
    pub open: bool,
}

impl<'a> SaveStatusView<'a> {
    /// Describe the current sync state for the header.
    pub fn new(glyph: &'a str, label: Option<&'a str>, tone: SaveTone, busy: bool) -> Self {
        Self {
            glyph,
            label,
            tone,
            busy,
            open: false,
        }
    }
    /// Say whether the popover this status opens is showing.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }
}

pub(crate) mod animation {
    use super::*;
    /// Per-widget animation memory for [`save_status`], kept in egui's temp data.
    #[derive(Clone, Debug, PartialEq)]
    pub struct SaveStatusAnim {
        /// The label currently targeted.
        pub shown: Option<String>,
        /// The label fading out.
        pub prev: Option<String>,
        /// Label-slot width when the current fade started.
        pub from_w: f32,
        /// `ui.input(|i| i.time)` when the current fade started.
        pub start: f64,
        /// Label-slot width drawn last frame.
        pub last_w: f32,
        /// Gap between glyph and label when the current fade started.
        pub from_gap: f32,
        /// Gap drawn last frame.
        pub last_gap: f32,
        /// Opacity the outgoing label had when the current fade started (it
        /// fades out from there, not from full).
        pub prev_alpha: f32,
        /// Opacity the incoming label was drawn at last frame.
        pub last_alpha: f32,
    }

    impl SaveStatusAnim {
        /// A settled state showing `label` with no fade in flight.
        pub fn settled(label: Option<&str>, width: f32, gap: f32) -> Self {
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
        pub fn advance(&mut self, t: &Tokens, label: Option<&str>, now: f64) -> f32 {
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
}
use animation::SaveStatusAnim;
/// The header's save status: a glyph, an optional short label and an
/// optional attention dot, in calm `subtle_foreground` ink.
///
/// A pure view, the app derives a [`SaveStatusView`] from its own state
/// (with whatever debounce it wants) and passes it in each frame; nothing
/// here times or decides anything. When the label changes it cross-fades
/// over the `motion.slow` time (0.3 s by default) while the widget's width
/// eases to fit, so the neighbours don't jump; a label that appears or goes
/// takes `motion.base` (0.2 s). Reduced motion skips the fade.
/// Pass stable text: a label that changes every frame never finishes
/// fading in. A `tone` change (the attention dot) is not eased.
/// Hover paints a `card_hover` pill. `busy` spins the glyph.
///
/// The returned [`Response`] is the trigger: `response.clicked()` is the
/// "popover requested" signal, pair it with [`popover`](crate::components::popover). `id_source` must
/// be stable and unique (it keys the fade state).
///
/// # Keyboard
///
/// It is a click target, so Tab reaches it and Space or Enter clicks it, as
/// for any egui button. The focus ring is drawn.
///
/// # Accessibility
///
/// A `Role::Button` named by the label, or "Save status" when there is no
/// label. It reports a popup (dialog) and expanded while `view.open` is set,
/// and busy while `view.busy` is set. With [`SaveTone::Attention`] it is
/// described as "needs attention", since the dot is only paint. The label is
/// also announced through a polite live region when it changes.
///
/// ```
/// use tokito_ui::{icons, studio::{save_status, SaveStatusView, SaveTone}, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// let mut details_open = false;
/// let view = SaveStatusView::new(icons::ph::CLOUD_CHECK, Some("Saved"), SaveTone::Neutral, false)
///     .open(details_open);
/// let response = save_status(ui, &t, "save_status", &view);
/// if response.clicked() {
///     details_open = !details_open; // show a popover anchored to `response`
/// }
/// # let _ = details_open;
/// # });
/// ```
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
        t.spacing.s1_5 + t.spacing.s2
    } else {
        0.0
    };
    t.spacing.s2 + dot_w + t.sizes.icon_base + gap + label_w + t.spacing.s2
}

/// Width of the label text at the save status's font.
pub(crate) fn save_status_label_width(ui: &Ui, t: &Tokens, label: &str) -> f32 {
    ui.painter()
        .layout_no_wrap(
            label.to_owned(),
            egui::FontId::proportional(t.typography.compact),
            t.colors.subtle_foreground,
        )
        .size()
        .x
}

/// The width a save status settles at for `view`.
pub(crate) fn save_status_target_width(ui: &Ui, t: &Tokens, view: &SaveStatusView<'_>) -> f32 {
    let label_w = view
        .label
        .map_or(0.0, |l| save_status_label_width(ui, t, l));
    let gap = if view.label.is_some() {
        t.spacing.s2
    } else {
        0.0
    };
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
    let ink = t.colors.subtle_foreground;

    let measure = ui.painter().clone();
    let galley_of = |text: &str, alpha: f32| {
        measure.layout_no_wrap(text.to_owned(), font.clone(), ink.gamma_multiply(alpha))
    };
    let target_w = view.label.map_or(0.0, |l| galley_of(l, 1.0).size().x);
    let target_gap = if view.label.is_some() {
        t.spacing.s2
    } else {
        0.0
    };
    let mut anim = ui
        .data(|d| d.get_temp::<SaveStatusAnim>(id))
        .unwrap_or_else(|| SaveStatusAnim::settled(view.label, target_w, target_gap));
    if crate::motion::reduced(ui.ctx()) {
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
    let (rect, _) = ui.allocate_exact_size(vec2(width, t.sizes.control_compact), Sense::hover());
    let response = ui.interact(rect, id.with("hit"), Sense::click());
    let labels = crate::studio::labels::StudioLabels::get(ui.ctx());
    crate::focus::ring(ui, &response);
    let name = a11y_label
        .filter(|s| !s.is_empty())
        .unwrap_or(&labels.save_status);
    response.widget_info(|| crate::a11y::labelled(egui::Role::Button, true, name));
    // The button opens a popover, which is open while the host says so. The
    // attention dot is paint, so the description says it in words.
    crate::a11y::node(&response, |n| {
        n.set_has_popup(egui::accesskit::HasPopup::Dialog);
        n.set_expanded(view.open);
        if view.tone == SaveTone::Attention {
            n.set_description(labels.needs_attention.clone());
        }
    });
    // A change of status is announced politely, once it has settled.
    crate::a11y::announce(
        ui.ctx(),
        id.with("announce"),
        egui::accesskit::Live::Polite,
        view.label.unwrap_or_default(),
    );
    if view.busy {
        crate::a11y::busy(&response);
    }
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }

    if ui.is_rect_visible(rect) {
        let hv = crate::motion::hover(ui, response.id, response.hovered());
        // The trigger keeps its hover fill while its popover is open, however
        // it was opened and wherever the pointer is.
        let open = crate::motion::animate(ui.ctx(), id.with("open"), view.open, t.motion.fast);
        let fill = hv.max(open);
        let painter = ui.painter();
        if fill > 0.0 {
            painter.rect_filled(
                rect,
                t.radius.rounding_sm(),
                t.colors.card_hover.gamma_multiply(fill),
            );
        }
        let cy = rect.center().y;
        let rtl = crate::theme::is_rtl(ui.ctx());
        // The items run from the start edge toward the end edge.
        let mut run = crate::theme::Run::new(rtl, rect, t.spacing.s2);
        if view.tone == SaveTone::Attention {
            painter.circle_filled(
                pos2(run.centre(t.spacing.s1_5), cy),
                t.spacing.s1_5 / 2.0,
                t.colors.warning,
            );
            run.advance(t.spacing.s1_5 + t.spacing.s2);
        }
        let glyph =
            painter.layout_no_wrap(view.glyph.to_owned(), icons::font(t.sizes.icon_base), ink);
        let at = pos2(run.centre(t.sizes.icon_base), cy) - glyph.size() / 2.0;
        let mut shape = egui::epaint::TextShape::new(at, glyph, ink);
        if view.busy && !crate::motion::reduced(ui.ctx()) {
            let angle = crate::motion::spin(ui, t.studio.status_spin_rate);
            shape = shape.with_angle_and_anchor(angle, egui::Align2::CENTER_CENTER);
        }
        painter.add(shape);
        run.advance(t.sizes.icon_base + gap);

        // Label slot, clipped to its eased width; old fades out as new fades in.
        let slot_near = run.x();
        let slot_far = if rtl {
            (slot_near - label_w).max(rect.left() + t.spacing.s2)
        } else {
            (slot_near + label_w).min(rect.right() - t.spacing.s2)
        };
        let slot = Rect::from_x_y_ranges(
            slot_near.min(slot_far)..=slot_near.max(slot_far),
            rect.top()..=rect.bottom(),
        );
        let clipped = painter.with_clip_rect(slot);
        if let Some(prev) = anim.prev.as_deref() {
            if e < 1.0 {
                let g = galley_of(prev, anim.prev_alpha * (1.0 - e));
                let gx = run.left(g.size().x);
                clipped.galley(pos2(gx, cy - g.size().y / 2.0), g, ink);
            }
        }
        if let Some(cur) = anim.shown.as_deref() {
            let g = galley_of(cur, e);
            let gx = run.left(g.size().x);
            clipped.galley(pos2(gx, cy - g.size().y / 2.0), g, ink);
        }
    }

    if e < 1.0 {
        ui.ctx().request_repaint();
    }
    ui.data_mut(|d| d.insert_temp(id, anim));
    response
}
