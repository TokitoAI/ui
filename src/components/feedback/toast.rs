use crate::components::*;
use crate::icons;
use crate::tokens::Tokens;
use crate::{a11y, focus, keyboard, theme};
use egui::{vec2, Align, Color32, Layout, RichText, Stroke, Ui};
use egui::{Align2, Id, Key, KeyboardShortcut, Modifiers, Response, Role, Vec2};
use std::time::{Duration, Instant};

/// Visual + semantic kind of a [`Toast`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum ToastKind {
    #[default]
    Info,
    Success,
    Warning,
    Error,
}

impl ToastKind {
    /// Leading Phosphor glyph painted beside the message.
    fn icon(self) -> &'static str {
        match self {
            ToastKind::Info => icons::ph::INFO,
            ToastKind::Success => icons::ph::CHECK_CIRCLE,
            ToastKind::Warning => icons::ph::WARNING,
            ToastKind::Error => icons::ph::WARNING_CIRCLE,
        }
    }

    /// The kind's accent colour (icon, border).
    fn accent(self, t: &Tokens) -> Color32 {
        match self {
            ToastKind::Info => t.colors.primary,
            ToastKind::Success => t.colors.success,
            ToastKind::Warning => t.colors.warning,
            ToastKind::Error => t.colors.destructive,
        }
    }

    /// Whether a toast of this kind persists until manually dismissed.
    /// Errors and warnings are actionable, so they stick; transient
    /// info/success toasts auto-expire after [`ToastStack::DEFAULT_TTL`].
    fn sticky(self) -> bool {
        matches!(self, ToastKind::Error | ToastKind::Warning)
    }
}

/// One notification message.
#[derive(Debug, Clone)]
pub struct Toast {
    /// Stable identity, used to dismiss a specific toast.
    id: u64,
    /// Optional dedupe key. A keyed toast replaces any existing toast with
    /// the same key instead of stacking a duplicate — for live status that
    /// updates in place (e.g. an ERC summary) rather than discrete events.
    key: Option<String>,
    /// What the user sees.
    pub message: String,
    /// Visual + semantic class.
    pub kind: ToastKind,
    /// When this toast auto-expires. `None` means it sticks until the user
    /// dismisses it with the ✕ button (errors and warnings).
    until: Option<std::time::Instant>,
    /// An optional one-click action: a button label plus an opaque tag the
    /// caller chose. `toast_overlay` doesn't interpret the tag — it just
    /// reports it back (see [`ToastActionClick`]) so the holder can carry
    /// whatever it needs to undo/follow up (e.g. `"bom_undo_boards:<id>:4"`).
    action: Option<(String, String)>,
    /// How [`toast_overlay`] lays it out.
    style: ToastStyle,
    /// For a keyed toast: how long its key stays quiet after the toast goes
    /// away (dismissed or cleared) — see
    /// [`ToastStack::set_keyed_with_cooldown`]. `Duration::ZERO` for none.
    cooldown: Duration,
    extra: Details,
}
#[derive(Clone, Debug, Default)]
struct Details {
    description: String,
    cancel: Option<(String, String)>,
    tone: Option<ToastTone>,
    announce: Option<Announce>,
    persistent_only: bool,
    pending: bool,
}

/// How [`toast_overlay`] lays a toast out.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
enum ToastStyle {
    /// A 300 px card: kind icon, the wrapped message and a ✕, then the
    /// action button (if any) on its own row.
    #[default]
    Card,
    /// One compact row (~38 px): a small kind icon, the message on a single
    /// line (ellipsised past a max width) and the action button inline on
    /// the right — [`ToastStack::push_action_line`].
    Line,
}

/// Reported by [`toast_overlay`] when a toast's action button is clicked
/// this frame — see [`ToastStack::push_with_action`].
#[derive(Debug, Clone)]
pub struct ToastActionClick {
    pub toast_id: u64,
    pub action_tag: String,
}

/// A queue of [`Toast`]s, drained by [`toast_overlay`].
///
/// Holders own this struct in their app state and call `push` from anywhere
/// in the update loop; once per frame they hand it to [`toast_overlay`] to
/// paint. Expired entries are pruned automatically; sticky entries stay until
/// dismissed.
#[derive(Debug, Default, Clone)]
pub struct ToastStack {
    lifetimes: Option<(Duration, Duration)>,
    items: Vec<Toast>,
    next_id: u64,
    /// Keys that may not re-show yet, with the instant they may again. Fed
    /// when a keyed toast with a cooldown goes away; bounded by
    /// [`ToastStack::MAX_RETAINED`].
    paused: Option<Instant>,
    clock: Option<Instant>,
    focused: Option<u64>,
    controls: Vec<(Id, u64)>,
    quiet: std::collections::HashMap<String, std::time::Instant>,
}

impl ToastStack {
    /// Default visible time per non-sticky toast — currently 4 seconds.
    pub const DEFAULT_TTL: std::time::Duration = crate::tokens::Feedback::TOAST_DURATION;

