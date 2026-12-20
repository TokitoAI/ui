//! Design tokens for the `studio` widgets, in one [`StudioTokens`] value.
//!
//! The base [`Tokens`](crate::Tokens) hold the colours, spacing and type scale
//! shared by every component. The product widgets need a few values of their
//! own (header and chip sizes, chat kit metrics, the "Saved" confirmation
//! time). They live here and are reached as `t.studio`. Change a field on a
//! copy of the tokens to restyle one surface; every field has a default.
//!
//! ```
//! use tokito_ui::Tokens;
//!
//! let mut t = Tokens::dark();
//! t.studio.chip_height = 34.0;
//! t.studio.saved_duration = std::time::Duration::from_secs(3);
//! ```
use egui::{Color32, Vec2};
/// A palette for a schematic editor canvas: grid, symbols, wires, labels and
/// pins. TokitoUI draws no canvas, so no widget in it reads these colours: a
/// host that draws its own canvas takes them from `t.studio.schematic`, and
/// the palette then follows the same theme switch and serialisation as the
/// rest of the tokens. It is the studio theming contract for such hosts, so
/// it stays part of the public tokens. [`Default`] is the dark palette and
/// [`Schematic::light`] the light one.
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(default)
)]
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Schematic {
    /// The canvas background.
    pub canvas_bg: Color32,
    /// The colour of the fine grid lines.
    pub canvas_grid_minor: Color32,
    /// The colour of the coarser grid lines.
    pub canvas_grid_major: Color32,
    /// The colour of the frame around the canvas.
    pub canvas_frame: Color32,
    /// The ink of a symbol's strokes at rest.
    pub sym_ink: Color32,
    /// The fill of a symbol body.
    pub sym_body_fill: Color32,
    /// The symbol ink while the pointer is over it.
    pub sym_ink_hover: Color32,
    /// The symbol ink while it is selected.
    pub sym_ink_selected: Color32,
    /// The outline colour of a symbol.
    pub sym_outline: Color32,
    /// The selection ring colour of a symbol.
    pub sym_sel_ring: Color32,
    /// A wire at rest.
    pub wire: Color32,
    /// The colour of a highlighted wire.
    pub wire_highlight: Color32,
    /// A selected wire.
    pub wire_selected: Color32,
    /// Net and free text labels.
    pub label_ink: Color32,
    /// Reference designators such as `R1` and `U3`.
    pub refdes_ink: Color32,
    /// A pin and its name at rest.
    pub pin_ink: Color32,
    /// The ink of an active (hot) pin.
    pub pin_hot: Color32,
    /// The translucent fill of a selection box.
    pub selection: Color32,
    /// The background of a symbol preview.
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
    /// The palette for a light canvas.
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
/// Fills for the chat bubbles and avatar discs. [`Default`] is the dark
/// palette and [`ChatColors::light`] the light one.
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(default)
)]
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct ChatColors {
    /// The fill of an assistant message panel ([`BubbleKind::AssistantPanel`](crate::studio::BubbleKind::AssistantPanel)) and of the outline bubble variant.
    pub bubble_bg: Color32,
    /// The fill of a user message bubble.
    pub bubble_bg_user: Color32,
    /// The fill of the assistant avatar disc.
    pub avatar_bg: Color32,
    /// The fill of the user avatar disc.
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
    /// The bubble and avatar fills for a light theme.
    pub fn light() -> Self {
        Self {
            bubble_bg: Color32::from_rgb(0xff, 0xff, 0xff),
            bubble_bg_user: Color32::from_rgb(0xdc, 0xf0, 0xea),
            avatar_bg: Color32::from_rgb(0xd8, 0xef, 0xea),
            avatar_bg_user: Color32::from_rgb(0xe6, 0xea, 0xef),
        }
    }
}
/// Colours and sizes for showing who else is in a design: their avatars,
/// cursors, name tags and the follow frame. [`Default`] is the dark set and
/// [`Presence::light`] the light one. The six `slots` are the person colours;
/// a host gives each person one slot and keeps it. The AI never takes a slot:
/// it is always `ai`.
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(default)
)]
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Presence {
    /// The six person colours, in slot order: sky, rose, mauve, lime, cyan, peach.
    /// Each is at least 3:1 against the canvas and the window surfaces, and they
    /// stay apart for colour-blind people (see the crate's presence tests).
    pub slots: [Color32; 6],
    /// The AI participant's colour. The same value as `colors.violet`.
    pub ai: Color32,
    /// Tag and initials text on a dark fill.
    pub ink_light: Color32,
    /// Tag and initials text on a light fill.
    pub ink_dark: Color32,
    /// Diameter of a header presence avatar, in points (30).
    pub avatar: f32,
    /// Diameter of an avatar in the people list, in points (20).
    pub list_avatar: f32,
    /// How far each avatar in a stack overlaps the one before it (6).
    pub overlap: f32,
    /// Width of the colour ring round an avatar (2).
    pub ring: f32,
    /// Diameter of the editing dot on an avatar (6).
    pub edit_dot: f32,
    /// Avatars a stack shows before the rest go into a "+N" disc (4).
    pub max_visible: usize,
    /// Opacity of someone idle for a minute (0.5).
    pub idle_opacity: f32,
    /// Opacity of someone away (0.4).
    pub away_opacity: f32,
    /// Gap between the header's presence stack and the account slot (12).
    pub header_gap: f32,
    /// Content width of the people list (260).
    pub list_width: f32,
    /// Side of the eye button that follows a person in the people list (28).
    pub list_eye: f32,
    /// Tallest the people list grows, in points, before its rows scroll (360).
    pub list_max_height: f32,
    /// Longest name-tag text before it is cut with "…" (160).
    pub tag_max_width: f32,
    /// Longest line of a canvas hint before it wraps (320).
    pub hint_max_width: f32,
    /// Width of the frame round the workspace while following (2).
    pub follow_frame: f32,
    /// Diameter of the colour dot in the follow pill (8).
    pub follow_dot: f32,
    /// How long a teammate's change glows on the canvas (1.2 s). The host's canvas reads it.
    pub glow: std::time::Duration,
}
impl Default for Presence {
    fn default() -> Self {
        Self {
            slots: [
                Color32::from_rgb(0x1F, 0x96, 0xFF), // sky
                Color32::from_rgb(0xFB, 0x34, 0x8C), // rose
                Color32::from_rgb(0xA2, 0x78, 0xBC), // mauve
                Color32::from_rgb(0xA3, 0xC9, 0x3B), // lime
                Color32::from_rgb(0x59, 0xC7, 0xE2), // cyan
                Color32::from_rgb(0xF0, 0xAF, 0x8F), // peach
            ],
            ai: Color32::from_rgb(0x9d, 0xa3, 0xff),
            ink_light: Color32::WHITE,
            ink_dark: Color32::from_rgb(0x0C, 0x0D, 0x10),
            avatar: 30.0,
            list_avatar: 20.0,
            overlap: 6.0,
            ring: 2.0,
            edit_dot: 6.0,
            max_visible: 4,
            idle_opacity: 0.5,
            away_opacity: 0.4,
            header_gap: 12.0,
            list_width: 260.0,
            list_eye: 28.0,
            list_max_height: 360.0,
            tag_max_width: 160.0,
            hint_max_width: 320.0,
            follow_frame: 2.0,
            follow_dot: 8.0,
            glow: std::time::Duration::from_millis(1200),
        }
    }
}
impl Presence {
    /// The light set: darker person colours and the light violet for the AI.
    pub fn light() -> Self {
        Self {
            slots: [
                Color32::from_rgb(0x00, 0x6F, 0xC6), // sky
                Color32::from_rgb(0x93, 0x0B, 0x56), // rose
                Color32::from_rgb(0x5E, 0x50, 0x84), // mauve
                Color32::from_rgb(0x60, 0x7A, 0x17), // lime
                Color32::from_rgb(0x02, 0x96, 0xA8), // cyan
                Color32::from_rgb(0xB0, 0x6F, 0x5A), // peach
            ],
            ai: Color32::from_rgb(0x44, 0x47, 0xe2),
            ..Self::default()
        }
    }
}
/// Sizes and colours of version history parts: the row's mark and heights, and
/// the three colours of the Compare-with-now key. [`Default`] is the dark set
/// and [`History::light`] the light one.
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(default)
)]
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct History {
    /// Diameter of the mark at a row's start: a person's initials, the AI or a glyph (20).
    pub mark: f32,
    /// Height of a row with a second line or an action (48).
    pub row_two_line: f32,
    /// Height of a row with one line; at least the 24 pt target size (34).
    pub row_one_line: f32,
    /// Compare with now: what exists now and not then, a dashed outline. The same as `colors.success`.
    pub added: Color32,
    /// Compare with now: what changed, an outline. The same as `colors.warning`.
    pub changed: Color32,
    /// Compare with now: what was there then and is gone now, a ghost. `colors.muted_foreground` at 54% opacity in dark and 69% in light, the lowest that gives 3:1 against `colors.background` (WCAG 1.4.11). The high-contrast presets use their ink at the same opacity.
    pub removed: Color32,
    /// Size of a swatch in the Compare-with-now key, which matches the outlines drawn on the canvas (14 × 8).
    pub swatch: Vec2,
    /// Width of a swatch's outline (1.5).
    pub swatch_stroke: f32,
    /// Length of a dash in the `added` swatch's dashed outline (3).
    pub swatch_dash: f32,
    /// Gap between the dashes of the `added` swatch (2).
    pub swatch_gap: f32,
}
impl History {
    /// Opacity of the `removed` ghost in the dark themes.
    pub(crate) const REMOVED_ALPHA_DARK: f32 = 0.54;
    /// Opacity of the `removed` ghost in the light themes.
    pub(crate) const REMOVED_ALPHA_LIGHT: f32 = 0.69;

