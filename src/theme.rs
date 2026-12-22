//! Apply [`Tokens`] to an egui [`Context`].
//!
//! [`apply`] sets the visuals, a named type scale and spacing. [`add_phosphor`]
//! wires the Phosphor icon font: call it from the consumer's font setup,
//! *after* the consumer has registered its own text fonts. [`tokens`] reads the
//! active palette back, and [`follow_system`] installs a dark and a light
//! palette that follow the OS. [`set_direction`] switches between left-to-right
//! and right-to-left layout, and [`horizontal`] and [`directional_icon`] follow
//! it.
//!
//! ```
//! use tokito_ui::{theme, Tokens};
//! let ctx = egui::Context::default();
//!
//! // Icon font first, then the palette.
//! let mut fonts = egui::FontDefinitions::default();
//! theme::add_phosphor(&mut fonts);
//! ctx.set_fonts(fonts);
//! theme::apply(&ctx, &Tokens::dark());
//! assert!(theme::tokens(&ctx).colors.dark);
//!
//! // Right-to-left layout for widgets that honour it.
//! theme::set_direction(&ctx, theme::Direction::Rtl);
//! assert!(theme::is_rtl(&ctx));
//! ```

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
///
/// The family holds its own copy of the font, with no vertical tweak, so a
/// glyph painted at a point centres on it. The proportional fallback keeps
/// egui-phosphor's tweak, which sits an icon on a text baseline.
pub const ICON_FAMILY: &str = "phosphor";

/// The name of the icon font copy that [`ICON_FAMILY`] resolves to.
const ICON_FONT: &str = "tokito-icons";

/// How far the icon font copy is shifted down, as a fraction of the font size, so
/// the centre of an icon's em box lands on the point it is painted at.
const ICON_Y_OFFSET: f32 = 0.0;

/// The cap height of Inter as a fraction of its em, the height of an upper
/// case letter. [`cap_center_y`] reads it to find the middle of a label's
/// capitals.
pub const INTER_CAP_EM: f32 = 1490.0 / 2048.0;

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
    use egui_phosphor::Variant;
    // The "phosphor" font carries a 0.1 em downward tweak that sits an icon on a
    // text baseline. The icon family wants none of it: its glyphs are placed by
    // their own centre.
    // Use one embedded font for both vertical alignments, including on wasm.
    let bytes = Variant::Regular.font_bytes();
    egui_phosphor::add_font_bytes_to_fonts(fonts, "phosphor", bytes);
    fonts.font_data.insert(
        ICON_FONT.to_owned(),
        egui::FontData::from_static(bytes)
            .tweak(egui::FontTweak {
                y_offset_factor: ICON_Y_OFFSET,
                ..Default::default()
            })
            .into(),
    );
    fonts.families.insert(
        FontFamily::Name(ICON_FAMILY.into()),
        vec![ICON_FONT.to_owned()],
    );
}

/// The y of the middle of a capital letter on the first row of `galley`, when
/// the galley is painted with its top-left at `pos`.
/// This estimate uses Inter’s cap height and the first glyph’s ascent. Custom fonts
/// and fallback glyphs can shift the result.
///
/// The middle of a galley's line box is not the middle of its capitals: the
/// line box carries descender room under the baseline. Centre an icon or a
/// close button on this, not on the galley's height, to line it up with what
/// the eye reads as the text's centre.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let galley = ui.painter().layout_no_wrap(
///     "Title".to_owned(),
///     egui::FontId::proportional(20.0),
///     egui::Color32::WHITE,
/// );
/// let y = tokito_ui::theme::cap_center_y(&galley, egui::pos2(0.0, 10.0));
/// assert!(y > 10.0 && y < 10.0 + galley.size().y);
/// # });
/// ```
#[must_use]
pub fn cap_center_y(galley: &egui::Galley, pos: egui::Pos2) -> f32 {
    let Some(row) = galley.rows.first() else {
        return pos.y + galley.size().y / 2.0;
    };
    let ascent = row.glyphs.first().map_or(0.0, |glyph| glyph.font_ascent);
    let size = galley
        .job
        .sections
        .first()
        .map_or(0.0, |section| section.format.font_id.size);
    pos.y + row.pos.y + ascent - INTER_CAP_EM * size / 2.0
}

/// Mixes a pressed control's fill toward `foreground`, by `opacity.pressed`.
///
/// A pressed control starts from the fill it shows on hover, so a held
/// button reads differently from a hovered one.
///
/// ```
/// use tokito_ui::{theme, Tokens};
/// let t = Tokens::light();
/// assert_ne!(theme::pressed(t.colors.card_hover, &t), t.colors.card_hover);
/// ```
#[must_use]
pub fn pressed(base: egui::Color32, t: &Tokens) -> egui::Color32 {
    crate::lerp_color(base, t.colors.foreground, t.opacity.pressed)
}

