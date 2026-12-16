//! A pressed button. This is not the switch; that stays [`toggle`](crate::components::toggle).
use super::{group, ActionSize, ToggleVariant};
use crate::lerp_color;
use crate::tokens::Tokens;
use egui::{vec2, Color32, Response, Sense, Stroke, Ui};

/// Caller-owned pressed state. `clicked` asks the caller to flip it.
///
/// ```
/// # fn demo(ui: &mut egui::Ui, t: &tokito_ui::Tokens, pressed: bool) {
/// let response = tokito_ui::components::ToggleButton::new("Bold")
///     .pressed(pressed)
///     .show(ui, t);
/// let _ = response.clicked();
/// # }
/// ```
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct ToggleButton<'a> {
    label: &'a str,
    pressed: bool,
    variant: ToggleVariant,
    size: ActionSize,
    disabled: bool,
}

impl<'a> ToggleButton<'a> {
    pub fn new(label: &'a str) -> Self {
        Self {
            label,
            pressed: false,
            variant: ToggleVariant::Default,
            size: ActionSize::Default,
            disabled: false,
        }
    }

    pub fn pressed(mut self, pressed: bool) -> Self {
        self.pressed = pressed;
        self
    }

    pub fn variant(mut self, variant: ToggleVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn size(mut self, size: ActionSize) -> Self {
        self.size = size;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    #[must_use]
    pub fn show(self, ui: &mut Ui, t: &Tokens) -> Response {
        let live = ui.is_enabled() && !self.disabled;
        let galley = ui.painter().layout_no_wrap(
            self.label.to_owned(),
            egui::TextStyle::Button.resolve(ui.style()),
            Color32::PLACEHOLDER,
        );
        let height = self.size.height(t);
        let width = if self.size.square() {
            height
        } else {
            galley.size().x + self.size.pad(t) * 2.0
        };
        let sense = if live { Sense::click() } else { Sense::hover() };
        let (rect, mut response) =
            ui.allocate_exact_size(crate::focus::target(t, vec2(width, height)), sense);
        if response.clicked() {
            response.mark_changed();
        }
        let radius = group::claim(ui.ctx(), t.radius.sm as u8);
        group::ring_above(ui, &response, rect);
        crate::a11y::toggle(&response, self.label, self.pressed);
        if !live {
            crate::a11y::disabled(&response);
        }
        let hv = crate::motion::hover(ui, response.id, live && response.hovered());
        let (fill, ink, border) = if !live {
            (
                t.colors.card_hover,
                t.colors.disabled_foreground,
                Some(t.colors.border),
            )
        } else if self.pressed {
            (
                lerp_color(t.colors.primary, t.colors.primary_hover, hv),
                t.colors.primary_foreground,
                None,
            )
        } else if self.variant == ToggleVariant::Outline {
            (
                t.colors.row_hover.gamma_multiply(hv),
                t.colors.foreground,
                Some(t.colors.border),
            )
        } else {
            (
                t.colors.row_hover.gamma_multiply(hv),
                t.colors.foreground,
                None,
            )
        };
        ui.painter().rect_filled(rect, radius, fill);
        if let Some(color) = border {
            ui.painter().rect_stroke(
                rect.shrink(t.sizes.stroke * 0.5),
                radius,
                Stroke::new(t.sizes.stroke, color),
                egui::StrokeKind::Outside,
            );
        }
        ui.painter()
            .galley(rect.center() - galley.size() * 0.5, galley, ink);
        if live && response.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        response
    }
}
