//! [`Tokens`] — the flat design palette.
//!
//! Start from one of the presets ([`Tokens::dark`] / [`Tokens::light`]). Every
//! component takes a `&Tokens`; there is no global theme singleton, so a
//! consumer can run two themes side by side if it ever needs to.
//!
//! To customise, start from a preset and assign fields:
//!
//! ```
//! let mut t = tokito_ui::Tokens::dark();
//! t.accent = egui::Color32::from_rgb(0xff, 0x6b, 0x35);
//! ```

use egui::{epaint::Shadow, Color32};

/// Transition curve, applied to normalized progress.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Easing {
    Linear,
    EaseOut,
    EaseInOut,
}

impl Easing {
    #[must_use]
    pub fn sample(self, value: f32) -> f32 {
        let x = value.clamp(0.0, 1.0);
        match self {
            Self::Linear => x,
            Self::EaseOut => 1.0 - (1.0 - x).powi(3),
            Self::EaseInOut => x * x * (3.0 - 2.0 * x),
        }
    }
}

/// Durations in seconds.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Motion {
    pub fast: f32,
    pub base: f32,
    pub slow: f32,
    pub easing: Easing,
    pub reduced: bool,
}

/// Font sizes in logical points.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Typography {
    pub micro: f32,
    pub caption: f32,
    pub detail: f32,
    pub compact: f32,
    pub lead: f32,
    pub small: f32,
    pub mono: f32,
    pub label: f32,
    pub button: f32,
    pub body: f32,
    pub subtitle: f32,
    pub title: f32,
    pub display: f32,
}

/// Floating surface shadows from lowest to highest.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Elevation {
    pub sm: Shadow,
    pub md: Shadow,
    pub lg: Shadow,
}

impl Elevation {
    fn new(dark: bool) -> Self {
        let shadow = |offset, blur, alpha| Shadow {
            offset: [0, offset],
            blur,
            spread: 0,
            color: Color32::from_black_alpha(alpha),
        };
        Self {
            sm: shadow(2, 6, if dark { 70 } else { 18 }),
            md: shadow(8, 24, if dark { 115 } else { 30 }),
            lg: shadow(12, 36, if dark { 150 } else { 46 }),
        }
    }
}

/// egui paints these layers in order. Modal content sits above its scrim.
pub struct Layers;
impl Layers {
    pub const BASE: egui::Order = egui::Order::Background;
    pub const SURFACE: egui::Order = egui::Order::Middle;
    pub const OVERLAY: egui::Order = egui::Order::Foreground;
    pub const MODAL: egui::Order = egui::Order::Tooltip;
}

/// The eight avatar fills. Each carries white initials at 4.5:1 contrast or
/// better. Fixed sRGB values: building them from `Hsva` gives pastel, because
/// egui reads HSV as linear light.
const AVATAR_PALETTE: [Color32; 8] = [
    Color32::from_rgb(0xB4, 0x52, 0x4E),
    Color32::from_rgb(0xB0, 0x61, 0x2C),
    Color32::from_rgb(0x8A, 0x74, 0x20),
    Color32::from_rgb(0x3F, 0x84, 0x52),
    Color32::from_rgb(0x1F, 0x80, 0x79),
    Color32::from_rgb(0x3C, 0x72, 0xB0),
    Color32::from_rgb(0x64, 0x61, 0xC4),
    Color32::from_rgb(0xA0, 0x4F, 0x94),
];

