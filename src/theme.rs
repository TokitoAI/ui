//! Apply [`Tokens`] to an egui [`Context`].
//!
//! [`apply`] sets the visuals, a named type scale and spacing. [`add_phosphor`]
//! wires the Phosphor icon font — call it from the consumer's font setup,
//! *after* the consumer has registered its own text fonts.

use crate::tokens::Tokens;
use egui::{Context, FontDefinitions, FontFamily, FontId, Stroke, TextStyle, Visuals};
use std::sync::Arc;

/// The dedicated egui font family that [`crate::icons`] renders glyphs through.
///
/// Phosphor is registered both as a *fallback* on the proportional family
/// (so a stray icon in normal text still resolves) and as this *dedicated*
/// family. Rendering icons through the dedicated family guarantees Phosphor's
/// Private-Use-Area codepoints are never intercepted by a text font that
/// happens to occupy the same PUA range (e.g. Inter Variable).
pub const ICON_FAMILY: &str = "phosphor";

/// Register the Phosphor icon font on `fonts`.
///
/// Call this from the consumer's font setup after inserting text fonts:
///
/// ```ignore
/// let mut fonts = egui::FontDefinitions::default();
/// // ... insert Inter / your text fonts ...
/// tokito_ui::theme::add_phosphor(&mut fonts);
/// ctx.set_fonts(fonts);
/// ```
pub fn add_phosphor(fonts: &mut FontDefinitions) {
    egui_phosphor::add_to_fonts(fonts, egui_phosphor::Variant::Regular);
    fonts.families.insert(
        FontFamily::Name(ICON_FAMILY.into()),
        vec!["phosphor".to_owned()],
    );
}

/// Text weight of regular body text.
pub const W_REGULAR: f32 = 400.0;
/// Text weight of labels and names (`wght` 500).
pub const W_MEDIUM: f32 = 500.0;
/// Text weight of titles (`wght` 600).
pub const W_SEMIBOLD: f32 = 600.0;

/// `rt` at weight `w` (`wght` axis). egui's `.strong()` changes *colour*, not
/// weight; this is how a title is actually bold. A font with no `wght` axis
/// (egui's built-in fonts) ignores it and draws its regular face; the app
/// bundles Inter Variable, which has one.
pub fn weight(rt: egui::RichText, w: f32) -> egui::RichText {
    rt.variation("wght", w)
}

/// A [`egui::text::TextFormat`] for a `LayoutJob`: proportional `size`,
/// `color` and weight `w` (see [`weight`]).
pub fn text_format(size: f32, color: egui::Color32, w: f32) -> egui::text::TextFormat {
    egui::text::TextFormat {
        font_id: FontId::proportional(size),
        color,
        coords: egui::epaint::text::VariationCoords::new([("wght", w)]),
        ..Default::default()
    }
}

/// A one-line galley of `text` at `size` and weight `w`, no wrapping. Pass
/// `Color32::PLACEHOLDER` to colour it at paint time.
pub(crate) fn weighted_galley(
    ui: &egui::Ui,
    text: &str,
    size: f32,
    w: f32,
    color: egui::Color32,
) -> Arc<egui::Galley> {
    let job = egui::text::LayoutJob::single_section(text.to_owned(), text_format(size, color, w));
    ui.fonts_mut(|f| f.layout_job(job))
}

/// A one-line galley of `text` at `size` and weight `w`, cut with "…" when
/// wider than `max_w`.
pub(crate) fn elided_weighted_galley(
    ui: &egui::Ui,
    text: &str,
    size: f32,
    w: f32,
    color: egui::Color32,
    max_w: f32,
) -> Arc<egui::Galley> {
    let mut job =
        egui::text::LayoutJob::single_section(text.to_owned(), text_format(size, color, w));
    job.wrap.max_width = max_w.max(1.0);
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    ui.fonts_mut(|f| f.layout_job(job))
}

