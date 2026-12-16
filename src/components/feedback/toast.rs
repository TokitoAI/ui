use crate::components::*;
use crate::icons;
use crate::tokens::Tokens;
use egui::{vec2, Align, Color32, Layout, RichText, Stroke, TextStyle, Ui};
use std::time::Duration;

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
            Some(std::time::Instant::now() + self.lifetimes.map_or(Self::DEFAULT_TTL, |d| d.0))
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
            until: (!kind.sticky()).then(|| std::time::Instant::now() + self.action_ttl()),
            action: Some((action_label.into(), action_tag.into())),
            style: ToastStyle::Card,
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
        let until = (!kind.sticky()).then(|| std::time::Instant::now() + self.action_ttl());
        let action = Some((action_label.into(), action_tag.into()));
        let message = message.into();
        if let Some(existing) = self
            .items
            .iter_mut()
            .find(|t| t.key.as_deref() == Some(key.as_str()))
        {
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
        let now = std::time::Instant::now();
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
            existing.message = message;
            existing.kind = kind;
            existing.until = None;
            existing.action = None;
            existing.style = ToastStyle::Card;
            existing.cooldown = cooldown;
            return true;
        }
        let now = std::time::Instant::now();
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

    fn prune(&mut self) {
        let now = std::time::Instant::now();
        self.retire(|t| t.until.is_some_and(|u| u <= now));
    }

    /// Remove every toast matching `gone`, starting the cooldown of each
    /// keyed one that has a cooldown. The path for every removal the user or
    /// the caller causes (dismiss, clear, expiry); capacity eviction of
    /// off-screen entries deliberately records no quiet period.
    fn retire(&mut self, gone: impl Fn(&Toast) -> bool) {
        let now = std::time::Instant::now();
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
        let now = std::time::Instant::now();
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
            self.items.remove(0);
        }
    }
}

/// Paint live toasts anchored to the bottom-right of the egui screen.
///
/// Call once per frame. The stack is mutated in place: expired (non-sticky)
/// toasts are pruned, toasts the user dismisses via the ✕ button are removed,
/// and egui is asked to repaint while a timed toast is still live so its
/// auto-dismissal happens on time. Each toast shows a kind icon, the message
/// (there is no "Error"/"Warning" header: the message is the title) and a
/// dismiss button.
pub fn toast_overlay(
    ctx: &egui::Context,
    t: &Tokens,
    stack: &mut ToastStack,
) -> Vec<ToastActionClick> {
    stack.prune();
    let region = egui::Id::unique("tokito_ui.toast");
    if let Some(toast) = stack.items.last() {
        let live = if matches!(toast.kind, ToastKind::Error) {
            egui::accesskit::Live::Assertive
        } else {
            egui::accesskit::Live::Polite
        };
        crate::a11y::announce(ctx, region, live, &toast.message);
    } else {
        crate::a11y::announce(ctx, region, egui::accesskit::Live::Polite, "");
    }
    if stack.is_empty() {
        return Vec::new();
    }

    // Keep repainting only while a *timed* toast is live, so it vanishes on
    // time even when nothing else moves; all-sticky stacks need no ticking.
    if let Some(deadline) = stack.items.iter().filter_map(|toast| toast.until).min() {
        ctx.request_repaint_after(deadline.saturating_duration_since(std::time::Instant::now()));
    }

    let mut dismiss: Option<u64> = None;
    let mut acted = Vec::new();
    egui::Area::new(egui::Id::unique("tokito_ui_toasts"))
        .anchor(egui::Align2::RIGHT_BOTTOM, [-t.spacing.s4, -t.spacing.s4])
        .show(ctx, |ui| {
            // (A right-aligned layout here would claim the Area's whole
            // max width; the Area sizes itself to the widest toast.)
            ui.vertical(|ui| {
                // Newest-first: most-recent push appears on top.
                for (i, toast) in stack
                    .items
                    .iter()
                    .rev()
                    .take(ToastStack::MAX_VISIBLE)
                    .enumerate()
                {
                    // Gaps only *between* toasts, so the Area hugs the
                    // bottom one.
                    if i > 0 {
                        ui.add_space(t.spacing.s2);
                    }
                    let accent = toast.kind.accent(t);
                    if toast.style == ToastStyle::Line {
                        if let Some(tag) =
                            toast_line(ui, t, toast, accent, t.feedback.toast_button_height)
                        {
                            acted.push(ToastActionClick {
                                toast_id: toast.id,
                                action_tag: tag,
                            });
                            dismiss = Some(toast.id);
                        }
                        continue;
                    }
                    egui::Frame::popup(ui.style())
                        .fill(t.colors.card)
                        .stroke(Stroke::new(t.sizes.stroke, accent))
                        .corner_radius(t.radius.rounding_md())
                        .inner_margin(egui::Margin::symmetric(
                            (t.spacing.s3) as i8,
                            (t.spacing.s2_5) as i8,
                        ))
                        .show(ui, |ui| {
                            ui.set_width(t.feedback.toast_width);
                            // The message is the title: icon · message · ✕ on
                            // one row (the message wraps in the space between).
                            let icon_w = t.typography.lead;
                            let close_w = t.spacing.s4_5;
                            let message_w =
                                t.feedback.toast_width - icon_w - close_w - t.spacing.s2 * 2.0;
                            ui.horizontal_top(|ui| {
                                ui.spacing_mut().item_spacing.x = 0.0;
                                ui.label(
                                    RichText::new(toast.kind.icon())
                                        .color(accent)
                                        .font(icons::font(icon_w)),
                                );
                                ui.add_space(t.spacing.s2);
                                ui.allocate_ui_with_layout(
                                    vec2(message_w, 0.0),
                                    Layout::top_down(Align::Min),
                                    |ui| {
                                        // Keep the slot full width so the ✕ stays flush right.
                                        ui.set_min_width(message_w);
                                        ui.add(
                                            egui::Label::new(
                                                RichText::new(&toast.message)
                                                    .color(t.colors.foreground),
                                            )
                                            .wrap(),
                                        );
                                    },
                                );
                                ui.add_space(t.spacing.s2);
                                if icon_button(
                                    ui,
                                    t,
                                    icons::ph::X,
                                    close_w,
                                    t.colors.muted_foreground,
                                )
                                .clicked()
                                {
                                    dismiss = Some(toast.id);
                                }
                            });
                            if let Some((label, tag)) = &toast.action {
                                ui.add_space(t.spacing.s1);
                                // A row of exactly the button's height. A bare
                                // `with_layout` here claimed the Area's whole
                                // available height and centred the button in
                                // it, and since the Area is anchored
                                // bottom-right its size fed back into its own
                                // position — the toast grew every frame.
                                ui.allocate_ui_with_layout(
                                    vec2(ui.available_width(), t.feedback.toast_button_height),
                                    Layout::right_to_left(Align::Center),
                                    |ui| {
                                        if text_button(
                                            ui,
                                            t,
                                            ButtonKind::Secondary,
                                            label,
                                            t.feedback.toast_button_height,
                                        )
                                        .clicked()
                                        {
                                            acted.push(ToastActionClick {
                                                toast_id: toast.id,
                                                action_tag: tag.clone(),
                                            });
                                            dismiss = Some(toast.id);
                                        }
                                    },
                                );
                            }
                        });
                }
            });
        });

    if let Some(id) = dismiss {
        stack.retire(|toast| toast.id == id);
    }
    acted
}