/// Colour + metrics palette. Cheap to copy.
///
/// `#[non_exhaustive]` — construct via [`Tokens::dark`] / [`Tokens::light`]
/// and assign fields; new fields can then be added without a breaking change.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Tokens {
    /// Whether this palette is a dark theme. Drives the egui base visuals.
    pub dark: bool,

    /// Semantic surface, content and chart colours. The existing `bg` and
    /// `text` fields are the background and foreground slots.
    pub card_foreground: Color32,
    pub popover: Color32,
    pub popover_foreground: Color32,
    pub primary: Color32,
    pub primary_foreground: Color32,
    pub secondary: Color32,
    pub secondary_foreground: Color32,
    pub muted: Color32,
    pub muted_foreground: Color32,
    pub accent_surface: Color32,
    pub accent_surface_foreground: Color32,
    pub accent_foreground: Color32,
    /// Muted status backgrounds. The destructive ink uses the existing `danger` slot.
    pub destructive_soft: Color32,
    pub success_soft: Color32,
    pub info_soft: Color32,
    pub control_icon_sm: f32,
    pub control_icon_md: f32,
    pub control_icon_lg: f32,
    pub destructive_foreground: Color32,
    pub success_foreground: Color32,
    pub warning_foreground: Color32,
    pub info: Color32,
    pub info_foreground: Color32,
    pub input: Color32,
    pub ring: Color32,
    pub sidebar: Color32,
    pub sidebar_foreground: Color32,
    pub sidebar_primary: Color32,
    pub sidebar_primary_foreground: Color32,
    pub sidebar_accent: Color32,
    pub sidebar_accent_foreground: Color32,
    pub sidebar_border: Color32,
    pub sidebar_ring: Color32,
    pub chart_1: Color32,
    pub chart_2: Color32,
    pub chart_3: Color32,
    pub chart_4: Color32,
    pub chart_5: Color32,
    pub chart_6: Color32,
    pub chart_7: Color32,
    pub chart_8: Color32,

    pub typography: Typography,
    pub elevation: Elevation,
    pub motion: Motion,
    pub radius_full: f32,
    pub control_xs: f32,
    pub icon_xs: f32,
    pub icon_xl: f32,
    pub header_height: f32,
    pub sidebar_width: f32,
    pub sidebar_icon_width: f32,
    pub sidebar_mobile_breakpoint: f32,
    pub scrollbar_width: f32,
    pub resize_handle_hit: f32,
    pub radius_xl: f32,
    pub space_half: f32,
    pub space_6: f32,
    pub space_7: f32,
    pub space_8: f32,
    pub stroke: f32,
    pub ring_width: f32,
    pub ring_offset: f32,
    pub avatar_palette: [Color32; 8],
    pub avatar_foreground: Color32,
    pub switch_thumb: Color32,
    pub brand_tile: Color32,
    pub slider_thumb_radius: f32,
    pub menu_min_width: f32,
    pub banner_button_height: f32,
    pub toast_button_height: f32,
    pub toast_text_width: f32,
    pub saved_duration: std::time::Duration,
    pub number_input_debounce: std::time::Duration,
    pub space_1_5: f32,
    pub space_2_5: f32,
    pub space_3_5: f32,
    pub space_4_5: f32,
    pub icon_base: f32,
    pub icon_button: f32,
    pub control_compact: f32,
    pub control_tall: f32,
    pub row_height: f32,
    pub row_height_lg: f32,
    pub panel_width: f32,
    pub content_width: f32,
    pub menu_item_highlight: Color32,
    pub control_sm: f32,
    pub control_md: f32,
    pub control_lg: f32,
    pub icon_sm: f32,
    pub icon_md: f32,
    pub icon_lg: f32,
    pub disabled_opacity: f32,
    pub target_size: f32,
    pub scrim: Color32,
    pub backdrop: Color32,
    pub toast_duration: std::time::Duration,
    pub action_toast_duration: std::time::Duration,

    /// Window background — the surface everything sits on.
    pub bg: Color32,
    /// Chrome surfaces: top bar, menus, overlays.
    pub bg_chrome: Color32,
    /// Card / raised surface at rest.
    pub card: Color32,
    /// Card / raised surface when hovered.
    pub card_hover: Color32,

    /// Default 1 px border.
    pub border: Color32,
    /// Quieter border — section dividers, soft separators.
    pub border_soft: Color32,
    /// Emphasised border — hover, focus rings.
    pub border_strong: Color32,

    /// Primary text.
    pub text: Color32,
    /// Secondary text — subtitles, secondary labels.
    pub text_2: Color32,
    /// Muted text — metadata, timestamps, placeholders.
    pub text_3: Color32,
    /// Disabled text / disabled control foreground.
    pub text_disabled: Color32,

    /// Brand / primary accent.
    pub accent: Color32,
    /// Readable ink on top of [`Self::accent`] fills.
    pub accent_ink: Color32,
    /// Translucent accent wash — tinted backgrounds, soft highlights.
    pub accent_soft: Color32,
    /// Calendar and other contiguous multi-selection backgrounds.
    pub selection_range: Color32,

    /// Secondary accent — a distinct category colour (e.g. templates).
    pub accent_2: Color32,
    /// Translucent secondary-accent wash.
    pub accent_2_soft: Color32,

    /// Hover fill for a row on a flat surface (menu rows, nav items, ghost
    /// buttons): white at 5.5 % on dark, ink at 5 % on light. Translucent, so
    /// it works on `card` and on `bg_chrome` alike.
    pub row_hover: Color32,
    /// Pressed / selected fill for a row: white at 8.5 % on dark, ink at 7 %
    /// on light. The quiet selection of a nav item or a pressed menu row.
    pub row_selected: Color32,

    /// Danger / destructive.
    pub danger: Color32,
    /// Warning / caution.
    pub warning: Color32,
    /// Translucent warning wash — rows / surfaces that need attention.
    pub warning_soft: Color32,
    /// Success / positive.
    pub success: Color32,

    /// Corner radii.
    /// Extra-small — tight controls where `radius_sm` reads as a circle
    /// (checkbox boxes, small swatches).
    pub radius_xs: f32,
    pub radius_sm: f32,
    pub radius_md: f32,
    pub radius_lg: f32,

    /// Spacing scale.
    pub space_1: f32,
    pub space_2: f32,
    pub space_3: f32,
    pub space_4: f32,
    pub space_5: f32,

    // -----------------------------------------------------------------------
    // Schematic palette
    // -----------------------------------------------------------------------
    //
    // These describe colours for a schematic / CAD-style canvas. They live
    // here (in the shared design layer) so a consumer's editor canvas pulls
    // from the same `Tokens` value that drives its chrome — one token source.
    //
    // A non-canvas consumer can ignore these fields; the presets below pick
    // reasonable defaults.
    /// Schematic sheet background.
    pub canvas_bg: Color32,
    /// Minor grid line — quiet, for the dense grid step.
    pub canvas_grid_minor: Color32,
    /// Major grid line — stronger, every Nth grid step.
    pub canvas_grid_major: Color32,
    /// Sheet frame border / title block strokes.
    pub canvas_frame: Color32,

    /// Symbol body ink — schematic outlines at rest.
    pub sym_ink: Color32,
    /// Symbol body fill — pale KiCad-style component body.
    pub sym_body_fill: Color32,
    /// Symbol body ink when hovered.
    pub sym_ink_hover: Color32,
    /// Symbol body ink when selected.
    pub sym_ink_selected: Color32,
    /// Subtle outline ring (anti-aliasing halo, soft separators).
    pub sym_outline: Color32,
    /// Selection ring around the symbol bounding box.
    pub sym_sel_ring: Color32,

    /// Wire — default ink.
    pub wire: Color32,
    /// Wire — highlighted (same net under cursor / search match).
    pub wire_highlight: Color32,
    /// Wire — selected.
    pub wire_selected: Color32,

    /// Net label ink.
    pub label_ink: Color32,
    /// Reference designator ink.
    pub refdes_ink: Color32,
    /// Pin name / number ink.
    pub pin_ink: Color32,
    /// Pin "hot" ink — active connection point, current drag.
    pub pin_hot: Color32,

    /// Marquee / multi-select fill.
    pub selection: Color32,
    /// Preview backdrop (place-tool ghost, drag preview).
    pub preview_bg: Color32,

    // -----------------------------------------------------------------------
    // Chat palette
    // -----------------------------------------------------------------------
    //
    // Surfaces for the chat / AI helper UI. Bubbles sit one step lighter than
    // [`Self::bg`]; avatars use a tinted disc behind a glyph or initials.
    /// Assistant chat bubble fill.
    pub chat_bubble_bg: Color32,
    /// User chat bubble fill.
    pub chat_bubble_bg_user: Color32,
    /// Assistant avatar disc — tinted with the brand accent.
    pub chat_avatar_bg: Color32,
    /// User avatar disc — neutral.
    pub chat_avatar_bg_user: Color32,
}

