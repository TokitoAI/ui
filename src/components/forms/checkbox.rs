//! [`checkbox`]: a labelled checkbox over a plain `bool`.
//!
//! It also owns the row drawing that [`check_field`](crate::components::check_field)
//! reuses for its mixed state. Reach for [`check_field`](crate::components::check_field)
//! inside a [`field`](fn@crate::components::field).
use super::{CheckState, Control};
use crate::lerp_color;
use crate::tokens::Tokens;
use egui::{pos2, vec2, Rect, Response, Sense, Stroke, TextStyle, Ui, Vec2};

/// A square checkbox with a `label` and an optional `description` line beneath.
///
/// Clicking anywhere on the row flips `*value`; the box eases an animated tick
/// in. `description` is muted helper text under the label. Returns the row's
/// [`Response`], test `.changed()` to react to a flip. Use this (not
/// [`toggle`](crate::components::toggle)) when the control is one of several settings in a form; reach
/// for [`toggle`](crate::components::toggle) for a single prominent on/off switch.
///
/// # Keyboard
///
/// Space toggles the focused checkbox. Enter does not.
///
/// # Accessibility
///
/// The role is `CheckBox`, named by `label`, with the toggled state reported
/// as true or false. `description`, when given, is the accessible description.
///
/// ```
/// # use tokito_ui::{components::*, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// let mut snap = false;
/// checkbox(
///     ui,
///     &t,
///     &mut snap,
///     "Snap to grid",
///     Some("Align items while dragging."),
/// );
/// # });
/// ```
pub fn checkbox(
    ui: &mut Ui,
    t: &Tokens,
    value: &mut bool,
    label: &str,
    description: Option<&str>,
) -> Response {
    let mut state = if *value {
        CheckState::On
    } else {
        CheckState::Off
    };
    let c = Control::new(ui.next_auto_id(), label);
    let r = check_row(ui, t, c, &mut state, description, 0.0);
    *value = state == CheckState::On;
    r
}

pub(super) fn check_row(
    ui: &mut Ui,
    t: &Tokens,
    c: Control<'_>,
    value: &mut CheckState,
    description: Option<&str>,
    min_height: f32,
) -> Response {
    let label = c.name;
    let box_side = t.sizes.icon_button;
    let gap = t.spacing.s2_5;
    let label_galley = ui.painter().layout_no_wrap(
        label.to_owned(),
        TextStyle::Body.resolve(ui.style()),
        t.colors.foreground,
    );
    let desc_galley = description.map(|d| {
        ui.painter().layout_no_wrap(
            d.to_owned(),
            TextStyle::Small.resolve(ui.style()),
            t.colors.muted_foreground,
        )
    });
    let label_h = label_galley.size().y;
    let text_w = label_galley
        .size()
        .x
        .max(desc_galley.as_ref().map_or(0.0, |g| g.size().x));
    let text_h = label_h
        + desc_galley
            .as_ref()
            .map_or(0.0, |g| (t.spacing.s1 - t.sizes.stroke) + g.size().y);
    let row_h = box_side.max(text_h).max(min_height);

    let (_, rect) = ui.allocate_space(crate::focus::target(
        t,
        vec2(box_side + gap + text_w, row_h),
    ));
    let mut response = ui.interact(
        rect,
        c.id,
        if c.read_only {
            Sense::focusable_noninteractive()
        } else {
            Sense::click()
        },
    );
    crate::focus::ring(ui, &response);
    // egui synthesizes the same click for Enter, Space and AccessKit activation.
    // Checkboxes use Space. Preserve simultaneous pointer and assistive clicks.
    if response.has_focus()
        && ui.input(|i| {
            i.key_pressed(egui::Key::Enter)
                && !i.key_pressed(egui::Key::Space)
                && !i.has_accesskit_action_request(response.id, egui::accesskit::Action::Click)
        })
    {
        response
            .flags
            .remove(egui::response::Flags::FAKE_PRIMARY_CLICKED);
    }
    if response.clicked() && !c.read_only {
        *value = if *value == CheckState::On {
            CheckState::Off
        } else {
            CheckState::On
        };
        response.mark_changed();
    }
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    crate::a11y::describe(&response, egui::Role::CheckBox, label);
    crate::a11y::node(&response, |n| {
        n.set_toggled(match value {
            CheckState::Off => egui::accesskit::Toggled::False,
            CheckState::On => egui::accesskit::Toggled::True,
            CheckState::Mixed => egui::accesskit::Toggled::Mixed,
        });
        if let Some(desc) = description {
            n.set_description(desc);
        }
    });
    let on = crate::motion::animate(
        ui.ctx(),
        response.id,
        *value != CheckState::Off,
        t.motion.fast,
    );
    let hv = crate::motion::hover(ui, response.id.with("hover"), response.hovered());

    // The box centres on the first line of text; a description below does not pull it down.
    let text_top = rect.top() + (row_h - text_h) / 2.0;
    let box_centre_y = (text_top + label_h / 2.0).max(rect.top() + box_side / 2.0);
    let box_rect = Rect::from_min_size(
        pos2(
            if crate::theme::is_rtl(ui.ctx()) {
                rect.right() - box_side
            } else {
                rect.left()
            },
            box_centre_y - box_side / 2.0,
        ),
        Vec2::splat(box_side),
    );
    // A checkbox box reads as a square, `radius_sm` on an 18 pt box looks
    // like a circle, so use the tighter `radius_xs`.
    let mut fill = lerp_color(t.colors.card, t.colors.primary, on);
    if response.is_pointer_button_down_on() {
        fill = crate::theme::pressed(fill, t);
    }
    ui.painter()
        .rect_filled(box_rect, t.radius.rounding_xs(), fill);
    let border = lerp_color(
        lerp_color(t.colors.border, t.colors.border_strong, hv),
        t.colors.primary,
        on,
    );
    ui.painter().rect_stroke(
        box_rect,
        t.radius.rounding_xs(),
        Stroke::new(t.sizes.stroke, c.validation.border(t, border)),
        egui::StrokeKind::Inside,
    );
    if on > 0.01 {
        let c = box_rect.center();
        let stroke = Stroke::new(
            t.sizes.stroke_heavy,
            t.colors.primary_foreground.gamma_multiply(on),
        );
        if *value == CheckState::Mixed {
            ui.painter().line_segment(
                [
                    c - vec2(box_side * 0.25, 0.0),
                    c + vec2(box_side * 0.25, 0.0),
                ],
                stroke,
            );
        } else {
            ui.painter().line_segment(
                [
                    pos2(c.x - box_side * 0.24, c.y + box_side * 0.02),
                    pos2(c.x - box_side * 0.04, c.y + box_side * 0.20),
                ],
                stroke,
            );
            ui.painter().line_segment(
                [
                    pos2(c.x - box_side * 0.04, c.y + box_side * 0.20),
                    pos2(c.x + box_side * 0.26, c.y - box_side * 0.18),
                ],
                stroke,
            );
        }
    }
    let text_x = if crate::theme::is_rtl(ui.ctx()) {
        rect.left()
    } else {
        rect.left() + box_side + gap
    };
    ui.painter()
        .galley(pos2(text_x, text_top), label_galley, t.colors.foreground);
    if let Some(g) = desc_galley {
        ui.painter().galley(
            pos2(text_x, text_top + label_h + (t.spacing.s1 - t.sizes.stroke)),
            g,
            t.colors.muted_foreground,
        );
    }
    response
}