    /// The `removed` ghost for text colour `ink` in a dark or light theme.
    pub(crate) fn removed_for(ink: Color32, dark: bool) -> Color32 {
        ink.gamma_multiply(if dark {
            Self::REMOVED_ALPHA_DARK
        } else {
            Self::REMOVED_ALPHA_LIGHT
        })
    }
}
impl Default for History {
    fn default() -> Self {
        Self {
            mark: 20.0,
            row_two_line: 48.0,
            row_one_line: 34.0,
            added: Color32::from_rgb(0x3e, 0xcf, 0x8e),
            changed: Color32::from_rgb(0xe0, 0xa4, 0x3f),
            removed: Self::removed_for(Color32::from_rgb(0x9c, 0xa4, 0xb0), true),
            swatch: Vec2::new(14.0, 8.0),
            swatch_stroke: 1.5,
            swatch_dash: 3.0,
            swatch_gap: 2.0,
        }
    }
}
impl History {
    /// The light set: the light theme's success, warning and muted colours.
    pub fn light() -> Self {
        Self {
            added: Color32::from_rgb(0x08, 0x70, 0x44),
            changed: Color32::from_rgb(0x85, 0x51, 0x00),
            removed: Self::removed_for(Color32::from_rgb(0x57, 0x60, 0x6f), false),
            ..Self::default()
        }
    }
}
/// Product-specific blend strengths, each 0..=1 unless the field says it is a
/// gain. A hover gain is added to full intensity.
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(default)
)]
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct StudioOpacity {
    /// The opacity multiplier applied to each of the three dots of the activity indicator, 0..=1.
    pub activity_dot: f32,
    /// How far an activity dot at the low point of its wave is blended from the muted text colour towards the primary colour, 0..=1.
    pub activity_rest: f32,
    /// How far an activity dot at the top of its wave is blended from the muted text colour towards the primary colour, 0..=1.
    pub activity_peak: f32,
    /// The opacity of the primary-coloured border on the recommended plan option, 0..=1.
    pub plan_border: f32,
    /// The opacity of the faint inner ring under the border of the recommended plan option, 0..=1.
    pub plan_inner_border: f32,
    /// The extra opacity a warning or danger pill link fill gains at full hover: the fill is multiplied by `1 + gain`.
    pub pill_hover_gain: f32,
    /// The extra opacity the composer Send button fill gains at full hover: the fill is multiplied by `1 + gain`.
    pub send_hover_gain: f32,
}

