//! A pressed button. This is not the switch; that stays [`toggle`](crate::components::toggle).
use super::{group, ActionSize, ToggleVariant};
use crate::lerp_color;
use crate::tokens::Tokens;
use egui::{vec2, Color32, Response, Sense, Stroke, Ui};

/// A button that is either pressed or not, such as "Bold" in a text toolbar.
///
/// The caller owns the pressed state. Pass it in with [`ToggleButton::pressed`]
/// and flip it when the [`Response`] reports a click. A pressed button has the
/// soft accent wash (`primary_soft`) with accent ink. An unpressed one has no
/// fill until hover, and an outline variant adds a border. Inside a [`ButtonGroup`](super::ButtonGroup) it joins its
/// neighbours like a [`Button`](super::Button).
///
/// # Keyboard
///
/// An enabled toggle is a tab stop. Enter and Space click it.
///
/// # Accessibility
///
/// It reports a button named by the label with a pressed (checked) state.
/// A disabled toggle also reports disabled and is not focusable.
///
/// ```
/// # use tokito_ui::{components::ToggleButton, Tokens};
/// # let mut bold = false;
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// if ToggleButton::new("Bold").pressed(bold).show(ui, &t).clicked() {
///     bold = !bold;
/// }
/// # });
/// ```
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct ToggleButton<'a> {
    label: &'a str,
    icon: Option<&'a str>,
    pressed: bool,
    variant: ToggleVariant,
    size: ActionSize,
    disabled: bool,
}

impl<'a> ToggleButton<'a> {
    /// An unpressed text toggle showing `label`, in the default variant and size.
    pub fn new(label: &'a str) -> Self {
        Self {
            label,
            icon: None,
            pressed: false,
            variant: ToggleVariant::Default,
            size: ActionSize::Default,
            disabled: false,
        }
    }

    /// A square icon toggle. `name` is the accessible name; icon sizes do not square a text label.
    pub fn icon(glyph: &'a str, name: &'a str) -> Self {
        Self {
            label: name,
            icon: Some(glyph),
            pressed: false,
            variant: ToggleVariant::Default,
            size: ActionSize::Icon,
            disabled: false,
        }
    }

    /// Say whether the button is pressed (on). The button never changes this itself.
    pub fn pressed(mut self, pressed: bool) -> Self {
        self.pressed = pressed;
        self
    }

    /// Choose the resting chrome. The default is [`ToggleVariant::Default`].
    pub fn variant(mut self, variant: ToggleVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Choose the height and padding. The default is [`ActionSize::Default`].
    pub fn size(mut self, size: ActionSize) -> Self {
        self.size = size;
        self
    }

    /// Draw the disabled look, ignore clicks and take the button out of the Tab order.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Lay out and paint the button. A click also marks the response as
    /// [changed](Response::changed), so either check works.
    #[must_use]
    pub fn show(self, ui: &mut Ui, t: &Tokens) -> Response {
        let live = ui.is_enabled() && !self.disabled;
        let galley = ui.painter().layout_no_wrap(
            self.label.to_owned(),
            egui::TextStyle::Button.resolve(ui.style()),
            Color32::PLACEHOLDER,
        );
        let height = self.size.height(t);
        let square = self.icon.is_some() && self.size.square();
        debug_assert!(
            self.icon.is_none() || !self.label.is_empty(),
            "an icon toggle requires a name"
        );
        let width = if square {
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
                lerp_color(t.colors.primary_soft, t.colors.row_selected, hv),
                t.colors.primary,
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
                rect,
                radius,
                Stroke::new(t.sizes.stroke, color),
                egui::StrokeKind::Inside,
            );
        }
        if square {
            if let Some(glyph) = self.icon {
                ui.painter().text(
                    rect.center(),
                    egui::Align2::CENTER_CENTER,
                    glyph,
                    crate::icons::font(self.size.icon(t)),
                    ink,
                );
            }
        } else {
            ui.painter()
                .galley(rect.center() - galley.size() * 0.5, galley, ink);
        }
        if live && response.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        response
    }
}
