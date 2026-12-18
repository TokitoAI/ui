//! Controls for a yes/no value or one pick from a short list.
//!
//! [`check_field`] is a checkbox that also shows a mixed state, [`switch_field`]
//! is an on/off switch, and [`radio_group`] picks one of a few choices. Each
//! takes a [`Control`] so it can sit in a [`field`](fn@crate::components::field). For a long
//! list use [`native_select`](fn@crate::components::native_select) instead, which takes the
//! same [`Choice`] values.
use super::Control;
use crate::{a11y, focus, keyboard, theme, Tokens};
use egui::{pos2, vec2, Align, Rect, Response, Role, Sense, Stroke, TextStyle, Ui};
use std::hash::Hash;

/// The value of a [`check_field`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum CheckState {
    /// Unchecked. The default.
    #[default]
    Off,
    /// Checked.
    On,
    /// Partly checked: some, not all, of the items a parent checkbox stands
    /// for are on. A click turns it `On`.
    Mixed,
}
/// Draws a checkbox with a label that can also show [`CheckState::Mixed`], for
/// a parent box over a list of children. Returns the row's response;
/// `.changed()` is true on the frame the user flips it.
///
/// A click flips `Off` and `Mixed` to `On` and `On` to `Off`. The label is the
/// control's name; the description is drawn under it unless the box sits in a
/// [`field`](fn@crate::components::field), which draws it instead. With `read_only` the box
/// can be focused but not changed. Use [`checkbox`](fn@crate::components::checkbox) for a
/// plain `bool`.
///
/// # Keyboard
///
/// Space toggles the focused box. Enter does not.
///
/// # Accessibility
///
/// The role is `CheckBox`, named by the control's name. The toggled state is
/// reported as false, true or mixed, and the node carries the description and
/// the required, read-only, disabled and invalid states.
///
/// ```
/// # use tokito_ui::{components::*, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// let mut v = CheckState::Off;
/// check_field(
///     ui,
///     &t,
///     Control::new(ui.scope_id().with("layers"), "All layers"),
///     &mut v,
/// );
/// # });
/// ```
pub fn check_field(ui: &mut Ui, t: &Tokens, c: Control<'_>, value: &mut CheckState) -> Response {
    let r = ui
        .add_enabled_ui(c.enabled, |ui| {
            super::checkbox::check_row(
                ui,
                t,
                c,
                value,
                if c.grouped || c.description.is_empty() {
                    None
                } else {
                    Some(c.description)
                },
                c.size.height(t),
            )
        })
        .inner;
    c.decorate(ui, &r, Role::CheckBox);

    r
}
/// Where a [`switch_field`] gets its visible label.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum SwitchLabel {
    /// The control's name is drawn beside the switch.
    Visible,
    /// Nothing is drawn beside the switch; the caller supplies the label, for
    /// example with [`field`](fn@crate::components::field). The control's name is still the
    /// accessible name.
    External,
}
/// Draws an on/off switch and returns its response; `.changed()` is true on
/// the frame the user flips it. The knob slides over the theme's fast motion
/// time.
///
/// Use [`SwitchLabel::Visible`] to draw the control's name beside the switch.
/// With `read_only` the switch can be focused but not flipped. Use
/// [`toggle`](fn@crate::components::toggle) for a switch with a plain label and no
/// [`Control`].
///
/// # Keyboard
///
/// Space or Enter flips the focused switch, as egui turns both into a click.
///
/// # Accessibility
///
/// The role is `Switch`, named by the control's name, with the on state
/// reported as checked. The node also carries the description and the
/// required, read-only, disabled and invalid states.
///
/// ```
/// # use tokito_ui::{components::*, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// let mut v = false;
/// switch_field(
///     ui,
///     &t,
///     Control::new(ui.scope_id().with("sync"), "Sync"),
///     SwitchLabel::Visible,
///     &mut v,
/// );
/// # });
/// ```
pub fn switch_field(
    ui: &mut Ui,
    t: &Tokens,
    c: Control<'_>,
    label: SwitchLabel,
    value: &mut bool,
) -> Response {
    let height = c.size.height(t);
    let track = egui::vec2(
        height,
        height * (t.sizes.icon_md + t.spacing.half) / t.sizes.control_md,
    );
    let galley = ui.painter().layout_no_wrap(
        if label == SwitchLabel::Visible {
            c.name
        } else {
            ""
        }
        .to_owned(),
        egui::TextStyle::Body.resolve(ui.style()),
        t.colors.foreground,
    );
    let width = track.x
        + if label == SwitchLabel::Visible {
            t.spacing.s2 + galley.size().x
        } else {
            0.0
        };
    let mut r = ui
        .add_enabled_ui(c.enabled, |ui| {
            let (_, rect) = ui.allocate_space(focus::target(t, egui::vec2(width, height)));
            ui.interact(rect, c.id, egui::Sense::click())
        })
        .inner;
    if r.clicked() && !c.read_only {
        *value = !*value;
        r.mark_changed();
    }
    let rtl = theme::is_rtl(ui.ctx());
    let x = if rtl {
        r.rect.right() - track.x
    } else {
        r.rect.left()
    };
    let rail = egui::Rect::from_min_size(egui::pos2(x, r.rect.center().y - track.y / 2.0), track);
    let on = crate::motion::animate(ui.ctx(), r.id, *value, t.motion.fast);
    let pos = if rtl { 1.0 - on } else { on };
    let mut painter = ui.painter().clone();
    painter.multiply_opacity(if r.enabled() { 1.0 } else { t.opacity.disabled });
    let mut fill = crate::lerp_color(t.colors.border_strong, t.colors.primary, on);
    if !c.read_only && r.is_pointer_button_down_on() {
        fill = theme::pressed(fill, t);
    }
    painter.rect_filled(rail, rail.height() / 2.0, fill);
    if c.validation.message().is_some() || (r.hovered() && !c.read_only) {
        painter.rect_stroke(
            rail,
            rail.height() / 2.0,
            egui::Stroke::new(t.sizes.stroke, c.validation.border(t, t.colors.foreground)),
            egui::StrokeKind::Inside,
        );
    }
    if r.hovered() && !c.read_only {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    painter.circle_filled(
        egui::pos2(
            egui::lerp(
                (rail.left() + track.y / 2.0)..=(rail.right() - track.y / 2.0),
                pos,
            ),
            rail.center().y,
        ),
        track.y / 2.0 - t.sizes.stroke_medium,
        t.colors.switch_thumb,
    );
    if label == SwitchLabel::Visible {
        let x = if rtl {
            r.rect.left()
        } else {
            rail.right() + t.spacing.s2
        };
        painter.galley(
            egui::pos2(x, rail.center().y - galley.size().y / 2.0),
            galley,
            t.colors.foreground,
        );
    }
    c.decorate(ui, &r, Role::Switch);
    a11y::checked(&r, *value);
    focus::ring(ui, &r);
    r
}

/// One option in a [`radio_group`] or a [`native_select`](fn@crate::components::native_select).
///
/// `K` is the caller's own key type (an enum, an integer): the widgets
/// report the pick as a `K`, never as an index.
#[must_use]
#[non_exhaustive]
#[derive(Clone, Copy, Debug)]
pub struct Choice<'a, K> {
    /// The value the widget stores in `selected` when this option is picked.
    /// Keys within one list must be unique.
    pub key: K,
    /// The text shown for the option and used as its accessible name.
    pub label: &'a str,
    /// When false the option is shown dimmed and cannot be picked or reached
    /// by the arrow keys.
    pub enabled: bool,
    /// Helper text shown beside a [`radio_group`] option. A
    /// [`native_select`](fn@crate::components::native_select) does not draw it.
    pub description: &'a str,
    /// A heading for [`native_select`](fn@crate::components::native_select): neighbouring
    /// options with the same `group` are listed under it. A [`radio_group`]
    /// ignores it.
    pub group: Option<&'a str>,
}
impl<'a, K> Choice<'a, K> {
    /// Creates an enabled option with no description and no group.
    pub fn new(key: K, label: &'a str) -> Self {
        Self {
            key,
            label,
            enabled: true,
            description: "",
            group: None,
        }
    }
    /// Sets whether the option can be picked.
    pub fn enabled(mut self, value: bool) -> Self {
        self.enabled = value;
        self
    }
    /// Sets the helper text.
    pub fn description(mut self, value: &'a str) -> Self {
        self.description = value;
        self
    }
    /// Sets the heading the option is listed under.
    pub fn group(mut self, value: &'a str) -> Self {
        self.group = Some(value);
        self
    }
}
/// One radio button: a circle and its label, painted the way a checkbox is. The circle sits on the
/// inline start side, so in a right-to-left layout it is to the right of the label.
fn radio_button(ui: &mut Ui, t: &Tokens, c: Control<'_>, selected: bool, label: &str) -> Response {
    let side = t.sizes.icon_button;
    let galley = ui.painter().layout_no_wrap(
        label.to_owned(),
        TextStyle::Body.resolve(ui.style()),
        t.colors.foreground,
    );
    let size = focus::target(
        t,
        vec2(
            side + t.spacing.s2_5 + galley.size().x,
            c.size.height(t).max(galley.size().y),
        ),
    );
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let on = crate::motion::animate(ui.ctx(), response.id, selected, t.motion.fast);
    let hover = crate::motion::hover(ui, response.id.with("hover"), response.hovered());
    let rtl = theme::is_rtl(ui.ctx());
    let circle = Rect::from_min_size(
        pos2(
            if rtl {
                rect.right() - side
            } else {
                rect.left()
            },
            rect.center().y - side / 2.0,
        ),
        egui::Vec2::splat(side),
    );
    let border = crate::lerp_color(
        crate::lerp_color(t.colors.border, t.colors.border_strong, hover),
        t.colors.primary,
        on,
    );
    let painter = ui.painter();
    let mut fill = crate::lerp_color(t.colors.card, t.colors.primary, on);
    if !c.read_only && response.is_pointer_button_down_on() {
        fill = theme::pressed(fill, t);
    }
    painter.circle_filled(circle.center(), side / 2.0, fill);
    painter.circle_stroke(
        circle.center(),
        side / 2.0 - t.sizes.stroke / 2.0,
        Stroke::new(t.sizes.stroke, c.validation.border(t, border)),
    );
    if on > 0.01 {
        painter.circle_filled(
            circle.center(),
            side * 0.2,
            t.colors.primary_foreground.gamma_multiply(on),
        );
    }
    let text_x = if rtl {
        rect.left()
    } else {
        rect.left() + side + t.spacing.s2_5
    };
    painter.galley(
        pos2(text_x, rect.center().y - galley.size().y / 2.0),
        galley,
        t.colors.foreground,
    );
    response
}

