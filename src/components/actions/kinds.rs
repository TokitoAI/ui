//! Shared variant, size and orientation enums for the actions family.
use crate::tokens::Tokens;

/// Visual weight of a [`Button`](super::Button).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ActionVariant {
    /// Accent fill. The one primary action on a surface.
    Default,
    /// Card fill and a border.
    Secondary,
    /// Destructive fill for a confirming step.
    Destructive,
    /// Transparent fill with a border.
    Outline,
    /// Transparent fill, with a row wash on hover.
    Ghost,
    /// Accent text. The role stays a button; a real link is [`Link`](super::Link).
    Link,
}

/// Named control sizes for [`Button`](super::Button),
/// [`ToggleButton`](super::ToggleButton) and [`ToggleGroup`](super::ToggleGroup).
///
/// Each size fixes the control height, the icon size and the side padding from
/// the [`Tokens`] sizes and spacing. The icon sizes are square: a button
/// with an icon and no label is as wide as it is tall.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ActionSize {
    /// `sizes.control_sm` tall (30 pt by default), 12 pt icon, 12 pt side padding.
    Sm,
    /// `sizes.control_md` tall (34 pt by default), 16 pt icon, 16 pt side padding.
    Default,
    /// `sizes.control_lg` tall (40 pt by default), 20 pt icon, 16 pt side padding.
    Lg,
    /// A square at the [`ActionSize::Default`] height, with a 16 pt icon.
    Icon,
    /// A square at `sizes.control_xs` (24 pt by default), with a 12 pt icon.
    IconSm,
    /// A square at the [`ActionSize::Lg`] height, with a 20 pt icon.
    IconLg,
}

impl ActionSize {
    pub(crate) fn height(self, t: &Tokens) -> f32 {
        match self {
            ActionSize::Sm => t.sizes.control_sm,
            ActionSize::Default | ActionSize::Icon => t.sizes.control_md,
            ActionSize::Lg | ActionSize::IconLg => t.sizes.control_lg,
            ActionSize::IconSm => t.sizes.control_xs,
        }
    }

    pub(crate) fn icon(self, t: &Tokens) -> f32 {
        match self {
            ActionSize::Sm | ActionSize::IconSm => t.sizes.icon_sm,
            ActionSize::Lg | ActionSize::IconLg => t.sizes.icon_lg,
            ActionSize::Default | ActionSize::Icon => t.sizes.icon_md,
        }
    }

    pub(crate) fn square(self) -> bool {
        matches!(
            self,
            ActionSize::Icon | ActionSize::IconSm | ActionSize::IconLg
        )
    }

    pub(crate) fn pad(self, t: &Tokens) -> f32 {
        match self {
            ActionSize::Sm | ActionSize::IconSm => t.spacing.s3,
            _ => t.spacing.s4,
        }
    }
}

/// Resting chrome for a [`ToggleButton`](super::ToggleButton) or the items of
/// a [`ToggleGroup`](super::ToggleGroup). A pressed button is the soft accent
/// wash; a pressed group item is the accent fill.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ToggleVariant {
    /// No border. A `row_hover` wash eases in on hover (`card_hover` inside a group).
    Default,
    /// A border at rest on a button. Inside a group the items are a flat card
    /// fill with no hover wash.
    Outline,
}

/// Layout direction for a [`ButtonGroup`](super::ButtonGroup),
/// a [`Separator`](super::Separator) and a [`ToggleGroup`](super::ToggleGroup).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Orientation {
    /// Items sit in a row, in reading order: right to left when the theme direction is RTL.
    Horizontal,
    /// Items sit in a column from top to bottom. Separators become a vertical rule.
    Vertical,
}

impl Orientation {
    pub(crate) fn horizontal(self) -> bool {
        matches!(self, Orientation::Horizontal)
    }
}

/// Chrome for [`Badge`](super::Badge).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum BadgeVariant {
    /// Accent fill (`primary`) with `primary_foreground` ink.
    Default,
    /// `muted` fill with `foreground` ink.
    Secondary,
    /// A soft `destructive_soft` wash with `destructive` ink.
    Destructive,
    /// `card` fill with `muted_foreground` ink and a `border` outline.
    Outline,
    /// No fill, `foreground` ink.
    Ghost,
    /// No fill, accent ink. The only variant that is a link: it takes focus and Enter activates it.
    Link,
}

/// The type scale painted by [`TypeText`](super::TypeText).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum TypeStyle {
    /// A level 1 heading: `typography.display` (27 pt by default), semibold.
    H1,
    /// A level 2 heading: `typography.subtitle` (16 pt), semibold.
    H2,
    /// A level 3 heading: `typography.label` (13 pt), semibold.
    H3,
    /// A level 4 heading: `typography.small` (12 pt), semibold.
    H4,
    /// A paragraph: `typography.body` (14 pt), regular weight, `foreground` ink.
    P,
    /// An introductory paragraph: body size in `subtle_foreground` ink.
    Lead,
    /// Emphasised body text: body size, semibold.
    Large,
    /// Fine print: `typography.small`, regular weight.
    Small,
    /// Secondary text: `typography.small` in `muted_foreground` ink.
    Muted,
    /// A quotation: body text in `subtle_foreground` ink behind a thin `border` bar.
    Blockquote,
    /// A code span: monospace on a `card` fill.
    InlineCode,
}

/// Placeholder shape for [`SkeletonView`](super::SkeletonView).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum SkeletonShape {
    /// A rounded rectangle that fills the whole size.
    Rectangle,
    /// A disc as wide as the shorter side of the size, centred in it.
    Circle,
    /// One text-line bar at the top: full width, at most `typography.small` tall.
    Text,
}