/// Returns `rt` at weight `w` (`wght` axis). egui's `.strong()` changes *colour*, not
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

/// A galley of `text` at `size` and weight `w`, wrapped at word breaks to
/// `max_w`.
pub(crate) fn wrapped_weighted_galley(
    ui: &egui::Ui,
    text: &str,
    size: f32,
    w: f32,
    color: egui::Color32,
    max_w: f32,
    rtl: bool,
) -> Arc<egui::Galley> {
    let mut job =
        egui::text::LayoutJob::single_section(text.to_owned(), text_format(size, color, w));
    job.wrap.max_width = max_w.max(1.0);
    if rtl {
        // Rows end at the galley's origin; paint it at the right edge of its rect.
        job.halign = egui::Align::RIGHT;
    }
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
/// The palette's dark flag selects the active style. The host controls fonts
/// (see [`add_phosphor`]), global interaction size and animation time.
pub fn apply(ctx: &Context, t: &Tokens) {
    install(ctx, t);
    ctx.set_theme(if t.colors.dark {
        egui::Theme::Dark
    } else {
        egui::Theme::Light
    });
}

/// Installs a dark and a light palette and follows the OS theme preference.
///
/// Each palette is installed for its own theme, so [`tokens`] returns the
/// one for the theme in effect, including any custom fields or
/// high-contrast values you set on it.
///
/// # Panics
/// The first palette must be dark and the second light.
///
/// ```
/// use tokito_ui::{theme, Tokens};
/// let ctx = egui::Context::default();
/// theme::follow_system(&ctx, &Tokens::dark(), &Tokens::light());
/// ```
pub fn follow_system(ctx: &Context, dark: &Tokens, light: &Tokens) {
    assert!(
        dark.colors.dark && !light.colors.dark,
        "expected a dark and a light theme"
    );
    install(ctx, dark);
    install(ctx, light);
    ctx.set_theme(egui::ThemePreference::System);
}

fn palette_id(dark: bool) -> egui::Id {
    egui::Id::unique(("tokito_ui.palette", dark))
}

/// Returns the active palette: the one last installed for the context's
/// current theme (dark or light), including overrides made through [`apply`]
/// or [`follow_system`]. Before any install it is [`Tokens::dark`] or
/// [`Tokens::light`].
///
/// ```
/// use tokito_ui::{theme, Tokens};
/// let ctx = egui::Context::default();
/// theme::apply(&ctx, &Tokens::light());
/// assert!(!theme::tokens(&ctx).colors.dark);
/// ```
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

/// The left edge of a `width` wide item that starts `inset` from the start edge of `within`.
#[cfg(feature = "studio")]
pub(crate) fn start_x(rtl: bool, within: egui::Rect, inset: f32, width: f32) -> f32 {
    if rtl {
        within.right() - inset - width
    } else {
        within.left() + inset
    }
}

/// The left edge of a `width` wide item that ends `inset` from the end edge of `within`.
#[cfg(feature = "studio")]
pub(crate) fn end_x(rtl: bool, within: egui::Rect, inset: f32, width: f32) -> f32 {
    start_x(!rtl, within, inset, width)
}

/// A cursor that lays items out from the start edge of a rectangle toward its
/// end edge, in the reading direction. In a left-to-right layout it adds up the
/// same sums a left edge plus offsets would, so a mirrored layout leaves the
/// left-to-right one exactly where it was.
#[cfg(feature = "studio")]
#[derive(Clone, Copy, Debug)]
pub(crate) struct Run {
    x: f32,
    rtl: bool,
}

#[cfg(feature = "studio")]
impl Run {
    /// A cursor `inset` from the start edge of `within`.
    pub(crate) fn new(rtl: bool, within: egui::Rect, inset: f32) -> Self {
        Self {
            x: if rtl {
                within.right() - inset
            } else {
                within.left() + inset
            },
            rtl,
        }
    }

    /// A cursor at `x`.
    pub(crate) fn at(rtl: bool, x: f32) -> Self {
        Self { x, rtl }
    }

    /// The cursor's x: the edge nearest the start edge of the next item.
    pub(crate) fn x(&self) -> f32 {
        self.x
    }

    /// The left edge of a `width` wide item placed at the cursor.
    pub(crate) fn left(&self, width: f32) -> f32 {
        if self.rtl {
            self.x - width
        } else {
            self.x
        }
    }

    /// The centre x of a `width` wide item placed at the cursor.
    pub(crate) fn centre(&self, width: f32) -> f32 {
        self.left(width) + width / 2.0
    }

    /// Moves the cursor `distance` toward the end edge.
    pub(crate) fn advance(&mut self, distance: f32) {
        if self.rtl {
            self.x -= distance;
        } else {
            self.x += distance;
        }
    }
}

/// The reading direction of the interface, which decides the leading and
/// trailing edges of directional widgets.
#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub enum Direction {
    /// Left to right. The default.
    #[default]
    Ltr,
    /// Right to left. Layouts from [`horizontal`] mirror, [`directional_icon`]
    /// swaps left and right glyphs, and the arrow keys of a horizontal
    /// [`Roving`](crate::keyboard::Roving) swap.
    Rtl,
}

