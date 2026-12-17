//! A stack of headers that each show or hide a panel of content.
//!
//! [`Accordion`] draws the headers and panels and follows the WAI-ARIA accordion
//! pattern. Register items with [`AccordionBuilder::item`] inside the closure.
//! Let the accordion remember which items are open with [`Accordion::show`], or
//! keep the open keys yourself in an [`AccordionState`] with
//! [`Accordion::show_controlled`]. [`AccordionType`] chooses one open item or
//! many, and [`AccordionVariant`] the framing. Reach for it for an FAQ or a
//! settings page where most sections stay closed. For one standalone
//! disclosure use a collapsing header.

use crate::components::layout::collapsing::draw_animated_body;
use crate::tokens::Tokens;
use crate::{icons, lerp_color};
use egui::{pos2, vec2, Key, Modifiers, Response, Sense, Stroke, TextStyle, Ui, UiBuilder};
use std::hash::Hash;

/// Whether an [`Accordion`] permits one or multiple items open at once.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum AccordionType {
    /// At most one item is open. Opening another closes the first.
    Single {
        /// Whether clicking the open item closes it. When `false`, the open item stays open and one item is always open once one has been opened.
        collapsible: bool,
    },
    /// Any number of items can be expanded independently.
    Multiple,
}

impl Default for AccordionType {
    fn default() -> Self {
        Self::Single { collapsible: true }
    }
}

/// Visual framing for an [`Accordion`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum AccordionVariant {
    /// Bottom hairline divider under each item (shadcn default).
    #[default]
    Default,
    /// Rounded card container around all items with internal dividers.
    Bordered,
    /// Each item rendered inside its own bordered card separated by a gap.
    Separated,
}

/// Caller-owned open state for controlled [`Accordion::show_controlled`] usage.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AccordionState {
    /// Keys of currently expanded items.
    pub open_items: Vec<String>,
}

impl AccordionState {
    /// Create state for a single-expansion accordion.
    #[must_use]
    pub fn single(open: impl Into<Option<String>>) -> Self {
        Self {
            open_items: open.into().into_iter().collect(),
        }
    }

    /// Create state with multiple open item keys.
    #[must_use]
    pub fn multiple(open: impl IntoIterator<Item = impl Into<String>>) -> Self {
        Self {
            open_items: open.into_iter().map(Into::into).collect(),
        }
    }

    /// Returns `true` if `value` is currently expanded.
    #[must_use]
    pub fn is_open(&self, value: &str) -> bool {
        self.open_items.iter().any(|k| k == value)
    }

    /// Toggle `value` according to `kind`. Returns `true` if state changed.
    pub fn toggle(&mut self, value: &str, kind: AccordionType) -> bool {
        match kind {
            AccordionType::Single { collapsible } => {
                if self.is_open(value) {
                    if collapsible {
                        self.open_items.clear();
                        true
                    } else {
                        false
                    }
                } else {
                    self.open_items.clear();
                    self.open_items.push(value.to_owned());
                    true
                }
            }
            AccordionType::Multiple => {
                if let Some(pos) = self.open_items.iter().position(|k| k == value) {
                    self.open_items.remove(pos);
                } else {
                    self.open_items.push(value.to_owned());
                }
                true
            }
        }
    }
}

/// Coordinated disclosure group following the WAI-ARIA Accordion pattern.
///
/// Supports `ArrowDown` / `ArrowUp` (wrapping across enabled triggers),
/// `Home` / `End`, `Enter` / `Space` toggling, single (collapsible or
/// non-collapsible) and multiple expansion modes, `Default` / `Bordered` /
/// `Separated` visual styles, reduced-motion animations, and RTL layout.
///
/// # Keyboard
///
/// Tab reaches each enabled header in turn. Enter or Space toggles the focused
/// header. ArrowDown and ArrowUp move focus to the next and previous enabled
/// header and wrap at the ends, and Home and End jump to the first and last.
/// Disabled items are skipped.
///
/// # Accessibility
///
/// Each header is a `Role::Heading` at the level set by
/// [`heading_level`](Accordion::heading_level) (default 3), holding a button named
/// by the header text. The button reports whether it is expanded and points at
/// its panel as the element it controls. A disabled item is reported disabled.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// let mut state = tokito_ui::components::AccordionState::single(Some("item-1".into()));
/// let _ = tokito_ui::components::Accordion::new(ui, "faq")
///     .show_controlled(ui, &t, &mut state, |acc| {
///         acc.item("item-1", "Is it accessible?", |ui| {
///             ui.label("Yes, it follows the WAI-ARIA Accordion pattern.");
///         });
///         acc.item("item-2", "Is it themed?", |ui| {
///             ui.label("All colors and sizes come from Tokens.");
///         });
///     });
/// # });
/// ```
#[must_use]
#[derive(Clone, Debug)]
pub struct Accordion {
    id: egui::Id,
    kind: AccordionType,
    variant: AccordionVariant,
    disabled: bool,
    heading_level: usize,
}

