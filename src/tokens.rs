//! Design tokens: the semantic colours and component metrics every TokitoUI
//! component reads, gathered in one [`Tokens`] value.
//!
//! Reach for this module to pick or change a theme. Start from one of the
//! presets ([`Tokens::dark`], [`Tokens::light`], [`Tokens::high_contrast_dark`]
//! or [`Tokens::high_contrast_light`]). Every context keeps its own palette.
//! Install it with [`crate::theme::apply`] and pass it to components that take
//! `&Tokens`.
//!
//! The tokens are split into groups, one struct each: [`Colors`], [`Opacity`],
//! [`Spacing`], [`Sizes`], [`Radius`], [`Typography`], [`Motion`],
//! [`Elevation`], [`Feedback`] and [`Keyboard`]. Lengths are in egui logical
//! points and times are in seconds unless a field says otherwise.
//!
//! To customise, start from a preset and assign fields:
//!
//! ```
//! let mut t = tokito_ui::Tokens::dark();
//! t.colors.primary = egui::Color32::from_rgb(0xff, 0x6b, 0x35);
//! ```
//!
//! With the `serde` feature a [`Tokens`] value can be saved and loaded as a
//! sparse document. See [`Tokens`] for an example.

use egui::{epaint::Shadow, Color32};

/// A transition curve, applied to normalised progress.
///
/// Set it with [`Motion::easing`]. [`crate::motion::animate`] runs every
/// animated state change through it.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Easing {
    /// Constant speed: the output equals the input.
    Linear,
    /// Fast start and slow finish, a cubic curve: `1 - (1 - x)^3`.
    EaseOut,
    /// Slow start and slow finish, the smoothstep curve `x * x * (3 - 2x)`.
    EaseInOut,
}

