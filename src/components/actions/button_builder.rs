//! Shadcn-style button builder. The older free functions stay as they are.
use super::{group, paint_spinner, ActionSize, ActionVariant};
use crate::tokens::Tokens;
use crate::{icons, lerp_color};
use egui::{pos2, vec2, Color32, CornerRadius, Response, Sense, Stroke, Ui};

/// A labelled or icon-only button.
///
/// Enter and Space activate a focused button. A disabled or busy button is
/// not in the tab order.
///
/// ```
/// # fn demo(ui: &mut egui::Ui, t: &tokito_ui::Tokens) {
/// let _ = tokito_ui::components::Button::new("Save")
///     .variant(tokito_ui::components::ActionVariant::Default)
///     .show(ui, t);
/// # }
/// ```
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct Button<'a> {
    label: &'a str,
    leading: Option<&'a str>,
    trailing: Option<&'a str>,
    variant: ActionVariant,
    size: ActionSize,
    busy: bool,
    disabled: bool,
    invalid: bool,
    min_width: f32,
    height: Option<f32>,
    ink: Option<Color32>,
    name: Option<&'a str>,
}

impl<'a> Button<'a> {
    pub fn new(label: &'a str) -> Self {
        Self {
            label,
            leading: None,
            trailing: None,
            variant: ActionVariant::Default,
            size: ActionSize::Default,
            busy: false,
            disabled: false,
            invalid: false,
            min_width: 0.0,
            height: None,
            ink: None,
            name: None,
        }
    }

    pub fn icon(glyph: &'a str) -> Self {
        Self::new("").leading_icon(glyph).size(ActionSize::Icon)
    }

    pub fn variant(mut self, variant: ActionVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn size(mut self, size: ActionSize) -> Self {
        self.size = size;
        self
    }

    pub fn leading_icon(mut self, glyph: &'a str) -> Self {
        self.leading = Some(glyph);
        self
    }

    pub fn trailing_icon(mut self, glyph: &'a str) -> Self {
        self.trailing = Some(glyph);
        self
    }

    pub fn busy(mut self, busy: bool) -> Self {
        self.busy = busy;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    pub fn min_width(mut self, min_width: f32) -> Self {
        self.min_width = min_width;
        self
    }

    /// Painted height before the minimum hit target is applied.
    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height);
        self
    }

    /// Glyph and label colour. The fill still comes from the variant.
    pub fn ink(mut self, ink: Color32) -> Self {
        self.ink = Some(ink);
        self
    }

    /// Accessible name. The English fallback for an unnamed icon button is `"Button"`.
    pub fn name(mut self, name: &'a str) -> Self {
        self.name = Some(name);
        self
    }

