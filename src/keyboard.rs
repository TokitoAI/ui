//! Keyboard navigation, typeahead and Escape routing for composite widgets.
//!
//! Reach for this module when you build a list, a tab strip, a menu or any
//! control that has one tab stop and moves a highlight with the arrow keys.
//! [`Roving`] maps keys to a new index when you track the highlight yourself.
//! [`RovingFocus`] moves real egui focus between several widgets and leaves
//! exactly one of them in the Tab order. [`Typeahead`] and [`typeahead`] jump
//! to an item by its first letters. [`claim_escape`], [`escape_owner`] and
//! [`take_escape`] route Escape to the topmost open layer, and [`composing`]
//! tells a shortcut handler to stay out of the way while an input method is
//! composing text.
//!
//! ```
//! # use tokito_ui::keyboard::{Axis, Roving, Typeahead};
//! # egui::__run_test_ui(|ui| {
//! let ctx = ui.ctx();
//! // Arrow keys, Home, End, Page Up and Page Down over 5 items, highlight on 2.
//! // `None` means no navigation key was pressed this frame.
//! let next = Roving::new(Axis::Vertical).wrap(false).navigate(ctx, 5, 2);
//! assert_eq!(next, None);
//!
//! // Prefix search: type "b" then "a" within half a second.
//! let mut search = Typeahead::default();
//! search.push(ctx, "b", 0.0);
//! search.push(ctx, "a", 0.1);
//! assert_eq!(search.match_next(&["Apple", "Banana", "Cherry"], 0), Some(1));
//! # });
//! ```
use egui::{Context, Id, Key, Modifiers};

/// Claims Escape for `owner` while a field or an inner layer is active.
///
/// The last claim in drawing order wins. The claim is kept through the next
/// pass, because egui surrenders keyboard focus before a widget sees Escape.
/// Call it each frame the layer is open; read the result with
/// [`escape_owner`] or [`take_escape`].
///
/// ```
/// # use tokito_ui::keyboard::{claim_escape, escape_owner};
/// # egui::__run_test_ctx(|ctx| {
/// let dialog = egui::Id::unique("dialog");
/// claim_escape(ctx, dialog);
/// assert_eq!(escape_owner(ctx), Some(dialog));
/// # });
/// ```
pub fn claim_escape(ctx: &Context, owner: Id) {
    let pass = ctx.cumulative_pass_nr();
    ctx.data_mut(|d| d.insert_temp(Id::unique("tokito_ui.escape"), (pass, owner)));
}

/// Returns the id that last called [`claim_escape`], if that was in this pass
/// or the one before. Returns `None` once a claim is older than that.
pub fn escape_owner(ctx: &Context) -> Option<Id> {
    let now = ctx.cumulative_pass_nr();
    ctx.data(|d| d.get_temp::<(u64, Id)>(Id::unique("tokito_ui.escape")))
        .filter(|(pass, _)| now.saturating_sub(*pass) <= 1)
        .map(|(_, id)| id)
}

/// Consumes an Escape press for `owner` and returns true, but only when
/// `owner` is the one [`escape_owner`] returns. Any other caller gets false and
/// the key press stays available.
///
/// ```
/// # use tokito_ui::keyboard::{claim_escape, take_escape};
/// # egui::__run_test_ctx(|ctx| {
/// let popup = egui::Id::unique("popup");
/// claim_escape(ctx, popup);
/// // No Escape was pressed in this test frame.
/// assert!(!take_escape(ctx, popup));
/// # });
/// ```
pub fn take_escape(ctx: &Context, owner: Id) -> bool {
    escape_owner(ctx) == Some(owner)
        && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape))
}

/// The arrow keys a composite control answers to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Axis {
    /// Left and Right move to the previous and next item. In a right-to-left
    /// context (see [`crate::theme::set_direction`]) the two swap.
    Horizontal,
    /// Up and Down move to the previous and next item.
    Vertical,
    /// All four arrow keys, with Left and Up going back and Right and Down
    /// going forward. Left and Right swap in a right-to-left context.
    Both,
}