impl Easing {
    /// Maps progress through the curve.
    ///
    /// `value` is clamped to `0.0..=1.0` first. The result is `0.0` at `0.0`
    /// and `1.0` at `1.0` for every curve.
    ///
    /// ```
    /// use tokito_ui::tokens::Easing;
    ///
    /// assert_eq!(Easing::Linear.sample(0.25), 0.25);
    /// // Ease-out covers most of the distance early.
    /// assert!(Easing::EaseOut.sample(0.25) > 0.5);
    /// // Out-of-range progress is clamped.
    /// assert_eq!(Easing::EaseInOut.sample(2.0), 1.0);
    /// ```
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

/// Durations, rates and the reduced-motion switch for animation.
///
/// Durations are in seconds unless a field says otherwise.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", serde(default))]
pub struct Motion {
    /// How long `number_input` waits after the last keystroke before it commits the typed value (600 ms).
    pub number_input_debounce: std::time::Duration,
    /// Phase offset in radians between neighbouring skeleton rows in a result list, so the rows pulse in a wave (0.6).
    pub pulse_stagger: f32,
    /// Speed of the skeleton pulse in radians per second (3.2); the shimmer is `0.5 + 0.5 * sin(time * pulse_rate)`.
    pub pulse_rate: f32,
    /// Revolutions per second of the spinner, and cycles per second of the indeterminate progress marker (1.1).
    pub spin_rate: f32,
    /// Delay before the next repaint that an endless animation (spinner, skeleton, indeterminate progress) asks egui for (1/30 s).
    pub frame_interval: std::time::Duration,
    /// Duration in seconds of quick state changes: hover fades, switch and checkbox toggles, slider thumb, floating-surface enter (0.11).
    pub fast: f32,
    /// Duration in seconds of standard transitions: collapsing bodies, sidebar and drawer motion, carousel scroll, dialog fade (0.2).
    pub base: f32,
    /// Duration in seconds of long transitions: sheets and drawers sliding in from an edge, and the studio meters and save status (0.3).
    pub slow: f32,
    /// Curve applied to every animation that goes through [`crate::motion::animate`] (default [`Easing::EaseInOut`]).
    pub easing: Easing,
    /// Turns motion off when `true`: [`crate::motion::animate`] jumps straight to its target and indicators stop animating (default `false`).
    pub reduced: bool,
}

/// Font sizes in logical points and the variable-font weights text uses.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", serde(default))]
pub struct Typography {
    /// Variable-font `wght` value for regular text (400); read by body, small and muted type styles.
    pub weight_regular: f32,
    /// Variable-font `wght` value for medium text (500).
    pub weight_medium: f32,
    /// Variable-font `wght` value for headings, avatar initials and other emphasised text (600).
    pub weight_semibold: f32,
    /// Smallest font size in points (10.5); read only by the studio settings notices.
    pub micro: f32,
    /// Caption font size in points (11): chips, pills, status badges, sidebar group captions and tree glyphs.
    pub caption: f32,
    /// Font size in points for secondary detail lines (11.5): menu captions and shortcuts, slider captions, stat tile labels.
    pub detail: f32,
    /// Font size in points for dense titles (12.5): result rows, toasts and tab headers.
    pub compact: f32,
    /// Font size in points for leading glyphs and short lead text (15): nav item and tab icons, the toast icon, calendar cells.
    pub lead: f32,
    /// Small text size in points (12), also egui's `TextStyle::Small`: chips, avatars, section headers and the `Small` and `Muted` type styles.
    pub small: f32,
    /// Monospace font size in points (12), also egui's `TextStyle::Monospace`: keyboard keys, one-time-code cells and code blocks.
    pub mono: f32,
    /// Label font size in points (13): the most common text size, used by fields, nav items and menus, and the `H3` type style and egui's `h3` text style.
    pub label: f32,
    /// Button font size in points (13.5), also egui's `TextStyle::Button`.
    pub button: f32,
    /// Body text size in points (14), also egui's `TextStyle::Body`: paragraphs and empty-state text.
    pub body: f32,
    /// Subtitle size in points (16): card, section and page headers, empty-state titles and the `H2` type style.
    pub subtitle: f32,
    /// Title size in points (20): the tab header title and the polar chart centre value.
    pub title: f32,
    /// Display size in points (27), also egui's `TextStyle::Heading`: the `H1` type style.
    pub display: f32,
}

/// Floating surface shadows, from lowest to highest.
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", serde(default))]
pub struct Elevation {
    /// Shadow of the lowest floating surfaces: tooltips, the menubar and floating status overlays.
    pub sm: Shadow,
    /// Shadow of popovers, menus and the floating sidebar, and egui's popup shadow.
    pub md: Shadow,
    /// Shadow of the highest surfaces: dialogs, sheets and drawers.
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

/// The egui paint layers TokitoUI uses, from lowest to highest. Modal content
/// sits above its scrim.
///
/// ```
/// use tokito_ui::tokens::Layers;
///
/// // Toasts draw above modal dialogs.
/// assert!(Layers::NOTICE > Layers::MODAL);
/// let layer = egui::LayerId::new(Layers::OVERLAY, egui::Id::new("my-popup"));
/// # let _ = layer;
/// ```
pub struct Layers;
impl Layers {
    /// Floating surfaces such as popovers and menus: egui's foreground layer.
    pub const OVERLAY: egui::Order = egui::Order::Foreground;
    /// Modal dialogs and sheets together with their backdrop: egui's tooltip layer.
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

/// Decorative outlines for passive surfaces, separate from control and focus colours.
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[non_exhaustive]
pub struct SurfaceEdges {
    /// Card outlines, panel boundaries and row dividers.
    pub normal: Color32,
    /// Elevated windows and emphasized surfaces.
    pub raised: Color32,
    /// Frames around decorative icons inside cards.
    pub icon: Color32,
}

impl SurfaceEdges {
    /// Sets the normal, raised and decorative icon outlines.
    pub const fn new(normal: Color32, raised: Color32, icon: Color32) -> Self {
        Self {
            normal,
            raised,
            icon,
        }
    }
}

/// Semantic colours: surfaces, text, borders, status colours and the colours of
/// individual controls.
///
/// Each field names a role, not a hue, so a theme can swap the value and every
/// component that plays that role follows. [`Colors::default`] is the dark
/// palette and [`Colors::light`] the light one. The `*_soft` fields are
/// translucent or pale washes for backgrounds. The `*_foreground` fields are
/// the text colour that sits on the matching fill.
///
/// ```
/// use tokito_ui::tokens::Colors;
///
/// assert!(Colors::default().dark);
/// assert!(!Colors::light().dark);
/// ```
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(default)
)]
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Colors {
    /// Whether this palette is dark. [`crate::theme::apply`] uses it to pick egui's dark or light theme, and skeletons and the screenshot harness read it too.
    pub dark: bool,
    /// Main text and icon colour, and the fill of tooltips; egui's `override_text_color` is set to it.
    pub foreground: Color32,
    /// Fill of floating and chrome surfaces: menus, popovers, dialogs, the app header and text inputs, and egui's window fill.
    pub popover: Color32,
    /// Brand colour: primary buttons, selected states, links, the active widget stroke and the tab indicator.
    pub primary: Color32,
    /// Text and icons drawn on a `primary` fill: primary buttons, default badges, checkbox ticks and selected segments.
    pub primary_foreground: Color32,
    /// Quiet surface fill: secondary badges, the progress track, muted cards and items, and avatar placeholder discs.
    pub muted: Color32,
    /// Secondary text and icon colour, and egui's foreground stroke for non-interactive widgets.
    pub muted_foreground: Color32,
    /// Soft wash for destructive elements: the destructive badge, the error toast and a destructive menu row when hovered or pressed.
    pub destructive_soft: Color32,
    /// Soft fill of a success toast when rich colours are on.
    pub success_soft: Color32,
    /// Soft fill of an info toast when rich colours are on.
    pub info_soft: Color32,
    /// Text and icons drawn on a `destructive` fill, such as the destructive button.
    pub destructive_foreground: Color32,
    /// Info colour: the accent of an info banner and the type colour in syntax-highlighted code.
    pub info: Color32,
    /// Default hairline colour: card, input and table borders, and egui's border for inactive and non-interactive widgets.
    pub border: Color32,
    /// Optional decorative colours. When absent, surfaces follow `border` and `border_strong`.
    #[cfg_attr(feature = "serde", serde(skip_serializing_if = "Option::is_none"))]
    pub surface_edges: Option<SurfaceEdges>,
    /// Colour of the keyboard focus ring.
    pub ring: Color32,
    /// First series colour of a chart; the series colours cycle through `chart_1` to `chart_8` in order.
    pub chart_1: Color32,
    /// Second series colour of a chart.
    pub chart_2: Color32,
    /// Third series colour of a chart.
    pub chart_3: Color32,
    /// Fourth series colour of a chart.
    pub chart_4: Color32,
    /// Fifth series colour of a chart.
    pub chart_5: Color32,
    /// Sixth series colour of a chart.
    pub chart_6: Color32,
    /// Seventh series colour of a chart.
    pub chart_7: Color32,
    /// Eighth series colour of a chart; a ninth series wraps back to `chart_1`.
    pub chart_8: Color32,
    /// The eight fills an avatar picks from by hashing its seed text; the same seed always gets the same fill.
    pub avatar_palette: [Color32; 8],
    /// Colour of the initials on an avatar disc.
    pub avatar_foreground: Color32,
    /// Colour of the knob on a switch.
    pub switch_thumb: Color32,
    /// Colour of the slider thumb.
    pub slider_thumb: Color32,
    /// Colour of the unfilled part of a slider track.
    pub slider_track: Color32,
    /// Colour of the filled part of a slider track, and of the slider's validation border.
    pub slider_fill: Color32,
    /// Fill of the dark rounded square that `brand_tile` draws behind the Tokito mark.
    pub brand_tile: Color32,
    /// Wash drawn over a row while the pointer is on it: menus, lists, sidebar, tabs, accordion and the navigation menu.
    pub row_hover: Color32,
    /// Near-opaque base layer painted over the whole area of a `gate`.
    pub scrim: Color32,
    /// Colour of the dimmed layer behind a modal dialog or sheet; it fades in with the modal.
    pub backdrop: Color32,
    /// Page background, egui's panel fill, and the fill of sidebars, docked footers, the menubar and side sheets. Tooltips use it for their text.
    pub background: Color32,
    /// Fill of cards, inputs, table stripes and most controls at rest, and egui's fill for widgets and editable fields.
    pub card: Color32,
    /// Fill of a control or card under the pointer, and egui's hovered and active widget fill.
    pub card_hover: Color32,
    /// Stronger border colour: hovered controls, dialog and window outlines, and the outlines of checkboxes, sliders and switches.
    pub border_strong: Color32,
    /// Text and icon colour that sits between `foreground` and `muted_foreground`: inactive controls, icons and the info banner accent.
    pub subtle_foreground: Color32,
    /// Text and icon colour of a disabled control.
    pub disabled_foreground: Color32,
    /// Soft primary wash: selected rows and items, egui's text selection fill, the gate glow and the selected calendar day or stat tile.
    pub primary_soft: Color32,
    /// Purple accent; today only the keyword colour in syntax-highlighted code reads it.
    pub violet: Color32,
    /// Soft purple wash: the organisation mark behind a menu initial and the glow centre of a `gate`.
    pub violet_soft: Color32,
    /// Wash drawn behind a selected or pressed row: nav items, tabs, list rows, accordion and menu rows.
    pub row_selected: Color32,
    /// Colour of destructive actions and errors: the destructive button, error banners, toasts and validation borders.
    pub destructive: Color32,
    /// Warning colour: warning banners, toasts and status, and numbers in syntax-highlighted code.
    pub warning: Color32,
    /// Soft warning wash: the warning toast and table rows marked as needing attention.
    pub warning_soft: Color32,
    /// Success colour: success banners, toasts and status, and strings in syntax-highlighted code.
    pub success: Color32,
    /// Colour of the initial inside an organisation mark in a menu.
    pub org_mark: Color32,
    /// Colour a primary button, or an on toggle, fades to while hovered.
    pub primary_hover: Color32,
    /// Colour the destructive button fades to while hovered.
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
            info: Color32::from_rgb(0x83, 0xbc, 0xff),
            surface_edges: None,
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
            warning_soft: Color32::from_rgb(0x32, 0x2c, 0x22),
            success: Color32::from_rgb(0x3e, 0xcf, 0x8e),
            org_mark: Color32::from_rgb(0xd3, 0xd6, 0xff),
            primary_hover: Color32::from_rgb(0x26, 0xcf, 0xb4),
            destructive_hover: Color32::from_rgb(0xff, 0x94, 0x9c),
        }
    }
}
impl Colors {
    /// Outline for ordinary panels and separators.
    pub fn surface_edge(&self) -> Color32 {
        self.surface_edges.map_or(self.border, |e| e.normal)
    }

