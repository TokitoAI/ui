//! The [`Button`] builder, which draws every button in the actions module. The fixed-kind free
//! functions ([`text_button`](super::text_button), [`icon_text_button`](super::icon_text_button) and
//! their sized and stateful forms) are supported thin wrappers over it.
use super::{group, paint_spinner, ActionSize, ActionVariant, ButtonKind};
use crate::tokens::Tokens;
use crate::{icons, lerp_color};
use egui::{pos2, vec2, Color32, CornerRadius, Response, Sense, Stroke, Ui};

/// A labelled or icon-only button.
///
/// Pick the look with [`ActionVariant`] and the height with [`ActionSize`],
/// then add icons, a busy spinner or an invalid border as needed. Inside a
/// [`ButtonGroup`](super::ButtonGroup) the button joins its neighbours.
///
/// # Keyboard
///
/// Enter and Space activate a focused button. A disabled or busy button is
/// not in the tab order.
///
/// # Accessibility
///
/// The button reports a button role. Its name is [`Button::name`] if set,
/// otherwise the label. An icon button with neither is named by
/// [`crate::icons::accessible_name`] for its glyph, which is "More options"
/// for a glyph the library does not know. A busy button reports busy (not
/// disabled). A disabled button reports disabled, and [`Button::invalid`]
/// reports invalid. The frameless forms ([`ButtonFrame::OnHover`],
/// [`ButtonFrame::GhostHover`]) report only the role and name.
///
/// ```
/// # use tokito_ui::{components::{ActionVariant, Button}, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// if Button::new("Save").variant(ActionVariant::Default).show(ui, &t).clicked() {
///     // save the file
/// }
/// # });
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
    frame: ButtonFrame,
    glyph_px: Option<f32>,
    font: Option<(f32, f32)>,
    gap: Option<f32>,
    tab_stop: bool,
    kind: Option<ButtonKind>,
    flush: bool,
}

fn kind_variant(kind: ButtonKind) -> ActionVariant {
    match kind {
        ButtonKind::Primary => ActionVariant::Default,
        ButtonKind::Secondary => ActionVariant::Secondary,
        ButtonKind::Danger => ActionVariant::Destructive,
        ButtonKind::Ghost => ActionVariant::Ghost,
    }
}

