//! Notice regions: a toaster's toasts and each floating status card.
//!
//! The toaster's hotkey is the key for going to notifications. It walks the
//! regions in order, toasts first, and remembers where focus came from, so
//! any region can hand focus back on Tab past an end, on Escape, or when it
//! closes with focus inside. Focus that leaves every region by another route,
//! such as a click on the page, forgets where it came from, so a later Tab
//! past an end moves on instead of jumping back to a stale place.

use crate::focus::FocusReturn;
use egui::{Context, FocusDirection, Id, Key, Modifiers};

/// Where a region sits in the hotkey's order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Kind {
    Toasts,
    Status,
}

#[derive(Clone, Debug)]
struct Region {
    id: Id,
    kind: Kind,
    controls: Vec<Id>,
}

/// One viewport's regions. `drawn` holds those registered in pass `pass`,
/// `last` those of the pass before it, the last complete list. `origin` is
/// where the hotkey took focus from, and lasts only while focus stays inside
/// a region.
#[derive(Clone, Default)]
struct Regions {
    pass: u64,
    drawn: Vec<Region>,
    last: Vec<Region>,
    origin: Option<FocusReturn>,
}

/// Run `f` on this viewport's regions, rolled over to this pass.
fn with<R>(ctx: &Context, f: impl FnOnce(&mut Regions) -> R) -> R {
    let key = Id::unique("tokito_ui.notice_regions").with(ctx.viewport_id());
    let pass = ctx.cumulative_pass_nr();
    let focused = ctx.memory(|m| m.focused());
    let escaped = ctx.input(|i| i.key_pressed(Key::Escape));
    ctx.data_mut(|d| {
        let r = d.get_temp_mut_or_default::<Regions>(key);
        if r.pass != pass {
            let drawn = std::mem::take(&mut r.drawn);
            let inside = focused.is_some_and(|f| drawn.iter().any(|g| g.controls.contains(&f)));
            // egui drops focus on Escape before a region can hand it back, so
            // an Escape pass keeps the origin for that hand-back.
            if !inside && !escaped {
                r.origin = None;
            }
            r.last = if r.pass + 1 == pass {
                drawn
            } else {
                Vec::new()
            };
            r.pass = pass;
        }
        f(r)
    })
}

/// Record region `id` with its controls in Tab order, after drawing it this
/// pass. A region with no controls is not a stop for the hotkey.
pub(crate) fn register(ctx: &Context, id: Id, kind: Kind, controls: Vec<Id>) {
    if controls.is_empty() {
        return;
    }
    with(ctx, |r| r.drawn.push(Region { id, kind, controls }));
}

/// The controls region `id` registered in the last pass.
pub(crate) fn controls(ctx: &Context, id: Id) -> Vec<Id> {
    with(ctx, |r| {
        r.last
            .iter()
            .find(|g| g.id == id)
            .map(|g| g.controls.clone())
            .unwrap_or_default()
    })
}

/// Whether the last pass drew any region the hotkey can go to.
pub(crate) fn any(ctx: &Context) -> bool {
    with(ctx, |r| !r.last.is_empty())
}

/// The hotkey: focus the first control of the region after the one holding
/// focus, wrapping after the last, or of the first region when focus is
/// outside them all. Coming from outside, remember where focus was.
pub(crate) fn go(ctx: &Context) {
    let from = FocusReturn::capture(ctx);
    let focused = ctx.memory(|m| m.focused());
    let target = with(ctx, |r| {
        let mut order: Vec<&Region> = r.last.iter().collect();
        order.sort_by_key(|g| g.kind);
        let at = order
            .iter()
            .position(|g| focused.is_some_and(|f| g.controls.contains(&f)));
        let next = order.get(at.map_or(0, |i| (i + 1) % order.len()))?;
        let target = next.controls.first().copied();
        if at.is_none() {
            r.origin = Some(from);
        }
        target
    });
    if let Some(target) = target {
        ctx.memory_mut(|m| m.request_focus(target));
    }
}

/// Whether the hotkey brought focus in from somewhere it can go back to.
fn returns(ctx: &Context) -> bool {
    with(ctx, |r| r.origin.is_some())
}

/// Send focus back to where the hotkey took it from.
pub(crate) fn give_back(ctx: &Context) {
    if let Some(origin) = with(ctx, |r| r.origin.take()) {
        origin.restore(ctx);
    }
}

/// Call before drawing region `id`'s controls. While one of them has focus,
/// Tab and Shift+Tab move between them and egui never sees the press. Past
/// either end, focus goes back to where the hotkey took it from. With no
/// such place, egui moves focus on from the end control, so nothing traps it.
pub(crate) fn tab(ctx: &Context, id: Id) {
    let controls = controls(ctx, id);
    let Some(at) = ctx
        .memory(|m| m.focused())
        .and_then(|f| controls.iter().position(|c| *c == f))
    else {
        return;
    };
    let pressed = |m| ctx.input(|i| i.key_pressed(Key::Tab) && i.modifiers.matches_exact(m));
    let next = if pressed(Modifiers::NONE) {
        Some(at + 1)
    } else if pressed(Modifiers::SHIFT) {
        at.checked_sub(1)
    } else {
        return;
    };
    let target = next.and_then(|n| controls.get(n)).copied();
    if target.is_none() && !returns(ctx) {
        return;
    }
    ctx.input_mut(|i| {
        let _ =
            i.consume_key(Modifiers::NONE, Key::Tab) || i.consume_key(Modifiers::SHIFT, Key::Tab);
    });
    ctx.memory_mut(|m| m.move_focus(FocusDirection::None));
    match target {
        Some(target) => ctx.memory_mut(|m| m.request_focus(target)),
        None => give_back(ctx),
    }
}
