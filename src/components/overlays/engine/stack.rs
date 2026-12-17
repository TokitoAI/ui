//! Open state and the stack of open overlays.
//!
//! egui's popup memory holds one open popup per viewport, so a select opened
//! inside a popover would close the popover. The stack keeps every open
//! overlay in the order it opened, with its parent, so that a child sits
//! above its parent and only the topmost layer takes Escape.
use egui::{Context, Id, LayerId, Rect};

/// Who owns whether an overlay is open.
#[derive(Debug)]
#[non_exhaustive]
pub enum Open<'a> {
    /// The caller's flag. The overlay writes `false` when it dismisses itself.
    Controlled(&'a mut bool),
    /// The overlay keeps the flag, keyed by its id. `default` applies the
    /// first time the id is seen.
    Uncontrolled { default: bool },
}

impl Open<'_> {
    /// Whether the overlay `id` is open.
    #[must_use]
    pub fn get(&self, ctx: &Context, id: Id) -> bool {
        match self {
            Open::Controlled(open) => **open,
            Open::Uncontrolled { default } => {
                ctx.data(|d| d.get_temp::<bool>(open_key(id)).unwrap_or(*default))
            }
        }
    }

    pub fn set(&mut self, ctx: &Context, id: Id, open: bool) {
        match self {
            Open::Controlled(flag) => **flag = open,
            Open::Uncontrolled { .. } => {
                ctx.data_mut(|d| d.insert_temp(open_key(id), open));
            }
        }
    }
}

fn open_key(id: Id) -> Id {
    id.with("tokito_ui.overlay_open")
}

/// Open or close an uncontrolled overlay from outside, for example from a
/// shortcut or a test. A controlled overlay follows its caller's flag.
pub fn set_open(ctx: &Context, id: impl Into<Id>, open: bool) {
    let id = id.into();
    ctx.data_mut(|d| d.insert_temp(open_key(id), open));
    ctx.request_repaint();
}

/// Whether the overlay `id` was on screen in this or the previous pass.
#[must_use]
pub fn is_open(ctx: &Context, id: impl Into<Id>) -> bool {
    let id = id.into();
    live(ctx).iter().any(|e| e.id == id)
}

/// Whether any overlay that takes the keyboard (a menu, list, popover or
/// dialog, but not a tooltip or hover card) is open. A global shortcut asks
/// this before acting on keys an overlay may own.
#[must_use]
pub fn any_open(ctx: &Context) -> bool {
    live(ctx).iter().any(|e| e.owns_keys)
}

/// Close every uncontrolled overlay. Controlled overlays close through
/// their caller's flag.
pub fn close_all(ctx: &Context) {
    for e in live(ctx) {
        ctx.data_mut(|d| d.insert_temp(open_key(e.id), false));
    }
    ctx.request_repaint();
}

/// Why an overlay closed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum DismissReason {
    Escape,
    PointerOutside,
    FocusOutside,
    /// Its trigger was activated again.
    Trigger,
    CloseButton,
    /// A menu item, option or day was chosen.
    ItemSelected,
    /// The content asked to close (`ui.close()`), or the caller closed it.
    Programmatic,
}

/// Which outside events dismiss an overlay.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct Dismiss {
    pub escape: bool,
    pub pointer_outside: bool,
    pub focus_outside: bool,
}

impl Default for Dismiss {
    fn default() -> Self {
        Self {
            escape: true,
            pointer_outside: true,
            focus_outside: false,
        }
    }
}

impl Dismiss {
    /// Nothing outside closes it; only its own controls do.
    #[must_use]
    pub fn none() -> Self {
        Self {
            escape: false,
            pointer_outside: false,
            focus_outside: false,
        }
    }
    #[must_use]
    pub fn escape(mut self, yes: bool) -> Self {
        self.escape = yes;
        self
    }
    #[must_use]
    pub fn pointer_outside(mut self, yes: bool) -> Self {
        self.pointer_outside = yes;
        self
    }
    #[must_use]
    pub fn focus_outside(mut self, yes: bool) -> Self {
        self.focus_outside = yes;
        self
    }
}

/// Where keyboard focus goes when an overlay opens.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum InitialFocus {
    /// The first focusable widget inside the overlay.
    FirstFocusable,
    /// A widget the caller names.
    Widget(Id),
    /// Focus stays where it is (on the trigger).
    None,
}

/// One open overlay.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Entry {
    pub id: Id,
    pub layer: LayerId,
    pub parent: Option<Id>,
    /// The surface rect from the last pass it was shown.
    pub rect: Rect,
    /// A press here is not outside (the trigger, or the context-menu target).
    pub anchor: Rect,
    pub owns_keys: bool,
    /// It blocks the layers beneath it (a dialog, or a modal popover or menu).
    pub modal: bool,
    pub seen: u64,
}

#[derive(Clone, Debug, Default)]
struct Stack(Vec<Entry>);

fn stack_key() -> Id {
    Id::unique("tokito_ui.overlay_stack")
}