/// Draws a group of radio buttons, one per choice, and stores the picked key
/// in `selected`. `None` means nothing is picked yet. Returns the group's
/// response; `.changed()` is true on the frame the pick changes.
///
/// `axis` only sets the layout: `Horizontal` lays the choices in a row and
/// anything else stacks them. Arrow keys move on both axes either way, as the
/// WAI-ARIA Authoring Practices radio group pattern asks: Right and Down move
/// to the next choice, Left and Up to the previous one. With `read_only` the
/// buttons can be focused but the pick cannot change.
///
/// # Keyboard
///
/// The group is one Tab stop, on the picked choice (or the first enabled one
/// if none is picked). Inside it the arrow keys, Home, End, PageUp and
/// PageDown move focus and pick the choice they land on, skipping disabled
/// choices and wrapping at the ends. Left and Right swap in a right-to-left
/// theme. Typing the start of a label jumps to the next matching choice. Space
/// picks the focused choice.
///
/// # Accessibility
///
/// The group has the role `RadioGroup`, named by the control's name. Each
/// choice is a `RadioButton` named by its label and reports whether it is
/// picked. A choice's description is linked as its accessible description.
/// With `read_only` each choice reports read-only.
///
/// ```
/// # use tokito_ui::{components::*, keyboard::Axis, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// let mut v = None;
/// radio_group(
///     ui,
///     &t,
///     Control::new(ui.scope_id().with("units"), "Units"),
///     Axis::Horizontal,
///     &[Choice::new(0, "mm"), Choice::new(1, "in")],
///     &mut v,
/// );
/// # });
/// ```
pub fn radio_group<K: Copy + Eq + Hash + std::fmt::Debug>(
    ui: &mut Ui,
    t: &Tokens,
    c: Control<'_>,
    axis: keyboard::Axis,
    choices: &[Choice<'_, K>],
    selected: &mut Option<K>,
) -> Response {
    let before = *selected;
    let mut scope = a11y::group(ui, c.id, Role::RadioGroup, c.name, |ui| {
        if !c.enabled {
            ui.disable();
        }
        let layout = if axis == keyboard::Axis::Horizontal {
            theme::horizontal(ui.ctx(), Align::Center)
        } else {
            theme::vertical(ui.ctx())
        };
        ui.allocate_ui_with_layout(
            egui::vec2(ui.available_width(), c.size.height(t)),
            layout,
            |ui| {
                let mut items = Vec::with_capacity(choices.len());
                for choice in choices {
                    let r = ui
                        .push_id(choice.key, |ui| {
                            if c.validation.message().is_some() {
                                let widgets = &mut ui.visuals_mut().widgets;
                                for visual in [
                                    &mut widgets.inactive,
                                    &mut widgets.hovered,
                                    &mut widgets.active,
                                    &mut widgets.noninteractive,
                                ] {
                                    visual.bg_stroke.color = t.colors.destructive;
                                }
                            }
                            ui.add_enabled_ui(choice.enabled, |ui| {
                                radio_button(ui, t, c, *selected == Some(choice.key), choice.label)
                            })
                            .inner
                        })
                        .inner;
                    if r.clicked() && !c.read_only {
                        *selected = Some(choice.key);
                    }
                    a11y::radio(&r, choice.label, *selected == Some(choice.key));
                    if !choice.description.is_empty() {
                        let d = ui.small(choice.description);
                        a11y::described_by(&r, d.id);
                    }
                    if r.has_focus() {
                        ui.memory_mut(|m| {
                            m.set_focus_lock_filter(
                                r.id,
                                egui::EventFilter {
                                    horizontal_arrows: true,
                                    vertical_arrows: true,
                                    ..Default::default()
                                },
                            )
                        });
                    }
                    if c.read_only {
                        a11y::read_only(&r);
                    }
                    focus::ring(ui, &r);
                    items.push((r.id, choice.label, r.enabled()));
                }
                let current = choices
                    .iter()
                    .position(|o| Some(o.key) == *selected)
                    .unwrap_or(usize::MAX);
                if let Some(next) = keyboard::RovingFocus::new(c.id, keyboard::Axis::Both).update(
                    ui.ctx(),
                    &items,
                    current,
                ) {
                    if !c.read_only {
                        *selected = Some(choices[next].key);
                    }
                }
                if let Some(it) = items
                    .get(current)
                    .filter(|it| it.2)
                    .or_else(|| items.iter().find(|it| it.2))
                {
                    ui.data_mut(|d| d.insert_temp(c.id.with("focus-target"), it.0));
                }
            },
        );
    })
    .response;
    c.decorate(ui, &scope, Role::RadioGroup);
    if before != *selected {
        scope.mark_changed();
    }
    scope
}
