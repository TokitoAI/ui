use crate::{a11y, Tokens};
use egui::{Id, Response, Ui};
use std::collections::HashSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum DataDensity {
    Compact,
    #[default]
    Default,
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

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum DataSelection {
    None,
    #[default]
    Single,
    Multiple,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum DataStatus<'a> {
    #[default]
    Ready,
    Loading,
    Empty(&'a str),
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
