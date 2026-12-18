//! Single-select (radio) and multi-select (toolbar) toggle groups.
use super::{group, ActionSize, Orientation, ToggleVariant};
use crate::tokens::Tokens;
use egui::{pos2, vec2, Color32, Key, Modifiers, Rect, Response, Sense, Ui};

/// One item in a [`ToggleGroup`]: a label, an optional icon and a disabled flag.
///
/// [`ToggleGroupItem::icon_named`] makes an icon-only item: the glyph alone is drawn, and the name
/// is the accessible name, the tooltip and the typeahead text.
#[derive(Clone, Copy, Debug)]
#[must_use]
#[non_exhaustive]
pub struct ToggleGroupItem<'a> {
    /// The text drawn in the item. It is also the item's accessible name and its typeahead text.
    /// An icon-only item (see [`ToggleGroupItem::icon_named`]) does not draw it, but keeps it as
    /// the accessible name, the tooltip and the typeahead text.
    pub label: &'a str,
    /// Whether the item ignores clicks and is skipped by keyboard navigation.
    pub disabled: bool,
    /// A [`crate::icons::ph`] glyph drawn before the label, when there is one.
    pub icon: Option<&'a str>,
    /// Whether the item draws only its icon, and shows `label` as a tooltip instead.
    pub icon_only: bool,
}

impl<'a> ToggleGroupItem<'a> {
    /// An enabled item showing `label`, with no icon.
    pub fn new(label: &'a str) -> Self {
        Self {
            label,
            disabled: false,
            icon: None,
            icon_only: false,
        }
    }

    /// Say whether the item is disabled. A disabled item is drawn in the disabled ink, ignores
    /// clicks and is skipped by the arrow keys.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Draw `glyph`, a [`crate::icons::ph`] constant, before the label.
    pub fn icon(mut self, glyph: &'a str) -> Self {
        self.icon = Some(glyph);
        self
    }

    /// An icon-only item that shows `glyph` and is named `name`. `name` is required (an empty
    /// one trips a debug assertion).
    ///
    /// Only the glyph is drawn, like [`icon_button`](super::icon_button). `name` is the item's
    /// accessible name and its tooltip, and it is what typing in the group matches: typing the
    /// start of `name` focuses the item, as for a labelled one.
    pub fn icon_named(glyph: &'a str, name: &'a str) -> Self {
        Self {
            label: name,
            disabled: false,
            icon: Some(glyph),
            icon_only: true,
        }
    }
}

