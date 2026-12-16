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

/// Named control sizes. Icon sizes are square.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ActionSize {
    Sm,
    Default,
    Lg,
    Icon,
    IconSm,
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

/// Pressed-button chrome for [`ToggleButton`](super::ToggleButton).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ToggleVariant {
    Default,
    Outline,
}

/// Layout direction for groups, separators and progress.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Orientation {
    Horizontal,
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
    Default,
    Secondary,
    Destructive,
    Outline,
    Ghost,
    Link,
}

/// The type scale painted by [`TypeText`](super::TypeText).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum TypeStyle {
    H1,
    H2,
    H3,
    H4,
    P,
    Lead,
    Large,
    Small,
    Muted,
    Blockquote,
    InlineCode,
}

/// Placeholder shape for [`SkeletonView`](super::SkeletonView).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum SkeletonShape {
    Rectangle,
    Circle,
    Text,
}
