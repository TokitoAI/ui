//! Product palettes and timing preferences.
use egui::Color32;
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(default)
)]
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Schematic {
    pub canvas_bg: Color32,
    pub canvas_grid_minor: Color32,
    pub canvas_grid_major: Color32,
    pub canvas_frame: Color32,
    pub sym_ink: Color32,
    pub sym_body_fill: Color32,
    pub sym_ink_hover: Color32,
    pub sym_ink_selected: Color32,
    pub sym_outline: Color32,
    pub sym_sel_ring: Color32,
    pub wire: Color32,
    pub wire_highlight: Color32,
    pub wire_selected: Color32,
    pub label_ink: Color32,
    pub refdes_ink: Color32,
    pub pin_ink: Color32,
    pub pin_hot: Color32,
    pub selection: Color32,
    pub preview_bg: Color32,
}
impl Default for Schematic {
    fn default() -> Self {
        Self {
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
        }
    }
}
impl Schematic {
    pub fn light() -> Self {
        Self {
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
pub struct ChatColors {
    pub bubble_bg: Color32,
    pub bubble_bg_user: Color32,
    pub avatar_bg: Color32,
    pub avatar_bg_user: Color32,
}
impl Default for ChatColors {
    fn default() -> Self {
        Self {
            bubble_bg: Color32::from_rgb(0x15, 0x18, 0x1d),
            bubble_bg_user: Color32::from_rgb(0x1c, 0x20, 0x27),
            avatar_bg: Color32::from_rgb(0x12, 0x34, 0x30),
            avatar_bg_user: Color32::from_rgb(0x24, 0x27, 0x2e),
        }
    }
}
impl ChatColors {
    pub fn light() -> Self {
        Self {
            bubble_bg: Color32::from_rgb(0xff, 0xff, 0xff),
            bubble_bg_user: Color32::from_rgb(0xf0, 0xfa, 0xf7),
            avatar_bg: Color32::from_rgb(0xd8, 0xef, 0xea),
            avatar_bg_user: Color32::from_rgb(0xe6, 0xea, 0xef),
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
pub struct StudioTokens {
    pub usage_stroke: f32,
    pub status_spin_rate: f32,
    pub chat_wave_phase: f32,
    pub chat_wave_rate: f32,
    pub chat_compact_width: f32,
    pub notice_search_width: f32,
    pub prominent_row_height: f32,
    pub account_row_height: f32,
    pub project_name_max_width: f32,
    pub saved_duration: std::time::Duration,
    pub number_input_debounce: std::time::Duration,
    pub schematic: Schematic,
    pub chat: ChatColors,
}
impl Default for StudioTokens {
    fn default() -> Self {
        Self {
            usage_stroke: 2.5,
            status_spin_rate: 1.0,
            chat_wave_phase: 0.72,
            chat_wave_rate: 2.8,
            chat_compact_width: 240.0,
            notice_search_width: 360.0,
            prominent_row_height: 68.0,
            account_row_height: 46.0,
            project_name_max_width: 260.0,
            saved_duration: std::time::Duration::from_secs(2),
            number_input_debounce: crate::tokens::DEFAULT_NUMBER_DEBOUNCE,
            schematic: Schematic::default(),
            chat: ChatColors::default(),
        }
    }
}
impl StudioTokens {
    pub fn light() -> Self {
        Self {
            schematic: Schematic::light(),
            chat: ChatColors::light(),
            ..Self::default()
        }
    }
}

// Fixed metrics also used in const expressions and context-free layout.
pub(crate) mod metrics {
    pub const NAME_MIN: f32 = 80.0;
    pub const NAME_HIDE: f32 = 24.0;
    pub const NOTICE_ROW_H: f32 = 52.0;
    pub const NOTICE_BODY_GUESS: f32 = 240.0;
    pub const NOTICE_MARGIN: f32 = 200.0;
    pub const ROW_BADGE_H: f32 = 20.0;
    pub const FACT_MIN_H: f32 = 34.0;
    pub const STACK_BELOW_W: f32 = 120.0;
    pub const CHIP_H: f32 = 30.0;
    pub const CHIP_AV: f32 = 22.0;
    pub const CHIP_MAX_W: f32 = 220.0;
    pub const CHIP_MIN_NAME_W: f32 = 48.0;
    pub const CHIP_PAD_L: f32 = 4.0;
    pub const CHIP_PAD_R: f32 = 9.0;
    pub const CHIP_GAP: f32 = 7.0;
    pub const CHIP_ORG_GAP: f32 = 4.0;
    pub const SLOT_BTN_H: f32 = 30.0;
    pub const RING_GAP: f32 = 6.0;
    pub const CHAT_COMPOSER_EDITOR_MIN_H: f32 = 44.0;
    pub const CHAT_COMPOSER_EDITOR_MAX_H: f32 = 160.0;
    pub const CHAT_COMPOSER_CHROME_H: f32 = 26.0;
}
