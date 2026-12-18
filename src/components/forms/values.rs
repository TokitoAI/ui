//! Sliders for picking a number: [`slider_field`], [`range_slider`] and
//! [`tier_field`].
//!
//! Use [`slider_field`] to pick one number from a range, [`range_slider`] to
//! pick a lower and an upper bound on one rail, and [`tier_field`] to pick one
//! of a few named, log-spaced stops. All take a [`Control`], so they sit in a
//! [`field`](fn@crate::components::field) like any other control. Pointer
//! dragging, the keyboard and assistive-technology actions all drive the same
//! value.
use super::{Control, TierSliderResponse, TierStop};
use crate::{a11y, focus, keyboard::Axis, theme, Tokens};
use egui::{
    accesskit::{Action, ActionData, Orientation},
    pos2, vec2, Key, Rect, Response, Role, Sense, Ui,
};
use std::ops::RangeInclusive;

/// The options for [`slider_field`] and [`range_slider`]: the control, the
/// limits, the orientation and the step.
#[must_use]
#[non_exhaustive]
#[derive(Clone)]
pub struct SliderOptions<'a> {
    /// Identity, name and state of the slider.
    pub control: Control<'a>,
    /// The smallest and largest value the rail covers. The bounds must be
    /// finite, with the start no greater than the end.
    pub limits: RangeInclusive<f64>,
    /// The orientation: `Vertical` for an upright rail with its minimum at the
    /// bottom; any other value gives a horizontal rail.
    pub axis: Axis,
    /// The distance between allowed values, counted from the minimum. `None`
    /// allows any value; a key press then moves by 1/100 of the range. Must be
    /// positive and finite.
    pub step: Option<f64>,
}
impl<'a> SliderOptions<'a> {
    /// Creates options for `control` over `limits`: a horizontal rail with no
    /// step.
    pub fn new(control: Control<'a>, limits: RangeInclusive<f64>) -> Self {
        Self {
            control,
            limits,
            axis: Axis::Horizontal,
            step: None,
        }
    }
    /// Sets the orientation of the rail.
    pub fn axis(mut self, axis: Axis) -> Self {
        self.axis = axis;
        self
    }
    /// Sets the distance between allowed values.
    pub fn step(mut self, step: f64) -> Self {
        self.step = Some(step);
        self
    }
}
/// What [`range_slider`] returns: one response for the whole slider and one
/// for each thumb.
#[must_use]
pub struct RangeResponse {
    /// The group's response. `.changed()` is true when either thumb moved.
    pub response: Response,
    /// The lower thumb's response.
    pub lower: Response,
    /// The upper thumb's response.
    pub upper: Response,
}
struct Thumb<'a> {
    value: &'a mut f64,
    name: &'a str,
}
/// Draws a slider for one number and returns its response; `.changed()` is
/// true on the frame the value changes. A click or drag on the rail moves the
/// thumb. With a [`SliderOptions::step`] the value snaps to a multiple of the
/// step counted from the minimum.
///
/// The configuration is invalid when the bounds or step are not finite, the
/// step is not positive, or `value` lies outside `limits`. An invalid slider
/// is disabled, is reported invalid and shows an error line in the
/// `destructive` colour under it. Set [`Control::configuration_error`] to
/// replace the default English message.
///
/// # Keyboard
///
/// On the focused thumb:
///
/// - Right and Up raise the value, Left and Down lower it. In a right-to-left
///   theme Left raises and Right lowers a horizontal slider.
/// - Home and End jump to the lowest and highest reachable value.
/// - One key press moves by the step, or by 1/100 of the range without one.
///
/// Nothing moves when the control is disabled or `read_only`.
///
/// # Accessibility
///
/// The thumb has the role `Slider`, named by the control's name, with its
/// orientation, minimum, maximum, current value and step. While editable it
/// offers the set-value action, and increment and decrement when the value has
/// room to move. It carries the description and the required, read-only,
/// disabled and invalid states.
///
/// ```
/// # use tokito_ui::{components::*, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// let mut v = 1.0;
/// slider_field(
///     ui,
///     &t,
///     SliderOptions::new(Control::new(ui.scope_id().with("zoom"), "Zoom"), 1.0..=10.0)
///         .step(1.0),
///     &mut v,
/// );
/// # });
/// ```
pub fn slider_field(ui: &mut Ui, t: &Tokens, opts: SliderOptions<'_>, value: &mut f64) -> Response {
    let name = opts.control.name;
    rail(ui, t, opts, &mut [Thumb { value, name }]).1.remove(0)
}
/// Draws one rail with two thumbs, for picking a lower and an upper bound.
/// The lower thumb can never pass the upper, and the other way round.
/// `lower_name` and `upper_name` name the thumbs for assistive technology.
///
/// Options and snapping follow [`slider_field`]. The configuration is also
/// invalid when `lower` is above `upper`. A press on the rail moves the nearer
/// thumb; if the thumbs are stacked, the first drag direction picks one.
///
/// # Keyboard
///
/// Each thumb is its own Tab stop and takes the keys of [`slider_field`],
/// limited by the other thumb: Home on the upper thumb stops at the lower one.
///
/// # Accessibility
///
/// The slider is a `Group` named by the control's name. Each thumb is a
/// `Slider` named by `lower_name` or `upper_name`, with its own value, range
/// and actions, and reports the read-only, required and invalid states.
///
/// ```
/// # use tokito_ui::{components::*, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// let mut lo = 20.0;
/// let mut hi = 80.0;
/// let _range = range_slider(
///     ui,
///     &t,
///     SliderOptions::new(
///         Control::new(ui.scope_id().with("range"), "Range"),
///         0.0..=100.0,
///     ),
///     "Minimum",
///     "Maximum",
///     &mut lo,
///     &mut hi,
/// );
/// # });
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