impl Default for StudioOpacity {
    fn default() -> Self {
        Self {
            activity_dot: 0.75,
            activity_rest: 0.35,
            activity_peak: 0.9,
            plan_border: 0.75,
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
    /// The diameter of the avatar disc beside a chat message, in points. It
    /// also sets the gutter that keeps a message without an avatar aligned
    /// with one that has it.
    pub avatar_sm: f32,
    /// Share of the row a bubble may take (shadcn: 80%).
    pub bubble_max_fraction: f32,
    /// Share of the row a user message may take.
    pub user_bubble_max_fraction: f32,
    /// How far reactions overlap the bubble edge.
    pub reaction_overlap: f32,
    /// The height of a reaction chip under or over a bubble, in points; also its minimum width.
    pub reaction_height: f32,
    /// The minimum height of a horizontal attachment card, in points, for the default, small and extra-small [`AttachmentSize`](crate::studio::AttachmentSize).
    pub attachment_height: [f32; 3],
    /// The side of the square media thumbnail in a horizontal attachment card, in points, per size (default, small, extra small).
    pub attachment_media: [f32; 3],
    /// The width of a horizontal attachment card, in points, per size (default, small, extra small). A card is never wider than the room left, but never narrower than the extra-small width.
    pub attachment_width: [f32; 3],
    /// The width of a vertical attachment card, in points, per size (default, small, extra small).
    pub attachment_vertical_width: [f32; 3],
    /// The side of the square media thumbnail in a vertical attachment card, in points, per size (default, small, extra small).
    pub attachment_vertical_media: [f32; 3],
    /// The height of the upload progress bar at the foot of an attachment card, in points.
    pub attachment_progress_height: f32,
    /// The width of the fade drawn over a clipped edge of the horizontal attachment strip, in points.
    pub fade_width: f32,
    /// The minimum height of one line of a trace, in points.
    pub trace_line_height: f32,
    /// The minimum height of a marker row, in points.
    pub marker_height: f32,
    /// The gap between the text of a separator marker and the rules on either side of it, in points.
    pub marker_rule_inset: f32,
    /// How long the loading shimmer takes to sweep across a text line once, in seconds (never less than 0.1). Not drawn under reduced motion.
    pub shimmer_period: f32,
    /// The width of the shimmer highlight as a share of the text width, 0..=1.
    pub shimmer_band: f32,
    /// How close to either end, in points, the message scroller still counts as being at that end. A host can override it per scroller with `scroll_edge_threshold`.
    pub scroller_edge_threshold: f32,
    /// How much of the previous row, in points, stays visible above a row the scroller moves to. A host can override it per scroller with `scroll_previous_item_peek`. A page key moves by the view height less this.
    pub scroller_peek: f32,
    /// How far, in points, above and below the viewport the scroller keeps laying out rows when culling is on.
    pub scroller_cull_overscan: f32,
    /// How far, in points, one Arrow Up or Arrow Down press scrolls the message scroller. It is also the smallest distance a page key moves.
    pub scroller_line_scroll: f32,
    /// The minimum height of one choice row in a questionnaire, in points.
    pub questionnaire_choice_height: f32,
    /// The side of the check box or radio circle beside a questionnaire choice, in points.
    pub questionnaire_indicator: f32,
    /// The widest a questionnaire grows, in points.
    pub questionnaire_max_width: f32,
    /// The width of the collapsed [`ai_helper_rail`](crate::studio::ai_helper_rail), in points. A narrower host gives it less.
    pub rail_collapsed_width: f32,
    /// The width of the expanded [`ai_helper_rail`](crate::studio::ai_helper_rail), in points. A narrower host gives it less.
    pub rail_expanded_width: f32,
    /// The gap, in points, between the help button and the corner of the screen it is anchored to, and between the message scroller's jump-to-latest button and the bottom of the scroller.
    pub help_offset: f32,
    /// The opacity of an item while the pointer drags it with [`drag_source`](crate::studio::drag_source), 0..=1.
    pub drag_grab_alpha: f32,
    /// Share of a choice indicator its check glyph fills.
    pub choice_glyph_ratio: f32,
    /// Share of a choice indicator its radio dot fills (as a radius).
    pub choice_dot_ratio: f32,
}
impl Default for KitMetrics {
    fn default() -> Self {
        Self {
            avatar_sm: 28.0,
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

/// The values the `studio` widgets read, held in `t.studio` on
/// [`Tokens`](crate::Tokens). Lengths are in points unless a field says
/// otherwise. [`Default`] is the dark set and [`StudioTokens::light`] swaps in
/// the light colours.
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(default)
)]
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct StudioTokens {
    /// The product blend strengths.
    pub opacity: StudioOpacity,
    /// The width, in points, the project name in [`studio_header`](crate::studio::studio_header) keeps while the account chip and the status label shrink first. Only when that is not enough does the name shrink below it.
    pub project_name_min_width: f32,
    /// Below this width, in points, or below the width of three wide glyphs and an ellipsis if that is more, the header drops the project name box altogether.
    pub project_name_hide_width: f32,
    /// The height of one collapsed licence notice row, in points.
    pub notice_row_height: f32,
    /// The height, in points, assumed for an expanded notice body that has not been laid out yet.
    pub notice_body_estimate: f32,
    /// How far, in points, above and below the viewport a notice row is still laid out; rows further away are replaced by a gap of the same height.
    pub notice_viewport_margin: f32,
    /// The height of a badge in a settings row, in points. The badge is a pill, so its corner radius is half of this.
    pub row_badge_height: f32,
    /// The minimum height of a row in [`settings_facts`](crate::studio::settings_facts), in points.
    pub fact_min_height: f32,
    /// The width, in points, below which a fact value drops under its label instead of sitting beside it.
    pub fact_stack_width: f32,
    /// The height of the account chip, in points.
    pub chip_height: f32,
    /// The diameter of the avatar in the account chip, in points.
    pub chip_avatar_size: f32,
    /// The widest the account chip grows, in points.
    pub chip_max_width: f32,
    /// The narrowest the name in the account chip is cut to, in points; below it the chip drops the org, then the name.
    pub chip_min_name_width: f32,
    /// The space before the avatar in the account chip, in points. An avatar-only chip also has this space after the avatar.
    pub chip_padding_left: f32,
    /// The space after the text in the account chip, in points.
    pub chip_padding_right: f32,
    /// The gap between the avatar and the name in the account chip, in points.
    pub chip_gap: f32,
    /// The gap between the name and the org name in the account chip, in points.
    pub chip_org_gap: f32,
    /// The side of the square sign-in and settings buttons in the account slot, in points.
    pub slot_button_height: f32,
    /// The gap between the usage ring and the account chip in the account slot, in points.
    pub usage_ring_gap: f32,
    /// The least height of the chat composer text editor, in points. An empty editor has this height.
    pub chat_composer_editor_min_height: f32,
    /// The greatest height of the chat composer text editor, in points. Past it the editor scrolls instead of growing.
    pub chat_composer_editor_max_height: f32,
    /// The vertical chrome of the chat composer card, in points. Half of it, less the border stroke and rounded to whole points, is the inner margin of the card.
    pub chat_composer_chrome_height: f32,
    /// The radius of the attention dot on the account chip avatar, in points.
    pub chip_dot_radius: f32,
    /// How far, in points, the centre of the attention dot sits in from the top right corner of the avatar.
    pub chip_dot_inset: f32,
    /// How many points the radius of an activity dot grows at the top of its wave.
    pub chat_wave_growth: f32,
    /// The stroke width of a usage ring, in points. A ring no larger than the small icon size uses the heavy stroke instead.
    pub usage_stroke: f32,
    /// How fast the busy glyph in [`save_status`](crate::studio::save_status()) turns, in revolutions per second. Not applied under reduced motion.
    pub status_spin_rate: f32,
    /// The phase offset between neighbouring activity dots, in radians.
    pub chat_wave_phase: f32,
    /// How fast the activity dots wave, in radians per second.
    pub chat_wave_rate: f32,
    /// Below this available width, in points, the activity indicator fills the width; above it, it is capped at the panel width.
    pub chat_compact_width: f32,
    /// The widest the filter field above the licence notices grows, in points.
    pub notice_search_width: f32,
    /// The minimum height of a prominent settings row, in points. A normal row uses `sizes.row_height_lg`.
    pub prominent_row_height: f32,
    /// The height of the account entry in a settings sidebar, in points.
    pub account_row_height: f32,
    /// The widest the project name box in the header grows, in points.
    pub project_name_max_width: f32,
    /// The left and right padding of the settings page content, in points.
    pub settings_pad_x: f32,
    /// The top padding of the settings page content, in points.
    pub settings_pad_top: f32,
    /// The bottom padding of the settings page content, in points.
    pub settings_pad_bottom: f32,
    /// Points of a full usage ring's arc drawn per turn.
    pub usage_arc_segments: f32,
    /// Share of a plan row the left-hand card takes.
    pub plan_label_share: f32,
    /// How long the "Saved" confirmation next to a settings field stays on screen.
    pub saved_duration: std::time::Duration,
    /// The schematic canvas palette, for a host that draws its own canvas.
    pub schematic: Schematic,
    /// The chat bubble and avatar colours, read by the chat kit.
    pub chat: ChatColors,
    /// The sizes and timings of the chat kit.
    pub kit: KitMetrics,
    /// The presence colours and sizes: avatars, name tags, the follow frame.
    pub presence: Presence,
    /// The sizes and colours of version history rows and the compare key.
    pub history: History,
    /// Height of the bar across the top of a canvas (36).
    pub canvas_top_bar_height: f32,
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
            presence: Presence::default(),
            history: History::default(),
            canvas_top_bar_height: 36.0,
        }
    }
}
impl StudioTokens {
    /// The defaults with the light schematic and chat colours.
    pub fn light() -> Self {
        Self {
            schematic: Schematic::light(),
            chat: ChatColors::light(),
            presence: Presence::light(),
            history: History::light(),
            ..Self::default()
        }
    }
}