/// Apply tokens to the context: visuals, the named type scale and spacing.
///
/// The theme (light / dark) comes from [`Tokens::dark`] — one source of truth.
/// Fonts are the consumer's responsibility (see [`add_phosphor`]); this only
/// touches [`egui::Style`] and [`egui::Visuals`].
pub fn apply(ctx: &Context, t: &Tokens) {
    let mut visuals = if t.dark {
        Visuals::dark()
    } else {
        Visuals::light()
    };

    visuals.override_text_color = Some(t.text);
    visuals.window_fill = t.bg_chrome;
    visuals.panel_fill = t.bg;
    visuals.extreme_bg_color = t.card; // editable widget backgrounds
    visuals.faint_bg_color = t.card;
    visuals.hyperlink_color = t.accent;

    visuals.widgets.noninteractive.bg_fill = t.card;
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, t.text_3);
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, t.border_soft);
    visuals.widgets.noninteractive.corner_radius = t.rounding_sm();

    visuals.widgets.inactive.bg_fill = t.card;
    visuals.widgets.inactive.weak_bg_fill = t.bg_chrome;
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, t.text_2);
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, t.border);
    visuals.widgets.inactive.corner_radius = t.rounding_sm();

    visuals.widgets.hovered.bg_fill = t.card_hover;
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, t.text);
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, t.border_strong);
    visuals.widgets.hovered.corner_radius = t.rounding_sm();

    visuals.widgets.active.bg_fill = t.card_hover;
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, t.text);
    visuals.widgets.active.bg_stroke = Stroke::new(1.0, t.accent);
    visuals.widgets.active.corner_radius = t.rounding_sm();

    visuals.widgets.open.bg_fill = t.card;
    visuals.widgets.open.bg_stroke = Stroke::new(1.0, t.border_strong);
    visuals.widgets.open.corner_radius = t.rounding_sm();

    visuals.selection.bg_fill = t.accent_soft;
    visuals.selection.stroke = Stroke::new(1.0, t.accent);

    visuals.window_corner_radius = t.rounding_md();
    visuals.menu_corner_radius = t.rounding_sm();
    visuals.window_stroke = Stroke::new(1.0, t.border_strong);
    visuals.window_shadow = egui::epaint::Shadow::NONE;
    visuals.popup_shadow = t.popup_shadow();

    // egui 0.34+ keeps separate dark/light `Style`s on the `Context` instead
    // of one active `Style`. Pin the active theme to what `t` resolved to,
    // then fully overwrite that theme's style — preserves the pre-0.34
    // behaviour of `apply()` unconditionally driving the single active style.
    let theme = if t.dark {
        egui::Theme::Dark
    } else {
        egui::Theme::Light
    };
    ctx.set_theme(theme);

    ctx.style_mut_of(theme, |style| {
        style.visuals = visuals;

        // Named type scale — consume via RichText::text_style(TextStyle::Name(..)).
        let proportional = |size: f32| FontId::new(size, FontFamily::Proportional);
        style
            .text_styles
            .insert(TextStyle::Heading, proportional(27.0));
        style
            .text_styles
            .insert(TextStyle::Name(Arc::from("h2")), proportional(16.0));
        style
            .text_styles
            .insert(TextStyle::Name(Arc::from("h3")), proportional(13.0));
        style
            .text_styles
            .insert(TextStyle::Body, proportional(14.0));
        style
            .text_styles
            .insert(TextStyle::Button, proportional(13.5));
        style
            .text_styles
            .insert(TextStyle::Small, proportional(12.0));
        style.text_styles.insert(
            TextStyle::Monospace,
            FontId::new(12.0, FontFamily::Monospace),
        );

        style.spacing.item_spacing = egui::vec2(t.space_3, t.space_3);
        style.spacing.button_padding = egui::vec2(t.space_3, t.space_2);
        style.spacing.window_margin = egui::Margin::same(t.space_2 as i8);
        style.spacing.menu_margin = egui::Margin::same(t.space_2 as i8);
        style.spacing.indent = 18.0;
    });
}