    /// Outline for raised surfaces such as windows.
    pub fn raised_edge(&self) -> Color32 {
        self.surface_edges.map_or(self.border_strong, |e| e.raised)
    }

    /// Outline for an icon tile inside another surface.
    pub fn icon_edge(&self) -> Color32 {
        self.surface_edges.map_or(self.border, |e| e.icon)
    }

    /// Returns the light palette.
    ///
    /// [`Tokens::light`] uses it. The dark palette is [`Colors::default`].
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
            info: Color32::from_rgb(0x15, 0x4f, 0x9e),
            surface_edges: None,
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
            // Black, not `foreground` (#14171D): that is 2.896:1 on `slider_fill` and the
            // minimum is 3:1.
            slider_thumb: Color32::from_rgb(0x00, 0x00, 0x00),
            slider_track: Color32::from_rgb(0x77, 0x7f, 0x8b),
            slider_fill: Color32::from_rgb(0x00, 0x6e, 0x5d),
            brand_tile: Color32::from_rgb(0x07, 0x10, 0x1e),
            row_hover: Color32::from_rgba_unmultiplied(20, 23, 29, 13),
            scrim: Color32::from_rgb(243, 245, 248),
            backdrop: Color32::from_black_alpha(150),
            background: Color32::from_rgb(0xf3, 0xf5, 0xf8),
            card: Color32::from_rgb(0xff, 0xff, 0xff),
            card_hover: Color32::from_rgb(0xee, 0xf1, 0xf5),
            border_strong: Color32::from_rgb(0x53, 0x5e, 0x6d),
            subtle_foreground: Color32::from_rgb(0x4e, 0x57, 0x66),
            disabled_foreground: Color32::from_rgb(0xaa, 0xb2, 0xbd),
            primary_soft: Color32::from_rgba_unmultiplied(0x08, 0xc9, 0xaa, 0x1f),
            violet: Color32::from_rgb(0x44, 0x47, 0xe2),
            violet_soft: Color32::from_rgba_unmultiplied(0x54, 0x56, 0xf0, 0x1f),
            row_selected: Color32::from_rgba_unmultiplied(20, 23, 29, 18),
            destructive: Color32::from_rgb(0xb0, 0x24, 0x37),
            warning: Color32::from_rgb(0x85, 0x51, 0x00),
            warning_soft: Color32::from_rgb(0xfb, 0xf2, 0xe4),
            success: Color32::from_rgb(0x08, 0x70, 0x44),
            org_mark: Color32::from_rgb(0x44, 0x47, 0xe2),
            primary_hover: Color32::from_rgb(0x00, 0x63, 0x54),
            destructive_hover: Color32::from_rgb(0x9e, 0x20, 0x32),
        }
    }
}
/// Fixed dimensions of controls, rows, icons, strokes and panels, in logical
/// points.
///
/// Heights follow a ladder (`control_xs`, `control_compact`, `control_sm`,
/// `control_md`, `control_lg`, `control_tall`) and icons follow another
/// (`icon_xs` to `icon_xl`). The defaults are listed on each field.
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(default)
)]
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Sizes {
    /// Height of one row in the tree view (30 pt).
    pub tree_row_height: f32,
    /// Horizontal indent added for each nesting level in the tree view (14 pt).
    pub tree_indent: f32,
    /// Height of a result row and of its loading skeleton (56 pt).
    pub result_row_height: f32,
    /// Height of a row in a menu, listbox or command palette (30 pt).
    pub menu_row_height: f32,
    /// Height of a menu row that has a caption line under its label (42 pt).
    pub menu_row_caption_height: f32,
    /// Tallest a scrolling list in a menu, select, combobox or native select grows before it scrolls (225 pt).
    pub menu_scroll_height: f32,
    /// Minimum width of menus, popups, the date picker and hover cards (256 pt).
    pub menu_width: f32,
    /// Widest a menu or listbox grows to fit a long label (430 pt).
    pub menu_max_width: f32,
    /// Side of the icon disc in empty states, empty panels and alert dialogs (64 pt).
    pub empty_icon: f32,
    /// Height of a data table header row (38 pt), unless `DataTable::header_height` sets one. A table reads it from the tokens it is drawn with.
    pub table_header_height: f32,
    /// Stroke width of a spinner of `icon_sm` or smaller (1.8 pt); larger spinners use `stroke_heavy`.
    pub spinner_stroke: f32,
    /// Widest the description bar of a result row skeleton gets (320 pt).
    pub skeleton_description_width: f32,
    /// Base width of the title bar of a result row skeleton (150 pt); each row varies it a little.
    pub skeleton_title_width: f32,
    /// Width of the trailing bar of a result row skeleton (110 pt).
    pub skeleton_body_width: f32,
    /// Height of the smallest controls (24 pt): icon-small buttons, keyboard keys, combobox rows and small sidebar rows.
    pub control_xs: f32,
    /// Height of default controls (34 pt): default and icon buttons, default fields, nav items and toolbar rows.
    pub control_md: f32,
    /// Height of large controls (40 pt): large buttons, fields and tabs, and the gate action buttons.
    pub control_lg: f32,
    /// Size of tiny icons (10 pt): sidebar and navigation-menu chevrons, input group icons and the resize grip glyph.
    pub icon_xs: f32,
    /// Size of the largest icons (24 pt): the alert dialog and empty state icon, and the upper limit of glyphs in icon discs.
    pub icon_xl: f32,
    /// Height of the app header bar (52 pt), the studio header and the account identity row.
    pub header_height: f32,
    /// Width of an expanded sidebar (256 pt), and the longest a vertical tab list gets.
    pub sidebar_width: f32,
    /// Width of a sidebar collapsed to its icon rail (48 pt).
    pub sidebar_icon_width: f32,
    /// Available width below which the sidebar switches to its modal sheet layout (768 pt).
    pub sidebar_mobile_breakpoint: f32,
    /// Width of an expanded scroll bar on either axis (8 pt).
    pub scrollbar_width: f32,
    /// Thickness of the draggable handle between resizable panels and on the sidebar edge (8 pt).
    pub resize_handle_hit: f32,
    /// Width of a hairline border or divider (1 pt), and of egui's widget strokes.
    pub stroke: f32,
    /// Stroke width of the focus ring (2 pt; 3 pt in the high-contrast presets).
    pub ring_width: f32,
    /// Gap between a control's edge and its focus ring (2 pt).
    pub ring_offset: f32,
    /// Radius of the slider thumb (8 pt); the track is inset by it at both ends.
    pub slider_thumb_radius: f32,
    /// Smallest width given to a flexible element (120 pt): the progress bar, the app header title editor, vertical tab lists and form controls.
    pub menu_min_width: f32,
    /// Standard icon size in rows (14 pt): tabs, breadcrumbs, sidebar items, text input icons and chart legends.
    pub icon_base: f32,
    /// Side of a small icon slot (18 pt): the checkbox box, banner icon and close button, tab close icon and slider header row.
    pub icon_button: f32,
    /// Height of compact controls and rows (28 pt): small sidebar rows, menubar items, calendar days, chips and the inline number input.
    pub control_compact: f32,
    /// Height of the tallest controls (44 pt): large sidebar rows, default list items and the icon disc of the small empty state.
    pub control_tall: f32,
    /// Side of the send button in the studio chat composer (36 pt). Nothing outside the studio reads it.
    pub row_height: f32,
    /// Minimum height of a studio settings row and a studio chat thread row (56 pt). Nothing outside the studio reads it.
    pub row_height_lg: f32,
    /// Width of a panel-sized surface (420 pt): the default chart, navigation menu content, and the limit on empty-state text width; dialog and sheet widths are derived from it.
    pub panel_width: f32,
    /// Width of a table column that holds a short code or a number (128 pt).
    pub column_narrow: f32,
    /// Width of a table column that holds a reference or a date (152 pt).
    pub column_medium: f32,
    /// Width of a table column that holds a name or a phrase (200 pt).
    pub column_wide: f32,
    /// Widest a studio chat message or bubble gets (880 pt); overlay widths for dialogs and drawers are derived from it.
    pub content_width: f32,
    /// Height of small controls (30 pt): small buttons, small fields and nav items.
    pub control_sm: f32,
    /// Size of small icons (12 pt): small button glyphs, accordion and breadcrumb icons, and the spinner stroke switch point.
    pub icon_sm: f32,
    /// Size of medium icons (16 pt): default button glyphs, item icons, tab and sidebar icons.
    pub icon_md: f32,
    /// Size of large icons (20 pt): large button glyphs, the default spinner, new-tile and empty-state icons.
    pub icon_lg: f32,
    /// Smallest pointer target in points (24 pt, [`Tokens::MIN_TARGET`]); `crate::focus::target` grows a smaller control to at least this.
    pub target_size: f32,
    /// How much of its diameter an avatar in an avatar group is covered by the next one (0.2).
    pub avatar_overlap_ratio: f32,
    /// Stroke width of medium emphasis lines (1.5 pt): the switch outline, slider markers, new-tile and empty-state borders.
    pub stroke_medium: f32,
    /// Stroke width of heavy lines (2 pt): slider tracks, chart lines, the tab indicator, checkmarks and larger spinners.
    pub stroke_heavy: f32,
    /// Stroke width of an active studio tool button outline (1.2 pt). Nothing outside the studio reads it.
    pub stroke_active: f32,
    /// Radius of the marker for a marked slider stop and for chart data points (5.5 pt).
    pub slider_marker_radius: f32,
    /// Extra letter spacing added to caption text (0.5 pt).
    pub caption_tracking: f32,
    /// Corner radius of an organisation mark as a fraction of its side (0.28).
    pub org_mark_radius_ratio: f32,
    /// Initial font size inside an organisation mark as a fraction of its side (0.58).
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
            column_narrow: 128.0,
            column_medium: 152.0,
            column_wide: 200.0,
            content_width: 880.0,
            control_sm: 30.0,
            icon_sm: 12.0,
            icon_md: 16.0,
            icon_lg: 20.0,
            target_size: Tokens::MIN_TARGET,
            avatar_overlap_ratio: 0.2,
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
/// The spacing scale: padding and gaps, in logical points.
///
/// The steps `s1` to `s8` grow from 4 pt to 48 pt. The half steps (`s1_5`,
/// `s2_5`, `s3_5`, `s4_5`) sit between them, and `half` is 2 pt. Components
/// pick steps from this scale instead of using literal numbers.
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(default)
)]
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Spacing {
    /// Half step (2 pt): hairline gaps and tight padding.
    pub half: f32,
    /// Step 6 (32 pt): large gaps, the switch width and minimum list row height.
    pub s6: f32,
    /// Step 7 (40 pt): minimum text widths in banners, breadcrumbs and menu notes, and a building block for overlay widths.
    pub s7: f32,
    /// Step 8 (48 pt): the margin kept clear around toasts, and a building block for overlay widths.
    pub s8: f32,
    /// Step 1.5 (6 pt): small gaps between an icon and its label.
    pub s1_5: f32,
    /// Step 2.5 (10 pt): toast padding and default table cell padding.
    pub s2_5: f32,
    /// Step 3.5 (14 pt): banner and empty-state padding, and skeleton bar offsets.
    pub s3_5: f32,
    /// Step 4.5 (20 pt): dialog insets, chip padding and the new-tile circle radius.
    pub s4_5: f32,
    /// Step 1 (4 pt): tight padding, and the inner margin of the scroll bar in `scrollable_content`.
    pub s1: f32,
    /// Step 2 (8 pt): small padding between related items.
    pub s2: f32,
    /// Step 3 (12 pt): the gap between items, egui's `item_spacing`.
    pub s3: f32,
    /// Step 4 (16 pt): popover padding and the gap between sections.
    pub s4: f32,
    /// Step 5 (24 pt): dialog and sheet padding.
    pub s5: f32,
    /// Padding inside a badge or pill as (horizontal, vertical) in points (8, 3).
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
/// Corner radii, in logical points.
///
/// Use the `rounding_*` helpers to get an [`egui::CornerRadius`].
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(default)
)]
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Radius {
    /// Radius that makes a rectangle fully round (255 pt): progress tracks and slider thumbs, and some studio chat pills and bars.
    pub full: f32,
    /// Extra-small radius (4 pt): badges, keyboard keys, small chips and skeleton bars.
    pub xs: f32,
    /// Small radius (7 pt): buttons, inputs and egui's widget and menu corners.
    pub sm: f32,
    /// Medium radius (12 pt): popovers, menus, tables and egui's window corners.
    pub md: f32,
    /// Large radius (16 pt): dialogs and drawers.
    pub lg: f32,
}
impl Default for Radius {
    fn default() -> Self {
        Self {
            full: 255.0,
            xs: 4.0,
            sm: 7.0,
            md: 12.0,
            lg: 16.0,
        }
    }
}
/// Sizes and lifetimes for banners, toasts and the gate.
///
/// Lengths are in logical points and durations are [`std::time::Duration`]s.
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(default)
)]
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Feedback {
    /// Side of the brand tile at the centre of a `gate` (72 pt).
    pub gate_tile_size: f32,
    /// Half the height a `gate` needs before it shows the brand tile (150 pt); it also centres the gate content.
    pub gate_content_inset: f32,
    /// Smallest radius of the glow behind a `gate` (120 pt).
    pub gate_min_radius: f32,
    /// Smallest width of the text column in a banner (80 pt).
    pub banner_text_min_width: f32,
    /// Height of the action buttons in a banner (32 pt).
    pub banner_button_height: f32,
    /// Height of the buttons inside a toast (26 pt).
    pub toast_button_height: f32,
    /// Widest the text of a compact one-line toast gets (320 pt).
    pub toast_text_width: f32,
    /// How long a plain toast stays before it expires (4 s).
    pub toast_duration: std::time::Duration,
    /// How long a toast that carries an action stays before it expires (10 s).
    pub action_toast_duration: std::time::Duration,
    /// Widest a toast gets (300 pt).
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
    /// Default lifetime of a transient toast: 4 seconds.
    pub const TOAST_DURATION: std::time::Duration = std::time::Duration::from_secs(4);
    /// Default lifetime of a toast that carries an action: 10 seconds.
    pub const ACTION_TOAST_DURATION: std::time::Duration = std::time::Duration::from_secs(10);
}
impl Radius {
    /// Returns [`Radius::xs`] as a uniform corner radius.
    ///
    /// The value is cut to whole points, and is capped at 255.
    ///
    /// ```
    /// use tokito_ui::Tokens;
    ///
    /// let t = Tokens::dark();
    /// assert_eq!(t.radius.rounding_xs(), egui::CornerRadius::same(4));
    /// ```
    pub fn rounding_xs(&self) -> egui::CornerRadius {
        egui::CornerRadius::same(self.xs as u8)
    }
    /// Returns [`Radius::sm`] as a uniform corner radius, cut to whole points.
    pub fn rounding_sm(&self) -> egui::CornerRadius {
        egui::CornerRadius::same(self.sm as u8)
    }
    /// Returns [`Radius::md`] as a uniform corner radius, cut to whole points.
    pub fn rounding_md(&self) -> egui::CornerRadius {
        egui::CornerRadius::same(self.md as u8)
    }
    /// Returns [`Radius::lg`] as a uniform corner radius, cut to whole points.
    pub fn rounding_lg(&self) -> egui::CornerRadius {
        egui::CornerRadius::same(self.lg as u8)
    }
}

