//! Standalone on/off switches: [`toggle`] with a trailing label and [`switch`]
//! for a settings row.
//!
//! Both flip a caller-owned `bool`. To put a switch in a
//! [`field`](fn@crate::components::field) with validation or a description,
//! use [`switch_field`](crate::components::switch_field).
use crate::lerp_color;
use crate::tokens::Tokens;
use egui::{pos2, vec2, Color32, Rect, Response, Sense, TextStyle, Ui};

/// A switch / toggle with a trailing `label`.
///
/// Flips `*value` on click and animates the knob + track. Returns the row's
/// [`Response`]; `.changed()` is true on the frame it flips. The label is
/// drawn after the track, on the other side in a right-to-left theme.
///
/// # Keyboard
///
/// Space or Enter flips the focused switch, as egui turns both into a click.
///
/// # Accessibility
///
/// The role is `Switch`, named by `label`, and the on state is reported as
/// checked. Icon-font glyphs in `label` are left out of the name.
///
/// ```
/// # use tokito_ui::{components::*, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// let mut enabled = false;
/// toggle(ui, &t, &mut enabled, "Show grid");
/// # });
/// ```
pub fn toggle(ui: &mut Ui, t: &Tokens, value: &mut bool, label: &str) -> Response {
    let track = vec2(
        t.sizes.control_lg - t.spacing.half,
        t.spacing.s5 - t.spacing.half,
    );
    let galley = ui.painter().layout_no_wrap(
        label.to_owned(),
        TextStyle::Body.resolve(ui.style()),
        Color32::PLACEHOLDER,
    );
    let total = vec2(
        track.x + (t.spacing.s2 + t.sizes.stroke) + galley.size().x,
        track.y,
    );
    let (rect, mut response) =
        ui.allocate_exact_size(crate::focus::target(t, total), Sense::click());
    crate::focus::ring(ui, &response);
    if response.clicked() {
        *value = !*value;
        response.mark_changed();
    }
    crate::a11y::describe(&response, egui::Role::Switch, label);
    crate::a11y::checked(&response, *value);
    let on = crate::motion::animate(ui.ctx(), response.id, *value, t.motion.fast);

    let rtl = crate::theme::is_rtl(ui.ctx());
    let track_rect = Rect::from_min_size(
        pos2(
            if rtl {
                rect.right() - track.x
            } else {
                rect.left()
            },
            rect.center().y - track.y / 2.0,
        ),
        track,
    );
    ui.painter().rect_filled(
        track_rect,
        egui::CornerRadius::same((track.y / 2.0) as u8),
        lerp_color(t.colors.border_strong, t.colors.primary, on),
    );
    let knob_x = egui::lerp(
        (track_rect.left() + track.y / 2.0)..=(track_rect.right() - track.y / 2.0),
        if crate::theme::is_rtl(ui.ctx()) {
            1.0 - on
        } else {
            on
        },
    );
    ui.painter().circle_filled(
        pos2(knob_x, track_rect.center().y),
        t.spacing.s2,
        t.colors.switch_thumb,
    );
    ui.painter().galley(
        pos2(
            if rtl {
                rect.left()
            } else {
                track_rect.right() + (t.spacing.s2 + t.sizes.stroke)
            },
            rect.center().y - galley.size().y / 2.0,
        ),
        galley,
        t.colors.foreground,
    );
    response
}

/// A bare 32 x 18 switch for a settings row: `primary` track when on, a 14 pt
/// knob, no label (the row carries it). Flips `*value` on click. Use
/// [`toggle`] when the switch has its own trailing label.
///
/// # Keyboard
///
/// Space or Enter flips the focused switch.
///
/// # Accessibility
///
/// The role is `Switch`, named by `label` even though nothing visible shows it.
/// The on state is reported as checked.
///
/// ```
/// # use tokito_ui::{components::*, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// let mut enabled = false;
/// switch(ui, &t, &mut enabled, "Show grid");
/// # });
/// ```
pub fn switch(ui: &mut Ui, t: &Tokens, value: &mut bool, label: &str) -> Response {
    let size = vec2(t.spacing.s6, t.sizes.icon_md + t.spacing.half);
    let (hit, mut response) = ui.allocate_exact_size(crate::focus::target(t, size), Sense::click());
    crate::focus::ring(ui, &response);
    let rect = Rect::from_center_size(hit.center(), size);
    if response.clicked() {
        *value = !*value;
        response.mark_changed();
    }

    crate::a11y::describe(&response, egui::Role::Switch, label);
    crate::a11y::checked(&response, *value);
    let on = crate::motion::animate(ui.ctx(), response.id, *value, t.motion.fast);
    ui.painter().rect_filled(
        rect,
        egui::CornerRadius::same((t.spacing.s2 + t.sizes.stroke) as u8),
        lerp_color(t.colors.border_strong, t.colors.primary, on),
    );
    let knob_x = egui::lerp(
        (rect.left() + (t.spacing.s2 + t.sizes.stroke))
            ..=(rect.right() - (t.spacing.s2 + t.sizes.stroke)),
        if crate::theme::is_rtl(ui.ctx()) {
            1.0 - on
        } else {
            on
        },
    );
    ui.painter().circle_filled(
        pos2(knob_x, rect.center().y),
        t.spacing.s2 - t.sizes.stroke,
        t.colors.switch_thumb,
    );
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response
}
