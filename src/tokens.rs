//! [`Tokens`] — semantic colours and component metrics.
//!
//! Start from one of the presets ([`Tokens::dark`] / [`Tokens::light`]). Every
//! context keeps its own palette. Install it with [`crate::theme::apply`]
//! and pass it to components that take `&Tokens`.
//!
//! To customise, start from a preset and assign fields:
//!
//! ```
//! let mut t = tokito_ui::Tokens::dark();
//! t.colors.primary = egui::Color32::from_rgb(0xff, 0x6b, 0x35);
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
#[cfg_attr(feature = "serde", serde(default))]
pub struct Motion {
    pub number_input_debounce: std::time::Duration,
    pub pulse_stagger: f32,
    pub pulse_rate: f32,
    pub spin_rate: f32,
    pub frame_interval: std::time::Duration,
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
#[cfg_attr(feature = "serde", serde(default))]
pub struct Typography {
    pub weight_regular: f32,
    pub weight_medium: f32,
    pub weight_semibold: f32,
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
#[cfg_attr(feature = "serde", serde(default))]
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
    /// Toasts and floating status. They sit above modals, so feedback from
    /// an action taken inside a dialog stays visible and clickable.
    pub const NOTICE: egui::Order = egui::Order::Debug;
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

impl Default for Motion {
    fn default() -> Self {
        Self {
            number_input_debounce: std::time::Duration::from_millis(600),
            pulse_stagger: 0.6,
            pulse_rate: 3.2,
            spin_rate: 1.1,
            frame_interval: std::time::Duration::from_secs_f32(1.0 / 30.0),
            fast: 0.11,
            base: 0.2,
            slow: 0.3,
            easing: Easing::EaseInOut,
            reduced: false,
        }
    }
}
impl Default for Typography {
    fn default() -> Self {
        Self {
            weight_regular: 400.0,
            weight_medium: 500.0,
            weight_semibold: 600.0,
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
        }
    }
}
impl Default for Elevation {
    fn default() -> Self {
        Self::new(true)
    }
}
/// Identity tint for textures. This is a multiplicative colour, independent of theme.
pub(crate) const TEXTURE_TINT: Color32 = Color32::WHITE;

#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(default)
)]
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Colors {
    pub dark: bool,
    pub foreground: Color32,
    pub popover: Color32,
    pub primary: Color32,
    pub primary_foreground: Color32,
    pub muted: Color32,
    pub muted_foreground: Color32,
    pub destructive_soft: Color32,
    pub success_soft: Color32,
    pub info_soft: Color32,
    pub destructive_foreground: Color32,
    pub success_foreground: Color32,
    pub warning_foreground: Color32,
    pub info: Color32,
    pub info_foreground: Color32,
    pub border: Color32,
    pub ring: Color32,
    pub chart_1: Color32,
    pub chart_2: Color32,
    pub chart_3: Color32,
    pub chart_4: Color32,
    pub chart_5: Color32,
    pub chart_6: Color32,
    pub chart_7: Color32,
    pub chart_8: Color32,
    pub avatar_palette: [Color32; 8],
    pub avatar_foreground: Color32,
    pub switch_thumb: Color32,
    pub slider_thumb: Color32,
    pub slider_track: Color32,
    pub slider_fill: Color32,
    pub brand_tile: Color32,
    pub row_hover: Color32,
    pub scrim: Color32,
    pub backdrop: Color32,
    pub background: Color32,
    pub card: Color32,
    pub card_hover: Color32,
    pub border_strong: Color32,
    pub subtle_foreground: Color32,
    pub disabled_foreground: Color32,
    pub primary_soft: Color32,
    pub violet: Color32,
    pub violet_soft: Color32,
    pub row_selected: Color32,
    pub destructive: Color32,
    pub warning: Color32,
    pub warning_soft: Color32,
    pub success: Color32,
    pub org_mark: Color32,
    pub primary_hover: Color32,
    pub destructive_hover: Color32,
}
impl Default for Colors {
    fn default() -> Self {
        Self {
            dark: true,
            foreground: Color32::from_rgb(0xec, 0xed, 0xf0),
            popover: Color32::from_rgb(0x11, 0x12, 0x16),
            primary: Color32::from_rgb(0x08, 0xc9, 0xaa),
            primary_foreground: Color32::from_rgb(0x03, 0x24, 0x1d),
            muted: Color32::from_rgb(0x1c, 0x1f, 0x26),
            muted_foreground: Color32::from_rgb(0x9c, 0xa4, 0xb0),
            destructive_soft: Color32::from_rgb(0x37, 0x19, 0x23),
            success_soft: Color32::from_rgb(0x0b, 0x31, 0x24),
            info_soft: Color32::from_rgb(0x12, 0x28, 0x40),
            destructive_foreground: Color32::from_rgb(0x19, 0x04, 0x08),
            success_foreground: Color32::from_rgb(0x04, 0x1f, 0x13),
            warning_foreground: Color32::from_rgb(0x25, 0x17, 0x05),
            info: Color32::from_rgb(0x83, 0xbc, 0xff),
            info_foreground: Color32::from_rgb(0x06, 0x18, 0x29),
            border: Color32::from_rgb(0x71, 0x76, 0x80),
            ring: Color32::from_rgb(0x49, 0xdb, 0xc7),
            chart_1: Color32::from_rgb(0x49, 0xdb, 0xc7),
            chart_2: Color32::from_rgb(0x99, 0xba, 0xff),
            chart_3: Color32::from_rgb(0xe4, 0xb8, 0x5e),
            chart_4: Color32::from_rgb(0xff, 0x85, 0x8e),
            chart_5: Color32::from_rgb(0xb5, 0x9b, 0xff),
            chart_6: Color32::from_rgb(0x65, 0xd9, 0x96),
            chart_7: Color32::from_rgb(0xfc, 0x9d, 0xd2),
            chart_8: Color32::from_rgb(0x78, 0xd4, 0xff),
            avatar_palette: AVATAR_PALETTE,
            avatar_foreground: Color32::WHITE,
            switch_thumb: Color32::from_rgb(0x03, 0x18, 0x16),
            slider_thumb: Color32::WHITE,
            slider_track: Color32::from_rgb(0x71, 0x76, 0x80),
            slider_fill: Color32::from_rgb(0x00, 0x94, 0x7e),
            brand_tile: Color32::from_rgb(0x07, 0x10, 0x1e),
            row_hover: Color32::from_rgba_unmultiplied(255, 255, 255, 14),
            scrim: Color32::from_rgba_unmultiplied(12, 13, 16, 247),
            backdrop: Color32::from_black_alpha(150),
            background: Color32::from_rgb(0x0c, 0x0d, 0x10),
            card: Color32::from_rgb(0x16, 0x18, 0x1d),
            card_hover: Color32::from_rgb(0x1c, 0x1f, 0x26),
            border_strong: Color32::from_rgb(0x94, 0x9a, 0xa6),
            subtle_foreground: Color32::from_rgb(0xb5, 0xbb, 0xc6),
            disabled_foreground: Color32::from_rgb(0x44, 0x47, 0x4f),
            primary_soft: Color32::from_rgba_unmultiplied(0x08, 0xc9, 0xaa, 0x24),
            violet: Color32::from_rgb(0x9d, 0xa3, 0xff),
            violet_soft: Color32::from_rgba_unmultiplied(0x54, 0x56, 0xf0, 0x29),
            row_selected: Color32::from_rgba_unmultiplied(255, 255, 255, 22),
            destructive: Color32::from_rgb(0xff, 0x85, 0x8e),
            warning: Color32::from_rgb(0xe0, 0xa4, 0x3f),
            warning_soft: Color32::from_rgba_unmultiplied(0xe0, 0xa4, 0x3f, 0x0c),
            success: Color32::from_rgb(0x3e, 0xcf, 0x8e),
            org_mark: Color32::from_rgb(0xd3, 0xd6, 0xff),
            primary_hover: Color32::from_rgb(0x26, 0xcf, 0xb4),
            destructive_hover: Color32::from_rgb(0xff, 0x94, 0x9c),
        }
    }
}
impl Colors {
    pub fn light() -> Self {
        Self {
            dark: false,
            foreground: Color32::from_rgb(0x14, 0x17, 0x1d),
            popover: Color32::from_rgb(0xff, 0xff, 0xff),
            primary: Color32::from_rgb(0x00, 0x6e, 0x5d),
            primary_foreground: Color32::from_rgb(0xff, 0xff, 0xff),
            muted: Color32::from_rgb(0xe5, 0xea, 0xf0),
            muted_foreground: Color32::from_rgb(0x57, 0x60, 0x6f),
            destructive_soft: Color32::from_rgb(0xff, 0xeb, 0xee),
            success_soft: Color32::from_rgb(0xe0, 0xf7, 0xed),
            info_soft: Color32::from_rgb(0xe6, 0xf2, 0xff),
            destructive_foreground: Color32::from_rgb(0xff, 0xff, 0xff),
            success_foreground: Color32::from_rgb(0xff, 0xff, 0xff),
            warning_foreground: Color32::from_rgb(0xff, 0xff, 0xff),
            info: Color32::from_rgb(0x15, 0x4f, 0x9e),
            info_foreground: Color32::from_rgb(0xff, 0xff, 0xff),
            border: Color32::from_rgb(0x77, 0x7f, 0x8b),
            ring: Color32::from_rgb(0x00, 0x5f, 0x9e),
            chart_1: Color32::from_rgb(0x00, 0x6e, 0x5d),
            chart_2: Color32::from_rgb(0x27, 0x56, 0xa0),
            chart_3: Color32::from_rgb(0x88, 0x51, 0x00),
            chart_4: Color32::from_rgb(0xb0, 0x24, 0x37),
            chart_5: Color32::from_rgb(0x71, 0x40, 0xa8),
            chart_6: Color32::from_rgb(0x17, 0x71, 0x43),
            chart_7: Color32::from_rgb(0xa2, 0x2c, 0x70),
            chart_8: Color32::from_rgb(0x02, 0x64, 0x85),
            avatar_palette: AVATAR_PALETTE,
            avatar_foreground: Color32::WHITE,
            switch_thumb: Color32::WHITE,
            slider_thumb: Color32::BLACK,
            slider_track: Color32::from_rgb(0x77, 0x7f, 0x8b),
            slider_fill: Color32::from_rgb(0x00, 0x6e, 0x5d),
            brand_tile: Color32::from_rgb(0x07, 0x10, 0x1e),
            row_hover: Color32::from_rgba_unmultiplied(20, 23, 29, 13),
            scrim: Color32::from_rgb(243, 245, 248),
            backdrop: Color32::from_black_alpha(150),
            background: Color32::from_rgb(0xf3, 0xf5, 0xf8),
            card: Color32::from_rgb(0xff, 0xff, 0xff),
            card_hover: Color32::from_rgb(0xfb, 0xfc, 0xfe),
            border_strong: Color32::from_rgb(0x53, 0x5e, 0x6d),
            subtle_foreground: Color32::from_rgb(0x4e, 0x57, 0x66),
            disabled_foreground: Color32::from_rgb(0xaa, 0xb2, 0xbd),
            primary_soft: Color32::from_rgba_unmultiplied(0x08, 0xc9, 0xaa, 0x1f),
            violet: Color32::from_rgb(0x44, 0x47, 0xe2),
            violet_soft: Color32::from_rgba_unmultiplied(0x54, 0x56, 0xf0, 0x1f),
            row_selected: Color32::from_rgba_unmultiplied(20, 23, 29, 18),
            destructive: Color32::from_rgb(0xb0, 0x24, 0x37),
            warning: Color32::from_rgb(0x85, 0x51, 0x00),
            warning_soft: Color32::from_rgba_unmultiplied(0xe0, 0xa4, 0x3f, 0x16),
            success: Color32::from_rgb(0x08, 0x70, 0x44),
            org_mark: Color32::from_rgb(0x44, 0x47, 0xe2),
            primary_hover: Color32::from_rgb(0x00, 0x63, 0x54),
            destructive_hover: Color32::from_rgb(0x9e, 0x20, 0x32),
        }
    }
}
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(default)
)]
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Sizes {
    pub tree_row_height: f32,
    pub tree_indent: f32,
    pub result_row_height: f32,
    pub menu_row_height: f32,
    /// A menu row that has a caption line under its label.
    pub menu_row_caption_height: f32,
    pub menu_scroll_height: f32,
    pub menu_width: f32,
    pub menu_max_width: f32,
    pub empty_icon: f32,
    pub table_header_height: f32,
    pub spinner_stroke: f32,
    pub skeleton_description_width: f32,
    pub skeleton_title_width: f32,
    pub skeleton_body_width: f32,
    pub control_xs: f32,
    pub control_md: f32,
    pub control_lg: f32,
    pub icon_xs: f32,
    pub icon_xl: f32,
    pub header_height: f32,
    pub sidebar_width: f32,
    pub sidebar_icon_width: f32,
    pub sidebar_mobile_breakpoint: f32,
    pub scrollbar_width: f32,
    pub resize_handle_hit: f32,
    pub stroke: f32,
    pub ring_width: f32,
    pub ring_offset: f32,
    pub slider_thumb_radius: f32,
    pub menu_min_width: f32,
    pub icon_base: f32,
    pub icon_button: f32,
    pub control_compact: f32,
    pub control_tall: f32,
    pub row_height: f32,
    pub row_height_lg: f32,
    pub panel_width: f32,
    pub content_width: f32,
    pub control_sm: f32,
    pub icon_sm: f32,
    pub icon_md: f32,
    pub icon_lg: f32,
    pub target_size: f32,
    pub stroke_medium: f32,
    pub stroke_heavy: f32,
    pub stroke_active: f32,
    pub slider_marker_radius: f32,
    pub caption_tracking: f32,
    pub org_mark_radius_ratio: f32,
    pub org_mark_text_ratio: f32,
}
impl Default for Sizes {
    fn default() -> Self {
        Self {
            tree_row_height: 30.0,
            tree_indent: 14.0,
            result_row_height: 56.0,
            menu_row_height: 30.0,
            menu_row_caption_height: 42.0,
            menu_scroll_height: 225.0,
            menu_width: 256.0,
            menu_max_width: 430.0,
            empty_icon: 64.0,
            table_header_height: 38.0,
            spinner_stroke: 1.8,
            skeleton_description_width: 320.0,
            skeleton_title_width: 150.0,
            skeleton_body_width: 110.0,
            control_xs: 24.0,
            control_md: 34.0,
            control_lg: 40.0,
            icon_xs: 10.0,
            icon_xl: 24.0,
            header_height: 52.0,
            sidebar_width: 256.0,
            sidebar_icon_width: 48.0,
            sidebar_mobile_breakpoint: 768.0,
            scrollbar_width: 8.0,
            resize_handle_hit: 8.0,
            stroke: 1.0,
            ring_width: 2.0,
            ring_offset: 2.0,
            slider_thumb_radius: 8.0,
            menu_min_width: 120.0,
            icon_base: 14.0,
            icon_button: 18.0,
            control_compact: 28.0,
            control_tall: 44.0,
            row_height: 36.0,
            row_height_lg: 56.0,
            panel_width: 420.0,
            content_width: 880.0,
            control_sm: 30.0,
            icon_sm: 12.0,
            icon_md: 16.0,
            icon_lg: 20.0,
            target_size: Tokens::MIN_TARGET,
            stroke_medium: 1.5,
            stroke_heavy: 2.0,
            stroke_active: 1.2,
            slider_marker_radius: 5.5,
            caption_tracking: 0.5,
            org_mark_radius_ratio: 0.28,
            org_mark_text_ratio: 0.58,
        }
    }
}
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(default)
)]
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Spacing {
    pub half: f32,
    pub s6: f32,
    pub s7: f32,
    pub s8: f32,
    pub s1_5: f32,
    pub s2_5: f32,
    pub s3_5: f32,
    pub s4_5: f32,
    pub s1: f32,
    pub s2: f32,
    pub s3: f32,
    pub s4: f32,
    pub s5: f32,
    pub pill_padding: egui::Vec2,
}
impl Default for Spacing {
    fn default() -> Self {
        Self {
            half: 2.0,
            s6: 32.0,
            s7: 40.0,
            s8: 48.0,
            s1_5: 6.0,
            s2_5: 10.0,
            s3_5: 14.0,
            s4_5: 20.0,
            s1: 4.0,
            s2: 8.0,
            s3: 12.0,
            s4: 16.0,
            s5: 24.0,
            pill_padding: egui::vec2(8.0, 3.0),
        }
    }
}
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(default)
)]
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Radius {
    pub full: f32,
    pub xl: f32,
    pub xs: f32,
    pub sm: f32,
    pub md: f32,
    pub lg: f32,
}
impl Default for Radius {
    fn default() -> Self {
        Self {
            full: 255.0,
            xl: 24.0,
            xs: 4.0,
            sm: 7.0,
            md: 12.0,
            lg: 16.0,
        }
    }
}
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(default)
)]
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Feedback {
    pub gate_tile_size: f32,
    pub gate_content_inset: f32,
    pub gate_min_radius: f32,
    pub banner_text_min_width: f32,
    pub banner_button_height: f32,
    pub toast_button_height: f32,
    pub toast_text_width: f32,
    pub toast_duration: std::time::Duration,
    pub action_toast_duration: std::time::Duration,
    pub toast_width: f32,
}
impl Default for Feedback {
    fn default() -> Self {
        Self {
            gate_tile_size: 72.0,
            gate_content_inset: 150.0,
            gate_min_radius: 120.0,
            banner_text_min_width: 80.0,
            banner_button_height: 32.0,
            toast_button_height: 26.0,
            toast_text_width: 320.0,
            toast_duration: Self::TOAST_DURATION,
            action_toast_duration: Self::ACTION_TOAST_DURATION,
            toast_width: 300.0,
        }
    }
}
impl Feedback {
    /// Default lifetime of a transient toast.
    pub const TOAST_DURATION: std::time::Duration = std::time::Duration::from_secs(4);
    pub const ACTION_TOAST_DURATION: std::time::Duration = std::time::Duration::from_secs(10);
}
impl Radius {
    pub fn rounding_xs(&self) -> egui::CornerRadius {
        egui::CornerRadius::same(self.xs as u8)
    }
    pub fn rounding_sm(&self) -> egui::CornerRadius {
        egui::CornerRadius::same(self.sm as u8)
    }
    pub fn rounding_md(&self) -> egui::CornerRadius {
        egui::CornerRadius::same(self.md as u8)
    }
    pub fn rounding_lg(&self) -> egui::CornerRadius {
        egui::CornerRadius::same(self.lg as u8)
    }
}

