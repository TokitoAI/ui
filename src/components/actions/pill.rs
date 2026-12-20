//! The shared look of a small inline pill.
//!
//! [`PillStyle`] names the two looks that tables, result rows and the badge
//! functions share. The painting helpers are crate-private; reach for
//! [`accent_badge`] or [`status_badge`] to draw one.
use crate::components::*;
use crate::tokens::Tokens;
use egui::{vec2, Color32, Rect, Stroke, TextStyle, Ui, Vec2};

/// How a small inline pill is painted, a [`CellText::badge`], a
/// [`ResultRow::badge`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum PillStyle {
    /// Solid accent fill with accent ink, the one recommended item
    /// ("Best"), as [`accent_badge`].
    Solid,
    /// A soft wash of the tone, inked in it ("Exact", "Obsolete"), as
    /// [`status_badge`]; [`BannerKind::Info`] is a neutral bordered pill
    /// (a package, "0603").
    Tone(BannerKind),
}

/// A pill's resolved colours (resolved against [`Tokens`] up front so a pill
/// can be painted where no `&Tokens` is in reach).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct PillColors {
    fill: Color32,
    ink: Color32,
    stroke: Option<Color32>,
}

impl PillColors {
    pub(crate) fn of(t: &Tokens, style: PillStyle) -> Self {
        match style {
            PillStyle::Solid => Self {
                fill: t.colors.primary,
                ink: t.colors.primary_foreground,
                stroke: None,
            },
            PillStyle::Tone(BannerKind::Info) => Self {
                fill: t.colors.card,
                ink: t.colors.subtle_foreground,
                stroke: Some(t.colors.surface_edge()),
            },
            PillStyle::Tone(kind) => {
                let accent = kind_accent(t, kind);
                Self {
                    fill: accent.gamma_multiply(t.opacity.badge),
                    ink: accent,
                    stroke: None,
                }
            }
        }
    }
}

pub(crate) fn pill_galley(ui: &Ui, text: &str) -> std::sync::Arc<egui::Galley> {
    ui.painter().layout_no_wrap(
        text.to_owned(),
        TextStyle::Small.resolve(ui.style()),
        Color32::PLACEHOLDER,
    )
}

pub(crate) fn pill_size(t: &Tokens, galley: &egui::Galley) -> Vec2 {
    vec2(
        galley.size().x + t.spacing.pill_padding.x * 2.0,
        galley.size().y.max(t.typography.caption) + t.spacing.pill_padding.y * 2.0,
    )
}

pub(crate) fn paint_pill(
    t: &Tokens,
    ui: &Ui,
    rect: Rect,
    galley: std::sync::Arc<egui::Galley>,
    colors: PillColors,
) {
    let radius = rect.height() * 0.5;
    ui.painter().rect_filled(rect, radius, colors.fill);
    if let Some(stroke) = colors.stroke {
        ui.painter().rect_stroke(
            rect.shrink(t.sizes.stroke * 0.5),
            radius,
            Stroke::new(t.sizes.stroke, stroke),
            egui::StrokeKind::Inside,
        );
    }
    let size = galley.size();
    ui.painter()
        .galley(rect.center() - size / 2.0, galley, colors.ink);
}