/// Settings for keyboard navigation in lists.
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(default)
)]
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Keyboard {
    /// Number of items PageUp and PageDown jump in a keyboard-driven list when the caller sets no page size (10).
    pub page_size: usize,
    /// Seconds after the last key press before typeahead starts a new prefix instead of extending the old one (0.5).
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

/// Alpha and colour blend strengths for shared controls, each in `0.0..=1.0`.
///
/// The light preset lowers `badge`, `banner` and `notice` so the washes stay
/// gentle on a pale background.
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(default)
)]
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct Opacity {
    /// Alpha multiplier for a disabled control (0.55).
    pub disabled: f32,
    /// Alpha of the tinted wash behind a badge, pill or status badge (0.18; 0.12 in the light preset).
    pub badge: f32,
    /// Alpha of the accent wash behind an inline banner (0.16; 0.10 in the light preset).
    pub banner: f32,
    /// Alpha of the accent border of an inline banner, and of a solid area-chart fill (0.55).
    pub banner_border: f32,
    /// Alpha of the accent wash behind a notice card, and of a gradient area chart at its lower edge (0.10; 0.07 in the light preset).
    pub notice: f32,
    /// Alpha of the accent border of a notice card (0.45).
    pub notice_border: f32,
    /// Alpha of the accent border of a toast (0.7).
    pub toast_border: f32,
    /// Alpha of the destructive ring around an invalid date picker and an invalid studio settings field (0.16).
    pub invalid_ring: f32,
    /// Alpha of the faint ring behind the turning part of a spinner (0.25).
    pub spinner_track: f32,
    /// How far a skeleton's colour travels from its base toward `border_strong` at the peak of its pulse, 0 to 1 (0.45).
    pub skeleton_pulse: f32,
    /// Alpha of the hairline around an avatar picture (0.6).
    pub avatar_border: f32,
    /// How far a filled icon button's glyph moves toward `foreground` while hovered, 0 to 1 (0.3); ghost icon buttons use the full hover amount.
    pub icon_hover: f32,
    /// How far a pressed control's hover fill moves toward `foreground`, 0 to 1 (0.12), so a held button reads differently from a hovered one. See [`crate::theme::pressed`].
    pub pressed: f32,
    /// Alpha of the `primary_soft` wash behind a selected table row, calendar day or stat tile, and of a gradient area chart at its upper edge (0.75).
    pub selection: f32,
    /// Alpha of the hover wash over a table row and a navigation menu row (0.7).
    pub row_hover: f32,
    /// Alpha of a highlighted stat tile's border at rest (0.45).
    pub stat_border: f32,
    /// Alpha of a highlighted stat tile's border while hovered (0.8).
    pub stat_border_hover: f32,
    /// How far a pressed card or stat tile fades toward `background`, 0 to 1 (0.35).
    pub stat_dim: f32,
    /// How far each further ring of a stacked pie or donut chart is mixed from its category colour toward `card`, per ring, 0 to 1 (0.3). The mix is opaque, so every ring is a solid colour.
    pub ring_step: f32,
    /// How far a slider stop inside the filled range is mixed from the fill toward the thumb colour, 0 to 1 (0.35).
    pub slider_stop: f32,
    /// Opacity of a themed scroll handle at rest (0.8).
    pub scroll_handle: f32,
    /// Opacity of the text colour used by native floating thumbs on hover and drag (0.65).
    pub scroll_interact: f32,
    /// Alpha of the outer edge of the glow behind a `gate` (0.3).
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
            pressed: 0.12,
            selection: 0.75,
            row_hover: 0.7,
            stat_border: 0.45,
            stat_border_hover: 0.8,
            stat_dim: 0.35,
            ring_step: 0.3,
            slider_stop: 0.35,
            scroll_handle: 0.8,
            scroll_interact: 0.65,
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

/// A built-in theme. It fills the groups and fields a saved theme leaves out.
///
/// With the `serde` feature a preset is written in kebab case: `"dark"`,
/// `"light"`, `"high-contrast-dark"` and `"high-contrast-light"`.
///
/// ```
/// use tokito_ui::tokens::Preset;
///
/// let t = Preset::HighContrastLight.tokens();
/// assert_eq!(t.base, Preset::HighContrastLight);
/// ```
#[cfg_attr(
    feature = "serde",
    derive(serde::Serialize, serde::Deserialize),
    serde(rename_all = "kebab-case")
)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum Preset {
    /// The default dark theme.
    #[default]
    Dark,
    /// The light theme.
    Light,
    /// The dark theme with black surfaces, white ink and a thicker focus ring.
    HighContrastDark,
    /// The light theme with white surfaces, black ink and a thicker focus ring.
    HighContrastLight,
}