/// A set of toggle buttons with one tab stop.
///
/// Single selection follows a radio keyboard: arrows move focus and selection.
/// Multiple selection follows a toolbar keyboard: arrows move focus, and
/// Space or Enter flips the focused item.
///
/// Use [`ToggleGroup::show_single`] for an exclusive choice such as a time
/// range, and [`ToggleGroup::show_multiple`] for independent switches such as
/// text styles. The items share one bordered frame and split it into
/// segments. The caller owns the state and passes it in on every frame.
///
/// # Keyboard
///
/// The group is one tab stop: Tab reaches the selected item (the first
/// pressed one in multiple mode), and the other items are skipped. Left and
/// Right move focus in a horizontal group, Up and Down in a vertical one
/// (Left and Right swap in a right-to-left theme). Home, End, PageUp and
/// PageDown jump, and typing the start of a label focuses the next match (an icon-only item
/// matches on its name).
/// Movement wraps at the ends and skips disabled items.
///
/// In single mode, moving focus also selects the item, and Enter or Space
/// selects the focused one. In multiple mode, moving focus changes nothing
/// and Enter or Space flips the focused item.
///
/// # Accessibility
///
/// A single-selection group reports a radio group and each item a radio
/// button with a checked state. A multiple-selection group reports a toolbar
/// and each item a button with a pressed state. The group is named by its
/// `label` and each item by its own. A disabled item reports disabled.
///
/// ```
/// # use tokito_ui::{components::{ToggleGroup, ToggleGroupItem}, Tokens};
/// # let mut selected = 0usize;
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// let items = [ToggleGroupItem::new("Day"), ToggleGroupItem::new("Week")];
/// let response = ToggleGroup::new("range", "Range", &items).show_single(ui, &t, &mut selected);
/// if response.changed() {
///     // `selected` now holds the new index
/// }
/// # });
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
    /// A horizontal group of `items`. `label` is the group's accessible name.
    ///
    /// `id` keys the group's focus state and each item's id through
    /// [`egui::Id::unique`], so two groups on screen need different ids.
    /// Items are as wide as their content, in the default variant and size.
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

    /// Lay the items out in a row (the default) or a column.
    pub fn orientation(mut self, orientation: Orientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// Choose the resting chrome of the items. The default is [`ToggleVariant::Default`].
    pub fn variant(mut self, variant: ToggleVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Choose the item height, icon size and padding. The default is [`ActionSize::Default`].
    pub fn size(mut self, size: ActionSize) -> Self {
        self.size = size;
        self
    }

    /// Fix the group's width in points. A horizontal group divides it evenly
    /// between the items. A vertical group makes every item that wide.
    /// Without this, each item is as wide as its content, and at least
    /// `sizes.target_size` (24 pt).
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// Disable every item and dim the group's frame to `opacity.disabled`.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.enabled = !disabled;
        self
    }

    /// Show the group as radio buttons, one selected at a time.
    ///
    /// `selected` is the index of the chosen item. The group writes a new
    /// index when the user clicks an item or moves to it with the keyboard,
    /// and marks the returned [`Response`] as [changed](Response::changed).
    /// An index past the end of the items selects nothing.
    ///
    /// ```
    /// # use tokito_ui::{components::{ToggleGroup, ToggleGroupItem, ToggleVariant}, Tokens};
    /// # let mut selected = 1usize;
    /// # egui::__run_test_ui(|ui| {
    /// let t = Tokens::dark();
    /// let items = [
    ///     ToggleGroupItem::new("Day"),
    ///     ToggleGroupItem::new("Week"),
    ///     ToggleGroupItem::new("Month").disabled(true),
    /// ];
    /// ToggleGroup::new("range-outline", "Range", &items)
    ///     .variant(ToggleVariant::Outline)
    ///     .show_single(ui, &t, &mut selected);
    /// # });
    /// ```
    #[must_use]
    pub fn show_single(self, ui: &mut Ui, t: &Tokens, selected: &mut usize) -> Response {
        self.show(ui, t, true, selected, &mut [])
    }

    /// Show the group as independent toggles, any number pressed.
    ///
    /// `pressed[i]` is whether item `i` is pressed. The group flips it when
    /// the user clicks the item or presses Enter or Space on it, and marks the
    /// returned [`Response`] as [changed](Response::changed). An item
    /// past the end of the slice reads as unpressed and cannot be flipped.
    ///
    /// ```
    /// # use tokito_ui::{components::{ToggleGroup, ToggleGroupItem}, icons::ph, Tokens};
    /// # let mut styles = [true, false];
    /// # egui::__run_test_ui(|ui| {
    /// let t = Tokens::dark();
    /// let items = [
    ///     ToggleGroupItem::new("Bold").icon(ph::TEXT_B),
    ///     ToggleGroupItem::new("Italic").icon(ph::TEXT_ITALIC),
    /// ];
    /// ToggleGroup::new("styles", "Text style", &items).show_multiple(ui, &t, &mut styles);
    /// # });
    /// ```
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
        let horizontal = self.orientation.horizontal();
        let rtl = crate::theme::is_rtl(ui.ctx()) && horizontal;
        let min_side = crate::focus::target(t, egui::Vec2::ZERO).x;
        let item_h = self.size.height(t).max(min_side);
        let content_w = self.content_widths(ui, t);
        let (group_w, extents) = if horizontal {
            if let Some(width) = self.width {
                let each = if n == 0 { width } else { width / n as f32 };
                (width, vec![each; n])
            } else {
                (
                    content_w.iter().sum::<f32>().max(min_side),
                    content_w.clone(),
                )
            }
        } else {
            let width = self
                .width
                .unwrap_or_else(|| content_w.iter().copied().fold(min_side, f32::max));
            (width, vec![item_h; n])
        };
        let group_h = if horizontal {
            item_h
        } else {
            item_h * n.max(1) as f32
        };
        let size = if n == 0 {
            egui::Vec2::ZERO
        } else {
            vec2(group_w, group_h)
        };
        let (rect, mut response) = ui.allocate_exact_size(size, Sense::hover());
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
            .map(|(i, item)| (ids[i], item_name(item), live && !item.disabled))
            .collect();
        let anchor = if single {
            (*selected).min(n - 1)
        } else {
            pressed.iter().position(|on| *on).unwrap_or(0).min(n - 1)
        };
        let tab_stop = crate::keyboard::RovingFocus::tab_stop(ui.ctx(), &meta, anchor);
        let axis = if horizontal {
            crate::keyboard::Axis::Horizontal
        } else {
            crate::keyboard::Axis::Vertical
        };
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
        let mut rings = Vec::new();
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
            let extent = extents[i];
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
            let sense = match (item_live, tab_stop == Some(i)) {
                (false, _) => Sense::hover(),
                (true, true) => Sense::click(),
                (true, false) => Sense::CLICK,
            };
            let row = child.interact(seg, ids[i], sense);
            if row.clicked() {
                child.memory_mut(|m| m.request_focus(ids[i]));
            }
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
            let name = item_name(item);
            if single {
                crate::a11y::radio(&row, name, on);
            } else {
                crate::a11y::toggle(&row, name, on);
            }
            if !item_live {
                crate::a11y::disabled(&row);
            }
            let hv = crate::motion::hover(ui, ids[i], item_live && row.hovered());
            let item_opacity = if item_live {
                opacity
            } else {
                t.opacity.disabled
            };
            let fill = if on {
                t.colors.primary.gamma_multiply(item_opacity)
            } else if self.variant == ToggleVariant::Outline {
                t.colors.card.gamma_multiply(opacity)
            } else {
                t.colors.card_hover.gamma_multiply(hv * opacity)
            };
            // The pill sits inside the group's border on both axes, whichever way the group runs.
            ui.painter().rect_filled(
                seg.shrink(t.sizes.stroke + t.spacing.half),
                t.radius.rounding_sm(),
                fill,
            );
            let ink = if !item_live && on {
                // A pale pill carries the theme's own text colour: the disabled grey would vanish.
                t.colors.foreground
            } else if !item_live {
                t.colors.disabled_foreground
            } else if on {
                t.colors.primary_foreground
            } else {
                t.colors.foreground
            };
            let icon_px = self.size.icon(t);
            let glyph = item.icon.filter(|g| !g.is_empty());
            let text = if item.label.is_empty() || item.icon_only {
                None
            } else {
                Some(item.label)
            };
            let rtl_item = crate::theme::is_rtl(ui.ctx());
            let icon_room = if glyph.is_some() {
                icon_px + t.spacing.s1
            } else {
                0.0
            };
            let label_galley = text.map(|s| {
                crate::components::elided(
                    ui,
                    s,
                    egui::TextStyle::Button.resolve(ui.style()),
                    Color32::PLACEHOLDER,
                    (seg.width() - self.size.pad(t) * 2.0 - icon_room).max(0.0),
                )
            });
            let content_w = label_galley.as_ref().map_or(0.0, |g| g.size().x)
                + if glyph.is_some() { icon_px } else { 0.0 }
                + if glyph.is_some() && label_galley.is_some() {
                    t.spacing.s1
                } else {
                    0.0
                };
            let mut x = seg.center().x - content_w * 0.5;
            if rtl_item {
                x = seg.center().x + content_w * 0.5;
            }
            if let Some(glyph) = glyph {
                let gx = if rtl_item { x - icon_px } else { x };
                ui.painter_at(seg).text(
                    pos2(gx + if rtl_item { icon_px } else { 0.0 }, seg.center().y),
                    if rtl_item {
                        egui::Align2::RIGHT_CENTER
                    } else {
                        egui::Align2::LEFT_CENTER
                    },
                    glyph,
                    crate::icons::font(icon_px),
                    ink,
                );
                if rtl_item {
                    x = gx - t.spacing.s1;
                } else {
                    x += icon_px + t.spacing.s1;
                }
            }
            if let Some(galley) = label_galley {
                let pos = pos2(
                    if rtl_item { x - galley.size().x } else { x },
                    seg.center().y - galley.size().y * 0.5,
                );
                ui.painter_at(seg).galley(pos, galley, ink);
            }
            if item.icon_only {
                if item_live {
                    row.clone().on_hover_text(item.label);
                } else {
                    row.clone().on_disabled_hover_text(item.label);
                }
            }
            rings.push((row, seg));
        }
        // The Tab stop was chosen before the items were drawn; this moves focus between them.
        if let Some(next) =
            crate::keyboard::RovingFocus::new(self.id, axis).update(ui.ctx(), &meta, anchor)
        {
            ui.ctx().request_repaint();
            if single && live && next != *selected {
                *selected = next;
                response.mark_changed();
            }
        }
        for (row, seg) in rings {
            group::ring_above(ui, &row, seg);
        }
        response
    }

    fn content_widths(&self, ui: &Ui, t: &Tokens) -> Vec<f32> {
        let min_side = crate::focus::target(t, egui::Vec2::ZERO).x;
        self.items
            .iter()
            .map(|item| {
                let label = if item.icon_only { "" } else { item.label };
                let galley = ui.painter().layout_no_wrap(
                    label.to_owned(),
                    egui::TextStyle::Button.resolve(ui.style()),
                    Color32::PLACEHOLDER,
                );
                let icon = if item.icon.is_some() {
                    self.size.icon(t)
                } else {
                    0.0
                };
                (galley.size().x + icon + self.size.pad(t) * 2.0).max(min_side)
            })
            .collect()
    }
}

fn item_name<'a>(item: &ToggleGroupItem<'a>) -> &'a str {
    debug_assert!(
        !item.label.is_empty(),
        "an icon-only toggle group item requires a name"
    );
    item.label
}