/// Result returned by [`Accordion::show`] and [`Accordion::show_controlled`].
#[must_use]
pub struct AccordionResponse {
    /// Outer container response.
    pub response: Response,
    /// `true` if any item opened or closed this frame.
    pub changed: bool,
    /// Value key of the item toggled this frame, if any.
    pub toggled_item: Option<String>,
}

struct AccordionEntry<'a> {
    value: String,
    trigger: String,
    disabled: bool,
    content: Box<dyn FnOnce(&mut Ui) + 'a>,
}

/// Builder passed to the [`Accordion`] closure for registering items.
pub struct AccordionBuilder<'a> {
    entries: Vec<AccordionEntry<'a>>,
}

impl<'a> AccordionBuilder<'a> {
    /// Registers an enabled item. `value` is the key stored in [`AccordionState`] and reported as [`AccordionResponse::toggled_item`], so keep it unique and stable. `trigger` is the header text and `add_content` draws the panel when the item is open.
    pub fn item(&mut self, value: &str, trigger: &str, add_content: impl FnOnce(&mut Ui) + 'a) {
        self.item_disabled(value, trigger, false, add_content);
    }

    /// Registers an item like [`item`](AccordionBuilder::item), with `disabled` set to turn this one header off. A disabled header cannot be toggled or focused with the arrow keys.
    pub fn item_disabled(
        &mut self,
        value: &str,
        trigger: &str,
        disabled: bool,
        add_content: impl FnOnce(&mut Ui) + 'a,
    ) {
        self.entries.push(AccordionEntry {
            value: value.to_owned(),
            trigger: trigger.to_owned(),
            disabled,
            content: Box::new(add_content),
        });
    }
}

impl Accordion {
    /// Create a new accordion scoped to `ui` with a stable `id_source`.
    pub fn new(ui: &Ui, id_source: impl Hash + std::fmt::Debug) -> Self {
        Self {
            id: ui.make_persistent_id(id_source),
            kind: AccordionType::default(),
            variant: AccordionVariant::default(),
            disabled: false,
            heading_level: 3,
        }
    }

    /// Select single or multiple expansion mode.
    pub fn kind(mut self, kind: AccordionType) -> Self {
        self.kind = kind;
        self
    }

