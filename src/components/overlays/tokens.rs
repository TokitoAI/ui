//! Overlay metrics that the shared [`Tokens`] table does not carry: tooltip
//! and hover-card timing, arrow geometry, surface widths and drawer physics.
//!
//! Each value is derived from [`Tokens`] where a shared token fits, so a
//! retuned theme carries through. Read the active set with [`overlay_tokens`]
//! and override it per context with [`set_overlay_tokens`].
//!
//! ```
//! # let ctx = egui::Context::default();
//! use tokito_ui::components::overlays::{overlay_tokens, set_overlay_tokens};
//! let mut o = overlay_tokens(&ctx);
//! o.tooltip_delay = 0.4;
//! set_overlay_tokens(&ctx, o);
//! ```
use crate::Tokens;

/// Overlay timings in seconds and metrics in logical points.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct OverlayTokens {
    /// Hover time before a tooltip opens (Radix `delayDuration`).
    pub tooltip_delay: f32,
    /// After a tooltip closes, another opens at once within this window.
    pub tooltip_skip_delay: f32,
    /// Hover or focus time before a hover card opens.
    pub hover_card_open_delay: f32,
    /// Time a hover card stays after the pointer and focus leave.
    pub hover_card_close_delay: f32,
    /// Hover time before a navigation-menu trigger opens its panel.
    pub navigation_delay: f32,
    /// The window after a navigation panel closes in which the next opens at once.
    pub navigation_skip_delay: f32,
    /// Touch press time that opens a context menu.
    pub long_press: f32,
    /// Base of the triangular arrow on a floating surface.
    pub arrow_width: f32,
    /// Height of that arrow, added to the side offset.
    pub arrow_height: f32,
    /// Default popover width (shadcn `w-72`).
    pub popover_width: f32,
    /// Default hover card width (shadcn `w-64`).
    pub hover_card_width: f32,
    /// Widest a tooltip grows before its text wraps.
    pub tooltip_max_width: f32,
    /// Dialog widths for `Sm`, `Md`, `Lg` and `Xl`.
    pub dialog_widths: [f32; 4],
    /// Alert dialog widths for `Sm` and `Default`.
    pub alert_dialog_widths: [f32; 2],
    /// Sheet extents for `Sm`, `Md` and `Lg` (width for a side sheet, height
    /// for a top or bottom one).
    pub sheet_sizes: [f32; 3],
    /// Fraction of the viewport a sheet may take at most.
    pub sheet_max_fraction: f32,
    /// Drawer handle bar size.
    pub drawer_handle: egui::Vec2,
    /// A release faster than this (points per second) flings the drawer.
    pub drawer_fling_velocity: f32,
    /// Dragged past this fraction of the lowest snap point, a drawer dismisses.
    pub drawer_dismiss_fraction: f32,
    /// Starting scale of a floating surface as it enters.
    pub enter_scale: f32,
    /// Command palette width and list height.
    pub command_width: f32,
    /// The tallest the command palette's result list grows before it scrolls.
    pub command_list_height: f32,
    /// How far down the screen the command palette's top edge sits, as a
    /// fraction of the screen height. The palette hangs from this line, so it
    /// does not re-centre as the results change.
    pub command_top_fraction: f32,
    /// Calendar day cell side.
    pub calendar_cell: f32,
}

impl OverlayTokens {
    /// Derive the set from a theme.
    #[must_use]
    pub fn from_tokens(t: &Tokens) -> Self {
        Self {
            tooltip_delay: 0.7,
            tooltip_skip_delay: 0.3,
            hover_card_open_delay: 0.7,
            hover_card_close_delay: 0.3,
            navigation_delay: 0.2,
            navigation_skip_delay: 0.3,
            long_press: 0.5,
            arrow_width: t.spacing.s3,
            arrow_height: t.spacing.s1_5,
            popover_width: t.spacing.s8 * 6.0,
            hover_card_width: t.sizes.menu_width,
            tooltip_max_width: t.sizes.menu_width + t.spacing.s8,
            dialog_widths: [
                t.sizes.panel_width - t.spacing.s8 - t.spacing.s4,
                t.sizes.panel_width + t.spacing.s7 + t.spacing.s1,
                t.sizes.panel_width + t.spacing.s8 * 4.0 + t.spacing.s4,
                t.sizes.content_width - t.spacing.s8 - t.spacing.s4,
            ],
            alert_dialog_widths: [
                t.sizes.panel_width - t.spacing.s8 * 2.0 - t.spacing.s4,
                t.sizes.panel_width + t.spacing.s7 + t.spacing.s1,
            ],
            sheet_sizes: [
                t.sizes.sidebar_width + t.spacing.s8,
                t.sizes.panel_width - t.spacing.s7 + t.spacing.s4,
                t.sizes.panel_width + t.spacing.s8 * 2.0,
            ],
            sheet_max_fraction: 0.75,
            drawer_handle: egui::vec2(t.spacing.s8 * 2.0, t.spacing.s1_5),
            drawer_fling_velocity: t.sizes.content_width,
            drawer_dismiss_fraction: 0.5,
            enter_scale: 0.95,
            command_width: t.sizes.panel_width + t.spacing.s7 + t.spacing.s1,
            command_list_height: t.sizes.menu_scroll_height + t.sizes.menu_row_height * 2.5,
            command_top_fraction: 0.15,
            calendar_cell: t.sizes.control_md - t.spacing.half,
        }
    }
}

fn key() -> egui::Id {
    egui::Id::unique("tokito_ui.overlay_tokens")
}

/// The overlay metrics in force on `ctx`: an override set with
/// [`set_overlay_tokens`], or the set derived from the active theme.
///
/// ```
/// # use tokito_ui::components::overlays::overlay_tokens;
/// # egui::__run_test_ctx(|ctx| {
/// let o = overlay_tokens(ctx);
/// assert!(o.tooltip_delay > 0.0);
/// # });
/// ```
#[must_use]
pub fn overlay_tokens(ctx: &egui::Context) -> OverlayTokens {
    ctx.data(|d| d.get_temp(key()))
        .unwrap_or_else(|| OverlayTokens::from_tokens(&crate::theme::tokens(ctx)))
}

/// Override the overlay metrics for every overlay drawn on `ctx`.
///
/// ```
/// # use tokito_ui::components::overlays::{overlay_tokens, set_overlay_tokens};
/// # egui::__run_test_ctx(|ctx| {
/// let mut o = overlay_tokens(ctx);
/// o.tooltip_delay = 0.2;
/// set_overlay_tokens(ctx, o);
/// # });
/// ```
pub fn set_overlay_tokens(ctx: &egui::Context, tokens: OverlayTokens) {
    ctx.data_mut(|d| d.insert_temp(key(), tokens));
}