    /// Visible time for a non-sticky toast carrying an action button
    /// ([`Self::push_with_action`]) — long enough to read the message and
    /// reach the button (an "Undo" gone in 4 s is barely an undo).
    pub const ACTION_TTL: std::time::Duration = crate::tokens::Feedback::ACTION_TOAST_DURATION;

    /// Newest toasts rendered at once; older live ones queue behind them.
    pub const MAX_VISIBLE: usize = 5;

    /// Hard cap on retained toasts, visible or not. `push`/`set_keyed` evict
    /// down to this once it's exceeded, so a recurring non-keyed
    /// `push_error`/`push_warning` (sticky, never auto-expiring) can't grow
    /// `items` without bound over a long-running session. The currently
    /// *visible* window (the newest [`Self::MAX_VISIBLE`] toasts, including
    /// sticky errors) is never evicted — only older, already-invisible
    /// entries are dropped, oldest/already-expired first.
    pub const MAX_RETAINED: usize = 100;

    /// Apply custom toast lifetimes to subsequently created or refreshed entries.
    pub fn set_durations(&mut self, t: &Tokens) {
        self.lifetimes = Some((t.feedback.toast_duration, t.feedback.action_toast_duration));
    }

    fn action_ttl(&self) -> Duration {
        self.lifetimes.map_or(Self::ACTION_TTL, |d| d.1)
    }

    fn alloc_id(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id = self.next_id.wrapping_add(1);
        id
    }

    fn expiry(&self, kind: ToastKind) -> Option<std::time::Instant> {
        if kind.sticky() {
            None
        } else {
            Some(self.now() + self.lifetimes.map_or(Self::DEFAULT_TTL, |d| d.0))
        }
    }

    /// Push a new toast. Sticky kinds (error/warning) persist until dismissed;
    /// others auto-expire after [`Self::DEFAULT_TTL`].
    pub fn push(&mut self, message: impl Into<String>, kind: ToastKind) {
        let id = self.alloc_id();
        self.items.push(Toast {
            id,
            key: None,
            message: message.into(),
            kind,
            until: self.expiry(kind),
            action: None,
            style: ToastStyle::Card,
            extra: Details::default(),
            cooldown: Duration::ZERO,
        });
        self.enforce_capacity();
    }

    /// Push a toast with a one-click action button (e.g. "Undo"). The
    /// `action_tag` is returned verbatim by `toast_overlay` through
    /// [`ToastActionClick`] when the button is clicked, so the caller can
    /// carry whatever state it needs to act on it — `toast_overlay` never
    /// interprets it. The action button dismisses the toast when clicked.
    /// A non-sticky action toast lives [`Self::ACTION_TTL`].
    /// Returns the new toast's id.
    pub fn push_with_action(
        &mut self,
        message: impl Into<String>,
        kind: ToastKind,
        action_label: impl Into<String>,
        action_tag: impl Into<String>,
    ) -> u64 {
        let id = self.alloc_id();
        self.items.push(Toast {
            id,
            key: None,
            message: message.into(),
            kind,
            until: (!kind.sticky()).then(|| self.now() + self.action_ttl()),
            action: Some((action_label.into(), action_tag.into())),
            style: ToastStyle::Card,
            extra: Details::default(),
            cooldown: Duration::ZERO,
        });
        self.enforce_capacity();
        id
    }

    /// Push a **compact, keyed** action toast: one ~38 px row — a small
    /// kind icon, `message` on a single line (ellipsised if long) and the
    /// action button inline on the right; no title row, no ✕. For a quick
    /// "did X · Undo" confirmation that shouldn't cover half the window.
    ///
    /// If a live toast with `key` is already showing, it is **replaced in
    /// place** — new message, kind, label and tag, and its timer reset to
    /// the full [`Self::ACTION_TTL`] — instead of stacking another. To carry
    /// state across replacements (an undo that should restore the value
    /// from before the *first* change), read the showing toast's tag with
    /// [`Self::live_action_tag`] before pushing. The tag is reported back
    /// through [`ToastActionClick`] exactly as for
    /// [`Self::push_with_action`], and the button dismisses the toast.
    /// Returns the toast's id (unchanged on a replace).
    pub fn push_action_line(
        &mut self,
        key: impl Into<String>,
        message: impl Into<String>,
        kind: ToastKind,
        action_label: impl Into<String>,
        action_tag: impl Into<String>,
    ) -> u64 {
        let key = key.into();
        let until = (!kind.sticky()).then(|| self.now() + self.action_ttl());
        let action = Some((action_label.into(), action_tag.into()));
        let message = message.into();
        if let Some(existing) = self
            .items
            .iter_mut()
            .find(|t| t.key.as_deref() == Some(key.as_str()))
        {
            existing.extra = Details::default();
            existing.message = message;
            existing.kind = kind;
            existing.until = until;
            existing.action = action;
            existing.style = ToastStyle::Line;
            return existing.id;
        }
        let id = self.alloc_id();
        self.items.push(Toast {
            id,
            key: Some(key),
            message,
            kind,
            until,
            action,
            style: ToastStyle::Line,
            extra: Details::default(),
            cooldown: Duration::ZERO,
        });
        self.enforce_capacity();
        id
    }