    /// Select the visual framing variant.
    pub fn variant(mut self, variant: AccordionVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Disable every item in the accordion.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Heading level announced on accordion item headers (`1..=6`, default `3`).
    pub fn heading_level(mut self, level: usize) -> Self {
        self.heading_level = level.clamp(1, 6);
        self
    }

    /// Render an uncontrolled accordion whose open keys persist in egui memory.
    pub fn show<'a>(
        self,
        ui: &mut Ui,
        t: &Tokens,
        default_open: &[&str],
        add_items: impl FnOnce(&mut AccordionBuilder<'a>),
    ) -> AccordionResponse {
        let state_id = self.id.with("state");
        let mut state = ui.data(|d| {
            d.get_temp::<AccordionState>(state_id)
                .unwrap_or_else(|| AccordionState::multiple(default_open.iter().copied()))
        });
        let resp = self.show_controlled(ui, t, &mut state, add_items);
        ui.data_mut(|d| d.insert_temp(state_id, state));
        resp
    }

    /// Render a controlled accordion backed by caller-owned [`AccordionState`].
    pub fn show_controlled<'a>(
        self,
        ui: &mut Ui,
        t: &Tokens,
        state: &mut AccordionState,
        add_items: impl FnOnce(&mut AccordionBuilder<'a>),
    ) -> AccordionResponse {
        let mut builder = AccordionBuilder {
            entries: Vec::new(),
        };
        add_items(&mut builder);

        let root_enabled = ui.is_enabled() && !self.disabled;
        let trigger_ids: Vec<(egui::Id, bool)> = builder
            .entries
            .iter()
            .map(|e| {
                (
                    self.id.with(("trigger", &e.value)),
                    root_enabled && !e.disabled,
                )
            })
            .collect();

        // WAI-ARIA Accordion APG: ArrowDown/ArrowUp/Home/End move focus between enabled triggers.
        let enabled_indices: Vec<usize> = trigger_ids
            .iter()
            .enumerate()
            .filter_map(|(i, (_, en))| (*en).then_some(i))
            .collect();
        if let Some(focused_id) = ui.memory(|m| m.focused()) {
            if let Some(pos) = enabled_indices
                .iter()
                .position(|&idx| trigger_ids[idx].0 == focused_id)
            {
                let next_pos = if crate::keyboard::composing(ui.ctx()) {
                    None
                } else {
                    ui.input_mut(|i| {
                        if i.consume_key(Modifiers::NONE, Key::ArrowDown) {
                            Some((pos + 1) % enabled_indices.len())
                        } else if i.consume_key(Modifiers::NONE, Key::ArrowUp) {
                            Some((pos + enabled_indices.len() - 1) % enabled_indices.len())
                        } else if i.consume_key(Modifiers::NONE, Key::Home) {
                            Some(0)
                        } else if i.consume_key(Modifiers::NONE, Key::End) {
                            Some(enabled_indices.len() - 1)
                        } else {
                            None
                        }
                    })
                };
                if let Some(np) = next_pos {
                    let target = trigger_ids[enabled_indices[np]].0;
                    ui.memory_mut(|m| {
                        m.move_focus(egui::FocusDirection::None);
                        m.request_focus(target);
                    });
                }
            }
        }

        let mut changed = false;
        let mut toggled_item = None;
        let count = builder.entries.len();

        let render_entries = |ui: &mut Ui,
                              entries: Vec<AccordionEntry<'a>>,
                              state: &mut AccordionState,
                              changed: &mut bool,
                              toggled_item: &mut Option<String>| {
            for (idx, entry) in entries.into_iter().enumerate() {
                let item_enabled = root_enabled && !entry.disabled;
                let trigger_id = self.id.with(("trigger", &entry.value));
                let heading_id = self.id.with(("heading", &entry.value));
                let body_id = self.id.with(("body", &entry.value));
                let is_open = state.is_open(&entry.value);
                let is_last = idx + 1 == count;

                let draw_item =
                    |ui: &mut Ui,
                     state: &mut AccordionState,
                     changed: &mut bool,
                     toggled_item: &mut Option<String>| {
                        let trigger_resp = draw_accordion_header(
                            ui,
                            t,
                            heading_id,
                            trigger_id,
                            body_id,
                            &entry.trigger,
                            is_open,
                            item_enabled,
                            self.heading_level,
                            self.variant != AccordionVariant::Default,
                        );
                        if item_enabled
                            && trigger_resp.clicked()
                            && state.toggle(&entry.value, self.kind)
                        {
                            *changed = true;
                            *toggled_item = Some(entry.value.clone());
                        }
                        let now_open = state.is_open(&entry.value);
                        crate::a11y::expanded(&trigger_resp, now_open);

                        let pad_x = if self.variant == AccordionVariant::Default {
                            0.0
                        } else {
                            t.spacing.s4
                        };
                        let _ = draw_animated_body(
                            ui,
                            t,
                            body_id,
                            trigger_id,
                            &entry.trigger,
                            now_open,
                            |ui| {
                                egui::Frame::new()
                                    .inner_margin(egui::Margin {
                                        left: pad_x as i8,
                                        right: pad_x as i8,
                                        top: 0,
                                        bottom: t.spacing.s3 as i8,
                                    })
                                    .show(ui, |ui| {
                                        ui.set_width((ui.available_width()).max(0.0));
                                        (entry.content)(ui);
                                    });
                            },
                        );
                    };

                match self.variant {
                    AccordionVariant::Default => {
                        draw_item(ui, state, changed, toggled_item);
                        let (sep, _) = ui.allocate_exact_size(
                            vec2(ui.available_width(), t.sizes.stroke),
                            Sense::hover(),
                        );
                        ui.painter().line_segment(
                            [sep.left_center(), sep.right_center()],
                            Stroke::new(t.sizes.stroke, t.colors.border),
                        );
                    }
                    AccordionVariant::Bordered => {
                        draw_item(ui, state, changed, toggled_item);
                        if !is_last {
                            let (sep, _) = ui.allocate_exact_size(
                                vec2(ui.available_width(), t.sizes.stroke),
                                Sense::hover(),
                            );
                            ui.painter().line_segment(
                                [sep.left_center(), sep.right_center()],
                                Stroke::new(t.sizes.stroke, t.colors.border),
                            );
                        }
                    }
                    AccordionVariant::Separated => {
                        egui::Frame::new()
                            .fill(t.colors.card)
                            .corner_radius(t.radius.rounding_md())
                            .stroke(Stroke::new(t.sizes.stroke, t.colors.border))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.spacing_mut().item_spacing.y = 0.0;
                                draw_item(ui, state, changed, toggled_item);
                            });
                        if !is_last {
                            ui.add_space(t.spacing.s2);
                        }
                    }
                }
            }
        };