impl Preset {
    /// Returns the full token set for this preset.
    ///
    /// It is the same as calling [`Tokens::dark`], [`Tokens::light`],
    /// [`Tokens::high_contrast_dark`] or [`Tokens::high_contrast_light`].
    pub fn tokens(self) -> Tokens {
        match self {
            Self::Dark => Tokens::dark(),
            Self::Light => Tokens::light(),
            Self::HighContrastDark => Tokens::high_contrast_dark(),
            Self::HighContrastLight => Tokens::high_contrast_light(),
        }
    }
}

/// The complete design-token set: a preset plus every group of values that
/// components read.
///
/// Build one with a preset constructor, change fields on it, then install it
/// with [`crate::theme::apply`]. The brand colour is `colors.primary`. Purple
/// uses `colors.violet` so old brand names cannot silently change colour.
///
/// ```
/// use tokito_ui::{theme, Tokens};
///
/// let mut t = Tokens::light();
/// t.colors.primary = egui::Color32::from_rgb(0xff, 0x6b, 0x35);
/// t.sizes.control_md = 36.0;
/// # let ctx = egui::Context::default();
/// theme::apply(&ctx, &t);
/// ```
///
/// # Saving and loading
///
/// With the `serde` feature a theme can be saved and loaded. A saved theme
/// may be sparse: name a `base` preset and list only the fields that differ.
/// Missing groups and fields come from the preset. If `base` is missing, an
/// older document with `colors.dark` set to `false` loads as light, and any
/// other document loads as dark. A colour is an array of four bytes
/// (red, green, blue, alpha).
///
/// ```
/// # #[cfg(feature = "serde")]
/// # {
/// use tokito_ui::Tokens;
///
/// let json = r#"{ "base": "light", "sizes": { "control_md": 36.0 } }"#;
/// let t: Tokens = serde_json::from_str(json).unwrap();
/// assert_eq!(t.sizes.control_md, 36.0);
/// // Everything else is the light preset.
/// assert_eq!(t.colors, Tokens::light().colors);
///
/// // A full value round-trips.
/// let saved = serde_json::to_string(&t).unwrap();
/// assert_eq!(serde_json::from_str::<Tokens>(&saved).unwrap(), t);
/// # }
/// ```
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
    /// The preset this set was built from. It fills in what a saved theme omits.
    pub base: Preset,
    /// Alpha and blend strengths.
    pub opacity: Opacity,
    /// Semantic colours.
    pub colors: Colors,
    /// Padding and gap scale.
    pub spacing: Spacing,
    /// Control, icon, stroke and panel dimensions.
    pub sizes: Sizes,
    /// Corner radii.
    pub radius: Radius,
    /// Font sizes and weights.
    pub typography: Typography,
    /// Animation durations, rates and the reduced-motion switch.
    pub motion: Motion,
    /// Floating-surface shadows.
    pub elevation: Elevation,
    /// Banner, toast and gate metrics.
    pub feedback: Feedback,
    /// Keyboard navigation settings.
    pub keyboard: Keyboard,
    /// Metrics and colours for the desktop studio widgets.
    #[cfg(feature = "studio")]
    pub studio: crate::studio::StudioTokens,
}
impl Tokens {
    /// Softens decorative edges while retaining control, selection and focus colours.
    /// High-contrast presets and explicit surface edges are left unchanged. All built-in presets opt out by default.
    ///
    /// ```
    /// let theme = tokito_ui::Tokens::dark().with_quiet_surfaces();
    /// assert_ne!(theme.colors.surface_edge(), theme.colors.border);
    /// ```
    pub fn with_quiet_surfaces(mut self) -> Self {
        if self.colors.surface_edges.is_none() && matches!(self.base, Preset::Dark | Preset::Light)
        {
            let (normal, raised) = if self.colors.dark {
                (
                    Color32::from_rgb(0x24, 0x26, 0x2d),
                    Color32::from_rgb(0x36, 0x39, 0x43),
                )
            } else {
                (
                    Color32::from_rgb(0xe2, 0xe6, 0xec),
                    Color32::from_rgb(0xc7, 0xcd, 0xd7),
                )
            };
            self.colors.surface_edges = Some(SurfaceEdges {
                normal,
                raised,
                icon: Color32::TRANSPARENT,
            });
        }
        self
    }

