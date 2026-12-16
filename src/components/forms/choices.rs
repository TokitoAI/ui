//! Boolean and closed-set value controls.
use super::Control;
use crate::{a11y, focus, keyboard, theme, Tokens};
use egui::{Align, Response, Role, Ui};
use std::hash::Hash;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum CheckState {
    #[default]
    Off,
    On,
    Mixed,
}
/// Checkbox supporting aggregate (partially checked) values.
/// ```
/// # use tokito_ui::{components::*, Tokens};
/// # fn draw(ui: &mut egui::Ui, t: &Tokens, v: &mut CheckState) {
/// check_field(
///     ui,
///     t,
///     Control::new(ui.scope_id().with("layers"), "All layers"),
///     v,
/// );
/// # }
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
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum SwitchLabel {
    Visible,
    External,
}
/// Named switch with an optional external label.
/// ```
/// # use tokito_ui::{components::*, Tokens};
/// # fn draw(ui: &mut egui::Ui, t: &Tokens, v: &mut bool) {
/// switch_field(
///     ui,
///     t,
///     Control::new(ui.scope_id().with("sync"), "Sync"),
///     SwitchLabel::Visible,
///     v,
/// );
/// # }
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
    painter.rect_filled(
        rail,
        rail.height() / 2.0,
        crate::lerp_color(t.colors.border_strong, t.colors.primary, on),
    );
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

#[must_use]
#[non_exhaustive]
#[derive(Clone, Copy, Debug)]
pub struct Choice<'a, K> {
    pub key: K,
    pub label: &'a str,
    pub enabled: bool,
    pub description: &'a str,
    pub group: Option<&'a str>,
}
impl<'a, K> Choice<'a, K> {
    pub fn new(key: K, label: &'a str) -> Self {
        Self {
            key,
            label,
            enabled: true,
            description: "",
            group: None,
        }
    }
    pub fn enabled(mut self, value: bool) -> Self {
        self.enabled = value;
        self
    }
    pub fn description(mut self, value: &'a str) -> Self {
        self.description = value;
        self
    }
    pub fn group(mut self, value: &'a str) -> Self {
        self.group = Some(value);
        self
    }
}
/// A single tab stop for mutually exclusive options. Arrows wrap past disabled choices.
/// ```
/// # use tokito_ui::{components::*, keyboard::Axis, Tokens};
/// # fn draw(ui: &mut egui::Ui, t: &Tokens, v: &mut Option<u8>) {
/// radio_group(
///     ui,
///     t,
///     Control::new(ui.scope_id().with("units"), "Units"),
///     Axis::Horizontal,
///     &[Choice::new(0, "mm"), Choice::new(1, "in")],
///     v,
/// );
/// # }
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
            egui::Layout::top_down(Align::Min)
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
                            ui.spacing_mut().interact_size =
                                focus::target(t, egui::vec2(0.0, c.size.height(t)));
                            ui.add_enabled(
                                choice.enabled,
                                egui::RadioButton::new(*selected == Some(choice.key), choice.label),
                            )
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