impl<'a> Button<'a> {
    /// An enabled, framed button showing `label`, in the [`ActionVariant::Default`]
    /// look and [`ActionSize::Default`] size.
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
            frame: ButtonFrame::Chrome,
            glyph_px: None,
            font: None,
            gap: None,
            tab_stop: true,
            kind: None,
            flush: false,
        }
    }

    /// A square, icon-only button showing `glyph`, a [`crate::icons::ph`]
    /// constant, at [`ActionSize::Icon`]. Name it with [`Button::name`] when the
    /// default for the glyph is not specific enough.
    pub fn icon(glyph: &'a str) -> Self {
        Self::new("").leading_icon(glyph).size(ActionSize::Icon)
    }

    /// Choose the fill and border. The default is [`ActionVariant::Default`].
    pub fn variant(mut self, variant: ActionVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Take the look of a [`ButtonKind`], the same one [`text_button`](super::text_button) draws.
    /// It replaces [`Button::variant`]. A Ghost button draws `muted_foreground` ink unless
    /// [`Button::ink`] is set.
    pub fn kind(mut self, kind: ButtonKind) -> Self {
        self.kind = Some(kind);
        self
    }

    /// Puts the label's leading edge on the layout cursor, so the text lines up with the column
    /// edge. The leading padding moves into the gutter: the hover wash, focus ring and hit area
    /// reach that far past the leading edge. For Ghost and Link buttons under a stacked form.
    pub fn flush(mut self, flush: bool) -> Self {
        self.flush = flush;
        self
    }

    /// Choose the height, icon size and side padding. The default is
    /// [`ActionSize::Default`]. The icon sizes make the button square.
    pub fn size(mut self, size: ActionSize) -> Self {
        self.size = size;
        self
    }

    /// Draw `glyph`, a [`crate::icons::ph`] constant, on the inline start side
    /// of the label (the right in a right-to-left theme).
    pub fn leading_icon(mut self, glyph: &'a str) -> Self {
        self.leading = Some(glyph);
        self
    }

    /// Draw `glyph`, a [`crate::icons::ph`] constant, on the inline end side of the label.
    pub fn trailing_icon(mut self, glyph: &'a str) -> Self {
        self.trailing = Some(glyph);
        self
    }

    /// Show a 12 pt spinner before the content and ignore clicks while an
    /// action runs. The button leaves the Tab order and reports busy.
    pub fn busy(mut self, busy: bool) -> Self {
        self.busy = busy;
        self
    }

    /// Draw the disabled look (`card_hover` fill, `disabled_foreground` ink,
    /// no border), ignore clicks, leave the Tab order and report disabled.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Mark the button as failing validation: a `destructive` border, and the
    /// invalid state for assistive technology.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Set the narrowest the button gets, in points. The default is 0, so the
    /// button fits its content. Equal-weight buttons use it to share one width.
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

    /// Accessible name. Without it the name is the label, or for an icon button
    /// the glyph's default name from [`crate::icons::accessible_name`]. A
    /// button with no label and no glyph falls back to the English `"Button"`.
    pub fn name(mut self, name: &'a str) -> Self {
        self.name = Some(name);
        self
    }

    /// Frameless icon chrome. [`ButtonFrame::OnHover`] is `icon_button`;
    /// [`ButtonFrame::GhostHover`] is `ghost_icon_button`.
    pub fn frame(mut self, frame: ButtonFrame) -> Self {
        self.frame = frame;
        self
    }

    /// Glyph size, in points, for a frameless icon button. `icon_button` uses half its side,
    /// never below `icon_sm`.
    pub fn glyph_size(mut self, points: f32) -> Self {
        self.glyph_px = Some(points);
        self
    }

    /// Label size and weight. Small free-function buttons use the label size.
    pub fn label_font(mut self, size: f32, weight: f32) -> Self {
        self.font = Some((size, weight));
        self
    }

    /// Space between a small button's icon and its label.
    pub fn content_gap(mut self, gap: f32) -> Self {
        self.gap = Some(gap);
        self
    }

    /// Keep the button clickable but out of the Tab order. A notice drawn
    /// above a modal uses this, so Tab stays inside the dialog.
    pub(crate) fn tab_stop(mut self, on: bool) -> Self {
        self.tab_stop = on;
        self
    }

    fn sense(&self, sense: Sense) -> Sense {
        if self.tab_stop {
            sense
        } else {
            sense.difference(Sense::FOCUSABLE)
        }
    }

    /// Lay out and paint the button and return its [`Response`]; check it with `.clicked()`.
    /// A busy button never reports a click.
    #[must_use]
    pub fn show(self, ui: &mut Ui, t: &Tokens) -> Response {
        if self.frame != ButtonFrame::Chrome {
            return self.show_frameless(ui, t);
        }
        let variant = self.kind.map_or(self.variant, kind_variant);
        let parent_enabled = ui.is_enabled();
        let live = parent_enabled && !self.disabled && !self.busy;
        let height = self.height.unwrap_or_else(|| self.size.height(t));
        let icon_px = self.glyph_px.unwrap_or_else(|| self.size.icon(t));
        let pad = self.size.pad(t);
        let gap = self.gap.unwrap_or(t.spacing.s2);
        let galley = if self.label.is_empty() {
            None
        } else if let Some((size, weight)) = self.font {
            Some(crate::theme::weighted_galley(
                ui,
                self.label,
                size,
                weight,
                Color32::PLACEHOLDER,
            ))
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
        let spin_d = t.spacing.s3;
        let spin_gap = t.spacing.s2 - t.sizes.stroke;
        if self.busy {
            content += spin_d;
            pieces += 1.0;
        }
        if pieces > 1.0 {
            content += gap * (pieces - 1.0);
            if self.busy {
                content += spin_gap - gap;
            }
        }
        let square = self.label.is_empty() && (self.size.square() || self.leading.is_some());
        let width = if square {
            height.max(self.min_width)
        } else {
            (content + pad * 2.0).max(self.min_width)
        };
        let sense = if live { Sense::click() } else { Sense::hover() };
        let sense = self.sense(sense);
        let target = crate::focus::target(t, vec2(width, height));
        let (rect, mut response) = if self.flush && !square {
            // The leading padding hangs in the gutter: the label starts at the cursor, and the
            // button paints and takes clicks on the full rect.
            let (id, laid) = ui.allocate_space(vec2((target.x - pad).max(0.0), target.y));
            let full = if crate::theme::is_rtl(ui.ctx()) {
                egui::Rect::from_min_max(laid.min, pos2(laid.max.x + pad, laid.max.y))
            } else {
                egui::Rect::from_min_max(pos2(laid.min.x - pad, laid.min.y), laid.max)
            };
            (full, ui.interact(full, id, sense))
        } else {
            ui.allocate_exact_size(target, sense)
        };
        // In a justified column, paint the full clickable width.
        let rect = if ui.layout().horizontal_justify() {
            response.rect
        } else {
            rect
        };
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
        if self.disabled || !parent_enabled {
            crate::a11y::disabled(&response);
        }
        if self.invalid {
            crate::a11y::invalid(&response);
        }
        let hv = crate::motion::hover(ui, response.id, live && response.hovered());
        let pressed = live && response.is_pointer_button_down_on();
        let (fill, variant_ink, border) = chrome(t, variant, hv, pressed, !self.disabled);
        let own_ink = self.ink.or(if self.kind == Some(ButtonKind::Ghost) {
            Some(t.colors.muted_foreground)
        } else {
            None
        });
        let ink = if self.disabled || !parent_enabled {
            variant_ink
        } else {
            own_ink.unwrap_or(variant_ink)
        };
        let border = if self.invalid {
            Some(t.colors.destructive)
        } else {
            border
        };
        paint(ui, rect, fill, border, radius, t);
        if variant == ActionVariant::Link && (response.hovered() || response.has_focus()) {
            let y =
                rect.center().y + (galley.as_ref().map(|g| g.size().y).unwrap_or(icon_px) * 0.5);
            ui.painter().hline(
                (rect.center().x - content * 0.5)..=(rect.center().x + content * 0.5),
                y,
                Stroke::new(t.sizes.stroke, ink),
            );
        }
        let rtl = crate::theme::is_rtl(ui.ctx());
        let flush = self.flush && !square;
        let mut cursor = rect.center().x - content * 0.5;
        if rtl {
            cursor = rect.center().x + content * 0.5;
        }
        if flush {
            // Flush content sits on the column edge, even when the rect is wider than the content.
            cursor = if rtl {
                rect.max.x - pad
            } else {
                rect.min.x + pad
            };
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
        if self.busy {
            let x = if rtl { cursor - spin_d } else { cursor };
            if rtl {
                cursor -= spin_d + spin_gap;
            } else {
                cursor += spin_d + spin_gap;
            }
            paint_spinner(ui, t, pos2(x + spin_d * 0.5, rect.center().y), spin_d, ink);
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
        if live && response.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        response
    }

    fn show_frameless(self, ui: &mut Ui, t: &Tokens) -> Response {
        let side = self.height.unwrap_or_else(|| self.size.height(t));
        let glyph = self.leading.unwrap_or("");
        let (rect, response) = ui.allocate_exact_size(
            crate::focus::target(t, egui::Vec2::splat(side)),
            self.sense(Sense::click()),
        );
        group::ring_above(ui, &response, rect);
        let name = self.name.unwrap_or(icons::accessible_name(glyph));
        crate::a11y::describe(&response, egui::Role::Button, name);
        let hv = crate::motion::hover(ui, response.id, response.hovered());
        let pressed = response.is_pointer_button_down_on();
        let ghost = self.frame == ButtonFrame::GhostHover;
        let shown = if pressed { 1.0 } else { hv };
        if shown > 0.001 {
            let fill = match (ghost, pressed) {
                (true, true) => t.colors.row_selected,
                (true, false) => t.colors.row_hover,
                (false, true) => crate::theme::pressed(t.colors.card, t),
                (false, false) => t.colors.card,
            };
            ui.painter()
                .rect_filled(rect, t.radius.rounding_sm(), fill.gamma_multiply(shown));
            if !ghost {
                ui.painter().rect_stroke(
                    rect,
                    t.radius.rounding_sm(),
                    Stroke::new(t.sizes.stroke, t.colors.border.gamma_multiply(shown)),
                    egui::StrokeKind::Inside,
                );
            }
        }
        let px = self.glyph_px.unwrap_or(if ghost {
            t.sizes.icon_md
        } else {
            (side * 0.5).max(t.sizes.icon_sm)
        });
        let ink = self.ink.unwrap_or(t.colors.foreground);
        let mix = if ghost { hv } else { t.opacity.icon_hover * hv };
        ui.painter().text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            glyph,
            icons::font(px),
            lerp_color(ink, t.colors.foreground, mix),
        );
        if ghost && response.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        response
    }
}

/// How a frameless icon button paints. [`ButtonFrame::Chrome`] is the variant fill.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ButtonFrame {
    /// Variant fill and border.
    Chrome,
    /// No frame at rest. Hover paints a card fill and a border. The glyph is `side * 0.5`.
    OnHover,
    /// No frame at rest. Hover paints `row_hover` and no border. The glyph is `icon_md`.
    GhostHover,
}

/// The fill, ink and border of a framed button. A pressed button starts from its hover look: the
/// solid variants darken or lighten that fill toward `foreground`, and the see-through ones
/// take the pressed-row wash.
fn chrome(
    t: &Tokens,
    variant: ActionVariant,
    hv: f32,
    pressed: bool,
    live: bool,
) -> (Color32, Color32, Option<Color32>) {
    if !live {
        return (t.colors.card_hover, t.colors.disabled_foreground, None);
    }
    let mix = if pressed { 1.0 } else { hv };
    let solid = |fill: Color32| {
        if pressed {
            crate::theme::pressed(fill, t)
        } else {
            fill
        }
    };
    match variant {
        ActionVariant::Default => (
            solid(lerp_color(t.colors.primary, t.colors.primary_hover, mix)),
            t.colors.primary_foreground,
            None,
        ),
        ActionVariant::Secondary => (
            solid(lerp_color(t.colors.card, t.colors.card_hover, mix)),
            lerp_color(t.colors.subtle_foreground, t.colors.foreground, mix),
            Some(lerp_color(t.colors.border, t.colors.border_strong, mix)),
        ),
        ActionVariant::Destructive => (
            solid(lerp_color(
                t.colors.destructive,
                t.colors.destructive_hover,
                mix,
            )),
            t.colors.destructive_foreground,
            None,
        ),
        ActionVariant::Outline => (
            if pressed {
                t.colors.row_selected
            } else {
                Color32::TRANSPARENT
            },
            lerp_color(t.colors.foreground, t.colors.primary, mix),
            Some(lerp_color(t.colors.border, t.colors.border_strong, mix)),
        ),
        ActionVariant::Ghost => (
            if pressed {
                t.colors.row_selected
            } else {
                t.colors.row_hover.gamma_multiply(hv)
            },
            lerp_color(t.colors.foreground, t.colors.primary, mix),
            None,
        ),
        ActionVariant::Link => (
            Color32::TRANSPARENT,
            solid(lerp_color(t.colors.primary, t.colors.primary_hover, mix)),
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
            rect,
            radius,
            Stroke::new(t.sizes.stroke, color),
            egui::StrokeKind::Inside,
        );
    }
}