/// A stepped rail is indexed from its minimum, including when either thumb
/// limits the part of the rail that the other thumb can reach.
struct StepGrid {
    origin: f64,
    step: f64,
    decimals: usize,
}

impl StepGrid {
    fn new(origin: f64, step: f64) -> Self {
        let precision = |value: f64| {
            value
                .to_string()
                .split_once('.')
                .map_or(0, |(_, digits)| digits.len())
        };
        Self {
            origin,
            step,
            decimals: precision(origin).max(precision(step)),
        }
    }
    fn index(&self, value: f64) -> f64 {
        let index = (value - self.origin) / self.step;
        let nearest = index.round();
        if (index - nearest).abs() <= f64::EPSILON * index.abs() * 2.0 {
            nearest
        } else {
            index
        }
    }
    fn value(&self, index: f64) -> f64 {
        egui::emath::round_to_decimals(self.step.mul_add(index, self.origin), self.decimals)
    }
    fn bounds(&self, lower: f64, upper: f64) -> (f64, f64) {
        (
            self.value(self.index(lower).ceil()).max(lower),
            self.value(self.index(upper).floor()).min(upper),
        )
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
        && opts
            .step
            .is_none_or(|s| s.is_finite() && s > 0.0 && (span / s).is_finite())
        && thumbs.iter().all(|v| opts.limits.contains(v.value))
        && (thumbs.len() == 1 || *thumbs[0].value <= *thumbs[1].value);
    let grid = opts
        .step
        .filter(|_| valid)
        .map(|step| StepGrid::new(min, step));
    let error = c
        .configuration_error
        .unwrap_or("Check the slider bounds, step and value.");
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
        let track = ui.interact(rect, c.id.with("rail"), Sense::CLICK | Sense::DRAG);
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
        // A press on overlapping handles cannot tell us which handle the user wants.
        // Keep the press position until movement along the rail resolves the choice.
        let split_key = c.id.with("stacked-press");
        let mut stacked_press = ui.data(|d| d.get_temp::<egui::Pos2>(split_key));
        if pointer_active {
            if let Some(p) = pointer {
                let axis = end - start;
                if ui.input(|i| i.pointer.primary_pressed()) {
                    if many && *thumbs[0].value == *thumbs[1].value {
                        if responses[0].rect.contains(p) {
                            stacked_press = Some(p);
                        } else {
                            active = usize::from((p - location(*thumbs[0].value)).dot(axis) > 0.0);
                        }
                    } else if many
                        && location(*thumbs[1 - active].value).distance_sq(p)
                            < location(*thumbs[active].value).distance_sq(p)
                    {
                        active = 1 - active;
                    }
                }
                if let Some(origin) = stacked_press {
                    let along = (p - origin).dot(axis);
                    if along != 0.0 {
                        active = usize::from(along > 0.0);
                        stacked_press = None;
                    }
                }
                responses[active].request_focus();
            }
        } else if let Some(index) = responses.iter().position(Response::has_focus) {
            active = index;
        }
        let held = ui.input(|i| i.pointer.primary_down());
        ui.data_mut(|d| {
            d.insert_temp(active_key, active);
            if let Some(origin) = stacked_press.filter(|_| held) {
                d.insert_temp(split_key, origin);
            } else {
                d.remove::<egui::Pos2>(split_key);
            }
        });
        for i in 0..thumbs.len() {
            let r = &mut responses[i];
            let lower = if i == 0 { min } else { *thumbs[0].value };
            let upper = if many && i == 0 {
                *thumbs[1].value
            } else {
                max
            };
            let (lower, upper) = grid
                .as_ref()
                .map_or((lower, upper), |g| g.bounds(lower, upper));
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
            if ui.is_enabled() && !c.read_only && lower <= upper {
                let step = opts.step.unwrap_or(span / 100.0);
                let advance = |delta: f64| {
                    grid.as_ref()
                        .map_or(v + delta * step, |g| g.value(g.index(v).round() + delta))
                };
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
                        return (delta != 0.0).then(|| advance(delta));
                    }
                    (inc != dec).then(|| advance(inc as f64 - dec as f64))
                });
                if pointer_active && stacked_press.is_none() && i == active {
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
                    v = grid
                        .as_ref()
                        .map_or(raw, |g| g.value(g.index(raw.clamp(lower, upper)).round()))
                        .clamp(lower, upper);
                    if v != *thumbs[i].value {
                        *thumbs[i].value = v;
                        r.mark_changed();
                        changed = true;
                    }
                }
            }
            if !many {
                c.decorate(ui, r, Role::Slider);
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
                    n.set_min_numeric_value(lower.min(v));
                    n.set_max_numeric_value(upper.max(v));
                    n.set_numeric_value(v);
                    if let Some(step) = opts.step {
                        n.set_numeric_value_step(step);
                    }
                    if !c.read_only && r.enabled() && lower <= upper {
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
                    n.set_description(error);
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
                (t.sizes.stroke, c.validation.border(t, outline)),
            );
            focus::ring_circle(ui, r, center, radius);
        }
        // When the thumbs coincide, mark the focused end inside the shared circle.
        // Paint last so the second thumb cannot cover the lower thumb's marker.
        if many && location(*thumbs[0].value) == location(*thumbs[1].value) {
            for (response, direction) in responses.iter().zip([start - end, end - start]) {
                if focus::is_focus_visible(ui, response) {
                    painter.circle_filled(
                        filled_start + direction.normalized() * (radius * 0.5),
                        t.sizes.stroke_heavy,
                        t.colors.background,
                    );
                }
            }
        }
        if many {
            ui.data_mut(|d| d.insert_temp(c.id.with("focus-target"), responses[active].id));
        }
        responses
    });
    let mut response = body.response;
    if many {
        c.decorate(ui, &response, Role::Group);
    }
    if !valid {
        ui.colored_label(t.colors.destructive, error);
    }
    if changed {
        response.mark_changed();
    }
    (response, body.inner)
}
/// Draws a log-scaled tier picker and returns when the user commits a stop or
/// previews one. `stops` are the allowed values (ascending, each at least 1),
/// `current` is the value now in use, `detail` is the line shown under the
/// track at rest, and `marked` rings one stop. The widget never changes
/// `current`: apply [`TierSliderResponse::committed`] yourself.
///
/// This is [`tier_slider`](crate::components::tier_slider) driven by a
/// [`Control`]: the control's name is the caption, `size` scales the thumb,
/// `width` caps the width, and `read_only` stops commits. With bad stops the
/// field is disabled, reported invalid, and shows [`Control::configuration_error`]
/// or a default message.
///
/// # Keyboard
///
/// On the focused track, the arrow keys step to the neighbouring stop and
/// commit at once; Home and End jump to the first and last stop. Escape during
/// a pointer drag cancels it. See [`tier_slider`](crate::components::tier_slider).
///
/// # Accessibility
///
/// The track has the role `Slider`, named by the control's name, with the
/// first and last stop values as its range and the value on show plus its
/// detail line as its text value. See
/// [`tier_slider`](crate::components::tier_slider) for the actions it offers.
///
/// ```
/// # use tokito_ui::{components::*, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// let stops = vec![
///     TierStop { value: 1, label: "1".into(), detail: "One board".into() },
///     TierStop { value: 10, label: "10".into(), detail: "Ten boards".into() },
///     TierStop { value: 100, label: "100".into(), detail: "A hundred boards".into() },
/// ];
/// let _result = tier_field(
///     ui,
///     &t,
///     Control::new(ui.scope_id().with("boards"), "Boards"),
///     &stops,
///     1,
///     "One board",
///     None,
/// );
/// # });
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
                c.validation,
            )
        })
        .inner;

    c.decorate(ui, &out.response, Role::Slider);
    if !valid {
        let error = c
            .configuration_error
            .unwrap_or("Tier stops must be positive and strictly increasing.");
        a11y::invalid(&out.response);
        a11y::node(&out.response, |node| node.set_description(error));
        ui.colored_label(t.colors.destructive, error);
    }
    out
}