        let response = ui
            .scope_builder(UiBuilder::new().id_salt(self.id), |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                match self.variant {
                    AccordionVariant::Bordered => {
                        egui::Frame::new()
                            .fill(t.colors.card)
                            .corner_radius(t.radius.rounding_md())
                            .stroke(Stroke::new(t.sizes.stroke, t.colors.border))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.spacing_mut().item_spacing.y = 0.0;
                                render_entries(
                                    ui,
                                    builder.entries,
                                    state,
                                    &mut changed,
                                    &mut toggled_item,
                                );
                            });
                    }
                    AccordionVariant::Default | AccordionVariant::Separated => {
                        render_entries(ui, builder.entries, state, &mut changed, &mut toggled_item);
                    }
                }
            })
            .response;

        AccordionResponse {
            response,
            changed,
            toggled_item,
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_accordion_header(
    ui: &mut Ui,
    t: &Tokens,
    heading_id: egui::Id,
    trigger_id: egui::Id,
    body_id: egui::Id,
    label: &str,
    open: bool,
    enabled: bool,
    heading_level: usize,
    padded: bool,
) -> Response {
    let pad_x = if padded { t.spacing.s4 } else { t.spacing.s1 };
    let font = TextStyle::Button.resolve(ui.style());
    let text_ink = if !enabled {
        t.colors.disabled_foreground
    } else {
        t.colors.foreground
    };
    let avail_w = ui.available_width();
    let max_text_w = (avail_w - pad_x * 2.0 - t.sizes.icon_md - t.spacing.s2).max(t.spacing.s6);
    let galley = crate::theme::elided_weighted_galley(
        ui,
        label,
        font.size,
        t.typography.weight_medium,
        text_ink,
        max_text_w,
    );
    let row_h = (galley.size().y + t.spacing.s3).max(t.sizes.control_lg);
    let size = crate::focus::target(t, vec2(avail_w, row_h));

    let resp = ui
        .scope_builder(
            UiBuilder::new()
                .id_salt(heading_id)
                .accessibility_role(egui::Role::Heading),
            |ui| {
                let h_uid = ui.unique_id();
                crate::a11y::node_by_id(ui.ctx(), h_uid, |n| {
                    n.set_level(heading_level.clamp(1, 6));
                });
                let sense = if enabled {
                    Sense::click()
                } else {
                    Sense::hover()
                };
                let (rect, _) = ui.allocate_exact_size(size, Sense::empty());
                let response = ui.interact(rect, trigger_id, sense);
                crate::a11y::describe(&response, egui::Role::Button, label);
                crate::a11y::expanded(&response, open);
                crate::a11y::set_controls(ui.ctx(), response.id, &[body_id]);
                if !enabled {
                    crate::a11y::disabled(&response);
                }
                if enabled && response.hovered() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                let pressed = enabled && response.is_pointer_button_down_on();
                let hv = if enabled {
                    crate::motion::hover(ui, response.id, response.hovered())
                } else {
                    0.0
                };
                let fill = if pressed {
                    t.colors.row_selected
                } else if hv > 0.0 {
                    t.colors.row_hover.gamma_multiply(hv)
                } else {
                    egui::Color32::TRANSPARENT
                };
                if fill.a() > 0 {
                    ui.painter().rect_filled(
                        rect.shrink(t.sizes.stroke),
                        t.radius.rounding_xs(),
                        fill,
                    );
                }
                let chevron_ink = if !enabled {
                    t.colors.disabled_foreground
                } else if pressed {
                    t.colors.primary
                } else {
                    lerp_color(t.colors.muted_foreground, t.colors.foreground, hv)
                };
                let chevron = if open {
                    icons::ph::CARET_UP
                } else {
                    icons::ph::CARET_DOWN
                };
                let rtl = crate::theme::is_rtl(ui.ctx());
                let text_size = galley.size();
                let text_pos = if rtl {
                    pos2(
                        rect.right() - pad_x - text_size.x,
                        rect.center().y - text_size.y * 0.5,
                    )
                } else {
                    pos2(rect.left() + pad_x, rect.center().y - text_size.y * 0.5)
                };
                ui.painter().galley(text_pos, galley, text_ink);
                if enabled && hv > 0.0 && !pressed {
                    let ul_y = text_pos.y + text_size.y;
                    ui.painter().line_segment(
                        [pos2(text_pos.x, ul_y), pos2(text_pos.x + text_size.x, ul_y)],
                        Stroke::new(t.sizes.stroke, t.colors.foreground.gamma_multiply(hv)),
                    );
                }
                let chevron_pos = if rtl {
                    pos2(rect.left() + pad_x + t.sizes.icon_sm * 0.5, rect.center().y)
                } else {
                    pos2(
                        rect.right() - pad_x - t.sizes.icon_sm * 0.5,
                        rect.center().y,
                    )
                };
                ui.painter().text(
                    chevron_pos,
                    egui::Align2::CENTER_CENTER,
                    chevron,
                    icons::font(t.sizes.icon_sm),
                    chevron_ink,
                );
                crate::focus::ring(ui, &response);
                response
            },
        )
        .inner;
    resp
}
