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
    Uncontrolled {
        /// Whether the overlay starts open.
        default: bool,
    },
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

    /// Set whether the overlay `id` is open: write the caller's flag, or the
    /// keyed state for an uncontrolled overlay.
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
    /// Escape was pressed while this was the topmost overlay.
    Escape,
    /// A pointer press landed outside the surface and its anchor.
    PointerOutside,
    /// Keyboard focus moved outside the surface and its anchor.
    FocusOutside,
    /// Its trigger was activated again.
    Trigger,
    /// Its own close button was pressed.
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
    /// Escape closes the topmost overlay. On by default.
    pub escape: bool,
    /// A pointer press outside the surface closes it. On by default.
    pub pointer_outside: bool,
    /// Focus leaving the surface closes it. Off by default.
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
    /// Set whether Escape closes the overlay.
    #[must_use]
    pub fn escape(mut self, yes: bool) -> Self {
        self.escape = yes;
        self
    }
    /// Set whether a pointer press outside closes the overlay.
    #[must_use]
    pub fn pointer_outside(mut self, yes: bool) -> Self {
        self.pointer_outside = yes;
        self
    }
    /// Set whether focus leaving the overlay closes it.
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
    /// A dialog, sheet or drawer (a surface of the modal engine), not a popup.
    pub dialog: bool,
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

/// The surfaces above the owner of `layer` in the chain of openers, joined
/// into one rect: the menus a nested submenu's parent was itself opened from.
/// The chain stops at a dialog.
pub(crate) fn beyond_parent(ctx: &Context, layer: LayerId) -> Option<Rect> {
    let entries = live(ctx);
    let mut next = entries.iter().find(|e| e.layer == layer)?.parent;
    let mut joined: Option<Rect> = None;
    while let Some(id) = next {
        let Some(e) = entries.iter().find(|e| e.id == id).filter(|e| !e.dialog) else {
            break;
        };
        joined = Some(joined.map_or(e.rect, |r| r.union(e.rect)));
        next = e.parent;
    }
    joined
}

/// The overlay a modal opens from: the one that drew the widget clicked
/// this pass, else the one that drew the focused widget. A click clears
/// focus, so after a click only egui's record of the clicked widget says
/// where the modal came from. A modal's `show` runs at the top level of a
/// frame, outside any overlay, so with neither the modal has no parent.
/// Where the pointer rests never decides it. Ask before the modal draws its
/// first frame and takes focus.
pub(crate) fn opener(ctx: &Context) -> Option<Id> {
    let source = ctx
        .viewport(|v| v.interact_widgets.clicked)
        .or_else(|| ctx.memory(|m| m.focused()))?;
    owner_of(ctx, ctx.read_response(source)?.layer_id)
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
/// children closes the whole chain. A press on a notice card, a toast or
/// the floating status card, belongs to the card.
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
    !covered
        && !on_notice(ctx, pos)
        && !fam
            .iter()
            .any(|e| e.rect.contains(pos) || e.anchor.contains(pos))
}

/// Notice cards drawn in this pass or the last one: the layer each was
/// drawn in, its rect and the pass. Each viewport keeps its own, as each
/// counts its own passes and a card is pressed only in its own window.
#[derive(Clone, Default)]
struct NoticeCards(Vec<(LayerId, Rect, u64)>);

fn notice_cards_key(ctx: &Context) -> Id {
    Id::unique("tokito_ui.notice_cards").with(ctx.viewport_id())
}

/// Record a notice card, a toast or the floating status card, drawn at
/// `rect` in `layer` this pass. Cards an earlier pass drew in `layer` are
/// dropped.
pub(crate) fn notice_card(ctx: &Context, layer: LayerId, rect: Rect) {
    let now = ctx.cumulative_pass_nr();
    let key = notice_cards_key(ctx);
    ctx.data_mut(|d| {
        let cards = d.get_temp_mut_or_default::<NoticeCards>(key);
        cards.0.retain(|(l, _, seen)| *l != layer || *seen == now);
        cards.0.push((layer, rect, now));
    });
}

/// Whether `pos` is on a notice card drawn in this pass or the last one. An
/// overlay drawn before the notices this pass sees the last pass's cards.
fn on_notice(ctx: &Context, pos: egui::Pos2) -> bool {
    let now = ctx.cumulative_pass_nr();
    let key = notice_cards_key(ctx);
    ctx.data_mut(|d| {
        let cards = d.get_temp_mut_or_default::<NoticeCards>(key);
        cards
            .0
            .retain(|(_, _, seen)| now.saturating_sub(*seen) <= 1);
        cards.0.iter().any(|(_, rect, _)| rect.contains(pos))
    })
}

/// Whether keyboard focus sits on a widget drawn by `id` or its children.
pub(crate) fn focus_within(ctx: &Context, id: Id) -> Option<bool> {
    let focused = ctx.memory(|m| m.focused())?;
    let layer = ctx.read_response(focused)?.layer_id;
    let entries = live(ctx);
    Some(family(&entries, id).iter().any(|e| e.layer == layer))
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{pos2, vec2, Order, RawInput, ViewportId};

    fn pass(ctx: &Context, viewport: ViewportId, f: impl FnMut(&Context)) {
        let raw = RawInput {
            viewport_id: viewport,
            viewports: std::iter::once((viewport, egui::ViewportInfo::default())).collect(),
            ..Default::default()
        };
        ctx.run_pass(raw, f).textures_delta.clear();
    }

    #[test]
    fn a_notice_card_exempts_presses_only_in_its_own_viewport() {
        let ctx = Context::default();
        let card = Rect::from_min_size(pos2(10.0, 10.0), vec2(80.0, 40.0));
        let other = ViewportId::from_hash_of("tokito_ui.second_window");
        pass(&ctx, ViewportId::ROOT, |ctx| {
            notice_card(ctx, LayerId::new(Order::Debug, Id::unique("toasts")), card);
        });
        let mut there = None;
        pass(&ctx, other, |ctx| {
            there = Some(on_notice(ctx, card.center()))
        });
        assert_eq!(there, Some(false), "another window's card does not count");
        let mut here = None;
        pass(&ctx, ViewportId::ROOT, |ctx| {
            here = Some(on_notice(ctx, card.center()))
        });
        assert_eq!(here, Some(true), "the card counts in its own window");
    }
}