/// Key handling for a list with a virtual highlight, which tracks the
/// highlighted index itself and has no real focus on the items.
///
/// [`navigate`](Self::navigate) reads this frame's keys and returns the new
/// index. It consumes these keys, with no modifier held:
///
/// - Home goes to the first item and End to the last.
/// - Page Up and Page Down move by the page size, stopping at the first and
///   last item without wrapping. The page size is 10 unless
///   [`page_size`](Self::page_size) or `keyboard.page_size` in the tokens says
///   otherwise.
/// - The arrow keys of the [`Axis`] move one item back or forward. They wrap
///   from the first item to the last and back unless
///   [`wrap(false)`](Self::wrap) is set, which stops at the ends.
///
/// It returns `None` when no such key was pressed, when `current` is out of
/// range (including an empty list), or while an input method is composing
/// text (see [`composing`]). When it returns an index it also stops egui from
/// moving focus with the same key. It can return the current index, for
/// example on Home while already on the first item.
///
/// ```
/// use tokito_ui::keyboard::{Axis, Roving};
/// # egui::__run_test_ctx(|ctx| {
/// let roving = Roving::new(Axis::Vertical).wrap(false).page_size(5);
/// // Highlight is on item 0 of 3 and no key was pressed.
/// assert_eq!(roving.navigate(ctx, 3, 0), None);
/// # });
/// ```
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct Roving {
    axis: Axis,
    wrap: bool,
    page: Option<usize>,
}
impl Roving {
    /// Starts a roving handler for `axis`. It wraps at the ends and uses the
    /// page size from the tokens.
    pub fn new(axis: Axis) -> Self {
        Self {
            axis,
            wrap: true,
            page: None,
        }
    }
    /// Sets whether an arrow key past either end wraps to the other end
    /// (true, the default) or stays on the last item (false).
    pub fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }
    /// Sets how many items Page Up and Page Down move, at least 1. Without it,
    /// the count comes from `keyboard.page_size` in the tokens (10 by default).
    pub fn page_size(mut self, page: usize) -> Self {
        self.page = Some(page.max(1));
        self
    }
    /// Like [`navigate`](Self::navigate) over `labels`, and when no navigation
    /// key was pressed it tries [`typeahead`] with the same `id`. Pass only the
    /// enabled items, in order. Returns the index of the item to highlight.
    pub fn navigate_labels(
        self,
        ctx: &Context,
        id: Id,
        labels: &[&str],
        current: usize,
    ) -> Option<usize> {
        self.navigate(ctx, labels.len(), current)
            .or_else(|| typeahead(ctx, id, labels, current))
    }
    /// Returns the new highlighted index for this frame's keys, among `n`
    /// items with the highlight on `current`. See the type docs for the keys.
    pub fn navigate(self, ctx: &Context, n: usize, current: usize) -> Option<usize> {
        let Self { axis, wrap, page } = self;
        let page = page
            .unwrap_or_else(|| crate::theme::tokens(ctx).keyboard.page_size)
            .max(1);
        if current >= n || composing(ctx) {
            return None;
        }
        let rtl = crate::theme::is_rtl(ctx);
        let (prev, next) = if rtl {
            (Key::ArrowRight, Key::ArrowLeft)
        } else {
            (Key::ArrowLeft, Key::ArrowRight)
        };
        let key = ctx.input_mut(|i| {
            let mut take = |k| i.consume_key(Modifiers::NONE, k);
            if take(Key::Home) {
                Some(0)
            } else if take(Key::End) {
                Some(n - 1)
            } else if take(Key::PageUp) {
                Some(current.saturating_sub(page))
            } else if take(Key::PageDown) {
                Some(current.saturating_add(page).min(n - 1))
            } else if (axis != Axis::Vertical && take(prev))
                || (axis != Axis::Horizontal && take(Key::ArrowUp))
            {
                Some(if current == 0 && wrap {
                    n - 1
                } else {
                    current.saturating_sub(1)
                })
            } else if (axis != Axis::Vertical && take(next))
                || (axis != Axis::Horizontal && take(Key::ArrowDown))
            {
                Some(if current + 1 == n && wrap {
                    0
                } else {
                    (current + 1).min(n - 1)
                })
            } else {
                None
            }
        });
        if key.is_some() {
            ctx.memory_mut(|m| m.move_focus(egui::FocusDirection::None));
        }
        key
    }
}

