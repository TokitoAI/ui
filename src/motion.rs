//! Animation using the current context's motion settings.
//!
//! Every helper reads `motion` from the active tokens ([`crate::theme::tokens`])
//! and honours reduced motion: when [`reduced`] is true, an animation snaps to
//! its end value and no repaint is scheduled. Reach for this module when a
//! control eases between two states ([`animate`], [`hover`], [`value`]) or
//! paints something that moves with time ([`time`], [`spin`]).
//!
//! ```
//! # use tokito_ui::motion;
//! # egui::__run_test_ui(|ui| {
//! let id = egui::Id::unique("panel-open");
//! let open = true;
//! // 0.0 to 1.0 over 0.2 seconds, eased by the tokens' easing curve.
//! let t = motion::animate(ui.ctx(), id, open, 0.2);
//! assert!((0.0..=1.0).contains(&t));
//!
//! // A slow spinner phase in radians: one turn every two seconds.
//! let angle = motion::spin(ui, 0.5);
//! # let _ = angle;
//! # });
//! ```
use crate::theme;
use egui::{Context, Id, Ui};

/// Returns whether motion is reduced: true when `motion.reduced` is set in
/// the tokens, or egui's `animation_time` is 0 or less.
///
/// ```
/// # egui::__run_test_ctx(|ctx| {
/// let _snap = tokito_ui::motion::reduced(ctx);
/// # });
/// ```
pub fn reduced(ctx: &Context) -> bool {
    theme::tokens(ctx).motion.reduced || ctx.global_style().animation_time <= 0.0
}

/// Eases a two-state transition and returns its progress from 0.0 to 1.0.
///
/// The value moves toward 1.0 while `on` is true and toward 0.0 while it is
/// false, over `seconds`, shaped by the tokens' easing curve. `id` keys the
/// animation, so keep it stable. When motion is reduced or `seconds` is 0 or
/// less, it returns the destination (1.0 or 0.0) at once.
///
/// ```
/// # egui::__run_test_ctx(|ctx| {
/// let id = egui::Id::unique("accordion");
/// let progress = tokito_ui::motion::animate(ctx, id, true, 0.15);
/// assert!((0.0..=1.0).contains(&progress));
/// # });
/// ```
pub fn animate(ctx: &Context, id: Id, on: bool, seconds: f32) -> f32 {
    let motion = theme::tokens(ctx).motion;
    if reduced(ctx) || seconds <= 0.0 {
        return f32::from(on);
    }
    motion
        .easing
        .sample(ctx.animate_bool_with_time(id, on, seconds))
}

/// Eases a hover highlight: like [`animate`] with the tokens' `motion.fast`
/// duration (0.11 s by default). Returns 0.0 to 1.0.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let response = ui.button("Save");
/// let glow = tokito_ui::motion::hover(ui, response.id.with("hover"), response.hovered());
/// assert!((0.0..=1.0).contains(&glow));
/// # });
/// ```
pub fn hover(ui: &Ui, id: Id, hovered: bool) -> f32 {
    animate(ui.ctx(), id, hovered, theme::tokens(ui.ctx()).motion.fast)
}

/// Returns the input time in seconds, to drive a looping animation.
///
/// It also asks egui for another frame after the tokens' `motion.frame_interval`
/// (1/30 s by default). When motion is reduced it returns 0.0 and schedules
/// nothing, so an indicator built on it holds a fixed phase.
pub fn time(ui: &Ui) -> f32 {
    if reduced(ui.ctx()) {
        return 0.0;
    }
    ui.ctx()
        .request_repaint_after(theme::tokens(ui.ctx()).motion.frame_interval);
    ui.input(|i| i.time) as f32
}

/// Eases a number toward `target` over `seconds` and returns its current
/// value, keyed by `id`. When motion is reduced or `seconds` is 0 or less, it
/// returns `target` at once and schedules no frames.
///
/// ```
/// # egui::__run_test_ctx(|ctx| {
/// let id = egui::Id::unique("indicator-x");
/// let x = tokito_ui::motion::value(ctx, id, 120.0, 0.2);
/// # let _ = x;
/// # });
/// ```
pub fn value(ctx: &Context, id: Id, target: f32, seconds: f32) -> f32 {
    if reduced(ctx) || seconds <= 0.0 {
        target
    } else {
        ctx.animate_value_with_time(id, target, seconds)
    }
}

/// Returns a spinner's phase in radians: [`time`] times a full turn
/// (2 pi) times `revolutions_per_second`. Reduced motion returns 0.0.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// // One turn per second.
/// let angle = tokito_ui::motion::spin(ui, 1.0);
/// # let _ = angle;
/// # });
/// ```
#[must_use]
pub fn spin(ui: &Ui, revolutions_per_second: f32) -> f32 {
    time(ui) * std::f32::consts::TAU * revolutions_per_second
}