/// Sets the reading direction for the context and asks for a repaint.
/// Switch it when the UI language changes.
///
/// ```
/// # egui::__run_test_ctx(|ctx| {
/// use tokito_ui::theme::{self, Direction};
/// theme::set_direction(ctx, Direction::Rtl);
/// assert_eq!(theme::direction(ctx), Direction::Rtl);
/// # });
/// ```
pub fn set_direction(ctx: &Context, direction: Direction) {
    ctx.data_mut(|d| d.insert_temp(egui::Id::unique("tokito_ui.direction"), direction));
    ctx.request_repaint();
}

/// Returns the reading direction set by [`set_direction`], [`Direction::Ltr`]
/// until one is set.
pub fn direction(ctx: &Context) -> Direction {
    ctx.data(|d| d.get_temp(egui::Id::unique("tokito_ui.direction")))
        .unwrap_or_default()
}

/// Returns whether the direction is [`Direction::Rtl`].
pub fn is_rtl(ctx: &Context) -> bool {
    direction(ctx) == Direction::Rtl
}

/// Returns a horizontal [`egui::Layout`] that flows in the reading direction:
/// right to left in [`Direction::Rtl`], left to right otherwise. `align` is the
/// cross-axis (vertical) alignment.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let layout = tokito_ui::theme::horizontal(ui.ctx(), egui::Align::Center);
/// ui.with_layout(layout, |ui| {
///     ui.label("Name");
///     ui.label("Value");
/// });
/// # });
/// ```
pub fn horizontal(ctx: &Context, align: egui::Align) -> egui::Layout {
    if is_rtl(ctx) {
        egui::Layout::right_to_left(align)
    } else {
        egui::Layout::left_to_right(align)
    }
}

/// A horizontal [`egui::Layout`] that flows from the end edge toward the start
/// edge: right to left, or left to right in [`Direction::Rtl`]. Use it for the
/// trailing controls of a row.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let layout = tokito_ui::theme::horizontal_end(ui.ctx(), egui::Align::Center);
/// ui.with_layout(layout, |ui| {
///     ui.label("Last");
///     ui.label("First from the end");
/// });
/// # });
/// ```
pub fn horizontal_end(ctx: &Context, align: egui::Align) -> egui::Layout {
    if is_rtl(ctx) {
        egui::Layout::left_to_right(align)
    } else {
        egui::Layout::right_to_left(align)
    }
}

/// [`egui::Ui::horizontal`], but always flowing in the reading direction. The
/// egui method follows the parent column, which is left to right unless the
/// parent happens to be a right-aligned column.
///
/// The row is as tall as the minimum hit target, so a label added before
/// icon buttons centres on them.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// tokito_ui::theme::row(ui, |ui| {
///     ui.label("Conversations");
/// });
/// # });
/// ```
pub fn row<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> egui::InnerResponse<R> {
    let t = tokens(ui.ctx());
    let height = ui
        .spacing()
        .interact_size
        .y
        .max(crate::focus::target(&t, egui::Vec2::ZERO).y);
    let size = egui::vec2(ui.available_size_before_wrap().x, height);
    let layout = horizontal(ui.ctx(), egui::Align::Center);
    ui.allocate_ui_with_layout(size, layout, add)
}

/// A column whose children start at the start edge: left aligned, or right aligned in a
/// right-to-left layout.
pub fn vertical(ctx: &Context) -> egui::Layout {
    egui::Layout::top_down(if is_rtl(ctx) {
        egui::Align::Max
    } else {
        egui::Align::Min
    })
}