impl Tokens {
    /// Dark theme — the default. Matches the locked Tokito design.
    pub fn dark() -> Self {
        Self {
            dark: true,
            scrim: Color32::from_rgba_unmultiplied(12, 13, 16, 247),
            backdrop: Color32::from_black_alpha(150),
            toast_duration: Self::TOAST_DURATION,
            action_toast_duration: Self::ACTION_TOAST_DURATION,
            bg: Color32::from_rgb(0x0c, 0x0d, 0x10),
            bg_chrome: Color32::from_rgb(0x11, 0x12, 0x16),
            card: Color32::from_rgb(0x16, 0x18, 0x1d),
            card_hover: Color32::from_rgb(0x1c, 0x1f, 0x26),
            border: Color32::from_rgb(0x71, 0x76, 0x80),
            border_soft: Color32::from_rgb(0x71, 0x76, 0x80),
            border_strong: Color32::from_rgb(0x94, 0x9a, 0xa6),
            text: Color32::from_rgb(0xec, 0xed, 0xf0),
            text_2: Color32::from_rgb(0xb5, 0xbb, 0xc6),
            text_3: Color32::from_rgb(0x9c, 0xa4, 0xb0),
            text_disabled: Color32::from_rgb(0x44, 0x47, 0x4f),
            accent: Color32::from_rgb(0x08, 0xc9, 0xaa),
            accent_ink: Color32::from_rgb(0x03, 0x24, 0x1d),
            accent_soft: Color32::from_rgba_unmultiplied(0x08, 0xc9, 0xaa, 0x24),
            selection_range: Color32::from_rgba_unmultiplied(0x08, 0xc9, 0xaa, 0x24),
            accent_2: Color32::from_rgb(0x9d, 0xa3, 0xff),
            accent_2_soft: Color32::from_rgba_unmultiplied(0x54, 0x56, 0xf0, 0x29),
            row_hover: Color32::from_rgba_unmultiplied(255, 255, 255, 14),
            menu_item_highlight: Color32::from_rgba_unmultiplied(255, 255, 255, 14),
            row_selected: Color32::from_rgba_unmultiplied(255, 255, 255, 22),
            danger: Color32::from_rgb(0xff, 0x85, 0x8e),
            warning: Color32::from_rgb(0xe0, 0xa4, 0x3f),
            warning_soft: Color32::from_rgba_unmultiplied(0xe0, 0xa4, 0x3f, 0x0c),
            success: Color32::from_rgb(0x3e, 0xcf, 0x8e),
            card_foreground: Color32::from_rgb(0xec, 0xed, 0xf0),
            popover: Color32::from_rgb(0x11, 0x12, 0x16),
            popover_foreground: Color32::from_rgb(0xec, 0xed, 0xf0),
            primary: Color32::from_rgb(0x08, 0xc9, 0xaa),
            primary_foreground: Color32::from_rgb(0x03, 0x24, 0x1d),
            secondary: Color32::from_rgb(0x1c, 0x1f, 0x26),
            secondary_foreground: Color32::from_rgb(0xec, 0xed, 0xf0),
            muted: Color32::from_rgb(0x1c, 0x1f, 0x26),
            muted_foreground: Color32::from_rgb(0x9c, 0xa4, 0xb0),
            accent_foreground: Color32::from_rgb(0x03, 0x24, 0x1d),
            destructive_soft: Color32::from_rgb(0x37, 0x19, 0x23),
            success_soft: Color32::from_rgb(0x0b, 0x31, 0x24),
            info_soft: Color32::from_rgb(0x12, 0x28, 0x40),
            control_icon_sm: 24.0,
            control_icon_md: 34.0,
            control_icon_lg: 40.0,
            destructive_foreground: Color32::from_rgb(0x19, 0x04, 0x08),
            success_foreground: Color32::from_rgb(0x04, 0x1f, 0x13),
            warning_foreground: Color32::from_rgb(0x25, 0x17, 0x05),
            info: Color32::from_rgb(0x83, 0xbc, 0xff),
            info_foreground: Color32::from_rgb(0x06, 0x18, 0x29),
            input: Color32::from_rgb(0x71, 0x76, 0x80),
            ring: Color32::from_rgb(0x49, 0xdb, 0xc7),
            sidebar: Color32::from_rgb(0x11, 0x12, 0x16),
            sidebar_foreground: Color32::from_rgb(0xec, 0xed, 0xf0),
            sidebar_primary: Color32::from_rgb(0x08, 0xc9, 0xaa),
            sidebar_primary_foreground: Color32::from_rgb(0x03, 0x24, 0x1d),
            sidebar_accent: Color32::from_rgb(0x1c, 0x1f, 0x26),
            sidebar_accent_foreground: Color32::from_rgb(0xec, 0xed, 0xf0),
            accent_surface: Color32::from_rgb(0x1c, 0x1f, 0x26),
            accent_surface_foreground: Color32::from_rgb(0xec, 0xed, 0xf0),
            sidebar_border: Color32::from_rgb(0x71, 0x76, 0x80),
            sidebar_ring: Color32::from_rgb(0x49, 0xdb, 0xc7),
            chart_1: Color32::from_rgb(0x49, 0xdb, 0xc7),
            chart_2: Color32::from_rgb(0x99, 0xba, 0xff),
            chart_3: Color32::from_rgb(0xe4, 0xb8, 0x5e),
            chart_4: Color32::from_rgb(0xff, 0x85, 0x8e),
            chart_5: Color32::from_rgb(0xb5, 0x9b, 0xff),
            chart_6: Color32::from_rgb(0x65, 0xd9, 0x96),
            chart_7: Color32::from_rgb(0xfc, 0x9d, 0xd2),
            chart_8: Color32::from_rgb(0x78, 0xd4, 0xff),
            typography: Typography {
                micro: 10.5,
                caption: 11.0,
                detail: 11.5,
                compact: 12.5,
                lead: 15.0,
                small: 12.0,
                mono: 12.0,
                label: 13.0,
                button: 13.5,
                body: 14.0,
                subtitle: 16.0,
                title: 20.0,
                display: 27.0,
            },
            motion: Motion {
                fast: 0.11,
                base: 0.2,
                slow: 0.3,
                easing: Easing::EaseInOut,
                reduced: false,
            },
            elevation: Elevation::new(true),
            radius_full: 255.0,
            control_xs: 24.0,
            icon_xs: 10.0,
            icon_xl: 24.0,
            header_height: 52.0,
            sidebar_width: 256.0,
            sidebar_icon_width: 48.0,
            sidebar_mobile_breakpoint: 768.0,
            scrollbar_width: 8.0,
            resize_handle_hit: 8.0,
            radius_xl: 24.0,
            space_half: 2.0,
            space_6: 32.0,
            space_7: 40.0,
            space_8: 48.0,
            stroke: 1.0,
            ring_width: 2.0,
            ring_offset: 2.0,
            avatar_palette: AVATAR_PALETTE,
            avatar_foreground: Color32::WHITE,
            switch_thumb: Color32::from_rgb(0xfa, 0xfb, 0xfc),
            brand_tile: Color32::from_rgb(0x07, 0x10, 0x1e),
            slider_thumb_radius: 8.0,
            menu_min_width: 120.0,
            banner_button_height: 32.0,
            toast_button_height: 26.0,
            toast_text_width: 320.0,
            saved_duration: std::time::Duration::from_secs(2),
            number_input_debounce: std::time::Duration::from_millis(600),
            space_1_5: 6.0,
            space_2_5: 10.0,
            space_3_5: 14.0,
            space_4_5: 20.0,
            icon_base: 14.0,
            icon_button: 18.0,
            control_compact: 28.0,
            control_tall: 44.0,
            row_height: 36.0,
            row_height_lg: 56.0,
            panel_width: 420.0,
            content_width: 880.0,
            control_sm: 30.0,
            control_md: 34.0,
            control_lg: 40.0,
            icon_sm: 12.0,
            icon_md: 16.0,
            icon_lg: 20.0,
            disabled_opacity: 0.55,
            target_size: Self::MIN_TARGET,
            radius_xs: 4.0,
            radius_sm: 7.0,
            radius_md: 12.0,
            radius_lg: 16.0,
            space_1: 4.0,
            space_2: 8.0,
            space_3: 12.0,
            space_4: 16.0,
            space_5: 24.0,
            // Schematic palette — dark variant. Cool teal-ink schematic
            // against a deep slate sheet, warm orange selection ring.
            canvas_bg: Color32::from_rgb(0x14, 0x16, 0x1c),
            canvas_grid_minor: Color32::from_rgba_unmultiplied(0x60, 0x64, 0x70, 0x1c),
            canvas_grid_major: Color32::from_rgba_unmultiplied(0x7a, 0x80, 0x8c, 0x34),
            canvas_frame: Color32::from_rgb(0x4a, 0x4f, 0x5a),
            sym_ink: Color32::from_rgb(0xe6, 0xe8, 0xec),
            sym_body_fill: Color32::from_rgb(0x22, 0x24, 0x2a),
            sym_ink_hover: Color32::from_rgb(0x2d, 0xd4, 0xbf),
            sym_ink_selected: Color32::from_rgb(0xff, 0xff, 0xff),
            sym_outline: Color32::from_rgb(0x2a, 0x2c, 0x32),
            sym_sel_ring: Color32::from_rgb(0xe0, 0x78, 0x20),
            wire: Color32::from_rgb(0x9d, 0xc7, 0xff),
            wire_highlight: Color32::from_rgb(0x2d, 0xd4, 0xbf),
            wire_selected: Color32::from_rgb(0xe0, 0x78, 0x20),
            label_ink: Color32::from_rgb(0xb9, 0xc7, 0xdc),
            refdes_ink: Color32::from_rgb(0x9a, 0x9d, 0xa7),
            pin_ink: Color32::from_rgb(0xa8, 0xb0, 0xbe),
            pin_hot: Color32::from_rgb(0xe0, 0x78, 0x20),
            selection: Color32::from_rgba_unmultiplied(0xe0, 0x78, 0x20, 0x33),
            preview_bg: Color32::from_rgb(0x1a, 0x1c, 0x22),
            // Chat palette — dark. Bubble one step lighter than `bg`; assistant
            // avatar tinted with the accent, user avatar a muted neutral disc.
            chat_bubble_bg: Color32::from_rgb(0x15, 0x18, 0x1d),
            chat_bubble_bg_user: Color32::from_rgb(0x1c, 0x20, 0x27),
            chat_avatar_bg: Color32::from_rgb(0x12, 0x34, 0x30),
            chat_avatar_bg_user: Color32::from_rgb(0x24, 0x27, 0x2e),
        }
    }

