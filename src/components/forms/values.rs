//! Stepped and continuous numeric controls.
use super::{Control, TierSliderResponse, TierStop};
use crate::{a11y, focus, keyboard::Axis, theme, Tokens};
use egui::{
    accesskit::{Action, ActionData, Orientation},
    pos2, vec2, Key, Rect, Response, Role, Sense, Ui,
};
use std::ops::RangeInclusive;

#[must_use]
#[non_exhaustive]
#[derive(Clone)]
pub struct SliderOptions<'a> {
    pub control: Control<'a>,
    pub limits: RangeInclusive<f64>,
    pub axis: Axis,
    pub step: Option<f64>,
}
impl<'a> SliderOptions<'a> {
    pub fn new(control: Control<'a>, limits: RangeInclusive<f64>) -> Self {
        Self {
            control,
            limits,
            axis: Axis::Horizontal,
            step: None,
        }
    }
    pub fn axis(mut self, axis: Axis) -> Self {
        self.axis = axis;
        self
    }
    pub fn step(mut self, step: f64) -> Self {
        self.step = Some(step);
        self
    }
}
#[must_use]
pub struct RangeResponse {
    pub response: Response,
    pub lower: Response,
    pub upper: Response,
}
struct Thumb<'a> {
    value: &'a mut f64,
    name: &'a str,
}
/// Continuous or stepped slider. Up and logical forward increase the value.
/// ```
/// # use tokito_ui::{components::*, Tokens};
/// # fn draw(ui: &mut egui::Ui, t: &Tokens, v: &mut f64) {
/// slider_field(
///     ui,
///     t,
///     SliderOptions::new(Control::new(ui.scope_id().with("zoom"), "Zoom"), 1.0..=10.0)
///         .step(1.0),
///     v,
/// );
/// # }
/// ```
pub fn slider_field(ui: &mut Ui, t: &Tokens, opts: SliderOptions<'_>, value: &mut f64) -> Response {
    let name = opts.control.name;
    rail(ui, t, opts, &mut [Thumb { value, name }]).1.remove(0)
}
/// Two independently focusable thumbs on a single rail with dependent bounds.
/// ```
/// # use tokito_ui::{components::*, Tokens};
/// # fn draw(ui: &mut egui::Ui, t: &Tokens, lo: &mut f64, hi: &mut f64) {
/// let _range = range_slider(
///     ui,
///     t,
///     SliderOptions::new(
///         Control::new(ui.scope_id().with("range"), "Range"),
///         0.0..=100.0,
///     ),
///     "Minimum",
///     "Maximum",
///     lo,
///     hi,
/// );
/// # }
/// ```
pub fn range_slider(
    ui: &mut Ui,
    t: &Tokens,
    opts: SliderOptions<'_>,
    lower_name: &str,
    upper_name: &str,
    lower: &mut f64,
    upper: &mut f64,
) -> RangeResponse {
    let (response, mut thumbs) = rail(
        ui,
        t,
        opts,
        &mut [
            Thumb {
                value: lower,
                name: lower_name,
            },
            Thumb {
                value: upper,
                name: upper_name,
            },
        ],
    );
    let upper = thumbs.pop().expect("upper thumb");
    let lower = thumbs.pop().expect("lower thumb");
    RangeResponse {
        response,
        lower,
        upper,
    }
}

