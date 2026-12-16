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
/// Product-specific blend strengths. Hover gains add to full intensity.
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(default)
)]
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct StudioOpacity {
    pub activity_dot: f32,
    pub activity_rest: f32,
    pub activity_peak: f32,
    pub plan_border: f32,
    pub plan_inner_border: f32,
    pub pill_hover_gain: f32,
    pub send_hover_gain: f32,
}

impl Default for StudioOpacity {
    fn default() -> Self {
        Self {
            activity_dot: 0.75,
            activity_rest: 0.35,
            activity_peak: 0.9,
            plan_border: 0.45,
            plan_inner_border: 0.10,
            pill_hover_gain: 0.5,
            send_hover_gain: 0.15,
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
    pub opacity: StudioOpacity,
    pub project_name_min_width: f32,
    pub project_name_hide_width: f32,
    pub notice_row_height: f32,
    pub notice_body_estimate: f32,
    pub notice_viewport_margin: f32,
    pub row_badge_height: f32,
    pub fact_min_height: f32,
    pub fact_stack_width: f32,
    pub chip_height: f32,
    pub chip_avatar_size: f32,
    pub chip_max_width: f32,
    pub chip_min_name_width: f32,
    pub chip_padding_left: f32,
    pub chip_padding_right: f32,
    pub chip_gap: f32,
    pub chip_org_gap: f32,
    pub slot_button_height: f32,
    pub usage_ring_gap: f32,
    pub chat_composer_editor_min_height: f32,
    pub chat_composer_editor_max_height: f32,
    pub chat_composer_chrome_height: f32,
    pub chip_dot_radius: f32,
    pub chip_dot_inset: f32,
    pub chat_wave_growth: f32,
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
    pub schematic: Schematic,
    pub chat: ChatColors,
}
impl Default for StudioTokens {
    fn default() -> Self {
        Self {
            opacity: StudioOpacity::default(),
            project_name_min_width: 80.0,
            project_name_hide_width: 24.0,
            notice_row_height: 52.0,
            notice_body_estimate: 240.0,
            notice_viewport_margin: 200.0,
            row_badge_height: 20.0,
            fact_min_height: 34.0,
            fact_stack_width: 120.0,
            chip_height: 30.0,
            chip_avatar_size: 22.0,
            chip_max_width: 220.0,
            chip_min_name_width: 48.0,
            chip_padding_left: 4.0,
            chip_padding_right: 9.0,
            chip_gap: 7.0,
            chip_org_gap: 4.0,
            slot_button_height: 30.0,
            usage_ring_gap: 6.0,
            chat_composer_editor_min_height: 44.0,
            chat_composer_editor_max_height: 160.0,
            chat_composer_chrome_height: 26.0,
            chip_dot_radius: 3.5,
            chip_dot_inset: 2.5,
            chat_wave_growth: 1.2,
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