    /// Light theme.
    pub fn light() -> Self {
        Self {
            dark: false,
            scrim: Color32::from_rgb(243, 245, 248),
            backdrop: Color32::from_black_alpha(150),
            toast_duration: Self::TOAST_DURATION,
            action_toast_duration: Self::ACTION_TOAST_DURATION,
            bg: Color32::from_rgb(0xf3, 0xf5, 0xf8),
            bg_chrome: Color32::from_rgb(0xff, 0xff, 0xff),
            card: Color32::from_rgb(0xff, 0xff, 0xff),
            card_hover: Color32::from_rgb(0xfb, 0xfc, 0xfe),
            border: Color32::from_rgb(0x77, 0x7f, 0x8b),
            border_soft: Color32::from_rgb(0x77, 0x7f, 0x8b),
            border_strong: Color32::from_rgb(0x53, 0x5e, 0x6d),
            text: Color32::from_rgb(0x14, 0x17, 0x1d),
            text_2: Color32::from_rgb(0x57, 0x60, 0x6f),
            text_3: Color32::from_rgb(0x60, 0x69, 0x77),
            text_disabled: Color32::from_rgb(0xaa, 0xb2, 0xbd),
            accent: Color32::from_rgb(0x00, 0x6e, 0x5d),
            accent_ink: Color32::from_rgb(0xff, 0xff, 0xff),
            accent_soft: Color32::from_rgba_unmultiplied(0x08, 0xc9, 0xaa, 0x1f),
            selection_range: Color32::from_rgba_unmultiplied(0x08, 0xc9, 0xaa, 0x1f),
            accent_2: Color32::from_rgb(0x44, 0x47, 0xe2),
            accent_2_soft: Color32::from_rgba_unmultiplied(0x54, 0x56, 0xf0, 0x1f),
            row_hover: Color32::from_rgba_unmultiplied(20, 23, 29, 13),
            menu_item_highlight: Color32::from_rgba_unmultiplied(20, 23, 29, 13),
            row_selected: Color32::from_rgba_unmultiplied(20, 23, 29, 18),
            danger: Color32::from_rgb(0xb0, 0x24, 0x37),
            warning: Color32::from_rgb(0x85, 0x51, 0x00),
            warning_soft: Color32::from_rgba_unmultiplied(0xe0, 0xa4, 0x3f, 0x16),
            success: Color32::from_rgb(0x08, 0x70, 0x44),
            card_foreground: Color32::from_rgb(0x14, 0x17, 0x1d),
            popover: Color32::from_rgb(0xff, 0xff, 0xff),
            popover_foreground: Color32::from_rgb(0x14, 0x17, 0x1d),
            primary: Color32::from_rgb(0x00, 0x6e, 0x5d),
            primary_foreground: Color32::from_rgb(0xff, 0xff, 0xff),
            secondary: Color32::from_rgb(0xe5, 0xea, 0xf0),
            secondary_foreground: Color32::from_rgb(0x14, 0x17, 0x1d),
            muted: Color32::from_rgb(0xe5, 0xea, 0xf0),
            muted_foreground: Color32::from_rgb(0x57, 0x60, 0x6f),
            accent_foreground: Color32::from_rgb(0xff, 0xff, 0xff),
            destructive_soft: Color32::from_rgb(0xff, 0xeb, 0xee),
            success_soft: Color32::from_rgb(0xe0, 0xf7, 0xed),
            info_soft: Color32::from_rgb(0xe6, 0xf2, 0xff),
            control_icon_sm: 24.0,
            control_icon_md: 34.0,
            control_icon_lg: 40.0,
            destructive_foreground: Color32::from_rgb(0xff, 0xff, 0xff),
            success_foreground: Color32::from_rgb(0xff, 0xff, 0xff),
            warning_foreground: Color32::from_rgb(0xff, 0xff, 0xff),
            info: Color32::from_rgb(0x15, 0x4f, 0x9e),
            info_foreground: Color32::from_rgb(0xff, 0xff, 0xff),
            input: Color32::from_rgb(0x77, 0x7f, 0x8b),
            ring: Color32::from_rgb(0x00, 0x5f, 0x9e),
            sidebar: Color32::from_rgb(0xff, 0xff, 0xff),
            sidebar_foreground: Color32::from_rgb(0x14, 0x17, 0x1d),
            sidebar_primary: Color32::from_rgb(0x00, 0x6e, 0x5d),
            sidebar_primary_foreground: Color32::from_rgb(0xff, 0xff, 0xff),
            sidebar_accent: Color32::from_rgb(0xe5, 0xea, 0xf0),
            sidebar_accent_foreground: Color32::from_rgb(0x14, 0x17, 0x1d),
            accent_surface: Color32::from_rgb(0xe5, 0xea, 0xf0),
            accent_surface_foreground: Color32::from_rgb(0x14, 0x17, 0x1d),
            sidebar_border: Color32::from_rgb(0x77, 0x7f, 0x8b),
            sidebar_ring: Color32::from_rgb(0x00, 0x5f, 0x9e),
            chart_1: Color32::from_rgb(0x00, 0x6e, 0x5d),
            chart_2: Color32::from_rgb(0x27, 0x56, 0xa0),
            chart_3: Color32::from_rgb(0x88, 0x51, 0x00),
            chart_4: Color32::from_rgb(0xb0, 0x24, 0x37),
            chart_5: Color32::from_rgb(0x71, 0x40, 0xa8),
            chart_6: Color32::from_rgb(0x17, 0x71, 0x43),
            chart_7: Color32::from_rgb(0xa2, 0x2c, 0x70),
            chart_8: Color32::from_rgb(0x02, 0x64, 0x85),
            typography: Typography {
                micro: 10.5,
                caption: 11.0,
                detail: 11.5,
                compact: 12.5,
                lead: 15.0,
                small: 12.0,
                mono: 12.0,
                label: 13.0,
                button: 13.5,
                body: 14.0,
                subtitle: 16.0,
                title: 20.0,
                display: 27.0,
            },
            motion: Motion {
                fast: 0.11,
                base: 0.2,
                slow: 0.3,
                easing: Easing::EaseInOut,
                reduced: false,
            },
            elevation: Elevation::new(false),
            radius_full: 255.0,
            control_xs: 24.0,
            icon_xs: 10.0,
            icon_xl: 24.0,
            header_height: 52.0,
            sidebar_width: 256.0,
            sidebar_icon_width: 48.0,
            sidebar_mobile_breakpoint: 768.0,
            scrollbar_width: 8.0,
            resize_handle_hit: 8.0,
            radius_xl: 24.0,
            space_half: 2.0,
            space_6: 32.0,
            space_7: 40.0,
            space_8: 48.0,
            stroke: 1.0,
            ring_width: 2.0,
            ring_offset: 2.0,
            avatar_palette: AVATAR_PALETTE,
            avatar_foreground: Color32::WHITE,
            switch_thumb: Color32::from_rgb(0xfa, 0xfb, 0xfc),
            brand_tile: Color32::from_rgb(0x07, 0x10, 0x1e),
            slider_thumb_radius: 8.0,
            menu_min_width: 120.0,
            banner_button_height: 32.0,
            toast_button_height: 26.0,
            toast_text_width: 320.0,
            saved_duration: std::time::Duration::from_secs(2),
            number_input_debounce: std::time::Duration::from_millis(600),
            space_1_5: 6.0,
            space_2_5: 10.0,
            space_3_5: 14.0,
            space_4_5: 20.0,
            icon_base: 14.0,
            icon_button: 18.0,
            control_compact: 28.0,
            control_tall: 44.0,
            row_height: 36.0,
            row_height_lg: 56.0,
            panel_width: 420.0,
            content_width: 880.0,
            control_sm: 30.0,
            control_md: 34.0,
            control_lg: 40.0,
            icon_sm: 12.0,
            icon_md: 16.0,
            icon_lg: 20.0,
            disabled_opacity: 0.55,
            target_size: Self::MIN_TARGET,
            radius_xs: 4.0,
            radius_sm: 7.0,
            radius_md: 12.0,
            radius_lg: 16.0,
            space_1: 4.0,
            space_2: 8.0,
            space_3: 12.0,
            space_4: 16.0,
            space_5: 24.0,
            // Schematic palette — light variant. Schematic-ink (near-black)
            // on a soft slate sheet; same warm orange selection.
            canvas_bg: Color32::from_rgb(0xf4, 0xf7, 0xfa),
            canvas_grid_minor: Color32::from_rgba_unmultiplied(0x8c, 0x94, 0x9e, 0x1c),
            canvas_grid_major: Color32::from_rgba_unmultiplied(0x78, 0x80, 0x8c, 0x34),
            canvas_frame: Color32::from_rgb(0xa8, 0xae, 0xb8),
            sym_ink: Color32::from_rgb(0x1c, 0x20, 0x26),
            sym_body_fill: Color32::from_rgb(0xff, 0xfb, 0xde),
            sym_ink_hover: Color32::from_rgb(0x14, 0x34, 0x5c),
            sym_ink_selected: Color32::from_rgb(0x10, 0x14, 0x1a),
            sym_outline: Color32::from_rgb(0xfa, 0xfb, 0xfc),
            sym_sel_ring: Color32::from_rgb(0xe0, 0x78, 0x20),
            wire: Color32::from_rgb(0x30, 0x5e, 0x84),
            wire_highlight: Color32::from_rgb(0x14, 0x84, 0x76),
            wire_selected: Color32::from_rgb(0xe0, 0x78, 0x20),
            label_ink: Color32::from_rgb(0x28, 0x48, 0x6c),
            refdes_ink: Color32::from_rgb(0x30, 0x36, 0x3e),
            pin_ink: Color32::from_rgb(0x48, 0x58, 0x6c),
            pin_hot: Color32::from_rgb(0xe0, 0x78, 0x20),
            selection: Color32::from_rgba_unmultiplied(0xe0, 0x78, 0x20, 0x33),
            preview_bg: Color32::from_rgb(0xf4, 0xf5, 0xf7),
            // Chat palette — light. Bubble matches `card`; assistant avatar
            // a pale teal wash, user avatar a soft neutral.
            chat_bubble_bg: Color32::from_rgb(0xff, 0xff, 0xff),
            chat_bubble_bg_user: Color32::from_rgb(0xf0, 0xfa, 0xf7),
            chat_avatar_bg: Color32::from_rgb(0xd8, 0xef, 0xea),
            chat_avatar_bg_user: Color32::from_rgb(0xe6, 0xea, 0xef),
        }
    }

