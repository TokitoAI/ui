//! Initial focus and return focus that survive egui's extra passes.
//!
//! Egui draws a new area invisibly in a sizing pass, may discard a pass and
//! run it again, and drops focus at the start of a pass when the focused
//! widget is not under the top modal layer. A single focus request made at
//! the moment a surface opens or closes can be lost to any of these. So a
//! request stays pending and is made again each pass until focus is seen
//! where it was asked for in a later pass, for at most [`SETTLE_PASSES`].
use super::stack::InitialFocus;
use egui::{Context, Id, LayerId};

/// How many passes a focus request is repeated before it is given up: the
/// sizing pass, one discarded pass, the pass a modal layer lingers after
/// closing, and the pass that confirms the focus held.
const SETTLE_PASSES: u64 = 4;

#[derive(Clone, Copy, Debug)]
struct Pending {
    focus: InitialFocus,
    since: u64,
}

#[derive(Clone, Copy, Debug)]
struct PendingReturn {
    target: Id,
    since: u64,
}

fn initial_key(id: Id) -> Id {
    id.with("tokito_ui.initial_focus")
}

fn return_key(id: Id) -> Id {
    id.with("tokito_ui.return_focus_pending")
}

/// Ask for `focus` inside surface `id`, which opened this pass.
pub(crate) fn want_initial(ctx: &Context, id: Id, focus: InitialFocus) {
    let since = ctx.cumulative_pass_nr();
    ctx.data_mut(|d| {
        d.remove::<PendingReturn>(return_key(id));
        if focus == InitialFocus::None {
            d.remove::<Pending>(initial_key(id));
        } else {
            d.insert_temp(initial_key(id), Pending { focus, since });
        }
    });
}

/// Call after the content of surface `id` was drawn in `layer` this pass:
/// place a pending initial focus, or retire it once it held.
pub(crate) fn settle_initial(ctx: &Context, id: Id, layer: LayerId) {
    let Some(p) = ctx.data(|d| d.get_temp::<Pending>(initial_key(id))) else {
        return;
    };
    let now = ctx.cumulative_pass_nr();
    let focused = ctx.memory(|m| m.focused());
    let landed = match p.focus {
        InitialFocus::Widget(w) => focused == Some(w),
        _ => focused
            .and_then(|f| ctx.read_response(f))
            .is_some_and(|r| r.layer_id == layer),
    };
    if (landed && p.since < now) || now.saturating_sub(p.since) > SETTLE_PASSES {
        ctx.data_mut(|d| d.remove::<Pending>(initial_key(id)));
        return;
    }
    if landed {
        return;
    }
    let target = match p.focus {
        InitialFocus::Widget(w) => Some(w),
        _ => first_focusable(ctx, layer),
    };
    if let Some(target) = target {
        ctx.memory_mut(|m| m.request_focus(target));
    }
}

/// The first enabled, focusable widget registered in `layer` this pass, in
/// registration (Tab) order. Child surfaces draw in their own layers, so
/// they are never picked.
fn first_focusable(ctx: &Context, layer: LayerId) -> Option<Id> {
    ctx.viewport(|v| {
        v.this_pass
            .widgets
            .get_layer(layer)
            .find(|w| w.enabled && w.sense.is_focusable())
            .map(|w| w.id)
    })
}

/// Hand focus back to `target` as surface `id` closes.
pub(crate) fn want_return(ctx: &Context, id: Id, target: Id) {
    let since = ctx.cumulative_pass_nr();
    ctx.memory_mut(|m| m.request_focus(target));
    ctx.data_mut(|d| {
        d.remove::<Pending>(initial_key(id));
        d.insert_temp(return_key(id), PendingReturn { target, since });
    });
}

/// Forget any pending focus for surface `id`: it closed without handing
/// focus back.
pub(crate) fn forget(ctx: &Context, id: Id) {
    ctx.data_mut(|d| {
        d.remove::<Pending>(initial_key(id));
        d.remove::<PendingReturn>(return_key(id));
    });
}

/// Call at the start of every pass that shows surface `id`, open or not:
/// repeat a pending return of focus until it held.
pub(crate) fn settle_return(ctx: &Context, id: Id) {
    let Some(p) = ctx.data(|d| d.get_temp::<PendingReturn>(return_key(id))) else {
        return;
    };
    let now = ctx.cumulative_pass_nr();
    let held = ctx.memory(|m| m.focused()) == Some(p.target);
    if (held && p.since < now) || now.saturating_sub(p.since) > SETTLE_PASSES {
        ctx.data_mut(|d| d.remove::<PendingReturn>(return_key(id)));
    } else if !held {
        ctx.memory_mut(|m| m.request_focus(p.target));
    }
}

/// From inside the content of surface `id`: while its initial focus is
/// still pending, aim it at `widget` (a control whose id is known only once
/// it is drawn, such as an alert dialog's Cancel button).
pub(crate) fn prefer(ctx: &Context, id: Id, widget: Id) {
    ctx.data_mut(|d| {
        if let Some(mut p) = d.get_temp::<Pending>(initial_key(id)) {
            p.focus = InitialFocus::Widget(widget);
            d.insert_temp(initial_key(id), p);
        }
    });
}
