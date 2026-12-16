//! Animation using the current context's motion settings.
use crate::theme;
use egui::{Context, Id, Ui};

pub fn reduced(ctx: &Context) -> bool {
    theme::tokens(ctx).motion.reduced || ctx.global_style().animation_time <= 0.0
}

/// Ease a transition, snapping to its destination when motion is reduced.
pub fn animate(ctx: &Context, id: Id, on: bool, seconds: f32) -> f32 {
    let motion = theme::tokens(ctx).motion;
    if motion.reduced || ctx.global_style().animation_time <= 0.0 || seconds <= 0.0 {
        return f32::from(on);
    }
    motion
        .easing
        .sample(ctx.animate_bool_with_time(id, on, seconds))
}

pub fn hover(ui: &Ui, id: Id, hovered: bool) -> f32 {
    animate(ui.ctx(), id, hovered, theme::tokens(ui.ctx()).motion.fast)
}

/// Periodic paint time. A reduced-motion indicator has a stable phase and
/// schedules no animation frames.
pub fn time(ui: &Ui) -> f32 {
    if reduced(ui.ctx()) {
        return 0.0;
    }
    ui.ctx()
        .request_repaint_after(std::time::Duration::from_secs_f32(1.0 / 30.0));
    ui.input(|i| i.time) as f32
}

/// Scale a duration or displacement, including those supplied by an application.
#[must_use]
pub fn factor(ctx: &Context) -> f32 {
    if reduced(ctx) {
        0.0
    } else {
        1.0
    }
}

/// Interpolate a numeric position without scheduling frames in reduced-motion mode.
pub fn value(ctx: &Context, id: Id, target: f32, seconds: f32) -> f32 {
    if reduced(ctx) || seconds <= 0.0 {
        target
    } else {
        ctx.animate_value_with_time(id, target, seconds)
    }
}

/// Clockwise phase in radians. Reduced motion uses a static leading arc.
#[must_use]
pub fn spin(ui: &Ui, revolutions_per_second: f32) -> f32 {
    time(ui) * std::f32::consts::TAU * revolutions_per_second
}
