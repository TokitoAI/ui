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

/// Sizes and timings for the chat kit (message, bubble, attachment, scroller,
/// questionnaire, trace, marker) and its transcript chrome. Each value is a
/// logical point count unless the name says otherwise.
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(default)
)]
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct KitMetrics {
    pub avatar_sm: f32,
    pub avatar_lg: f32,
    /// Share of the row a bubble may take (shadcn: 80%).
    pub bubble_max_fraction: f32,
    /// Share of the row a user message may take.
    pub user_bubble_max_fraction: f32,
    /// How far reactions overlap the bubble edge.
    pub reaction_overlap: f32,
    pub reaction_height: f32,
    pub attachment_height: [f32; 3],
    pub attachment_media: [f32; 3],
    pub attachment_width: [f32; 3],
    pub attachment_vertical_width: [f32; 3],
    pub attachment_vertical_media: [f32; 3],
    pub attachment_progress_height: f32,
    pub fade_width: f32,
    pub trace_line_height: f32,
    pub marker_height: f32,
    pub marker_rule_inset: f32,
    pub shimmer_period: f32,
    pub shimmer_band: f32,
    pub scroller_edge_threshold: f32,
    pub scroller_peek: f32,
    pub scroller_cull_overscan: f32,
    pub scroller_row_estimate: f32,
    pub scroller_line_scroll: f32,
    pub questionnaire_choice_height: f32,
    pub questionnaire_indicator: f32,
    pub questionnaire_max_width: f32,
    pub rail_collapsed_width: f32,
    pub rail_expanded_width: f32,
    pub help_offset: f32,
    pub drag_grab_alpha: f32,
    /// Share of a choice indicator its check glyph fills.
    pub choice_glyph_ratio: f32,
    /// Share of a choice indicator its radio dot fills (as a radius).
    pub choice_dot_ratio: f32,
}
impl Default for KitMetrics {
    fn default() -> Self {
        Self {
            avatar_sm: 24.0,
            avatar_lg: 36.0,
            bubble_max_fraction: 0.8,
            user_bubble_max_fraction: 0.72,
            reaction_overlap: 8.0,
            reaction_height: 24.0,
            attachment_height: [56.0, 44.0, 32.0],
            attachment_media: [40.0, 32.0, 24.0],
            attachment_width: [240.0, 200.0, 160.0],
            attachment_vertical_width: [128.0, 104.0, 80.0],
            attachment_vertical_media: [96.0, 72.0, 48.0],
            attachment_progress_height: 3.0,
            fade_width: 24.0,
            trace_line_height: 28.0,
            marker_height: 24.0,
            marker_rule_inset: 12.0,
            shimmer_period: 1.6,
            shimmer_band: 0.35,
            scroller_edge_threshold: 8.0,
            scroller_peek: 64.0,
            scroller_cull_overscan: 800.0,
            scroller_row_estimate: 80.0,
            scroller_line_scroll: 40.0,
            questionnaire_choice_height: 40.0,
            questionnaire_indicator: 16.0,
            questionnaire_max_width: 560.0,
            rail_collapsed_width: 44.0,
            rail_expanded_width: 280.0,
            help_offset: 16.0,
            drag_grab_alpha: 0.5,
            choice_glyph_ratio: 0.75,
            choice_dot_ratio: 0.25,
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
    pub settings_pad_x: f32,
    pub settings_pad_top: f32,
    pub settings_pad_bottom: f32,
    /// Points of a full usage ring's arc drawn per turn.
    pub usage_arc_segments: f32,
    /// Share of a plan row the left-hand card takes.
    pub plan_label_share: f32,
    pub saved_duration: std::time::Duration,
    pub schematic: Schematic,
    pub chat: ChatColors,
    pub kit: KitMetrics,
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
            settings_pad_x: 28.0,
            settings_pad_top: 24.0,
            settings_pad_bottom: 28.0,
            usage_arc_segments: 64.0,
            plan_label_share: 0.4,
            saved_duration: std::time::Duration::from_secs(2),
            schematic: Schematic::default(),
            chat: ChatColors::default(),
            kit: KitMetrics::default(),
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
