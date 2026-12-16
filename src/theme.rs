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
/// ```
/// # let ctx = egui::Context::default();
/// let mut fonts = egui::FontDefinitions::default();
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
    install(ctx, t);
    ctx.set_theme(if t.dark {
        egui::Theme::Dark
    } else {
        egui::Theme::Light
    });
}

/// Install both styles once. egui switches between them when the OS changes.
pub fn follow_system(ctx: &Context) {
    install(ctx, &Tokens::dark());
    install(ctx, &Tokens::light());
    ctx.set_theme(egui::ThemePreference::System);
}

fn palette_id(dark: bool) -> egui::Id {
    egui::Id::unique(("tokito_ui.palette", dark))
}

/// The active palette, including runtime overrides made through [`apply`].
#[must_use]
pub fn tokens(ctx: &Context) -> Tokens {
    let dark = ctx.theme() == egui::Theme::Dark;
    ctx.data(|d| d.get_temp(palette_id(dark)))
        .unwrap_or_else(|| {
            if dark {
                Tokens::dark()
            } else {
                Tokens::light()
            }
        })
}

/// Logical leading and trailing edges for directional widgets.
#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum Direction {
    #[default]
    Ltr,
    Rtl,
}

pub fn set_direction(ctx: &Context, direction: Direction) {
    ctx.data_mut(|d| d.insert_temp(egui::Id::unique("tokito_ui.direction"), direction));
    ctx.request_repaint();
}

pub fn direction(ctx: &Context) -> Direction {
    ctx.data(|d| d.get_temp(egui::Id::unique("tokito_ui.direction")))
        .unwrap_or_default()
}

pub fn is_rtl(ctx: &Context) -> bool {
    direction(ctx) == Direction::Rtl
}

pub fn horizontal(ctx: &Context, align: egui::Align) -> egui::Layout {
    if is_rtl(ctx) {
        egui::Layout::right_to_left(align)
    } else {
        egui::Layout::left_to_right(align)
    }
}

fn install(ctx: &Context, t: &Tokens) {
    ctx.data_mut(|d| d.insert_temp(palette_id(t.dark), *t));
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
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(t.stroke, t.text_3);
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(t.stroke, t.border_soft);
    visuals.widgets.noninteractive.corner_radius = t.rounding_sm();

    visuals.widgets.inactive.bg_fill = t.card;
    visuals.widgets.inactive.weak_bg_fill = t.bg_chrome;
    visuals.widgets.inactive.fg_stroke = Stroke::new(t.stroke, t.text_2);
    visuals.widgets.inactive.bg_stroke = Stroke::new(t.stroke, t.border);
    visuals.widgets.inactive.corner_radius = t.rounding_sm();

    visuals.widgets.hovered.bg_fill = t.card_hover;
    visuals.widgets.hovered.fg_stroke = Stroke::new(t.stroke, t.text);
    visuals.widgets.hovered.bg_stroke = Stroke::new(t.stroke, t.border_strong);
    visuals.widgets.hovered.corner_radius = t.rounding_sm();

    visuals.widgets.active.bg_fill = t.card_hover;
    visuals.widgets.active.fg_stroke = Stroke::new(t.stroke, t.text);
    visuals.widgets.active.bg_stroke = Stroke::new(t.stroke, t.accent);
    visuals.widgets.active.corner_radius = t.rounding_sm();

    visuals.widgets.open.bg_fill = t.card;
    visuals.widgets.open.bg_stroke = Stroke::new(t.stroke, t.border_strong);
    visuals.widgets.open.corner_radius = t.rounding_sm();

    visuals.selection.bg_fill = t.accent_soft;
    visuals.selection.stroke = Stroke::new(t.stroke, t.accent);

    visuals.window_corner_radius = t.rounding_md();
    visuals.menu_corner_radius = t.rounding_sm();
    visuals.window_stroke = Stroke::new(t.stroke, t.border_strong);
    visuals.window_shadow = egui::epaint::Shadow::NONE;
    visuals.popup_shadow = t.popup_shadow();

    let theme = if t.dark {
        egui::Theme::Dark
    } else {
        egui::Theme::Light
    };

    ctx.style_mut_of(theme, |style| {
        style.visuals = visuals;

        // Named type scale — consume via RichText::text_style(TextStyle::Name(..)).
        let proportional = |size: f32| FontId::new(size, FontFamily::Proportional);
        style
            .text_styles
            .insert(TextStyle::Heading, proportional(t.typography.display));
        style.text_styles.insert(
            TextStyle::Name(Arc::from("h2")),
            proportional(t.typography.subtitle),
        );
        style.text_styles.insert(
            TextStyle::Name(Arc::from("h3")),
            proportional(t.typography.label),
        );
        style
            .text_styles
            .insert(TextStyle::Body, proportional(t.typography.body));
        style
            .text_styles
            .insert(TextStyle::Button, proportional(t.typography.button));
        style
            .text_styles
            .insert(TextStyle::Small, proportional(t.typography.small));
        style.text_styles.insert(
            TextStyle::Monospace,
            FontId::new(t.typography.small, FontFamily::Monospace),
        );

        style.spacing.item_spacing = egui::vec2(t.space_3, t.space_3);
        style.spacing.button_padding = egui::vec2(t.space_3, t.space_2);
        style.spacing.window_margin = egui::Margin::same(t.space_2 as i8);
        style.spacing.menu_margin = egui::Margin::same(t.space_2 as i8);
        style.spacing.indent = t.space_4 + t.space_half;
        style.spacing.interact_size = crate::focus::target(t, style.spacing.interact_size);
        style.animation_time = if t.motion.reduced { 0.0 } else { t.motion.fast };
    });
}

/// Mirror horizontal Phosphor glyphs while preserving non-directional icons.
#[must_use]
pub fn directional_icon<'a>(ctx: &Context, glyph: &'a str) -> &'a str {
    use crate::icons::ph;
    if !is_rtl(ctx) {
        return glyph;
    }
    match glyph {
        ph::CARET_LEFT => ph::CARET_RIGHT,
        ph::CARET_RIGHT => ph::CARET_LEFT,
        ph::CARET_DOUBLE_LEFT => ph::CARET_DOUBLE_RIGHT,
        ph::CARET_DOUBLE_RIGHT => ph::CARET_DOUBLE_LEFT,
        ph::ARROW_LEFT => ph::ARROW_RIGHT,
        ph::ARROW_RIGHT => ph::ARROW_LEFT,
        ph::ARROW_FAT_LEFT => ph::ARROW_FAT_RIGHT,
        ph::ARROW_FAT_RIGHT => ph::ARROW_FAT_LEFT,
        ph::ARROW_BEND_UP_LEFT => ph::ARROW_BEND_UP_RIGHT,
        ph::ARROW_BEND_UP_RIGHT => ph::ARROW_BEND_UP_LEFT,
        _ => glyph,
    }
}
