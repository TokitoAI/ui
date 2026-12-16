//! Single-select (radio) and multi-select (toolbar) toggle groups.
use super::{ActionSize, Orientation, ToggleVariant};
use crate::tokens::Tokens;
use egui::{pos2, vec2, Color32, Key, Modifiers, Rect, Response, Sense, Ui};

/// One item in a [`ToggleGroup`].
#[derive(Clone, Copy, Debug)]
#[must_use]
#[non_exhaustive]
pub struct ToggleGroupItem<'a> {
    pub label: &'a str,
    pub disabled: bool,
    pub icon: Option<&'a str>,
}

impl<'a> ToggleGroupItem<'a> {
    pub fn new(label: &'a str) -> Self {
        Self {
            label,
            disabled: false,
            icon: None,
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn icon(mut self, glyph: &'a str) -> Self {
        self.icon = Some(glyph);
        self
    }
}

/// A set of toggle buttons with one tab stop.
///
/// Single selection follows a radio keyboard: arrows move focus and selection.
/// Multiple selection follows a toolbar keyboard: arrows move focus, and
/// Space or Enter flips the focused item.
///
/// ```
/// # fn demo(ui: &mut egui::Ui, t: &tokito_ui::Tokens, selected: &mut usize) {
/// use tokito_ui::components::{ToggleGroup, ToggleGroupItem};
/// let items = [ToggleGroupItem::new("Day"), ToggleGroupItem::new("Week")];
/// let _ = ToggleGroup::new("range", "Range", &items).show_single(ui, t, selected);
/// # }
/// ```
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct ToggleGroup<'a> {
    id: egui::Id,
    label: &'a str,
    items: &'a [ToggleGroupItem<'a>],
    orientation: Orientation,
    variant: ToggleVariant,
    size: ActionSize,
    width: Option<f32>,
    enabled: bool,
}