/// A prefix search buffer for "type to find" in a list.
///
/// [`push`](Self::push) adds a typed character and takes the time in seconds.
/// A character typed within `keyboard.typeahead_timeout` of the live tokens
/// (half a second by default) of the last one, and different from the whole
/// buffer,
/// extends the buffer: "b" then "a" searches for "ba", starting at the current
/// item. Otherwise the buffer restarts, so pressing the same letter again, or
/// pausing, searches from the item after the current one and cycles through
/// the items that start with that letter. Matching ignores case and icon
/// glyphs (see [`crate::a11y::name`]).
///
/// ```
/// # egui::__run_test_ctx(|ctx| {
/// use tokito_ui::keyboard::Typeahead;
/// let labels = ["Apple", "Banana", "Bandana", "Cherry"];
/// let mut search = Typeahead::default();
///
/// // "b" jumps past the current item to the next label that starts with "b".
/// search.push(ctx, "b", 0.0);
/// assert_eq!(search.match_next(&labels, 0), Some(1));
/// // Pressing "b" again restarts and moves on to the next "b" label.
/// search.push(ctx, "b", 0.1);
/// assert_eq!(search.match_next(&labels, 1), Some(2));
///
/// // "b" then "a" quickly searches for "ba" from the current item.
/// search.push(ctx, "b", 5.0);
/// search.push(ctx, "a", 5.1);
/// assert_eq!(search.match_next(&labels, 1), Some(1));
/// # });
/// ```
#[derive(Clone, Default, Debug)]
pub struct Typeahead {
    prefix: String,
    last: f64,
    extending: bool,
}

impl Typeahead {
    /// Adds `key_text` to the search at time `now` (seconds) and returns the
    /// lower-case search text. The buffer restarts when the last push was
    /// `keyboard.typeahead_timeout` or more ago, read from the tokens live in
    /// `ctx`, or when `key_text` equals the whole buffer.
    pub fn push(&mut self, ctx: &Context, key_text: &str, now: f64) -> &str {
        let timeout = crate::theme::tokens(ctx).keyboard.typeahead_timeout;
        let typed = key_text.to_lowercase();
        self.extending =
            !self.prefix.is_empty() && now - self.last < timeout && self.prefix != typed;
        if !self.extending {
            self.prefix.clear();
        }
        self.last = now;
        self.prefix.push_str(&typed);
        &self.prefix
    }
    /// Returns the index of the first label whose name starts with the search
    /// text, or `None` when the buffer is empty, `current` is out of range or
    /// nothing matches. The search wraps around the list. It starts at
    /// `current` when the last push extended the buffer and at the item after
    /// `current` otherwise.
    pub fn match_next(&self, labels: &[&str], current: usize) -> Option<usize> {
        if self.prefix.is_empty() || current >= labels.len() {
            return None;
        }
        (0..labels.len())
            .map(|i| i + usize::from(!self.extending))
            .map(|i| (current + i) % labels.len())
            .find(|&i| {
                crate::a11y::name(labels[i])
                    .to_lowercase()
                    .starts_with(&self.prefix)
            })
    }
}