    /// The action tag of the toast with `key`, if one is still showing —
    /// `None` once it expired, was dismissed, or its action was clicked.
    /// Lets a caller of [`Self::push_action_line`] merge a new event into
    /// the payload of the run already on screen.
    pub fn live_action_tag(&self, key: &str) -> Option<&str> {
        let now = self.now();
        self.items
            .iter()
            .filter(|t| t.until.is_none_or(|u| u > now))
            .find(|t| t.key.as_deref() == Some(key))
            .and_then(|t| t.action.as_ref())
            .map(|(_, tag)| tag.as_str())
    }

    /// Upsert a **keyed** toast: if one with `key` already exists its message
    /// and kind are updated in place; otherwise a new one is inserted. Use for
    /// live status that changes over time rather than discrete events, so it
    /// never stacks duplicates. Keyed toasts are always sticky.
    pub fn set_keyed(
        &mut self,
        key: impl Into<String>,
        message: impl Into<String>,
        kind: ToastKind,
    ) {
        self.set_keyed_with_cooldown(key, message, kind, Duration::ZERO);
    }

    /// [`Self::set_keyed`] with a **cooldown**: once the keyed toast goes
    /// away (the user dismissed it, it was cleared), the same `key` is
    /// ignored for `cooldown`, so a failure that recurs every few seconds
    /// can't re-show the toast the user just closed. While the toast is
    /// still showing, a re-push updates it in place and never stacks.
    ///
    /// Returns `true` if the toast is retained afterwards, `false` if the
    /// push was suppressed by the cooldown. A zero `cooldown` never
    /// suppresses.
    pub fn set_keyed_with_cooldown(
        &mut self,
        key: impl Into<String>,
        message: impl Into<String>,
        kind: ToastKind,
        cooldown: Duration,
    ) -> bool {
        let key = key.into();
        let message = message.into();
        if let Some(existing) = self
            .items
            .iter_mut()
            .find(|t| t.key.as_deref() == Some(&key))
        {
            existing.extra = Details::default();
            existing.message = message;
            existing.kind = kind;
            existing.until = None;
            existing.action = None;
            existing.style = ToastStyle::Card;
            existing.cooldown = cooldown;
            return true;
        }
        let now = self.wall();
        if self.quiet.get(&key).is_some_and(|&until| until > now) {
            return false;
        }
        self.quiet.remove(&key);
        let id = self.alloc_id();
        self.items.push(Toast {
            id,
            key: Some(key),
            message,
            kind,
            until: None,
            action: None,
            style: ToastStyle::Card,
            extra: Details::default(),
            cooldown,
        });
        self.enforce_capacity();
        true
    }

    /// Remove the keyed toast with `key`, if present. No-op otherwise. The
    /// key's cooldown (if it had one) starts now, so clearing on recovery
    /// also silences a failure that comes straight back.
    pub fn clear_keyed(&mut self, key: &str) {
        self.retire(|t| t.key.as_deref() == Some(key));
    }

    /// Push an [`ToastKind::Info`] toast.
    pub fn push_info(&mut self, message: impl Into<String>) {
        self.push(message, ToastKind::Info);
    }

    /// Push a [`ToastKind::Success`] toast.
    pub fn push_success(&mut self, message: impl Into<String>) {
        self.push(message, ToastKind::Success);
    }

    /// Push a [`ToastKind::Warning`] toast.
    pub fn push_warning(&mut self, message: impl Into<String>) {
        self.push(message, ToastKind::Warning);
    }

    /// Push a [`ToastKind::Error`] toast.
    pub fn push_error(&mut self, message: impl Into<String>) {
        self.push(message, ToastKind::Error);
    }

    /// True when there are no live toasts.
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// How many toasts are retained (showing or queued behind the visible
    /// window). A timed toast past its expiry still counts until the next
    /// [`toast_overlay`] frame prunes it. For tests: "the status code
    /// raised no toast" is `stack.count() == 0`.
    pub fn count(&self) -> usize {
        self.items.len()
    }

    /// How many retained toasts have a key starting with `prefix` — e.g.
    /// `count_for_prefix("sync:")` for a test asserting that sync code
    /// raised none.
    pub fn count_for_prefix(&self, prefix: &str) -> usize {
        self.items
            .iter()
            .filter(|t| t.key.as_deref().is_some_and(|k| k.starts_with(prefix)))
            .count()
    }

    fn retire(&mut self, gone: impl Fn(&Toast) -> bool) {
        let now = self.wall();
        let quiet = &mut self.quiet;
        self.items.retain(|t| {
            if !gone(t) {
                return true;
            }
            if let (Some(key), false) = (&t.key, t.cooldown.is_zero()) {
                quiet.insert(key.clone(), now + t.cooldown);
            }
            false
        });
        if self.quiet.len() > Self::MAX_RETAINED {
            self.quiet.retain(|_, until| *until > now);
            while self.quiet.len() > Self::MAX_RETAINED {
                let Some(soonest) = self
                    .quiet
                    .iter()
                    .min_by_key(|(_, until)| **until)
                    .map(|(k, _)| k.clone())
                else {
                    break;
                };
                self.quiet.remove(&soonest);
            }
        }
    }