    #[must_use]
    pub fn show(self, ui: &mut Ui, t: &Tokens) -> Response {
        let shown = ui.is_enabled() && !self.disabled;
        let live = shown && !self.busy;
        let height = self.height.unwrap_or_else(|| self.size.height(t));
        let icon_px = self.size.icon(t);
        let pad = self.size.pad(t);
        let gap = t.spacing.s2;
        let galley = if self.label.is_empty() {
            None
        } else {
            Some(ui.painter().layout_no_wrap(
                self.label.to_owned(),
                egui::TextStyle::Button.resolve(ui.style()),
                Color32::PLACEHOLDER,
            ))
        };
        let text_w = galley.as_ref().map(|g| g.size().x).unwrap_or(0.0);
        let mut pieces = 0.0;
        let mut content = 0.0;
        if self.leading.is_some() {
            content += icon_px;
            pieces += 1.0;
        }
        if text_w > 0.0 {
            content += text_w;
            pieces += 1.0;
        }
        if self.trailing.is_some() {
            content += icon_px;
            pieces += 1.0;
        }
        if self.busy {
            content += icon_px;
            pieces += 1.0;
        }
        if pieces > 1.0 {
            content += gap * (pieces - 1.0);
        }
        let square = self.size.square() || (self.label.is_empty() && self.leading.is_some());
        let width = if square {
            height.max(self.min_width)
        } else {
            (content + pad * 2.0).max(self.min_width)
        };
        let sense = if live { Sense::click() } else { Sense::hover() };
        let (rect, mut response) =
            ui.allocate_exact_size(crate::focus::target(t, vec2(width, height)), sense);
        if self.busy {
            response.flags -= egui::response::Flags::CLICKED;
            response.flags -= egui::response::Flags::FAKE_PRIMARY_CLICKED;
        }
        let radius = group::claim(ui.ctx(), t.radius.sm as u8);
        group::ring_above(ui, &response, rect);
        let name = self.name.unwrap_or(if self.label.is_empty() {
            self.leading
                .or(self.trailing)
                .map(icons::accessible_name)
                .unwrap_or("Button")
        } else {
            self.label
        });
        crate::a11y::button(&response, name);
        if self.busy {
            crate::a11y::busy(&response);
            crate::a11y::node(&response, |node| node.clear_disabled());
        }
        if !shown {
            crate::a11y::disabled(&response);
        }
        if self.invalid {
            crate::a11y::invalid(&response);
        }
        let hv = crate::motion::hover(ui, response.id, shown && response.hovered());
        let pressed = live && response.is_pointer_button_down_on();
        let (fill, variant_ink, border) = chrome(t, self.variant, hv, pressed, shown);
        let ink = self.ink.unwrap_or(variant_ink);
        let border = if self.invalid {
            Some(t.colors.destructive)
        } else {
            border
        };
        paint(ui, rect, fill, border, radius, t);
        if self.variant == ActionVariant::Link && (response.hovered() || response.has_focus()) {
            let y =
                rect.center().y + (galley.as_ref().map(|g| g.size().y).unwrap_or(icon_px) * 0.5);
            ui.painter().hline(
                (rect.center().x - content * 0.5)..=(rect.center().x + content * 0.5),
                y,
                Stroke::new(t.sizes.stroke, ink),
            );
        }
        let rtl = crate::theme::is_rtl(ui.ctx());
        let mut cursor = rect.center().x - content * 0.5;
        if rtl {
            cursor = rect.center().x + content * 0.5;
        }
        let advance = |cursor: &mut f32, w: f32| {
            let x = if rtl { *cursor - w } else { *cursor };
            if rtl {
                *cursor -= w + gap;
            } else {
                *cursor += w + gap;
            }
            x
        };
        let spin = if self.busy { icon_px } else { 0.0 };
        if self.busy {
            let x = advance(&mut cursor, spin);
            paint_spinner(ui, t, pos2(x + spin * 0.5, rect.center().y), icon_px, ink);
        }
        if let Some(glyph) = self.leading {
            let x = advance(&mut cursor, icon_px);
            ui.painter().text(
                pos2(x + if rtl { icon_px } else { 0.0 }, rect.center().y),
                if rtl {
                    egui::Align2::RIGHT_CENTER
                } else {
                    egui::Align2::LEFT_CENTER
                },
                glyph,
                icons::font(icon_px),
                ink,
            );
        }
        if let Some(galley) = galley {
            let x = advance(&mut cursor, galley.size().x);
            ui.painter().galley(
                pos2(x, rect.center().y - galley.size().y * 0.5),
                galley,
                ink,
            );
        }
        if let Some(glyph) = self.trailing {
            let x = advance(&mut cursor, icon_px);
            ui.painter().text(
                pos2(x + if rtl { icon_px } else { 0.0 }, rect.center().y),
                if rtl {
                    egui::Align2::RIGHT_CENTER
                } else {
                    egui::Align2::LEFT_CENTER
                },
                glyph,
                icons::font(icon_px),
                ink,
            );
        }
        if shown && response.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        response
    }
}

fn chrome(
    t: &Tokens,
    variant: ActionVariant,
    hv: f32,
    pressed: bool,
    live: bool,
) -> (Color32, Color32, Option<Color32>) {
    if !live {
        return (
            t.colors.card_hover,
            t.colors.disabled_foreground,
            Some(t.colors.border),
        );
    }
    let mix = if pressed { 1.0 } else { hv };
    match variant {
        ActionVariant::Default => (
            lerp_color(t.colors.primary, t.colors.primary_hover, mix),
            t.colors.primary_foreground,
            None,
        ),
        ActionVariant::Secondary => (
            lerp_color(t.colors.card, t.colors.card_hover, mix),
            lerp_color(t.colors.subtle_foreground, t.colors.foreground, mix),
            Some(lerp_color(t.colors.border, t.colors.border_strong, mix)),
        ),
        ActionVariant::Destructive => (
            lerp_color(t.colors.destructive, t.colors.destructive_hover, mix),
            t.colors.destructive_foreground,
            None,
        ),
        ActionVariant::Outline => (
            Color32::TRANSPARENT,
            lerp_color(t.colors.foreground, t.colors.primary, mix),
            Some(lerp_color(t.colors.border, t.colors.border_strong, mix)),
        ),
        ActionVariant::Ghost => (
            t.colors.row_hover.gamma_multiply(mix),
            lerp_color(t.colors.foreground, t.colors.primary, mix),
            None,
        ),
        ActionVariant::Link => (
            Color32::TRANSPARENT,
            lerp_color(t.colors.primary, t.colors.primary_hover, mix),
            None,
        ),
    }
}

fn paint(
    ui: &Ui,
    rect: egui::Rect,
    fill: Color32,
    border: Option<Color32>,
    radius: CornerRadius,
    t: &Tokens,
) {
    ui.painter().rect_filled(rect, radius, fill);
    if let Some(color) = border {
        ui.painter().rect_stroke(
            rect.shrink(t.sizes.stroke * 0.5),
            radius,
            Stroke::new(t.sizes.stroke, color),
            egui::StrokeKind::Outside,
        );
    }
}