#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(default)
)]
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Keyboard {
    pub page_size: usize,
    pub typeahead_timeout: f64,
}
impl Default for Keyboard {
    fn default() -> Self {
        Self {
            page_size: 10,
            typeahead_timeout: 0.5,
        }
    }
}

/// Alpha and colour blend strengths for shared controls.
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(default)
)]
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Opacity {
    pub disabled: f32,
    pub badge: f32,
    pub banner: f32,
    pub banner_border: f32,
    pub notice: f32,
    pub notice_border: f32,
    pub toast_border: f32,
    pub invalid_ring: f32,
    pub spinner_track: f32,
    pub skeleton_pulse: f32,
    pub avatar_border: f32,
    pub icon_hover: f32,
    pub selection: f32,
    pub row_hover: f32,
    pub stat_border: f32,
    pub stat_border_hover: f32,
    pub stat_dim: f32,
    pub slider_stop: f32,
    pub scroll_handle: f32,
    pub gate_glow_edge: f32,
}

impl Default for Opacity {
    fn default() -> Self {
        Self {
            disabled: 0.55,
            badge: 0.18,
            banner: 0.16,
            banner_border: 0.55,
            notice: 0.10,
            notice_border: 0.45,
            toast_border: 0.7,
            invalid_ring: 0.16,
            spinner_track: 0.25,
            skeleton_pulse: 0.45,
            avatar_border: 0.6,
            icon_hover: 0.3,
            selection: 0.75,
            row_hover: 0.7,
            stat_border: 0.45,
            stat_border_hover: 0.8,
            stat_dim: 0.35,
            slider_stop: 0.35,
            scroll_handle: 0.8,
            gate_glow_edge: 0.3,
        }
    }
}