    /// Bound `items` to [`Self::MAX_RETAINED`] after an insert.
    ///
    /// `items` is oldest-first (pushes append), and [`toast_overlay`] renders
    /// the newest [`Self::MAX_VISIBLE`] — that tail is the "currently
    /// visible" window and is never touched here, so a live sticky error on
    /// screen can never be evicted out from under the user. Already-expired
    /// entries are dropped first (mirrors [`Self::prune`], since `push` can
    /// run several times between overlay frames); if that alone isn't enough,
    /// the oldest remaining invisible entries are dropped next, regardless of
    /// kind — an off-screen sticky error the user will never scroll back to
    /// is retained no better than a duplicate one further down the queue.
    fn enforce_capacity(&mut self) {
        if self.items.len() <= Self::MAX_RETAINED {
            return;
        }
        let now = self.now();
        self.items.retain(|t| t.until.is_none_or(|u| u > now));

        let visible = Self::MAX_VISIBLE.min(self.items.len());
        while self.items.len() > Self::MAX_RETAINED {
            let evictable = self.items.len() - visible;
            if evictable == 0 {
                // Nothing left outside the visible window to evict — the cap
                // is smaller than MAX_VISIBLE (misconfiguration); stop rather
                // than evict something on screen.
                break;
            }
            let pos = usize::from(self.focused == Some(self.items[0].id));
            self.items.remove(pos);
        }
    }
}

/// Paint live toasts anchored to the bottom-right of the egui screen.
///
/// This compatibility entry point leaves Alt+T to the host and lets timers
/// run while the window is unfocused. Use [`toaster`] with [`Toaster::new`]
/// to opt into its focus shortcut and pause on window blur.
///
/// Call once per frame. The stack is mutated in place: expired (non-sticky)
/// toasts are pruned, toasts the user dismisses via the ✕ button are removed,
/// and egui is asked to repaint while a timed toast is still live so its
/// auto-dismissal happens on time. Each toast shows a kind icon, the message
/// (there is no "Error"/"Warning" header: the message is the title) and a
/// dismiss button.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// # use tokito_ui::{components::*, icons::ph};
/// let t = tokito_ui::theme::tokens(ui.ctx());
/// let mut stack=ToastStack::default();
/// stack.push_success("Uploaded");
/// let _=toast_overlay(ui.ctx(),&t,&mut stack);
/// # });
/// ```
pub fn toast_overlay(
    ctx: &egui::Context,
    t: &Tokens,
    stack: &mut ToastStack,
) -> Vec<ToastActionClick> {
    let mut opts = Toaster::new("Notifications").pause_on_blur(false);
    opts.legacy = true;
    toaster(ctx, t, "tokito_ui_toasts", stack, opts).actions
}