/// Entries shown in this or the previous pass, in opening order. An entry
/// that went unshown longer was abandoned (its caller stopped drawing it).
pub(crate) fn live(ctx: &Context) -> Vec<Entry> {
    let now = ctx.cumulative_pass_nr();
    ctx.data_mut(|d| {
        let stack = d.get_temp_mut_or_default::<Stack>(stack_key());
        stack.0.retain(|e| now.saturating_sub(e.seen) <= 1);
        stack.0.clone()
    })
}

/// Record that `entry` is on screen this pass. A new entry goes on top; a
/// known one keeps its place.
pub(crate) fn touch(ctx: &Context, entry: Entry) {
    ctx.data_mut(|d| {
        let stack = d.get_temp_mut_or_default::<Stack>(stack_key());
        if let Some(e) = stack.0.iter_mut().find(|e| e.id == entry.id) {
            *e = entry;
        } else {
            stack.0.push(entry);
        }
    });
}

pub(crate) fn remove(ctx: &Context, id: Id) {
    ctx.data_mut(|d| {
        d.get_temp_mut_or_default::<Stack>(stack_key())
            .0
            .retain(|e| e.id != id);
    });
}

/// The entry that owns `layer`, if an overlay drew it.
pub(crate) fn owner_of(ctx: &Context, layer: LayerId) -> Option<Id> {
    live(ctx).iter().find(|e| e.layer == layer).map(|e| e.id)
}

/// The overlay a surface opens from: the one that drew the focused widget
/// (a keyboard open), else the one under the pointer. egui doesn't focus a
/// clicked button, and a click takes focus away from other widgets, so
/// after a click only the pointer says where it came from. Ask before the
/// new surface draws its first frame, so its own layer isn't under the
/// pointer yet.
pub(crate) fn opener(ctx: &Context) -> Option<Id> {
    let focused = ctx
        .memory(|m| m.focused())
        .and_then(|f| ctx.read_response(f))
        .map(|r| r.layer_id);
    let layer = focused.or_else(|| {
        ctx.input(|i| i.pointer.latest_pos())
            .and_then(|pos| ctx.layer_id_at(pos))
    })?;
    owner_of(ctx, layer)
}

/// `id` and every overlay opened from it, directly or through children.
pub(crate) fn family(entries: &[Entry], id: Id) -> Vec<Entry> {
    let mut out: Vec<Entry> = entries.iter().filter(|e| e.id == id).copied().collect();
    let mut i = 0;
    while i < out.len() {
        let parent = out[i].id;
        out.extend(entries.iter().filter(|e| e.parent == Some(parent)).copied());
        i += 1;
    }
    out
}

/// Whether `id` is the most recently opened overlay that is still live.
pub(crate) fn is_top(ctx: &Context, id: Id) -> bool {
    live(ctx).last().is_some_and(|e| e.id == id)
}

/// Consume Escape for `id` when it is the topmost overlay and no field owns
/// Escape ([`crate::keyboard::claim_escape`]). The next overlay down never
/// sees the same press.
pub(crate) fn take_escape(ctx: &Context, id: Id) -> bool {
    is_top(ctx, id)
        && crate::keyboard::escape_owner(ctx).is_none()
        && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape))
}

/// Whether a pointer press this pass landed outside `id`, its children and
/// its anchor, with nothing above `id` to take it.
///
/// Only the topmost layer acts on a press. An overlay opened above `id`
/// that is not one of its children owns the press, and so does a modal
/// child, whose backdrop covers `id`. A press outside a chain of non-modal
/// children closes the whole chain. A press on a layer of a higher order
/// that is not an overlay, such as a toast, belongs to that layer.
pub(crate) fn pressed_outside(ctx: &Context, id: Id) -> bool {
    let Some(pos) = ctx.input(|i| {
        i.pointer
            .any_pressed()
            .then(|| i.pointer.press_origin())
            .flatten()
    }) else {
        return false;
    };
    let entries = live(ctx);
    let Some(at) = entries.iter().position(|e| e.id == id) else {
        return false;
    };
    let fam = family(&entries, id);
    let in_family = |e: &Entry| fam.iter().any(|f| f.id == e.id);
    let covered = entries[at + 1..].iter().any(|e| e.modal || !in_family(e));
    let on_notice = ctx.layer_id_at(pos).is_some_and(|hit| {
        hit.order > entries[at].layer.order && !entries.iter().any(|e| e.layer == hit)
    });
    !covered
        && !on_notice
        && !fam
            .iter()
            .any(|e| e.rect.contains(pos) || e.anchor.contains(pos))
}

/// Whether keyboard focus sits on a widget drawn by `id` or its children.
pub(crate) fn focus_within(ctx: &Context, id: Id) -> Option<bool> {
    let focused = ctx.memory(|m| m.focused())?;
    let layer = ctx.read_response(focused)?.layer_id;
    let entries = live(ctx);
    Some(family(&entries, id).iter().any(|e| e.layer == layer))
}