fn install(ctx: &Context, t: &Tokens) {
    ctx.data_mut(|d| d.insert_temp(palette_id(t.colors.dark), *t));
    let mut visuals = if t.colors.dark {
        Visuals::dark()
    } else {
        Visuals::light()
    };

    visuals.override_text_color = Some(t.colors.foreground);
    visuals.window_fill = t.colors.popover;
    visuals.panel_fill = t.colors.background;
    visuals.extreme_bg_color = t.colors.card; // editable widget backgrounds
    visuals.faint_bg_color = t.colors.card;
    visuals.hyperlink_color = t.colors.primary;
    visuals.text_cursor.stroke = Stroke::new(t.sizes.stroke_heavy, t.colors.foreground);

    visuals.widgets.noninteractive.bg_fill = t.colors.card;
    visuals.widgets.noninteractive.fg_stroke =
        Stroke::new(t.sizes.stroke, t.colors.muted_foreground);
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(t.sizes.stroke, t.colors.surface_edge());
    visuals.widgets.noninteractive.corner_radius = t.radius.rounding_sm();

    visuals.widgets.inactive.bg_fill = t.colors.card;
    visuals.widgets.inactive.weak_bg_fill = t.colors.popover;
    visuals.widgets.inactive.fg_stroke = Stroke::new(t.sizes.stroke, t.colors.subtle_foreground);
    visuals.widgets.inactive.bg_stroke = Stroke::new(t.sizes.stroke, t.colors.border);
    visuals.widgets.inactive.corner_radius = t.radius.rounding_sm();

    visuals.widgets.hovered.bg_fill = t.colors.card_hover;
    visuals.widgets.hovered.weak_bg_fill = t.colors.card_hover;
    visuals.widgets.hovered.fg_stroke = Stroke::new(t.sizes.stroke, t.colors.foreground);
    visuals.widgets.hovered.bg_stroke = Stroke::new(t.sizes.stroke, t.colors.border_strong);
    visuals.widgets.hovered.corner_radius = t.radius.rounding_sm();

    // egui styles a focused widget as `active`, so its border must match the
    // hovered one: focus shows through the ring alone.
    visuals.widgets.active.bg_fill = t.colors.card_hover;
    visuals.widgets.active.weak_bg_fill = t.colors.muted;
    visuals.widgets.active.fg_stroke = Stroke::new(t.sizes.stroke, t.colors.foreground);
    visuals.widgets.active.bg_stroke = Stroke::new(t.sizes.stroke, t.colors.border_strong);
    visuals.widgets.active.corner_radius = t.radius.rounding_sm();

    visuals.widgets.open.bg_fill = t.colors.card;
    visuals.widgets.open.weak_bg_fill = t.colors.card_hover;
    visuals.widgets.open.bg_stroke = Stroke::new(t.sizes.stroke, t.colors.border_strong);
    visuals.widgets.open.corner_radius = t.radius.rounding_sm();

    visuals.selection.bg_fill = t.colors.primary_soft;
    visuals.selection.stroke = Stroke::new(t.sizes.stroke, t.colors.primary);

    visuals.window_corner_radius = t.radius.rounding_md();
    visuals.menu_corner_radius = t.radius.rounding_sm();
    visuals.window_stroke = Stroke::new(t.sizes.stroke, t.colors.raised_edge());
    visuals.window_shadow = egui::epaint::Shadow::NONE;
    visuals.popup_shadow = t.elevation.md;

    let theme = if t.colors.dark {
        egui::Theme::Dark
    } else {
        egui::Theme::Light
    };

    ctx.style_mut_of(theme, |style| {
        style.visuals = visuals;
        style.interaction.tooltip_delay =
            crate::components::overlays::OverlayTokens::from_tokens(t).tooltip_delay;

        // Named type scale, consume via RichText::text_style(TextStyle::Name(..)).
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
            FontId::new(t.typography.mono, FontFamily::Monospace),
        );

        style.spacing.item_spacing = egui::vec2(t.spacing.s3, t.spacing.s3);
        style.spacing.button_padding = egui::vec2(t.spacing.s3, t.spacing.s2);
        style.spacing.window_margin = egui::Margin::same(t.spacing.s2 as i8);
        style.spacing.menu_margin = egui::Margin::same(t.spacing.s2 as i8);
        style.spacing.indent = t.spacing.s4 + t.spacing.half;

        // Native scroll areas (including nested site and Studio views) use the
        // text foreground for both axes. Keep a hovered thumb quieter than text.
        let scroll = &mut style.spacing.scroll;
        scroll.bar_width = t.sizes.scrollbar_width;
        scroll.bar_outer_margin = t.spacing.half;
        scroll.interact_handle_opacity = t.opacity.scroll_interact;
    });
}

/// Returns the mirrored Phosphor glyph in right-to-left layout, and `glyph`
/// unchanged otherwise.
///
/// The pairs swapped are caret left and right, double caret left and right,
/// arrow left and right, fat arrow left and right, and arrow bend up left and
/// right. Any other glyph is returned as is.
///
/// ```
/// use tokito_ui::{icons::ph, theme::{self, Direction}};
/// # egui::__run_test_ctx(|ctx| {
/// assert_eq!(theme::directional_icon(ctx, ph::CARET_LEFT), ph::CARET_LEFT);
/// theme::set_direction(ctx, Direction::Rtl);
/// assert_eq!(theme::directional_icon(ctx, ph::CARET_LEFT), ph::CARET_RIGHT);
/// # });
/// ```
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