/// Finds the next item that starts with the text typed this frame, and
/// returns its index.
///
/// It collects this frame's text events (ignoring whitespace-only text and
/// anything typed with the command key held) and adds them to a [`Typeahead`]
/// buffer kept per `id`, using the time egui reports for the frame and
/// `keyboard.typeahead_timeout` from the tokens (0.5 s by default). Matching is
/// by case-insensitive prefix, from `current`. Returns `None` when nothing was
/// typed, `current` is out of range, no label matches, or an input method is
/// composing text.
///
/// ```
/// # egui::__run_test_ctx(|ctx| {
/// let labels = ["Apple", "Banana", "Cherry"];
/// let found = tokito_ui::keyboard::typeahead(ctx, egui::Id::unique("fruit"), &labels, 0);
/// assert_eq!(found, None); // no text was typed in this frame
/// # });
/// ```
pub fn typeahead(ctx: &Context, id: Id, labels: &[&str], current: usize) -> Option<usize> {
    let (now, typed) = ctx.input(|i| {
        (
            i.time,
            i.events
                .iter()
                .filter_map(|e| match e {
                    egui::Event::Text(s) if !i.modifiers.command && !s.trim().is_empty() => {
                        Some(s.to_lowercase())
                    }
                    _ => None,
                })
                .collect::<String>(),
        )
    });
    if typed.is_empty() || current >= labels.len() || composing(ctx) {
        return None;
    }
    let key = id.with("typeahead");
    let mut buffer = ctx.data_mut(|d| d.get_temp::<Typeahead>(key).unwrap_or_default());
    buffer.push(ctx, &typed, now);
    let found = buffer.match_next(labels, current);
    ctx.data_mut(|d| d.insert_temp(key, buffer));
    found
}

/// Moves real keyboard focus between the widgets of a composite control, such
/// as a tab strip or a toolbar, and keeps exactly one of them in the Tab order.
///
/// Call [`update`](Self::update) each frame, before drawing the items, with
/// every item's widget id, accessible name and enabled state. Only enabled
/// items take part. When one of them has focus, the keys of [`Roving`] (arrows
/// for the [`Axis`], Home, End, Page Up, Page Down) and typeahead on the
/// names choose the next item, and focus moves to it. Every other item is
/// removed from the Tab order, so Tab enters the control on one item and
/// leaves it from there. That item is the one just focused, else the one that
/// has focus, else `selected` if it is enabled, else the first enabled item.
///
/// A caller can select on movement or wait for an explicit activation with
/// Enter or Space.
///
/// ```
/// use tokito_ui::keyboard::{Axis, RovingFocus};
/// # egui::__run_test_ctx(|ctx| {
/// let (a, b, c) = (egui::Id::unique("a"), egui::Id::unique("b"), egui::Id::unique("c"));
/// // (widget id, accessible name, enabled): "Beta" is skipped.
/// let items = [(a, "Alpha", true), (b, "Beta", false), (c, "Gamma", true)];
/// let selected = 0;
/// let roving = RovingFocus::new(egui::Id::unique("tabs"), Axis::Horizontal);
/// // Some(index into `items`) when focus moved; None here, as no item has focus.
/// assert_eq!(roving.update(ctx, &items, selected), None);
/// # });
/// ```
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct RovingFocus {
    id: Id,
    axis: Axis,
    wrap: bool,
}

