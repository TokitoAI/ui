//! Determinate and indeterminate progress. The indicator grows from the inline start.
use crate::tokens::Tokens;
use egui::{vec2, Rect, Response, Sense, Ui};

/// A thin progress bar, determinate or indeterminate.
///
/// The track is `spacing.s2` (8 pt) tall and fills the available width, but
/// never less than `sizes.menu_min_width` (120 pt). It is a rounded `muted`
/// track with a `primary` indicator that grows from the inline start, which
/// is the right edge when the theme direction is RTL.
///
/// A determinate bar fills `value` of the track. An indeterminate bar slides
/// a 40 pt marker (`sizes.control_lg`) along it, and under reduced motion
/// shows the marker still at the start.
///
/// # Accessibility
///
/// The bar reports a progress indicator named by the label ("Loading"
/// unless [`Progress::label`] says otherwise) with a numeric range of 0 to 1.
/// A determinate bar reports its clamped value. An indeterminate bar reports
/// no value and is marked busy. The bar is not focusable.
///
/// ```
/// # use tokito_ui::{components::Progress, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// Progress::determinate(0.4).label("Upload").show(ui, &t);
/// Progress::indeterminate("syncing").label("Syncing").show(ui, &t);
/// # });
/// ```
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct Progress<'a> {
    value: Option<f32>,
    label: &'a str,
    id: Option<egui::Id>,
}

impl<'a> Progress<'a> {
    /// A bar filled to `value`, a fraction from 0.0 to 1.0. A value outside that range is clamped.
    pub fn determinate(value: f32) -> Self {
        Self {
            value: Some(value),
            label: "Loading",
            id: None,
        }
    }

    /// A bar with no known end. `id` scopes the bar's egui id through
    /// [`egui::Id::unique`], so give each bar on screen its own.
    pub fn indeterminate(id: impl std::hash::Hash + std::fmt::Debug) -> Self {
        Self {
            value: None,
            label: "Loading",
            id: Some(egui::Id::unique(id)),
        }
    }

    /// Set the accessible name. The default is "Loading".
    pub fn label(mut self, label: &'a str) -> Self {
        self.label = label;
        self
    }

    /// Allocate the bar and paint it. The [`Response`] senses hover only.
    #[must_use]
    pub fn show(self, ui: &mut Ui, t: &Tokens) -> Response {
        if let Some(id) = self.id {
            return ui.push_id(id, |ui| self.paint(ui, t)).inner;
        }
        self.paint(ui, t)
    }

    fn paint(self, ui: &mut Ui, t: &Tokens) -> Response {
        let width = ui.available_width().max(t.sizes.menu_min_width);
        let height = t.spacing.s2;
        let (rect, response) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
        crate::a11y::progress(&response, self.label, self.value.map(|v| v.clamp(0.0, 1.0)));
        let radius = egui::CornerRadius::same(t.radius.full as u8);
        ui.painter().rect_filled(rect, radius, t.colors.muted);
        let rtl = crate::theme::is_rtl(ui.ctx());
        let span = if let Some(value) = self.value {
            rect.width() * value.clamp(0.0, 1.0)
        } else if crate::motion::reduced(ui.ctx()) {
            t.sizes.control_lg.min(rect.width())
        } else {
            let travel = crate::motion::time(ui);
            let period = travel * t.motion.spin_rate;
            let phase = period - period.floor();
            let marker = t.sizes.control_lg.min(rect.width());
            let mut start = (rect.width() - marker) * phase;
            if rtl {
                start = rect.width() - marker - start;
            }
            paint_span(ui, rect, start, marker, t);
            return response;
        };
        let start = if rtl { rect.width() - span } else { 0.0 };
        paint_span(ui, rect, start, span, t);
        response
    }
}

fn paint_span(ui: &Ui, track: Rect, start: f32, width: f32, t: &Tokens) {
    if width <= 0.0 {
        return;
    }
    let bar = Rect::from_min_size(
        egui::pos2(track.left() + start, track.top()),
        vec2(width, track.height()),
    );
    ui.painter().rect_filled(
        bar,
        egui::CornerRadius::same(t.radius.full as u8),
        t.colors.primary,
    );
}