#[cfg(feature = "testing")]
#[doc(hidden)]
impl ToastStack {
    pub fn entries(&self) -> &[Toast] {
        &self.items
    }
    pub fn set_expiry(&mut self, index: usize, until: Option<std::time::Instant>) {
        self.items[index].until = until;
    }
    pub fn set_clock(&mut self, now: Instant) {
        self.clock = Some(now);
    }
    pub fn cooldowns(&mut self) -> &mut std::collections::HashMap<String, std::time::Instant> {
        &mut self.quiet
    }
}
#[cfg(feature = "testing")]
#[doc(hidden)]
impl Toast {
    pub fn id(&self) -> u64 {
        self.id
    }
    pub fn until(&self) -> Option<std::time::Instant> {
        self.until
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ToastTone {
    Default,
    Info,
    Success,
    Warning,
    Error,
    Loading,
}
impl ToastTone {
    fn kind(self) -> ToastKind {
        match self {
            Self::Warning => ToastKind::Warning,
            Self::Error => ToastKind::Error,
            Self::Success => ToastKind::Success,
            _ => ToastKind::Info,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ToastPosition {
    TopLeft,
    TopCenter,
    TopRight,
    BottomLeft,
    BottomCenter,
    BottomRight,
}
impl ToastPosition {
    fn anchor(self) -> Align2 {
        match self {
            Self::TopLeft => Align2::LEFT_TOP,
            Self::TopCenter => Align2::CENTER_TOP,
            Self::TopRight => Align2::RIGHT_TOP,
            Self::BottomLeft => Align2::LEFT_BOTTOM,
            Self::BottomCenter => Align2::CENTER_BOTTOM,
            Self::BottomRight => Align2::RIGHT_BOTTOM,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ToastLifetime {
    Automatic,
    Persistent,
    Timed(Duration),
}
#[must_use]
#[non_exhaustive]
pub struct ToastOptions {
    message: String,
    description: String,
    tone: ToastTone,
    action: Option<(String, String)>,
    cancel: Option<(String, String)>,
    lifetime: ToastLifetime,
    compact: bool,
    dismissible: bool,
    announce: Option<Announce>,
}
impl ToastOptions {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            description: String::new(),
            tone: ToastTone::Default,
            action: None,
            cancel: None,
            lifetime: ToastLifetime::Automatic,
            compact: false,
            dismissible: true,
            announce: None,
        }
    }
    pub fn description(mut self, text: impl Into<String>) -> Self {
        self.description = text.into();
        self
    }
    pub fn tone(mut self, tone: ToastTone) -> Self {
        self.tone = tone;
        self
    }
    pub fn action(mut self, label: impl Into<String>, tag: impl Into<String>) -> Self {
        self.action = Some((label.into(), tag.into()));
        self
    }
    pub fn cancel(mut self, label: impl Into<String>, tag: impl Into<String>) -> Self {
        self.cancel = Some((label.into(), tag.into()));
        self
    }
    pub fn lifetime(mut self, lifetime: ToastLifetime) -> Self {
        self.lifetime = lifetime;
        self
    }
    pub fn compact(mut self, b: bool) -> Self {
        self.compact = b;
        self
    }
    pub fn dismissible(mut self, b: bool) -> Self {
        self.dismissible = b;
        self
    }
    pub fn announce(mut self, a: Announce) -> Self {
        self.announce = Some(a);
        self
    }
}
#[must_use]
#[non_exhaustive]
pub struct Toaster<'a> {
    name: &'a str,
    position: ToastPosition,
    rich_colors: bool,
    expand: bool,
    close_button: bool,
    offset: Option<Vec2>,
    pause_on_blur: bool,
    hotkey: KeyboardShortcut,
    legacy: bool,
}
impl<'a> Toaster<'a> {
    pub fn new(name: &'a str) -> Self {
        Self {
            name,
            position: ToastPosition::BottomRight,
            rich_colors: false,
            expand: true,
            close_button: true,
            offset: None,
            pause_on_blur: true,
            hotkey: KeyboardShortcut::new(Modifiers::ALT, Key::T),
            legacy: false,
        }
    }
    pub fn position(mut self, p: ToastPosition) -> Self {
        self.position = p;
        self
    }
    pub fn rich_colors(mut self, b: bool) -> Self {
        self.rich_colors = b;
        self
    }
    pub fn expand(mut self, b: bool) -> Self {
        self.expand = b;
        self
    }
    pub fn close_button(mut self, b: bool) -> Self {
        self.close_button = b;
        self
    }
    /// Insets from the chosen physical screen edges.
    pub fn offset(mut self, v: Vec2) -> Self {
        self.offset = Some(v);
        self
    }
    pub fn pause_on_blur(mut self, b: bool) -> Self {
        self.pause_on_blur = b;
        self
    }
    pub fn hotkey(mut self, key: KeyboardShortcut) -> Self {
        self.hotkey = key;
        self
    }
}
#[must_use]
#[derive(Default)]
pub struct ToasterResponse {
    pub response: Option<Response>,
    pub actions: Vec<ToastActionClick>,
    pub cancelled: Vec<ToastActionClick>,
    pub dismissed: Vec<u64>,
    pub expired: Vec<u64>,
}

impl ToastStack {
    fn wall(&self) -> Instant {
        self.clock.unwrap_or_else(Instant::now)
    }
    fn now(&self) -> Instant {
        self.paused.unwrap_or_else(|| self.wall())
    }
    fn pause(&mut self, paused: bool) {
        let now = self.wall();
        if paused {
            self.paused.get_or_insert(now);
        } else if let Some(start) = self.paused.take() {
            let delta = now.saturating_duration_since(start);
            for item in &mut self.items {
                item.until = item.until.and_then(|u| u.checked_add(delta));
            }
        }
    }
    pub fn enqueue(&mut self, opts: ToastOptions) -> u64 {
        let id = self.alloc_id();
        let kind = opts.tone.kind();
        let until = match opts.lifetime {
            ToastLifetime::Persistent => None,
            ToastLifetime::Timed(d) => self.now().checked_add(d),
            ToastLifetime::Automatic if opts.tone == ToastTone::Loading || kind.sticky() => None,
            ToastLifetime::Automatic if opts.action.is_some() || opts.cancel.is_some() => {
                self.now().checked_add(self.action_ttl())
            }
            ToastLifetime::Automatic => self.expiry(kind),
        };
        let extra = Details {
            description: opts.description,
            cancel: opts.cancel,
            tone: Some(opts.tone),
            announce: opts.announce,
            persistent_only: !opts.dismissible,
            pending: false,
        };
        self.items.push(Toast {
            id,
            key: None,
            message: opts.message,
            kind,
            until,
            action: opts.action,
            style: if opts.compact {
                ToastStyle::Line
            } else {
                ToastStyle::Card
            },
            cooldown: Duration::ZERO,
            extra,
        });
        self.enforce_capacity();
        id
    }
    /// Explicitly start a new pending operation even if the key was previously dismissed.
    pub fn promise(&mut self, key: impl Into<String>, pending: impl Into<String>) -> u64 {
        self.start(key.into(), pending.into(), Duration::ZERO)
    }
    pub fn promise_with_cooldown(
        &mut self,
        key: impl Into<String>,
        pending: impl Into<String>,
        cooldown: Duration,
    ) -> Option<u64> {
        let key = key.into();
        if self.quiet.get(&key).is_some_and(|end| *end > self.wall()) {
            return None;
        }
        Some(self.start(key, pending.into(), cooldown))
    }
    fn start(&mut self, key: String, message: String, cooldown: Duration) -> u64 {
        self.quiet.remove(&key);
        let id = self.alloc_id();
        let index = self
            .items
            .iter()
            .position(|item| item.key.as_ref() == Some(&key));
        let item = Toast {
            id,
            key: Some(key),
            message,
            kind: ToastKind::Info,
            until: None,
            action: None,
            style: ToastStyle::Card,
            cooldown,
            extra: Details {
                tone: Some(ToastTone::Loading),
                pending: true,
                ..Details::default()
            },
        };
        if let Some(i) = index {
            self.items[i] = item;
        } else {
            self.items.push(item);
            self.enforce_capacity();
        }
        id
    }
    /// A completion is accepted once, only by its still-pending operation.
    pub fn resolve(&mut self, id: u64, outcome: Result<String, String>) -> bool {
        let (kind, message) = match outcome {
            Ok(msg) => (ToastKind::Success, msg),
            Err(msg) => (ToastKind::Error, msg),
        };
        let until = self.expiry(kind);
        let Some(item) = self
            .items
            .iter_mut()
            .find(|item| item.id == id && item.extra.pending)
        else {
            return false;
        };
        item.kind = kind;
        item.message = message;
        item.until = until;
        item.extra = Details::default();
        true
    }
    pub fn dismiss(&mut self, id: u64) -> bool {
        let before = self.items.len();
        self.retire(|item| item.id == id);
        self.items.len() != before
    }
}
impl Toast {
    fn dismissible(&self) -> bool {
        !self.extra.persistent_only || self.until.is_none()
    }
    fn speak(&self, ctx: &egui::Context, id: Id) {
        self.extra
            .announce
            .unwrap_or(if self.kind == ToastKind::Error {
                Announce::Assertive
            } else {
                Announce::Polite
            })
            .speak(
                ctx,
                id,
                format!("{} {}", self.message, self.extra.description).trim_end(),
            );
    }
}
fn button(
    ui: &mut Ui,
    t: &Tokens,
    toast: &Toast,
    action: &(String, String),
    controls: &mut Vec<(Id, u64)>,
    events: &mut Vec<ToastActionClick>,
) {
    let r = Button::new(&action.0)
        .variant(ActionVariant::Secondary)
        .height(t.feedback.toast_button_height)
        .tab_stop(focus::notice_tab_stop(ui))
        .show(ui, t);
    controls.push((r.id, toast.id));
    if r.clicked() {
        events.push(ToastActionClick {
            toast_id: toast.id,
            action_tag: action.1.clone(),
        });
    }
}
fn card(
    ui: &mut Ui,
    t: &Tokens,
    toast: &Toast,
    opts: &Toaster<'_>,
    controls: &mut Vec<(Id, u64)>,
    out: &mut ToasterResponse,
) -> Response {
    let compact = toast.style == ToastStyle::Line;
    let loading = toast.extra.tone == Some(ToastTone::Loading);
    let neutral = toast.extra.tone == Some(ToastTone::Default);
    let accent = if neutral {
        t.colors.muted_foreground
    } else {
        toast.kind.accent(t)
    };
    let rich = match toast.kind {
        ToastKind::Info => t.colors.info_soft,
        ToastKind::Success => t.colors.success_soft,
        ToastKind::Warning => t.colors.warning_soft,
        ToastKind::Error => t.colors.destructive_soft,
    };
    let close = toast.dismissible()
        && (toast.until.is_none() || opts.close_button && !(opts.legacy && compact));
    let padding = if compact {
        t.spacing.s1
    } else {
        t.spacing.s2_5
    };
    let available = (ui.ctx().content_rect().width() - t.spacing.s8 * 2.).max(t.sizes.target_size);
    let width = available.min(t.feedback.toast_width);
    let icon = if compact {
        t.spacing.s3_5
    } else {
        t.typography.lead
    };
    let icon_space = if neutral { 0. } else { icon + t.spacing.s2 };
    let close_space = if close {
        t.sizes.target_size + t.spacing.s2
    } else {
        0.
    };
    let action_space = toast.action.as_ref().map_or(0., |(label, _)| {
        let galley = button_galley(ui, t, ButtonKind::Secondary, None, label);
        label_text_button_width(t, None, &galley) + t.spacing.s2
    });
    let inline_text_width =
        (available - icon_space - close_space - action_space).min(t.feedback.toast_text_width);
    let inline = compact
        && toast.extra.description.is_empty()
        && toast.extra.cancel.is_none()
        && inline_text_width >= t.sizes.control_lg;
    let frame = egui::Frame::popup(ui.style())
        .fill(if opts.rich_colors && !neutral {
            t.colors.card.blend(rich)
        } else {
            t.colors.card
        })
        .stroke(Stroke::new(
            t.sizes.stroke,
            if compact {
                accent.gamma_multiply(t.opacity.toast_border)
            } else {
                accent
            },
        ))
        .corner_radius(t.radius.rounding_md())
        .inner_margin(egui::Margin::symmetric(t.spacing.s3 as i8, padding as i8));
    let shown = frame.show(ui, |ui| {
        if !inline {
            ui.set_width(width);
        }
        let message_w = (width - icon_space - close_space).max(t.sizes.target_size);
        let inline_width = icon_space + close_space + action_space + inline_text_width;
        ui.allocate_ui_with_layout(
            vec2(
                if inline { inline_width } else { width },
                t.feedback.toast_button_height,
            ),
            theme::horizontal(ui.ctx(), if inline { Align::Center } else { Align::Min }),
            |ui| {
                ui.spacing_mut().item_spacing.x = t.spacing.s2;
                if loading {
                    spinner(ui, t, icon);
                } else if !neutral {
                    ui.label(
                        RichText::new(toast.kind.icon())
                            .color(accent)
                            .font(icons::font(icon)),
                    );
                }
                if inline {
                    let message = elided(
                        ui,
                        &toast.message,
                        egui::FontId::proportional(t.typography.label),
                        t.colors.foreground,
                        inline_text_width,
                    );
                    let label = ui.add(egui::Label::new(message).selectable(false));
                    let _ = Tooltip::new(toast.message.as_str()).show(&label, t);
                    if let Some(action) = &toast.action {
                        button(ui, t, toast, action, controls, &mut out.actions);
                    }
                } else {
                    let align = if theme::is_rtl(ui.ctx()) {
                        Align::Max
                    } else {
                        Align::Min
                    };
                    ui.allocate_ui_with_layout(
                        vec2(message_w, 0.),
                        Layout::top_down(align),
                        |ui| {
                            ui.set_width(message_w);
                            ui.add(
                                egui::Label::new(
                                    RichText::new(&toast.message).color(t.colors.foreground),
                                )
                                .wrap(),
                            );
                            if !toast.extra.description.is_empty() {
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(&toast.extra.description)
                                            .color(t.colors.muted_foreground),
                                    )
                                    .wrap(),
                                );
                            }
                        },
                    );
                }
                if close {
                    let side = t.sizes.target_size;
                    let r = Button::icon(icons::ph::X)
                        .frame(ButtonFrame::OnHover)
                        .height(side)
                        .ink(t.colors.muted_foreground)
                        .glyph_size(side * 0.5)
                        .tab_stop(focus::notice_tab_stop(ui))
                        .show(ui, t);
                    a11y::button(&r, "Dismiss notification");
                    controls.push((r.id, toast.id));
                    if Tooltip::new("Dismiss notification").show(&r, t).clicked() {
                        out.dismissed.push(toast.id);
                    }
                }
            },
        );
        if !inline && (toast.action.is_some() || toast.extra.cancel.is_some()) {
            ui.allocate_ui_with_layout(
                vec2(width, t.feedback.toast_button_height),
                theme::horizontal(ui.ctx(), Align::Center).with_main_wrap(true),
                |ui| {
                    if let Some(action) = &toast.action {
                        button(ui, t, toast, action, controls, &mut out.actions);
                    }
                    if let Some(cancel) = &toast.extra.cancel {
                        button(ui, t, toast, cancel, controls, &mut out.cancelled);
                    }
                },
            );
        }
    });
    let r = shown.response;
    crate::components::overlays::engine::notice_card(ui.ctx(), ui.layer_id(), r.rect);
    a11y::describe(&r, Role::Group, &toast.message);
    if loading {
        a11y::busy(&r);
    }
    if toast.dismissible() {
        let swipe = r.id.with("swipe");
        let (pressed, released, pos) = ui.input(|i| {
            (
                i.pointer.primary_pressed(),
                i.pointer.primary_released(),
                i.pointer.latest_pos(),
            )
        });
        if pressed {
            if let Some(pos) = pos.filter(|p| r.rect.contains(*p)) {
                ui.data_mut(|d| d.insert_temp(swipe, pos));
            }
        }
        if released {
            let start = ui.data_mut(|d| d.remove_temp::<egui::Pos2>(swipe));
            if start.zip(pos).is_some_and(|(a, b)| {
                (a.x - b.x).abs() > r.rect.width() / 3. && (a.x - b.x).abs() > (a.y - b.y).abs()
            }) {
                out.dismissed.push(toast.id);
            }
        }
    }
    r
}
/// Paint a stack in a bounded overlay. Hover, keyboard focus and window blur
/// pause expiration until all reasons clear.
///
/// The hotkey ([`Toaster::hotkey`], Alt+T by default) goes to notifications:
/// the toasts first, then each [`status_overlay`] card. Pressed again while
/// focus is in one of them, it moves to the next, wrapping after the last.
/// Inside one, Tab and Shift+Tab move between its own buttons, with or
/// without a modal open. Past either end, on Escape, or when it closes,
/// focus goes back to where it was before the hotkey. Draw a toaster
/// wherever status cards are shown, even with no toasts, so they keep a
/// keyboard path.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// # use tokito_ui::components::*;
/// let t=tokito_ui::theme::tokens(ui.ctx());
/// let mut stack=ToastStack::default();
/// let operation=stack.promise("save","Saving…");
/// assert!(stack.resolve(operation,Ok("Saved".into())));
/// let _=toaster(ui.ctx(),&t,"updates",&mut stack,Toaster::new("Updates"));
/// # });
/// ```
pub fn toaster(
    ctx: &egui::Context,
    t: &Tokens,
    id: impl std::hash::Hash + std::fmt::Debug,
    stack: &mut ToastStack,
    opts: Toaster<'_>,
) -> ToasterResponse {
    let id = Id::unique(id);
    let mut out = ToasterResponse::default();
    let hot = !opts.legacy
        && !keyboard::composing(ctx)
        && super::regions::any(ctx)
        && ctx.input_mut(|i| i.consume_shortcut(&opts.hotkey));
    let focused = ctx.memory(|m| m.focused());
    let inside = stack
        .controls
        .iter()
        .find(|(k, _)| Some(*k) == focused)
        .map(|(_, i)| *i);
    if hot {
        super::regions::go(ctx);
    }
    let hover = ctx
        .memory(|m| m.area_rect(id))
        .is_some_and(|rect| ctx.input(|i| i.pointer.hover_pos().is_some_and(|p| rect.contains(p))));
    let blur = opts.pause_on_blur && !ctx.input(|i| i.focused);
    let escape = keyboard::take_escape(ctx, id);
    if escape {
        if let Some(key) = stack.focused.filter(|key| {
            stack
                .items
                .iter()
                .any(|item| item.id == *key && item.dismissible())
        }) {
            out.dismissed.push(key);
        }
    }
    stack.pause(hover || inside.is_some() || blur || hot);
    let now = stack.now();
    out.expired = stack
        .items
        .iter()
        .filter(|item| item.until.is_some_and(|u| u <= now))
        .map(|item| item.id)
        .collect();
    stack.retire(|item| item.until.is_some_and(|u| u <= now));
    if stack.paused.is_none() {
        if let Some(next) = stack.items.iter().filter_map(|item| item.until).min() {
            ctx.request_repaint_after(next.saturating_duration_since(now));
        }
    }
    if stack.items.is_empty() {
        if inside.is_some() {
            super::regions::give_back(ctx);
        }
        stack.controls.clear();
        stack.focused = None;
        return out;
    }
    super::regions::tab(ctx, id);
    let mut controls = Vec::new();
    let anchor = opts.position.anchor();
    let inset = opts.offset.unwrap_or_else(|| Vec2::splat(t.spacing.s4));
    let offset = vec2(
        match anchor.x() {
            Align::Min => inset.x,
            Align::Center => 0.,
            Align::Max => -inset.x,
        },
        if anchor.y() == Align::Min {
            inset.y
        } else {
            -inset.y
        },
    );
    let limit = if opts.expand || hover || inside.is_some() || hot {
        ToastStack::MAX_VISIBLE
    } else {
        1
    };
    let mut visible = stack.items.iter().rev().take(limit).collect::<Vec<_>>();
    if let Some(item) = stack.items.iter().find(|item| Some(item.id) == inside) {
        if !visible.iter().any(|i| i.id == item.id) {
            visible.pop();
            visible.push(item);
        }
    }
    if !opts.legacy && anchor.y() == Align::Max {
        visible.reverse();
    }
    // Keep one stable live node per retained message. A hover or collapse
    // changes the cards, never the lifetime or order of their announcements.
    for item in &stack.items {
        item.speak(ctx, id.with(("live", item.id)));
    }
    let area = egui::Area::new(id)
        .anchor(anchor, offset)
        .order(crate::tokens::Layers::NOTICE)
        .movable(false)
        .sense(egui::Sense::hover())
        .show(ctx, |ui| {
            a11y::group(ui, id.with("region"), Role::Region, opts.name, |ui| {
                ui.spacing_mut().item_spacing.y = t.spacing.s2;
                for toast in visible {
                    ui.push_id(toast.id, |ui| {
                        card(ui, t, toast, &opts, &mut controls, &mut out);
                    });
                }
            });
        });
    out.response = Some(area.response);
    stack.controls = controls;
    for key in out
        .dismissed
        .iter()
        .copied()
        .chain(out.actions.iter().chain(&out.cancelled).map(|a| a.toast_id))
    {
        stack.dismiss(key);
    }
    stack
        .controls
        .retain(|(_, key)| stack.items.iter().any(|item| item.id == *key));
    let lost = inside.is_some_and(|key| !stack.items.iter().any(|item| item.id == key));
    if escape || lost {
        if let Some((target, _)) = stack
            .controls
            .first()
            .filter(|_| !escape || !out.dismissed.is_empty())
        {
            ctx.memory_mut(|m| m.request_focus(*target));
        } else {
            super::regions::give_back(ctx);
        }
    }
    super::regions::register(
        ctx,
        id,
        super::regions::Kind::Toasts,
        stack.controls.iter().map(|(c, _)| *c).collect(),
    );
    let focused = ctx.memory(|m| m.focused());
    stack.focused = stack
        .controls
        .iter()
        .find(|(key, _)| Some(*key) == focused)
        .map(|(_, item)| *item);
    if stack.focused.is_some() {
        keyboard::claim_escape(ctx, id);
    }
    out
}