impl<'a> ToggleGroup<'a> {
    pub fn new(
        id: impl std::hash::Hash + std::fmt::Debug,
        label: &'a str,
        items: &'a [ToggleGroupItem<'a>],
    ) -> Self {
        Self {
            id: egui::Id::unique(id),
            label,
            items,
            orientation: Orientation::Horizontal,
            variant: ToggleVariant::Default,
            size: ActionSize::Default,
            width: None,
            enabled: true,
        }
    }

    pub fn orientation(mut self, orientation: Orientation) -> Self {
        self.orientation = orientation;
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

    /// Split the cross-axis evenly. Without this, items size to their labels.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.enabled = !disabled;
        self
    }

    #[must_use]
    pub fn show_single(self, ui: &mut Ui, t: &Tokens, selected: &mut usize) -> Response {
        self.show(ui, t, true, selected, &mut [])
    }

    #[must_use]
    pub fn show_multiple(self, ui: &mut Ui, t: &Tokens, pressed: &mut [bool]) -> Response {
        let mut unused = 0;
        self.show(ui, t, false, &mut unused, pressed)
    }

    fn show(
        self,
        ui: &mut Ui,
        t: &Tokens,
        single: bool,
        selected: &mut usize,
        pressed: &mut [bool],
    ) -> Response {
        let live = ui.is_enabled() && self.enabled;
        let n = self.items.len();
        let height = self.size.height(t);
        let min = crate::focus::target(t, egui::Vec2::ZERO);
        let horizontal = self.orientation.horizontal();
        let rtl = crate::theme::is_rtl(ui.ctx()) && horizontal;
        let item_w = self.item_widths(ui, t, height);
        let cross = if let Some(width) = self.width {
            width.max(n as f32 * min.x)
        } else {
            item_w.iter().sum::<f32>().max(min.x)
        };
        let along = height.max(min.y);
        let size = if horizontal {
            vec2(cross, along)
        } else {
            vec2(
                along.max(cross.min(self.width.unwrap_or(along))),
                along * n.max(1) as f32,
            )
        };
        let (rect, mut response) =
            ui.allocate_exact_size(if n == 0 { egui::Vec2::ZERO } else { size }, Sense::hover());
        let role = if single {
            egui::Role::RadioGroup
        } else {
            egui::Role::Toolbar
        };
        crate::a11y::describe(&response, role, self.label);
        let opacity = if live { 1.0 } else { t.opacity.disabled };
        ui.painter().rect(
            rect,
            t.radius.rounding_sm(),
            t.colors.card.gamma_multiply(opacity),
            egui::Stroke::new(t.sizes.stroke, t.colors.border.gamma_multiply(opacity)),
            egui::StrokeKind::Inside,
        );
        if n == 0 {
            return response;
        }
        let ids: Vec<_> = (0..n).map(|i| self.id.with(i)).collect();
        let meta: Vec<_> = self
            .items
            .iter()
            .enumerate()
            .map(|(i, item)| (ids[i], item.label, live && !item.disabled))
            .collect();
        let anchor = if single {
            (*selected).min(n - 1)
        } else {
            pressed.iter().position(|on| *on).unwrap_or(0).min(n - 1)
        };
        let axis = if horizontal {
            crate::keyboard::Axis::Horizontal
        } else {
            crate::keyboard::Axis::Vertical
        };
        if let Some(next) =
            crate::keyboard::RovingFocus::new(self.id, axis).update(ui.ctx(), &meta, anchor)
        {
            if single && live && next != *selected {
                *selected = next;
                response.mark_changed();
            }
        }
        let focused = ui.memory(|m| m.focused());
        if live {
            if let Some(i) = ids.iter().position(|id| Some(*id) == focused) {
                let activate = ui.input_mut(|input| {
                    input.consume_key(Modifiers::NONE, Key::Enter)
                        || input.consume_key(Modifiers::NONE, Key::Space)
                });
                if activate && !self.items[i].disabled {
                    if single {
                        if *selected != i {
                            *selected = i;
                            response.mark_changed();
                        }
                    } else if i < pressed.len() {
                        pressed[i] = !pressed[i];
                        response.mark_changed();
                    }
                }
            }
        }
        let child = ui.new_child(crate::a11y::parent(
            egui::UiBuilder::new().max_rect(rect),
            response.id,
        ));
        let equal = self
            .width
            .map(|w| if horizontal { w / n as f32 } else { height });
        let mut cursor = if horizontal {
            if rtl {
                rect.right()
            } else {
                rect.left()
            }
        } else {
            rect.top()
        };
        for (i, item) in self.items.iter().enumerate() {
            let extent = equal.unwrap_or(item_w[i]);
            let seg = if horizontal {
                let x = if rtl { cursor - extent } else { cursor };
                if rtl {
                    cursor -= extent;
                } else {
                    cursor += extent;
                }
                Rect::from_min_size(pos2(x, rect.top()), vec2(extent, rect.height()))
            } else {
                let y = cursor;
                cursor += extent;
                Rect::from_min_size(pos2(rect.left(), y), vec2(rect.width(), extent))
            };
            let item_live = live && !item.disabled;
            let sense = if item_live {
                Sense::click()
            } else {
                Sense::hover()
            };
            let row = child.interact(seg, ids[i], sense);
            let on = if single {
                i == *selected
            } else {
                pressed.get(i).copied().unwrap_or(false)
            };
            if item_live && row.clicked() {
                if single {
                    if *selected != i {
                        *selected = i;
                        response.mark_changed();
                    }
                } else if i < pressed.len() {
                    pressed[i] = !on;
                    response.mark_changed();
                }
            }
            if single {
                crate::a11y::radio(&row, item.label, on);
            } else {
                crate::a11y::toggle(&row, item.label, on);
            }
            if !item_live {
                crate::a11y::disabled(&row);
            }
            let hv = crate::motion::hover(ui, ids[i], item_live && row.hovered());
            let fill = if on {
                t.colors.primary.gamma_multiply(opacity)
            } else if self.variant == ToggleVariant::Outline {
                t.colors.card.gamma_multiply(opacity)
            } else {
                t.colors.card_hover.gamma_multiply(hv * opacity)
            };
            ui.painter()
                .rect_filled(seg.shrink(t.sizes.stroke), t.radius.rounding_sm(), fill);
            let ink = if !item_live {
                t.colors.disabled_foreground
            } else if on {
                t.colors.primary_foreground
            } else {
                t.colors.foreground
            };
            ui.painter_at(seg).text(
                seg.center(),
                egui::Align2::CENTER_CENTER,
                item.label,
                egui::TextStyle::Button.resolve(ui.style()),
                ink,
            );
            crate::focus::ring_at(ui, &row, seg);
        }
        response
    }

    fn item_widths(&self, ui: &Ui, t: &Tokens, height: f32) -> Vec<f32> {
        let min = crate::focus::target(t, egui::Vec2::ZERO).x;
        self.items
            .iter()
            .map(|item| {
                let galley = ui.painter().layout_no_wrap(
                    item.label.to_owned(),
                    egui::TextStyle::Button.resolve(ui.style()),
                    Color32::PLACEHOLDER,
                );
                (galley.size().x + self.size.pad(t) * 2.0)
                    .max(min)
                    .max(height)
            })
            .collect()
    }
}