fn rail(
    ui: &mut Ui,
    t: &Tokens,
    opts: SliderOptions<'_>,
    thumbs: &mut [Thumb<'_>],
) -> (Response, Vec<Response>) {
    let c = opts.control;
    let min = *opts.limits.start();
    let max = *opts.limits.end();
    let span = max - min;
    let valid = span.is_finite()
        && span >= 0.0
        && opts.step.is_none_or(|s| s.is_finite() && s > 0.0)
        && thumbs.iter().all(|v| opts.limits.contains(v.value))
        && (thumbs.len() == 1 || *thumbs[0].value <= *thumbs[1].value);
    let mut changed = false;
    let many = thumbs.len() > 1;
    let vertical = opts.axis == Axis::Vertical;
    let rtl = !vertical && theme::is_rtl(ui.ctx());
    let mut scope = egui::UiBuilder::new().id_salt(c.id.with("slider-group"));
    if many {
        scope = scope.accessibility_role(Role::Group);
    }
    let body = ui.scope_builder(scope, |ui| {
        if !c.enabled || !valid {
            ui.disable();
        }
        let size = c.dimensions(ui, t);
        let size = if vertical {
            vec2(size.y, c.width.unwrap_or(t.sizes.menu_min_width))
        } else {
            size
        };
        let (_, rect) = ui.allocate_space(focus::target(t, size));
        let radius = t
            .sizes
            .slider_thumb_radius
            .min(rect.size().min_elem() / 2.0);
        let (start, end) = if vertical {
            (
                pos2(rect.center().x, rect.bottom() - radius),
                pos2(rect.center().x, rect.top() + radius),
            )
        } else if rtl {
            (
                pos2(rect.right() - radius, rect.center().y),
                pos2(rect.left() + radius, rect.center().y),
            )
        } else {
            (
                pos2(rect.left() + radius, rect.center().y),
                pos2(rect.right() - radius, rect.center().y),
            )
        };
        let location = |v: f64| {
            if valid && span > 0.0 {
                start + (end - start) * ((v - min) / span).clamp(0.0, 1.0) as f32
            } else {
                rect.center()
            }
        };
        let track = ui.interact(rect, c.id.with("rail"), Sense::click_and_drag());
        ui.memory_mut(|m| m.ignore_focus(track.id));
        let mut responses = Vec::with_capacity(thumbs.len());
        for (i, thumb) in thumbs.iter().enumerate() {
            let id = if many { c.id.with(i) } else { c.id };
            let hit = Rect::from_center_size(
                location(*thumb.value),
                focus::target(t, egui::Vec2::splat(radius * 2.0)),
            );
            responses.push(ui.interact(hit, id, Sense::click_and_drag()));
        }
        let active_key = c.id.with("active-thumb");
        let mut active = ui
            .data(|d| d.get_temp::<usize>(active_key))
            .unwrap_or(0)
            .min(thumbs.len() - 1);
        let pointer = ui.input(|i| i.pointer.interact_pos());
        let is_tracking = |r: &Response| {
            r.clicked_by(egui::PointerButton::Primary)
                || r.is_pointer_button_down_on()
                || r.dragged()
                || r.drag_stopped()
        };
        let pointer_active = is_tracking(&track) || responses.iter().any(is_tracking);
        if pointer_active {
            if let Some(p) = pointer {
                if ui.input(|i| i.pointer.primary_pressed()) || track.clicked() {
                    let dist = |i: usize| location(*thumbs[i].value).distance_sq(p);
                    if many && dist(1 - active) < dist(active) {
                        active = 1 - active;
                    }
                }
                responses[active].request_focus();
            }
        } else if let Some(index) = responses.iter().position(Response::has_focus) {
            active = index;
        }
        ui.data_mut(|d| d.insert_temp(active_key, active));
        for i in 0..thumbs.len() {
            let r = &mut responses[i];
            let lower = if i == 0 { min } else { *thumbs[0].value };
            let upper = if many && i == 0 {
                *thumbs[1].value
            } else {
                max
            };
            let mut v = *thumbs[i].value;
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
            if ui.is_enabled() && !c.read_only {
                let step = opts.step.unwrap_or(span / 100.0);
                let focused = r.has_focus();
                let mut next = ui.input(|input| {
                    let inc = input.num_accesskit_action_requests(r.id, Action::Increment);
                    let dec = input.num_accesskit_action_requests(r.id, Action::Decrement);
                    if let Some(n) = input
                        .accesskit_action_requests(r.id, Action::SetValue)
                        .find_map(|a| match &a.data {
                            Some(ActionData::NumericValue(n)) if n.is_finite() => Some(*n),
                            _ => None,
                        })
                    {
                        return Some(n);
                    }
                    if focused {
                        if input.key_pressed(Key::Home) {
                            return Some(lower);
                        }
                        if input.key_pressed(Key::End) {
                            return Some(upper);
                        }
                        let (forward, backward) = if rtl {
                            (Key::ArrowLeft, Key::ArrowRight)
                        } else {
                            (Key::ArrowRight, Key::ArrowLeft)
                        };
                        let delta =
                            (inc + input.num_presses(forward) + input.num_presses(Key::ArrowUp))
                                as f64
                                - (dec
                                    + input.num_presses(backward)
                                    + input.num_presses(Key::ArrowDown))
                                    as f64;
                        return (delta != 0.0).then_some(v + delta * step);
                    }
                    (inc != dec).then_some(v + (inc as f64 - dec as f64) * step)
                });
                if pointer_active && i == active {
                    if let Some(p) = pointer {
                        let dir = end - start;
                        let fraction = if dir.length_sq() == 0.0 {
                            0.0
                        } else {
                            ((p - start).dot(dir) / dir.length_sq()).clamp(0.0, 1.0)
                        };
                        next = Some(min + span * f64::from(fraction));
                    }
                }
                if let Some(raw) = next {
                    v = if raw <= lower {
                        lower
                    } else if raw >= upper {
                        upper
                    } else if let Some(step) = opts.step {
                        (min + ((raw - min) / step).round() * step).clamp(lower, upper)
                    } else {
                        raw
                    };
                    if v != *thumbs[i].value {
                        *thumbs[i].value = v;
                        r.mark_changed();
                        changed = true;
                    }
                }
            }
            if !many {
                c.decorate(ui, t, r, Role::Slider);
            } else {
                a11y::describe(r, Role::Slider, thumbs[i].name);
                if c.read_only {
                    a11y::read_only(r);
                }
                if c.required {
                    a11y::required(r);
                }
                if matches!(c.validation, super::Validation::Invalid(_)) {
                    a11y::invalid(r);
                }
            }
            a11y::node(r, |n| {
                n.set_orientation(if vertical {
                    Orientation::Vertical
                } else {
                    Orientation::Horizontal
                });
                if valid {
                    n.set_min_numeric_value(lower);
                    n.set_max_numeric_value(upper);
                    n.set_numeric_value(v);
                    if let Some(step) = opts.step {
                        n.set_numeric_value_step(step);
                    }
                    if !c.read_only && r.enabled() {
                        n.add_action(Action::SetValue);
                        if v < upper {
                            n.add_action(Action::Increment);
                        }
                        if v > lower {
                            n.add_action(Action::Decrement);
                        }
                    }
                } else {
                    n.set_invalid(egui::accesskit::Invalid::True);
                    n.set_description("Invalid slider bounds or value");
                }
            });
        }
        let mut painter = ui.painter().clone();
        painter.multiply_opacity(if ui.is_enabled() {
            1.0
        } else {
            t.opacity.disabled
        });
        painter.line_segment([start, end], (t.sizes.stroke_heavy, t.colors.slider_track));
        let filled_start = if many {
            location(*thumbs[0].value)
        } else {
            start
        };
        painter.line_segment(
            [filled_start, location(*thumbs.last().unwrap().value)],
            (t.sizes.stroke_heavy, t.colors.slider_fill),
        );
        for (r, thumb) in responses.iter().zip(thumbs.iter()) {
            let center = location(*thumb.value);
            let outline = if r.is_pointer_button_down_on() {
                t.colors.primary
            } else if r.hovered() {
                t.colors.border_strong
            } else {
                t.colors.border
            };
            painter.circle(
                center,
                radius,
                t.colors.slider_thumb,
                (t.sizes.stroke, outline),
            );
            focus::ring_at(
                ui,
                r,
                Rect::from_center_size(center, egui::Vec2::splat(radius * 2.0)),
            );
        }
        if many {
            ui.data_mut(|d| d.insert_temp(c.id.with("focus-target"), responses[active].id));
        }
        responses
    });
    let mut response = body.response;
    if many {
        c.decorate(ui, t, &response, Role::Group);
    }
    if !valid {
        ui.colored_label(
            t.colors.destructive,
            "Check the slider bounds, step and value.",
        );
    }
    if changed {
        response.mark_changed();
    }
    (response, body.inner)
}
/// Logarithmic tier picker with caller-owned commit and preview events.
/// ```
/// # use tokito_ui::{components::*, Tokens};
/// # fn draw(ui: &mut egui::Ui, t: &Tokens, stops: &[TierStop]) {
/// let _result = tier_field(
///     ui,
///     t,
///     Control::new(ui.scope_id().with("boards"), "Boards"),
///     stops,
///     1,
///     "One board",
///     None,
/// );
/// # }
/// ```
pub fn tier_field(
    ui: &mut Ui,
    t: &Tokens,
    c: Control<'_>,
    stops: &[TierStop],
    current: u64,
    detail: &str,
    marked: Option<usize>,
) -> TierSliderResponse {
    let valid = stops.first().is_none_or(|s| s.value > 0)
        && stops.windows(2).all(|pair| pair[0].value < pair[1].value);
    let out = ui
        .add_enabled_ui(c.enabled && valid, |ui| {
            if let Some(w) = c.width {
                ui.set_width(w.min(ui.available_width()));
            }
            let mut sized = *t;
            sized.sizes.slider_thumb_radius *= c.size.height(t) / t.sizes.control_md;
            super::slider::tier_control(
                ui,
                &sized,
                c.id,
                c.name,
                stops,
                current,
                detail,
                marked,
                c.read_only,
            )
        })
        .inner;

    c.decorate(ui, t, &out.response, Role::Slider);
    if !valid {
        a11y::invalid(&out.response);
        ui.colored_label(
            t.colors.destructive,
            "Tier stops must be positive and strictly increasing.",
        );
    }
    out
}