/// One [`ToastStyle::Line`] toast: icon · single-line message · action
/// button, in a compact frame sized to its content. Returns the action tag
/// when the button was clicked this frame.
fn toast_line(
    ui: &mut Ui,
    t: &Tokens,
    toast: &Toast,
    accent: Color32,
    button_h: f32,
) -> Option<String> {
    let mut clicked = None;
    egui::Frame::popup(ui.style())
        .fill(t.colors.card)
        .stroke(Stroke::new(
            t.sizes.stroke,
            accent.gamma_multiply(t.opacity.toast_border),
        ))
        .corner_radius(t.radius.rounding_md())
        .inner_margin(egui::Margin::symmetric(
            t.spacing.s2_5 as i8,
            (t.spacing.s1 + t.sizes.stroke) as i8,
        ))
        .show(ui, |ui| {
            // A row of exactly the button's height — see the card's action
            // row in `toast_overlay` for why the height must be fixed.
            let message = elided(
                ui,
                &toast.message,
                egui::FontId::proportional(t.typography.label),
                t.colors.foreground,
                t.feedback.toast_text_width,
            );
            let label = toast.action.as_ref().map(|(label, _)| label.as_str());
            let icon_w = t.spacing.s3_5;
            let button_w = label.map_or(0.0, |l| {
                ui.painter()
                    .layout_no_wrap(
                        l.to_owned(),
                        TextStyle::Button.resolve(ui.style()),
                        Color32::PLACEHOLDER,
                    )
                    .size()
                    .x
                    + t.spacing.s4 * 2.0
                    + t.spacing.s3
            });
            let w = icon_w + t.spacing.s2 + message.size().x + button_w;
            ui.allocate_ui_with_layout(
                vec2(w, button_h),
                Layout::left_to_right(Align::Center),
                |ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    ui.label(
                        RichText::new(toast.kind.icon())
                            .color(accent)
                            .font(icons::font(icon_w)),
                    );
                    ui.add_space(t.spacing.s2);
                    ui.add(egui::Label::new(message).selectable(false));
                    if let Some((label, tag)) = &toast.action {
                        ui.add_space(t.spacing.s3);
                        if text_button(ui, t, ButtonKind::Secondary, label, button_h).clicked() {
                            clicked = Some(tag.clone());
                        }
                    }
                },
            );
        });
    clicked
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
    pub fn dismiss(&mut self, id: u64) {
        self.retire(|entry| entry.id == id);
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
