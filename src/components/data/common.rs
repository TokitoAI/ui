//! Types shared by the data components: density, selection mode and load status.
//!
//! [`DataDensity`], [`DataSelection`] and [`DataStatus`] appear in the options of
//! [`data_table`](super::data_table), [`data_grid`](super::data_grid),
//! [`tree_view`](super::tree_view) and the other data components.
use crate::{a11y, Tokens};
use egui::{Id, Response, Ui};
use std::collections::HashSet;

/// How tightly a data component packs its rows. It sets the row height and the
/// padding inside a cell or tile.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum DataDensity {
    /// Rows as tall as `sizes.control_sm` (30 pt by default) with `spacing.s1_5` padding.
    Compact,
    /// Rows as tall as `sizes.control_md` (34 pt by default) with `spacing.s2_5` padding.
    #[default]
    Default,
    /// Rows as tall as `sizes.control_lg` (40 pt by default) with `spacing.s4` padding.
    Comfortable,
}
impl DataDensity {
    pub(super) fn height(self, t: &Tokens) -> f32 {
        match self {
            Self::Compact => t.sizes.control_sm,
            Self::Default => t.sizes.control_md,
            Self::Comfortable => t.sizes.control_lg,
        }
        .max(t.sizes.target_size)
    }
    pub(super) fn pad(self, t: &Tokens) -> f32 {
        match self {
            Self::Compact => t.spacing.s1_5,
            Self::Default => t.spacing.s2_5,
            Self::Comfortable => t.spacing.s4,
        }
    }
}

/// How many rows or nodes of a data component the user can select.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum DataSelection {
    /// Nothing can be selected.
    None,
    /// One item at a time: selecting an item replaces the previous selection.
    #[default]
    Single,
    /// Any number of items: selecting toggles one item, and Shift extends a range from the last one chosen.
    Multiple,
}

/// What a data component shows in place of its rows when it has nothing to list.
///
/// Anything but `Ready` replaces the rows with a message; the component also
/// tells assistive technology when it is loading or in error.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum DataStatus<'a> {
    /// Show the rows. If there are none, show "No results".
    #[default]
    Ready,
    /// Show "Loading…" and mark the component busy.
    Loading,
    /// Show this message, for a result that is empty on purpose.
    Empty(&'a str),
    /// Show this message in the error colour and mark the component invalid.
    Error(&'a str),
}
impl DataStatus<'_> {
    pub(super) fn show(self, ui: &mut Ui, t: &Tokens, empty: bool) -> bool {
        match self {
            Self::Ready if !empty => return false,
            Self::Loading => {
                ui.colored_label(t.colors.muted_foreground, "Loading…");
            }
            Self::Error(msg) => {
                ui.colored_label(t.colors.destructive, msg);
            }
            Self::Empty(msg) => {
                ui.label(msg);
            }
            Self::Ready => {
                ui.label("No results");
            }
        }
        true
    }
    pub(super) fn describe(self, r: &Response) {
        match self {
            Self::Loading => a11y::busy(r),
            Self::Error(_) => a11y::invalid(r),
            _ => {}
        }
    }
}

// Range endpoints are stable keys, even after the view was filtered or reordered.
pub(super) fn select(
    keys: &[Id],
    selected: &mut HashSet<Id>,
    anchor: &mut Option<Id>,
    mode: DataSelection,
    key: Id,
    extend: bool,
) {
    match mode {
        DataSelection::None => return,
        DataSelection::Single => {
            selected.clear();
            selected.insert(key);
        }
        DataSelection::Multiple => {
            if extend {
                if let (Some(a), Some(b)) = (
                    keys.iter().position(|k| Some(*k) == *anchor),
                    keys.iter().position(|k| *k == key),
                ) {
                    selected.extend(&keys[a.min(b)..=a.max(b)]);
                    return;
                }
            } else if !selected.insert(key) {
                selected.remove(&key);
            }
            if extend {
                selected.insert(key);
            }
        }
    }
    *anchor = Some(key);
}
