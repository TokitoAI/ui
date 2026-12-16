//! Determinate and indeterminate progress. The indicator grows from the inline start.
use crate::tokens::Tokens;
use egui::{vec2, Rect, Response, Sense, Ui};

/// ```
/// # fn demo(ui: &mut egui::Ui, t: &tokito_ui::Tokens) {
/// let _ = tokito_ui::components::Progress::determinate(0.4)
///     .label("Upload")
///     .show(ui, t);
/// # }
/// ```
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct Progress<'a> {
    value: Option<f32>,
    label: &'a str,
    id: Option<egui::Id>,
}

impl<'a> Progress<'a> {
    pub fn determinate(value: f32) -> Self {
        Self {
            value: Some(value),
            label: "Loading",
            id: None,
        }
    }

    pub fn indeterminate(id: impl std::hash::Hash + std::fmt::Debug) -> Self {
        Self {
            value: None,
            label: "Loading",
            id: Some(egui::Id::unique(id)),
        }
    }

    pub fn label(mut self, label: &'a str) -> Self {
        self.label = label;
        self
    }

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
