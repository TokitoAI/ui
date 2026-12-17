//! The colour level a credit window is drawn at.
use crate::Tokens;
use egui::Color32;

/// How much of a credit window is used, as one of four looks. Red is only for
/// a window with nothing left to spend: a used-up week with top-ups left is
/// a warning, because the run still goes ahead.
///
/// ```
/// # use tokito_ui::{studio::UsageLevel, Tokens};
/// let t = Tokens::dark();
/// let level = UsageLevel::from(80, false, false);
/// assert_eq!(level, UsageLevel::Warning);
/// let _bar_colour = level.ink(&t);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum UsageLevel {
    /// Under 50 % used: `subtle_foreground`.
    Quiet,
    /// 50–74 %: `primary` (the count stays in `foreground`).
    Accent,
    /// 75 % or more, or running on top-up credits: `warning`.
    Warning,
    /// Nothing left to spend (`state: exhausted`): `destructive`.
    Danger,
}

impl UsageLevel {
    /// The level for a window's `used_percent` (0–100) and the credits state:
    /// `exhausted` is [`UsageLevel::Danger`]; running on `topup` credits or
    /// 75 % and over is [`UsageLevel::Warning`]; 50 % and over is
    /// [`UsageLevel::Accent`]; anything less is [`UsageLevel::Quiet`].
    pub fn from(used_percent: u8, exhausted: bool, topup: bool) -> UsageLevel {
        if exhausted {
            UsageLevel::Danger
        } else if topup || used_percent >= 75 {
            UsageLevel::Warning
        } else if used_percent >= 50 {
            UsageLevel::Accent
        } else {
            UsageLevel::Quiet
        }
    }

    /// The colour of a bar or an arc at this level.
    pub fn ink(self, t: &Tokens) -> Color32 {
        match self {
            UsageLevel::Quiet => t.colors.subtle_foreground,
            UsageLevel::Accent => t.colors.primary,
            UsageLevel::Warning => t.colors.warning,
            UsageLevel::Danger => t.colors.destructive,
        }
    }

    /// The colour of a count at this level: `foreground` until it needs attention.
    pub fn count_ink(self, t: &Tokens) -> Color32 {
        match self {
            UsageLevel::Quiet | UsageLevel::Accent => t.colors.foreground,
            UsageLevel::Warning => t.colors.warning,
            UsageLevel::Danger => t.colors.destructive,
        }
    }
}