    /// Default lifetime of a transient toast.
    pub const TOAST_DURATION: std::time::Duration = std::time::Duration::from_secs(4);
    pub const ACTION_TOAST_DURATION: std::time::Duration = std::time::Duration::from_secs(10);
    /// Minimum interactive dimension in logical points.
    pub const MIN_TARGET: f32 = 24.0;

    /// The existing danger ink is also the destructive surface.
    pub fn destructive(&self) -> Color32 {
        self.danger
    }
    pub fn danger_ink(&self) -> Color32 {
        self.destructive_foreground
    }
    pub fn danger_soft(&self) -> Color32 {
        self.destructive_soft
    }
    pub fn control_height_sm(&self) -> f32 {
        self.control_sm
    }
    pub fn control_height_md(&self) -> f32 {
        self.control_md
    }
    pub fn control_height_lg(&self) -> f32 {
        self.control_lg
    }
    pub fn hit_min(&self) -> f32 {
        self.target_size.max(Self::MIN_TARGET)
    }
    pub fn type_h1(&self) -> f32 {
        self.typography.display
    }
    pub fn type_h2(&self) -> f32 {
        self.typography.subtitle
    }
    pub fn type_h3(&self) -> f32 {
        self.typography.label
    }
    pub fn type_body(&self) -> f32 {
        self.typography.body
    }
    pub fn type_button(&self) -> f32 {
        self.typography.button
    }
    pub fn type_small(&self) -> f32 {
        self.typography.small
    }
    pub fn type_mono(&self) -> f32 {
        self.typography.mono
    }
    pub fn motion_hover(&self) -> f32 {
        self.motion.fast
    }
    pub fn popover_fg(&self) -> Color32 {
        self.popover_foreground
    }
    pub fn muted_fg(&self) -> Color32 {
        self.muted_foreground
    }
    pub fn destructive_fg(&self) -> Color32 {
        self.destructive_foreground
    }
    pub fn background(&self) -> Color32 {
        self.bg
    }
    pub fn foreground(&self) -> Color32 {
        self.text
    }