    /// Smallest pointer target in logical points: 24. [`Sizes::target_size`]
    /// defaults to it, and `crate::focus::target` never goes below it.
    pub const MIN_TARGET: f32 = 24.0;
    /// Returns the dark preset. This is also [`Tokens::default`].
    ///
    /// ```
    /// use tokito_ui::Tokens;
    ///
    /// let t = Tokens::dark();
    /// assert!(t.colors.dark);
    /// assert_eq!(t, Tokens::default());
    /// ```
    pub fn dark() -> Self {
        Self::default()
    }
    /// Returns the light preset.
    ///
    /// It swaps the colours, the shadows and the opacity washes. Sizes,
    /// spacing, radii, type and motion stay the same as the dark preset.
    ///
    /// ```
    /// use tokito_ui::{theme, Tokens};
    ///
    /// let t = Tokens::light();
    /// assert!(!t.colors.dark);
    /// # let ctx = egui::Context::default();
    /// theme::apply(&ctx, &t);
    /// ```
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
    /// Returns the dark preset with maximum contrast.
    ///
    /// Surfaces, text, borders and the focus ring become pure black and white,
    /// and the focus ring grows to 3 pt.
    ///
    /// ```
    /// use tokito_ui::Tokens;
    ///
    /// let t = Tokens::high_contrast_dark();
    /// assert_eq!(t.colors.background, egui::Color32::BLACK);
    /// assert_eq!(t.colors.foreground, egui::Color32::WHITE);
    /// assert_eq!(t.sizes.ring_width, 3.0);
    /// ```
    pub fn high_contrast_dark() -> Self {
        Self::dark().high_contrast()
    }
    /// Returns the light preset with maximum contrast.
    ///
    /// The mirror of [`Tokens::high_contrast_dark`]: white surfaces and black
    /// text, borders and focus ring.
    ///
    /// ```
    /// use tokito_ui::Tokens;
    ///
    /// let t = Tokens::high_contrast_light();
    /// assert_eq!(t.colors.background, egui::Color32::WHITE);
    /// assert_eq!(t.colors.foreground, egui::Color32::BLACK);
    /// ```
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
        // The Compare-with-now ghost follows the ink the way muted text does.
        #[cfg(feature = "studio")]
        {
            self.studio.history.removed =
                crate::studio::History::removed_for(ink, self.colors.dark);
        }
        self.opacity.scroll_interact = 1.0;
        self.sizes.ring_width = 3.0;
        self
    }
    /// Resolves a preset by name, ignoring case, and falls back to dark.
    ///
    /// The names are `"light"`, `"dark"`, `"high-contrast-light"` and
    /// `"high-contrast-dark"`. Any other name gives the dark preset.
    ///
    /// ```
    /// use tokito_ui::{tokens::Preset, Tokens};
    ///
    /// assert_eq!(Tokens::from_name("High-Contrast-Light").base, Preset::HighContrastLight);
    /// assert_eq!(Tokens::from_name("sepia"), Tokens::dark());
    /// ```
    pub fn from_name(name: &str) -> Self {
        match name.to_ascii_lowercase().as_str() {
            "light" => Self::light(),
            "high-contrast-light" => Self::high_contrast_light(),
            "high-contrast-dark" => Self::high_contrast_dark(),
            _ => Self::dark(),
        }
    }
}

/// Mixes two colours channel by channel.
///
/// The mix works on non-premultiplied RGBA, and `t` is clamped to `0.0..=1.0`:
/// `0.0` gives `a` and `1.0` gives `b`. Components use it to fade a fill on
/// hover.
///
/// ```
/// use egui::Color32;
/// use tokito_ui::lerp_color;
///
/// let mid = lerp_color(Color32::BLACK, Color32::WHITE, 0.5);
/// assert_eq!(mid, Color32::from_gray(128));
/// ```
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