impl Opacity {
    fn light() -> Self {
        Self {
            badge: 0.12,
            banner: 0.10,
            notice: 0.07,
            ..Self::default()
        }
    }
}

/// Preset used to fill omitted groups and individual fields when loading a theme.
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "kebab-case")
)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum Preset {
    #[default]
    Dark,
    Light,
    HighContrastDark,
    HighContrastLight,
}

impl Preset {
    pub fn tokens(self) -> Tokens {
        match self {
            Self::Dark => Tokens::dark(),
            Self::Light => Tokens::light(),
            Self::HighContrastDark => Tokens::high_contrast_dark(),
            Self::HighContrastLight => Tokens::high_contrast_light(),
        }
    }
}

/// A preset and its overrides. The brand colour is `colors.primary`. Purple
/// uses `colors.violet` so old brand names cannot silently change colour.
///
/// ```compile_fail,E0609
/// let _ = tokito_ui::Tokens::dark().colors.accent;
/// ```
/// ```compile_fail,E0609
/// let _ = tokito_ui::Tokens::dark().colors.accent_soft;
/// ```
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[derive(Clone, Copy, Debug, PartialEq, Default)]
#[non_exhaustive]
pub struct Tokens {
    pub base: Preset,
    pub opacity: Opacity,
    pub colors: Colors,
    pub spacing: Spacing,
    pub sizes: Sizes,
    pub radius: Radius,
    pub typography: Typography,
    pub motion: Motion,
    pub elevation: Elevation,
    pub feedback: Feedback,
    pub keyboard: Keyboard,
    #[cfg(feature = "studio")]
    pub studio: crate::studio::StudioTokens,
}
impl Tokens {
    pub const MIN_TARGET: f32 = 24.0;
    pub fn dark() -> Self {
        Self::default()
    }
    pub fn light() -> Self {
        Self {
            base: Preset::Light,
            opacity: Opacity::light(),
            colors: Colors::light(),
            elevation: Elevation::new(false),
            #[cfg(feature = "studio")]
            studio: crate::studio::StudioTokens::light(),
            ..Self::dark()
        }
    }
    pub fn high_contrast_dark() -> Self {
        Self::dark().high_contrast()
    }
    pub fn high_contrast_light() -> Self {
        Self::light().high_contrast()
    }
    fn high_contrast(mut self) -> Self {
        self.base = if self.colors.dark {
            Preset::HighContrastDark
        } else {
            Preset::HighContrastLight
        };
        let c = &mut self.colors;
        let (surface, ink) = if c.dark {
            (Color32::BLACK, Color32::WHITE)
        } else {
            (Color32::WHITE, Color32::BLACK)
        };
        c.background = surface;
        c.popover = surface;
        c.card = surface;
        c.foreground = ink;
        c.subtle_foreground = ink;
        c.muted_foreground = ink;
        c.border = ink;
        c.border_strong = ink;
        c.ring = ink;
        c.switch_thumb = surface;
        self.sizes.ring_width = 3.0;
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
}

/// Linear-interpolate between two colours (channel-wise, non-premultiplied).
pub fn lerp_color(a: egui::Color32, b: egui::Color32, t: f32) -> egui::Color32 {
    let t = t.clamp(0.0, 1.0);
    let mix = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    egui::Color32::from_rgba_unmultiplied(
        mix(a.r(), b.r()),
        mix(a.g(), b.g()),
        mix(a.b(), b.b()),
        mix(a.a(), b.a()),
    )
}

#[cfg(feature = "serde")]
mod persistence;
