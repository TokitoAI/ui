//! One Tab stop for a group of controls (WAI-ARIA "roving tabindex").
//!
//! egui hands Tab to the next widget that asks for focus the moment it is
//! created, so a widget cannot be removed from the Tab order afterwards. The
//! controls that are not the group's stop are created without the focusable
//! flag; the arrow keys, Home and End move focus to them by request.
use egui::{Context, Id, Sense};

use crate::keyboard::{Axis, Roving};

/// Tab stop bookkeeping for one group.
pub(crate) struct TabStop {
    group: Id,
}

impl TabStop {
    pub(crate) fn new(group: Id) -> Self {
        Self { group }
    }

    fn key(&self) -> Id {
        self.group.with("tab_stop")
    }

    /// The sense to create control `id` with. Until the group has chosen its
    /// stop (the first frame), every control is focusable.
    pub(crate) fn sense(&self, ctx: &Context, id: Id) -> Sense {
        match ctx.data(|d| d.get_temp::<Id>(self.key())) {
            Some(stop) if stop != id => Sense::CLICK,
            _ => Sense::click(),
        }
    }

    /// Whether control `id` is the group's Tab stop right now.
    pub(crate) fn is_stop(&self, ctx: &Context, id: Id) -> bool {
        ctx.data(|d| d.get_temp::<Id>(self.key()))
            .is_none_or(|s| s == id)
    }

    /// Make `id` the stop, for a group that moves focus itself.
    pub(crate) fn set_stop(&self, ctx: &Context, id: Id) {
        ctx.data_mut(|d| d.insert_temp(self.key(), id));
    }

    /// Call after every control exists. `items` are (id, accessible name,
    /// enabled) in order, `selected` the index to enter on. Arrow keys, Home
    /// and End move focus; the stop follows focus, else the selection, else
    /// the first enabled control. Returns the index focus moved to.
    pub(crate) fn finish(
        &self,
        ctx: &Context,
        items: &[(Id, &str, bool)],
        selected: usize,
        axis: Axis,
        wrap: bool,
    ) -> Option<usize> {
        self.finish_owned(ctx, items, &[], selected, axis, wrap)
    }

    /// Like [`finish`](Self::finish), for items that own a child control.
    /// `owned[i]` is a control that belongs to item `i` (such as its action
    /// link; `owned` may be shorter than `items`). While focus is on `owned[i]`
    /// and item `i` is enabled, item `i` stays the stop and no arrow
    /// navigation happens (`next` is `None`).
    pub(crate) fn finish_owned(
        &self,
        ctx: &Context,
        items: &[(Id, &str, bool)],
        owned: &[Option<Id>],
        selected: usize,
        axis: Axis,
        wrap: bool,
    ) -> Option<usize> {
        let enabled: Vec<usize> = items
            .iter()
            .enumerate()
            .filter_map(|(i, item)| item.2.then_some(i))
            .collect();
        let focused = ctx.memory(|m| m.focused());
        let on_owned = focused.and_then(|f| {
            enabled
                .iter()
                .position(|&i| owned.get(i).copied().flatten() == Some(f))
        });
        let current = enabled.iter().position(|&i| Some(items[i].0) == focused);
        let next = current.and_then(|pos| {
            let labels: Vec<&str> = enabled.iter().map(|&i| items[i].1).collect();
            Roving::new(axis)
                .wrap(wrap)
                .navigate_labels(ctx, self.group, &labels, pos)
                .map(|i| enabled[i])
        });
        let active = next
            .or_else(|| current.map(|i| enabled[i]))
            .or_else(|| on_owned.map(|i| enabled[i]))
            .or_else(|| enabled.contains(&selected).then_some(selected))
            .or_else(|| enabled.first().copied());
        if let Some(i) = next {
            ctx.memory_mut(|m| m.request_focus(items[i].0));
        }
        match active {
            Some(i) => ctx.data_mut(|d| {
                d.insert_temp(self.key(), items[i].0);
            }),
            None => ctx.data_mut(|d| d.remove::<Id>(self.key())),
        }
        next
    }
}