    pub fn high_contrast_dark() -> Self {
        Self::dark().high_contrast()
    }
    pub fn high_contrast_light() -> Self {
        Self::light().high_contrast()
    }

    fn high_contrast(mut self) -> Self {
        let (surface, ink) = if self.dark {
            (Color32::BLACK, Color32::WHITE)
        } else {
            (Color32::WHITE, Color32::BLACK)
        };
        self.bg = surface;
        self.bg_chrome = surface;
        self.card = surface;
        self.popover = surface;
        self.sidebar = surface;
        self.text = ink;
        self.card_foreground = ink;
        self.popover_foreground = ink;
        self.secondary_foreground = ink;
        self.sidebar_foreground = ink;
        self.sidebar_accent_foreground = ink;
        self.text_2 = ink;
        self.text_3 = ink;
        self.muted_foreground = ink;
        self.border = ink;
        self.border_soft = ink;
        self.border_strong = ink;
        self.input = ink;
        self.ring = ink;
        self.sidebar_border = ink;
        self.sidebar_ring = ink;
        self.ring_width = 3.0;
        self
    }

    /// Resolve a named preset, falling back to dark.
    pub fn from_name(name: &str) -> Self {
        match name.to_ascii_lowercase().as_str() {
            "light" => Self::light(),
            "high-contrast-light" => Self::high_contrast_light(),
            "high-contrast-dark" => Self::high_contrast_dark(),
            _ => Self::dark(),
        }
    }

    pub fn popup_shadow(&self) -> Shadow {
        self.elevation.md
    }
    pub fn rounding_lg(&self) -> egui::CornerRadius {
        egui::CornerRadius::same(self.radius_lg as u8)
    }

    /// `radius_md` as an [`egui::CornerRadius`].
    pub fn rounding_md(&self) -> egui::CornerRadius {
        egui::CornerRadius::same(self.radius_md as u8)
    }

    /// `radius_sm` as an [`egui::CornerRadius`].
    pub fn rounding_sm(&self) -> egui::CornerRadius {
        egui::CornerRadius::same(self.radius_sm as u8)
    }

    /// `radius_xs` as an [`egui::CornerRadius`].
    pub fn rounding_xs(&self) -> egui::CornerRadius {
        egui::CornerRadius::same(self.radius_xs as u8)
    }
}