impl RovingFocus {
    /// Starts a handler for `axis`. `id` keeps the typeahead buffer apart from
    /// other controls, so use one stable id per control. It wraps at the ends.
    pub fn new(id: Id, axis: Axis) -> Self {
        Self {
            id,
            axis,
            wrap: true,
        }
    }
    /// Sets whether an arrow key past either end wraps to the other end
    /// (true, the default) or stays on the last enabled item (false).
    pub fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }

    /// Returns the index of the one item that is a Tab stop in this pass, or `None` when no item is
    /// enabled. It is the item that has focus, else `selected`, else the first enabled item.
    ///
    /// Call it before the items are drawn and give every other item a sense without
    /// [`egui::Sense::FOCUSABLE`]. egui hands focus to the next focusable widget the moment it is
    /// created, so a widget cannot be taken out of Tab order after it has been drawn.
    pub fn tab_stop(ctx: &Context, items: &[(Id, &str, bool)], selected: usize) -> Option<usize> {
        let focused = ctx.memory(|m| m.focused());
        items
            .iter()
            .position(|item| item.2 && Some(item.0) == focused)
            .or_else(|| items.get(selected).filter(|item| item.2).map(|_| selected))
            .or_else(|| items.iter().position(|item| item.2))
    }

    /// Moves focus for this frame's keys and returns the index in `items` of
    /// the item that received focus, or `None` when none was pressed or no
    /// enabled item has focus. `items` is an ordered slice of (widget id,
    /// accessible name, enabled). `selected` is the index of the current
    /// selection, which stays the tab stop while focus is elsewhere.
    pub fn update(
        &self,
        ctx: &Context,
        items: &[(Id, &str, bool)],
        selected: usize,
    ) -> Option<usize> {
        let enabled: Vec<_> = items
            .iter()
            .enumerate()
            .filter_map(|(i, item)| item.2.then_some(i))
            .collect();
        let focused = ctx.memory(|m| m.focused());
        let current = enabled.iter().position(|&i| Some(items[i].0) == focused);
        let next = current.and_then(|pos| {
            let labels: Vec<_> = enabled.iter().map(|&i| items[i].1).collect();
            Roving::new(self.axis)
                .wrap(self.wrap)
                .navigate_labels(ctx, self.id, &labels, pos)
                .map(|i| enabled[i])
        });
        let active = next
            .or_else(|| current.map(|i| enabled[i]))
            .or_else(|| enabled.contains(&selected).then_some(selected))
            .or_else(|| enabled.first().copied());
        ctx.memory_mut(|m| {
            if let Some(i) = next {
                m.request_focus(items[i].0);
            }
            for (i, item) in items.iter().enumerate() {
                if Some(i) != active {
                    m.ignore_focus(item.0);
                }
            }
        });
        next
    }
}

/// Returns whether the focused text editor owns Enter for IME composition.
///
/// Call it in each pass before processing submit or navigation shortcuts, and
/// skip them while it is true. It is true while a preedit is on screen and
/// for the frame that commits it, even if the platform sends Enter with the
/// final text. It resets when focus changes, the window loses focus or the
/// input method turns off. [`Roving::navigate`] and [`typeahead`] already
/// check it.
///
/// ```
/// # egui::__run_test_ctx(|ctx| {
/// assert!(!tokito_ui::keyboard::composing(ctx));
/// # });
/// ```
pub fn composing(ctx: &Context) -> bool {
    #[derive(Clone, Default)]
    struct Composition {
        owner: Option<Id>,
        frame: Option<u64>,
        guarded: bool,
    }
    let key = Id::unique(("tokito_ui.ime", ctx.viewport_id()));
    let frame = ctx.cumulative_frame_nr();
    let focus = ctx.memory(|m| m.focused());
    let mut state = ctx
        .data(|data| data.get_temp::<Composition>(key))
        .unwrap_or_default();
    if state.frame == Some(frame) {
        return state.guarded;
    }
    state.frame = Some(frame);
    if state.owner != focus {
        state.owner = None;
    }
    state.guarded = state.owner.is_some();
    ctx.input(|i| {
        for event in &i.raw.events {
            #[allow(deprecated)]
            match event {
                egui::Event::Ime(egui::ImeEvent::Preedit { text, .. }) => {
                    state.owner = if text.is_empty() { None } else { focus };
                    state.guarded |= !text.is_empty();
                }
                egui::Event::Ime(egui::ImeEvent::Commit(_)) => {
                    state.owner = None;
                    state.guarded = true;
                }
                egui::Event::WindowFocused(false) | egui::Event::Ime(egui::ImeEvent::Disabled) => {
                    state.owner = None;
                }
                _ => {}
            }
        }
    });
    let guarded = state.guarded;
    ctx.data_mut(|data| data.insert_temp(key, state));
    guarded
}

/// Keep candidate confirmation inside the input method.
pub(crate) fn guard_enter<'a>(ctx: &Context, edit: egui::TextEdit<'a>) -> egui::TextEdit<'a> {
    if composing(ctx) {
        edit.return_key(None)
    } else {
        edit
    }
}
