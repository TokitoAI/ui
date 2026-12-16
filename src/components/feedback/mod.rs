use crate::components::*;
use crate::tokens::Tokens;
use crate::{icons, lerp_color};
use egui::{
    pos2, vec2, Align, Color32, Layout, Response, RichText, Sense, Stroke, TextStyle, Ui,
    UiBuilder, Vec2,
};
use std::{hash::Hash, time::Duration};

// ---------------------------------------------------------------------------
// banner & collapsing
// ---------------------------------------------------------------------------

/// Visual tone of a [`banner`] — picks its accent colour.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum BannerKind {
    /// Positive / ready state — the `success` colour.
    Success,
    /// Error / blocking state — the `danger` colour.
    Danger,
    /// Caution — the `warning` colour.
    Warning,
    /// Neutral information — a muted grey.
    Info,
    /// Brand emphasis — the mint `accent` (a healthy / best-choice state in
    /// a data table, e.g. plenty of stock).
    Accent,
}

/// Interaction result from [`status_card`] and [`status_overlay`].
#[must_use]
pub struct StatusOverlayResponse<R> {
    /// Value returned by the caller's content closure.
    pub inner: R,
    /// The user activated the optional header action.
    pub action_clicked: bool,
    /// The user dismissed the overlay with its close button.
    pub dismissed: bool,
}

/// A compact, dismissible status card that participates in its parent's
/// layout.
///
/// Use this for persistent workspace state that has a natural home in a side
/// rail or panel. Unlike [`status_overlay`], it never creates a foreground
/// layer, so it cannot cover adjacent controls. Domain content is supplied by
/// `add_contents`; the component owns the surface, header, optional action,
/// and close affordance.
pub fn status_card<R>(
    ui: &mut Ui,
    t: &Tokens,
    kind: BannerKind,
    glyph: &str,
    title: &str,
    action_label: Option<&str>,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> StatusOverlayResponse<R> {
    status_card_frame(ui, t, kind, glyph, title, action_label, false, add_contents)
}

/// A compact, dismissible floating status panel.
///
/// This is the shared primitive for contextual summaries that must sit above
/// a workspace without becoming an undismissable obstruction. Domain content
/// is supplied by `add_contents`; the component owns the surface, header,
/// optional action and close affordance. Consumers should remember dismissal
/// state and provide another discoverable route back to the same information.
pub fn status_overlay<R>(
    ctx: &egui::Context,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    anchor_offset: Vec2,
    width: f32,
    kind: BannerKind,
    glyph: &str,
    title: &str,
    action_label: Option<&str>,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> StatusOverlayResponse<R> {
    let mut inner = None;

    egui::Area::new(egui::Id::unique(id_source))
        .anchor(egui::Align2::RIGHT_TOP, anchor_offset)
        .order(crate::tokens::Layers::OVERLAY)
        .interactable(true)
        .show(ctx, |ui| {
            ui.set_width(width);
            inner = Some(status_card_frame(
                ui,
                t,
                kind,
                glyph,
                title,
                action_label,
                true,
                add_contents,
            ));
        });

    inner.expect("status overlay content is always rendered")
}

fn status_card_frame<R>(
    ui: &mut Ui,
    t: &Tokens,
    kind: BannerKind,
    glyph: &str,
    title: &str,
    action_label: Option<&str>,
    floating: bool,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> StatusOverlayResponse<R> {
    let accent = match kind {
        BannerKind::Success => t.success,
        BannerKind::Danger => t.danger,
        BannerKind::Warning => t.warning,
        BannerKind::Info => t.text_2,
        BannerKind::Accent => t.accent,
    };
    let mut dismissed = false;
    let mut action_clicked = false;
    let shadow = if floating {
        t.elevation.sm
    } else {
        egui::epaint::Shadow::NONE
    };
    let response = egui::Frame::new()
        .fill(t.card)
        .stroke(Stroke::new(t.stroke, t.border))
        .inner_margin(egui::Margin::symmetric(t.space_3 as i8, t.space_2_5 as i8))
        .corner_radius(t.rounding_md())
        .shadow(shadow)
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(icons::icon(glyph, t.typography.body, accent));
                ui.label(RichText::new(title).strong().color(t.text));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if icon_button(ui, t, icons::ph::X, t.space_5 - t.space_half, t.text_2)
                        .on_hover_text("Dismiss")
                        .clicked()
                    {
                        dismissed = true;
                    }
                    if let Some(label) = action_label {
                        action_clicked = text_button(
                            ui,
                            t,
                            ButtonKind::Secondary,
                            label,
                            t.space_5 - t.space_half,
                        )
                        .clicked();
                    }
                });
            });
            ui.add_space(t.space_1_5);
            add_contents(ui)
        });

    crate::a11y::describe(&response.response, egui::Role::Status, title);
    StatusOverlayResponse {
        inner: response.inner,
        action_clicked,
        dismissed,
    }
}

/// A full-width status callout: a leading icon, a bold `title`, and a wrapped
/// muted `body` line, on a tinted panel.
///
/// `kind` sets the accent colour; `glyph` is the leading [`icons::ph`] icon.
/// The banner sizes its height to the wrapped body text.
pub fn banner(
    ui: &mut Ui,
    t: &Tokens,
    kind: BannerKind,
    glyph: &str,
    title: &str,
    body: &str,
) -> Response {
    let accent = match kind {
        BannerKind::Success => t.success,
        BannerKind::Danger => t.danger,
        BannerKind::Warning => t.warning,
        BannerKind::Info => t.text_2,
        BannerKind::Accent => t.accent,
    };
    let pad = t.space_3;
    let icon_box = t.space_5 - t.space_half;
    let width = ui.available_width();
    let text_left = pad + icon_box + t.space_2_5;

    let title_galley = ui.painter().layout_no_wrap(
        title.to_owned(),
        TextStyle::Body.resolve(ui.style()),
        t.text,
    );
    let body_galley = ui.painter().layout(
        body.to_owned(),
        TextStyle::Small.resolve(ui.style()),
        t.text_2,
        (width - text_left - pad).max(t.space_7),
    );
    let title_h = title_galley.size().y;
    let content_h = title_h + (t.space_1 - t.stroke) + body_galley.size().y;
    let height = (content_h + pad * 2.0).max(icon_box + pad * 2.0);

    let (rect, response) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    ui.painter().rect_filled(
        rect,
        t.rounding_md(),
        accent.gamma_multiply(if t.dark { 0.16 } else { 0.10 }),
    );
    ui.painter().rect_stroke(
        rect.shrink(t.stroke * 0.5),
        t.rounding_md(),
        Stroke::new(t.stroke, accent.gamma_multiply(0.55)),
        egui::StrokeKind::Outside,
    );
    ui.painter().text(
        pos2(
            rect.left() + pad + icon_box / 2.0,
            rect.top() + pad + icon_box / 2.0,
        ),
        egui::Align2::CENTER_CENTER,
        glyph,
        icons::font(t.icon_button),
        accent,
    );
    crate::a11y::describe(&response, egui::Role::Group, &format!("{title}. {body}"));
    let tx = rect.left() + text_left;
    let ty = rect.top() + (height - content_h) / 2.0;
    ui.painter().galley(pos2(tx, ty), title_galley, t.text);
    ui.painter().galley(
        pos2(tx, ty + title_h + (t.space_1 - t.stroke)),
        body_galley,
        t.text_2,
    );
    response
}

// ---------------------------------------------------------------------------
// toast
// ---------------------------------------------------------------------------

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
            ToastKind::Info => t.accent,
            ToastKind::Success => t.success,
            ToastKind::Warning => t.warning,
            ToastKind::Error => t.danger,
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
    pub const DEFAULT_TTL: std::time::Duration = Tokens::TOAST_DURATION;

    /// Visible time for a non-sticky toast carrying an action button
    /// ([`Self::push_with_action`]) — long enough to read the message and
    /// reach the button (an "Undo" gone in 4 s is barely an undo).
    pub const ACTION_TTL: std::time::Duration = Tokens::ACTION_TOAST_DURATION;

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
        self.lifetimes = Some((t.toast_duration, t.action_toast_duration));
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
        .anchor(egui::Align2::RIGHT_BOTTOM, [-t.space_4, -t.space_4])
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
                        ui.add_space(t.space_2);
                    }
                    let accent = toast.kind.accent(t);
                    if toast.style == ToastStyle::Line {
                        if let Some(tag) = toast_line(ui, t, toast, accent, t.toast_button_height) {
                            acted.push(ToastActionClick {
                                toast_id: toast.id,
                                action_tag: tag,
                            });
                            dismiss = Some(toast.id);
                        }
                        continue;
                    }
                    egui::Frame::popup(ui.style())
                        .fill(t.card)
                        .stroke(Stroke::new(t.stroke, accent))
                        .corner_radius(t.rounding_md())
                        .inner_margin(egui::Margin::symmetric(
                            (t.space_3) as i8,
                            (t.space_2_5) as i8,
                        ))
                        .show(ui, |ui| {
                            ui.set_width(300.0);
                            // The message is the title: icon · message · ✕ on
                            // one row (the message wraps in the space between).
                            let icon_w = t.typography.lead;
                            let close_w = t.space_4_5;
                            let message_w = 300.0 - icon_w - close_w - t.space_2 * 2.0;
                            ui.horizontal_top(|ui| {
                                ui.spacing_mut().item_spacing.x = 0.0;
                                ui.label(
                                    RichText::new(toast.kind.icon())
                                        .color(accent)
                                        .font(icons::font(icon_w)),
                                );
                                ui.add_space(t.space_2);
                                ui.allocate_ui_with_layout(
                                    vec2(message_w, 0.0),
                                    Layout::top_down(Align::Min),
                                    |ui| {
                                        // Keep the slot full width so the ✕ stays flush right.
                                        ui.set_min_width(message_w);
                                        ui.add(
                                            egui::Label::new(
                                                RichText::new(&toast.message).color(t.text),
                                            )
                                            .wrap(),
                                        );
                                    },
                                );
                                ui.add_space(t.space_2);
                                if icon_button(ui, t, icons::ph::X, close_w, t.text_3).clicked() {
                                    dismiss = Some(toast.id);
                                }
                            });
                            if let Some((label, tag)) = &toast.action {
                                ui.add_space(t.space_1);
                                // A row of exactly the button's height. A bare
                                // `with_layout` here claimed the Area's whole
                                // available height and centred the button in
                                // it, and since the Area is anchored
                                // bottom-right its size fed back into its own
                                // position — the toast grew every frame.
                                ui.allocate_ui_with_layout(
                                    vec2(ui.available_width(), t.toast_button_height),
                                    Layout::right_to_left(Align::Center),
                                    |ui| {
                                        if text_button(
                                            ui,
                                            t,
                                            ButtonKind::Secondary,
                                            label,
                                            t.toast_button_height,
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
        .fill(t.card)
        .stroke(Stroke::new(t.stroke, accent.gamma_multiply(0.7)))
        .corner_radius(t.rounding_md())
        .inner_margin(egui::Margin::symmetric(
            t.space_2_5 as i8,
            (t.space_1 + t.stroke) as i8,
        ))
        .show(ui, |ui| {
            // A row of exactly the button's height — see the card's action
            // row in `toast_overlay` for why the height must be fixed.
            let message = elided(
                ui,
                &toast.message,
                egui::FontId::proportional(t.typography.label),
                t.text,
                t.toast_text_width,
            );
            let label = toast.action.as_ref().map(|(label, _)| label.as_str());
            let icon_w = t.space_3_5;
            let button_w = label.map_or(0.0, |l| {
                ui.painter()
                    .layout_no_wrap(
                        l.to_owned(),
                        TextStyle::Button.resolve(ui.style()),
                        Color32::PLACEHOLDER,
                    )
                    .size()
                    .x
                    + t.space_4 * 2.0
                    + t.space_3
            });
            let w = icon_w + t.space_2 + message.size().x + button_w;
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
                    ui.add_space(t.space_2);
                    ui.add(egui::Label::new(message).selectable(false));
                    if let Some((label, tag)) = &toast.action {
                        ui.add_space(t.space_3);
                        if text_button(ui, t, ButtonKind::Secondary, label, button_h).clicked() {
                            clicked = Some(tag.clone());
                        }
                    }
                },
            );
        });
    clicked
}

#[cfg(all(test, feature = "testing"))]
mod toast_stack_tests {
    use super::*;

    /// A keyed line toast pushed again while showing is replaced in place
    /// — same id, new text and tag, timer back to the full action TTL —
    /// rather than stacked; other keys still stack.
    #[test]
    fn a_keyed_action_line_replaces_in_place_and_resets_its_timer() {
        crate::testing::both(|| {
            let mut stack = ToastStack::default();
            let id = stack.push_action_line("k", "first", ToastKind::Info, "Undo", "t1");
            assert_eq!(stack.live_action_tag("k"), Some("t1"));
            // Age it to a second before expiry.
            let now = std::time::Instant::now();
            stack.items[0].until = Some(now + std::time::Duration::from_secs(1));
            let again = stack.push_action_line("k", "second", ToastKind::Info, "Undo", "t2");
            assert_eq!(again, id, "a replace keeps the toast's identity");
            assert_eq!(stack.items.len(), 1, "a keyed push stacked");
            assert_eq!(stack.items[0].message, "second");
            assert_eq!(stack.live_action_tag("k"), Some("t2"));
            let until = stack.items[0].until.expect("an info line toast is timed");
            assert!(
                until >= now + ToastStack::ACTION_TTL - std::time::Duration::from_millis(500),
                "the timer wasn't reset to the full TTL"
            );
            // A different key is a different toast.
            stack.push_action_line("other", "x", ToastKind::Info, "Undo", "t3");
            assert_eq!(stack.items.len(), 2);
            crate::testing::picture(
                "feedback/a_keyed_action_line_replaces_in_place_and_resets_its_timer",
                [480.0, 400.0],
                |ui, t| {
                    toast_overlay(ui.ctx(), t, &mut stack);
                    if stack.is_empty() {
                        ui.label("No notifications");
                    }
                },
            );
        });
    }

    /// An expired line toast's payload is gone even before the overlay
    /// prunes it, so the next change starts a fresh run.
    #[test]
    fn an_expired_action_line_has_no_live_tag() {
        crate::testing::both(|| {
            let mut stack = ToastStack::default();
            stack.push_action_line("k", "m", ToastKind::Info, "Undo", "t1");
            stack.items[0].until =
                Some(std::time::Instant::now() - std::time::Duration::from_millis(1));
            assert_eq!(stack.live_action_tag("k"), None);
            assert_eq!(stack.live_action_tag("missing"), None);
            crate::testing::picture(
                "feedback/an_expired_action_line_has_no_live_tag",
                [480.0, 400.0],
                |ui, t| {
                    toast_overlay(ui.ctx(), t, &mut stack);
                    if stack.is_empty() {
                        ui.label("No notifications");
                    }
                },
            );
        });
    }

    /// A recurring failure condition (e.g. repeated catalog-transport
    /// errors) hammering `push_error` for a long-running session must not
    /// grow `items` without bound — that was the whole bug (#26).
    #[test]
    fn push_error_is_bounded_under_hammering() {
        crate::testing::both(|| {
            let mut stack = ToastStack::default();
            for i in 0..10_000 {
                stack.push_error(format!("error {i}"));
            }
            assert!(
                stack.items.len() <= ToastStack::MAX_RETAINED,
                "items grew unbounded: {} entries after 10k pushes",
                stack.items.len()
            );
            crate::testing::picture(
                "feedback/push_error_is_bounded_under_hammering",
                [480.0, 400.0],
                |ui, t| {
                    toast_overlay(ui.ctx(), t, &mut stack);
                    if stack.is_empty() {
                        ui.label("No notifications");
                    }
                },
            );
        });
    }

    /// Same hammering, mixing in warnings (also sticky) and infos (timed) —
    /// the mix shouldn't change the bound.
    #[test]
    fn mixed_kinds_stay_bounded_under_hammering() {
        crate::testing::both(|| {
            let mut stack = ToastStack::default();
            for i in 0..10_000 {
                match i % 3 {
                    0 => stack.push_error(format!("error {i}")),
                    1 => stack.push_warning(format!("warning {i}")),
                    _ => stack.push_info(format!("info {i}")),
                }
            }
            assert!(stack.items.len() <= ToastStack::MAX_RETAINED);
            crate::testing::picture(
                "feedback/mixed_kinds_stay_bounded_under_hammering",
                [480.0, 400.0],
                |ui, t| {
                    toast_overlay(ui.ctx(), t, &mut stack);
                    if stack.is_empty() {
                        ui.label("No notifications");
                    }
                },
            );
        });
    }

    /// `toast_overlay` renders `items.iter().rev().take(MAX_VISIBLE)` — the
    /// newest `MAX_VISIBLE` toasts. Those must survive eviction even under
    /// heavy hammering, so a sticky error currently on screen never
    /// disappears out from under the user.
    #[test]
    fn newest_visible_stickies_survive_hammering() {
        crate::testing::both(|| {
            let mut stack = ToastStack::default();
            for i in 0..10_000u32 {
                stack.push_error(format!("error {i}"));
            }
            let visible: Vec<&str> = stack
                .items
                .iter()
                .rev()
                .take(ToastStack::MAX_VISIBLE)
                .map(|t| t.message.as_str())
                .collect();
            let expected: Vec<String> = (10_000 - ToastStack::MAX_VISIBLE as u32..10_000)
                .rev()
                .map(|i| format!("error {i}"))
                .collect();
            assert_eq!(visible, expected);
            crate::testing::picture(
                "feedback/newest_visible_stickies_survive_hammering",
                [480.0, 400.0],
                |ui, t| {
                    toast_overlay(ui.ctx(), t, &mut stack);
                    if stack.is_empty() {
                        ui.label("No notifications");
                    }
                },
            );
        });
    }

    /// Dismissing a toast (the ✕ button in `toast_overlay`, reproduced here
    /// via the same `retain(|t| t.id != id)` it uses) drops it immediately —
    /// it must not linger invisibly waiting for capacity eviction.
    #[test]
    fn dismissed_toast_is_removed_immediately() {
        crate::testing::both(|| {
            let mut stack = ToastStack::default();
            stack.push_error("first");
            stack.push_error("second");
            stack.push_error("third");
            assert_eq!(stack.items.len(), 3);

            let dismiss_id = stack.items[1].id;
            stack.items.retain(|t| t.id != dismiss_id);

            assert_eq!(stack.items.len(), 2);
            assert!(stack.items.iter().all(|t| t.id != dismiss_id));
            assert_eq!(stack.items[0].message, "first");
            assert_eq!(stack.items[1].message, "third");
            crate::testing::picture(
                "feedback/dismissed_toast_is_removed_immediately",
                [480.0, 400.0],
                |ui, t| {
                    toast_overlay(ui.ctx(), t, &mut stack);
                    if stack.is_empty() {
                        ui.label("No notifications");
                    }
                },
            );
        });
    }

    /// When eviction is forced, an already-expired (but not yet pruned)
    /// entry goes before any live one, even an older live one.
    #[test]
    fn capacity_eviction_prefers_expired_over_oldest_live() {
        crate::testing::both(|| {
            let mut stack = ToastStack::default();
            stack.push_info("stale");
            stack.items[0].until =
                Some(std::time::Instant::now() - std::time::Duration::from_secs(1));

            for i in 0..ToastStack::MAX_RETAINED {
                stack.push_error(format!("error {i}"));
            }

            assert!(stack.items.len() <= ToastStack::MAX_RETAINED);
            assert!(
                stack.items.iter().all(|t| t.kind == ToastKind::Error),
                "expired info toast should have been evicted before any live error"
            );
            crate::testing::picture(
                "feedback/capacity_eviction_prefers_expired_over_oldest_live",
                [480.0, 400.0],
                |ui, t| {
                    toast_overlay(ui.ctx(), t, &mut stack);
                    if stack.is_empty() {
                        ui.label("No notifications");
                    }
                },
            );
        });
    }

    /// `set_keyed` goes through the same capacity enforcement as `push`.
    #[test]
    fn set_keyed_is_bounded_under_hammering() {
        crate::testing::both(|| {
            let mut stack = ToastStack::default();
            for i in 0..10_000 {
                stack.set_keyed(format!("key-{i}"), format!("status {i}"), ToastKind::Error);
            }
            assert!(stack.items.len() <= ToastStack::MAX_RETAINED);
            crate::testing::picture(
                "feedback/set_keyed_is_bounded_under_hammering",
                [480.0, 400.0],
                |ui, t| {
                    toast_overlay(ui.ctx(), t, &mut stack);
                    if stack.is_empty() {
                        ui.label("No notifications");
                    }
                },
            );
        });
    }
}

#[cfg(all(test, feature = "testing"))]
mod toast_overlay_tests {
    use super::*;
    use egui_kittest::kittest::NodeT;
    use egui_kittest::{kittest::Queryable, Harness};

    struct ToastApp {
        stack: ToastStack,
        clicks: Vec<ToastActionClick>,
        rects: Vec<egui::Rect>,
    }

    impl eframe::App for ToastApp {
        fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
            let ctx = ui.ctx().clone();
            let tokens = crate::testing::test_tokens();
            crate::theme::apply(&ctx, &tokens);
            self.clicks
                .extend(toast_overlay(&ctx, &tokens, &mut self.stack));
            if let Some(r) = ctx.memory(|m| m.area_rect(egui::Id::unique("tokito_ui_toasts"))) {
                self.rects.push(r);
            }
        }
    }

    fn harness_with_action_toast() -> Harness<'static, ToastApp> {
        let mut stack = ToastStack::default();
        stack.push_with_action(
            "Boards set to 25 to reach this price break — every line was re-priced for \
             the whole design.",
            ToastKind::Info,
            "Undo · back to 10",
            "undo:10",
        );
        harness_with_stack(stack)
    }

    fn harness_with_stack(stack: ToastStack) -> Harness<'static, ToastApp> {
        crate::testing::case_builder()
            .with_size(vec2(1400.0, 900.0))
            .build_eframe(move |cc| {
                cc.egui_ctx.set_fonts(crate::testing::fonts());
                ToastApp {
                    stack,
                    clicks: Vec::new(),
                    rects: Vec::new(),
                }
            })
    }

    /// TokitoAI/tokito BOM check: the action row used a bare
    /// `right_to_left(Align::Center)` layout in the toast's vertical body,
    /// which claimed the whole available height and centred the button in
    /// it — a window-tall panel, its message clipped off the top, and an
    /// anchored Area whose size fed back into its own position each frame.
    /// An action toast must stay a compact card, fully on screen, and hold
    /// still.
    #[test]
    fn action_toast_is_compact_on_screen_and_stable() {
        crate::testing::both(|| {
            let mut harness = harness_with_action_toast();
            for _ in 0..6 {
                harness.step();
            }
            let rects = harness.state().rects.clone();
            let last = *rects.last().expect("toast area painted");
            assert!(
                last.height() < 200.0,
                "action toast is {} px tall — should be a compact card ({rects:?})",
                last.height()
            );
            assert!(
                last.width() < 400.0,
                "action toast is {} px wide",
                last.width()
            );
            let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(1400.0, 900.0));
            assert!(
                screen.contains_rect(last),
                "toast {last:?} leaves the screen"
            );
            for pair in rects[rects.len() - 3..].windows(2) {
                assert_eq!(pair[0], pair[1], "toast area moves between frames");
            }
            crate::testing::capture(
                &mut harness,
                "feedback/action_toast_is_compact_on_screen_and_stable",
            );
        });
    }

    /// Clicking the action button reports its tag exactly once and
    /// dismisses the toast.
    #[test]
    fn action_button_click_reports_its_tag_and_dismisses() {
        crate::testing::both(|| {
            let mut harness = harness_with_action_toast();
            for _ in 0..4 {
                harness.step();
            }
            crate::testing::capture(&mut harness, "feedback/action-toast");
            harness.get_by_label("Undo · back to 10").click();
            for _ in 0..3 {
                harness.step();
            }
            let clicks = &harness.state().clicks;
            assert_eq!(clicks.len(), 1, "expected one action click, got {clicks:?}");
            assert_eq!(clicks[0].action_tag, "undo:10");
            assert!(harness.state().stack.is_empty(), "toast not dismissed");
            crate::testing::capture(
                &mut harness,
                "feedback/action_button_click_reports_its_tag_and_dismisses",
            );
        });
    }

    /// Joel's live check: an "Undo" toast was a 120 px card (title row,
    /// two-line message, its own button row) and a second change stacked
    /// another. A line toast is one short row — message and button side by
    /// side — that holds still, and replacing it keeps it one toast.
    #[test]
    fn a_line_toast_is_one_short_row_and_a_keyed_push_never_stacks() {
        crate::testing::both(|| {
            let mut stack = ToastStack::default();
            stack.push_action_line(
                "boards",
                "Boards 10 → 25 · all lines repriced",
                ToastKind::Info,
                "Undo",
                "undo:10",
            );
            let mut harness = harness_with_stack(stack);
            harness.run_steps(6);
            let rects = harness.state().rects.clone();
            let last = *rects.last().expect("toast area painted");
            assert!(
                last.height() < 44.0,
                "line toast is {} px tall ({rects:?})",
                last.height()
            );
            assert!(
                last.width() < 460.0,
                "line toast is {} px wide",
                last.width()
            );
            let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(1400.0, 900.0));
            assert!(
                screen.contains_rect(last),
                "toast {last:?} leaves the screen"
            );
            for pair in rects[rects.len() - 3..].windows(2) {
                assert_eq!(pair[0], pair[1], "toast area moves between frames");
            }
            // Message and button share one row.
            let undo = harness.get_by_label("Undo").rect();
            let text = harness
                .get_all_by_label("Boards 10 → 25 · all lines repriced")
                .find(|n| n.accesskit_node().role() == egui::Role::Label)
                .expect("visible toast text")
                .rect();
            assert!(
                (undo.center().y - text.center().y).abs() < 2.0 && undo.left() > text.right(),
                "button {undo:?} isn't inline right of the message {text:?}"
            );

            crate::testing::capture(&mut harness, "feedback/undo-line-initial");
            // A second change while it shows replaces it: still one toast.
            harness.state_mut().stack.push_action_line(
                "boards",
                "Boards 10 → 50 · all lines repriced",
                ToastKind::Info,
                "Undo",
                "undo:10",
            );
            harness.run_steps(3);
            assert_eq!(harness.get_all_by_label("Undo").count(), 1);
            harness
                .get_all_by_label("Boards 10 → 50 · all lines repriced")
                .find(|n| n.accesskit_node().role() == egui::Role::Label)
                .expect("visible toast text");
            crate::testing::capture(&mut harness, "feedback/undo-line");
            harness.get_by_label("Undo").click();
            harness.run_steps(3);
            let clicks = &harness.state().clicks;
            assert_eq!(clicks.len(), 1);
            assert_eq!(clicks[0].action_tag, "undo:10");
            assert!(harness.state().stack.is_empty(), "Undo left the toast up");
            crate::testing::capture(
                &mut harness,
                "feedback/a_line_toast_is_one_short_row_and_a_keyed_push_never_stacks",
            );
        });
    }
}

// ---------------------------------------------------------------------------
// gate_overlay
// ---------------------------------------------------------------------------

/// A full-bleed gated / locked state: a heavy tinted scrim filling `ui`'s
/// current available rect, with a centred vertical stack — a rounded
/// brand-tile visual carrying a small corner badge glyph, a display-weight
/// heading, one muted subline, and a primary CTA with a leading icon.
///
/// egui has no real backdrop blur, so the scrim is approximated with a
/// high-opacity base fill plus a soft two-layer accent glow behind the
/// card for depth, rather than a translucent wash over live content —
/// give this its own `Ui` scoped to exactly the region that should read as
/// gated (e.g. a `CentralPanel` spanning a message list *and* its
/// composer), not a thin strip over just part of it.
///
/// Generalized on purpose: only the icon, heading, body copy, and button
/// icon/label are baked in here — what the button *does* is entirely the
/// caller's concern. Today's only consumer is the chat panel's Tokito
/// Cloud sign-in gate, but any future gated/empty chrome state (a locked
/// feature, an unconfigured integration, …) can reuse this unchanged.
///
/// Returns `true` on the frame the CTA is clicked.
#[allow(clippy::too_many_arguments)]
pub fn gate_overlay(
    ui: &mut Ui,
    t: &Tokens,
    badge_icon: &str,
    heading: &str,
    body: &str,
    button_icon: &str,
    button_label: &str,
) -> bool {
    let rect = ui.available_rect_before_wrap();
    // Claim the whole area as click-and-drag so nothing behind it is
    // clickable while gated — `Sense::hover()` alone does not intercept
    // clicks under egui 0.35's hit-testing (a hover-only rect never blocks
    // a click from reaching whatever egui would otherwise hit at that
    // position), so it would silently fail to actually gate the area.
    // Intercept the pointer without adding an empty tab stop before the action.
    let shield = ui.allocate_rect(rect, Sense::CLICK | Sense::DRAG);
    crate::a11y::describe(&shield, egui::Role::Region, heading);

    // Layer 1: a near-opaque base — the closest egui gets to a heavy
    // backdrop scrim without real blur support.
    let scrim = t.scrim;
    ui.painter().rect_filled(rect, 0.0, scrim);

    // Layer 2: a soft accent glow centred behind the card, for depth — not
    // a real blur, but a multi-step alpha ramp (several concentric fills,
    // each fainter and larger than the last) reads as a soft falloff
    // rather than the hard-edged concentric rings a single pair of flat
    // circles produced. Colour drifts from `accent` at the rim to
    // `accent_2` at the core so the glow itself carries the two-tone brand
    // gradient instead of a flat wash.
    let glow_r = (rect.width().min(rect.height()) * 0.42).max(120.0);
    const GLOW_STEPS: usize = 7;
    for step in 0..GLOW_STEPS {
        // `f` sweeps 0.0 (outermost, faintest) .. 1.0 (innermost, most
        // saturated) — painted in that order so each smaller, stronger
        // ring layers on top of the softer ones behind it.
        let f = step as f32 / (GLOW_STEPS - 1) as f32;
        let r = glow_r * (1.0 - f * 0.8);
        let colour = lerp_color(t.accent_soft, t.accent_2_soft, f);
        let step_colour = colour.gamma_multiply(0.3 + 0.7 * f);
        ui.painter().circle_filled(rect.center(), r, step_colour);
    }

    let mut clicked = false;
    ui.scope_builder(
        crate::a11y::parent(UiBuilder::new().max_rect(rect), shield.id),
        |ui| {
            ui.allocate_ui_with_layout(rect.size(), Layout::top_down(Align::Center), |ui| {
                ui.add_space((rect.height() * 0.5 - 150.0).max(rect.height() * 0.12));

                // Visual: the brand tile with a small lock badge overlapped at
                // its bottom-right corner (falls back to a plain rounded tile
                // if the caller ever needs a badge-less variant — not needed
                // today, so not parameterised yet).
                let tile_side = 72.0;
                let tile_resp = crate::brand::brand_tile(ui, tile_side);
                let badge_d = t.control_sm;
                let badge_c = tile_resp.rect.right_bottom() - Vec2::splat(badge_d * 0.32);
                // Separation ring so the badge reads as sitting *on* the tile
                // rather than merging into it.
                ui.painter()
                    .circle_filled(badge_c, badge_d * 0.5 + (t.space_1 - t.stroke), scrim);
                ui.painter().circle_filled(badge_c, badge_d * 0.5, t.accent);
                ui.painter().text(
                    badge_c,
                    egui::Align2::CENTER_CENTER,
                    badge_icon,
                    icons::font(badge_d * 0.56),
                    t.accent_ink,
                );

                ui.add_space(t.space_5);
                ui.label(
                    RichText::new(heading)
                        .text_style(TextStyle::Heading)
                        .strong()
                        .color(t.text),
                );
                ui.add_space(t.space_2);
                ui.label(RichText::new(body).size(t.typography.body).color(t.text_2));
                ui.add_space(t.space_5);
                if icon_text_button(
                    ui,
                    t,
                    ButtonKind::Primary,
                    button_icon,
                    button_label,
                    t.control_lg - t.space_half,
                )
                .clicked()
                {
                    clicked = true;
                }
            });
        },
    );
    clicked
}

/// The width [`banner_actions`] takes, from the buttons' own sizing.
fn banner_actions_width(ui: &Ui, t: &Tokens, actions: BannerActions<'_>) -> f32 {
    let spacing = ui.spacing().item_spacing.x;
    let mut widths = Vec::new();
    if actions.dismissible {
        widths.push(t.space_5);
    }
    if let Some((_, label)) = actions.primary {
        let galley = button_galley(ui, ButtonKind::Primary, None, label);
        widths.push(icon_text_button_width(
            t,
            None,
            &galley,
            t.banner_button_height,
        ));
    }
    if let Some(label) = actions.secondary {
        let galley = button_galley(ui, ButtonKind::Secondary, None, label);
        widths.push(label_text_button_width(t, None, &galley));
    }
    widths.iter().sum::<f32>() + spacing * widths.len().saturating_sub(1) as f32
}

/// An [`action_banner_with`]'s controls, laid out from the right edge: the
/// dismiss ✕, the primary action, then the secondary one.
fn banner_actions(ui: &mut Ui, t: &Tokens, actions: BannerActions<'_>) -> BannerResponse {
    let mut out = BannerResponse::default();
    let rtl = ui.layout().prefer_right_to_left();
    let mut controls: Vec<u8> = Vec::new();
    if actions.dismissible {
        controls.push(0);
    }
    if actions.primary.is_some() {
        controls.push(1);
    }
    if actions.secondary.is_some() {
        controls.push(2);
    }
    if !rtl {
        controls.reverse();
    }
    for control in controls {
        match control {
            0 => {
                let dismiss = icon_button(ui, t, icons::ph::X, t.space_5, t.text_2);
                dismiss.widget_info(|| crate::a11y::labeled(egui::Role::Button, true, "Dismiss"));
                out.dismissed = dismiss.on_hover_text("Dismiss").clicked();
            }
            1 => {
                if let Some((icon, label)) = actions.primary {
                    out.primary = icon_text_button(
                        ui,
                        t,
                        ButtonKind::Primary,
                        icon,
                        label,
                        t.banner_button_height,
                    )
                    .clicked();
                }
            }
            _ => {
                if let Some(label) = actions.secondary {
                    out.secondary =
                        text_button(ui, t, ButtonKind::Secondary, label, t.banner_button_height)
                            .clicked();
                }
            }
        }
    }
    out
}

#[cfg(all(test, feature = "testing"))]
mod action_banner_tests {
    use super::*;
    use egui::Rect;
    use egui_kittest::{kittest::Queryable, Harness};

    struct State {
        out: BannerResponse,
        banner: Rect,
        fonts: bool,
    }

    fn harness(width: f32, actions: BannerActions<'static>) -> Harness<'static, State> {
        crate::testing::case_builder()
            .with_size(vec2(width, 240.0))
            .build_ui_state(
                move |ui, state: &mut State| {
                    if !state.fonts {
                        // The fonts take effect next frame; draw nothing first.
                        state.fonts = true;
                        ui.ctx().set_fonts(crate::testing::fonts());
                        return;
                    }
                    let top = ui.cursor().top();
                    let out = action_banner_with(
                        ui,
                        &crate::testing::test_tokens(),
                        BannerKind::Warning,
                        icons::ph::WARNING,
                        "You've been signed out",
                        "Your work is saved on this computer. Sign in to keep saving to Tokito Cloud.",
                        actions,
                    );
                    state.banner = Rect::from_x_y_ranges(
                        ui.min_rect().x_range(),
                        top..=ui.min_rect().bottom(),
                    );
                    state.out.primary |= out.primary;
                    state.out.secondary |= out.secondary;
                    state.out.dismissed |= out.dismissed;
                },
                State {
                    out: BannerResponse::default(),
                    banner: Rect::NOTHING,
                    fonts: false,
                },
            )
    }

    const ALL: BannerActions<'static> = BannerActions {
        primary: Some((icons::ph::SIGN_IN, "Sign in")),
        secondary: Some("Later"),
        dismissible: true,
    };

    /// A narrow window wraps the body; every control stays inside the banner.
    #[test]
    fn a_narrow_banner_keeps_its_controls_inside() {
        crate::testing::both(|| {
            let mut h = harness(380.0, ALL);
            h.run();
            let banner = h.state().banner;
            for label in ["Sign in", "Later", "Dismiss"] {
                let rect = h.get_by_label(label).rect();
                assert!(
                    banner.contains_rect(rect),
                    "{label} at {rect:?} is outside the banner {banner:?}"
                );
            }
            let body = h.get_by_label_contains("Sign in to keep saving").rect();
            let sign_in = h.get_by_label("Sign in").rect();
            assert!(
                body.right() <= sign_in.left(),
                "the body runs under the buttons"
            );
            assert!(body.height() > 20.0, "the body did not wrap: {body:?}");
            crate::testing::capture(&mut h, "feedback/a_narrow_banner_keeps_its_controls_inside");
        });
    }

    #[test]
    fn each_control_reports_its_click() {
        crate::testing::both(|| {
            for (label, check) in [
                (
                    "Sign in",
                    (|o: &BannerResponse| o.primary) as fn(&BannerResponse) -> bool,
                ),
                ("Later", |o| o.secondary),
                ("Dismiss", |o| o.dismissed),
            ] {
                let mut h = harness(900.0, ALL);
                h.run();
                h.get_by_label(label).click();
                h.run();
                assert!(check(&h.state().out), "{label} click not reported");
                let others = [
                    h.state().out.primary,
                    h.state().out.secondary,
                    h.state().out.dismissed,
                ];
                assert_eq!(
                    others.iter().filter(|c| **c).count(),
                    1,
                    "{label}: {:?}",
                    h.state().out
                );
                crate::testing::capture(&mut h, &format!("feedback/banner-click-{label}"));
            }
        });
    }

    /// Given a tall area, the banner is as tall as its text, and its
    /// actions sit on the text's row, centred.
    #[test]
    fn a_banner_is_as_tall_as_its_text() {
        crate::testing::both(|| {
            let mut h = harness(900.0, ALL);
            h.run();
            let banner = h.state().banner;
            assert!(banner.height() < 80.0, "the banner grew to {banner:?}");
            let title = h.get_by_label("You've been signed out").rect();
            let body = h.get_by_label_contains("Sign in to keep saving").rect();
            let text_mid = (title.top() + body.bottom()) / 2.0;
            let sign_in = h.get_by_label("Sign in").rect();
            assert!(
                (sign_in.center().y - text_mid).abs() < 3.0,
                "Sign in at {sign_in:?}, text centred at {text_mid}"
            );
            crate::testing::capture(&mut h, "feedback/a_banner_is_as_tall_as_its_text");
        });
    }

    #[test]
    fn without_the_flag_there_is_no_dismiss() {
        crate::testing::both(|| {
            let mut h = harness(900.0, BannerActions::default());
            h.run();
            assert!(h.query_by_label("Dismiss").is_none());
            crate::testing::capture(&mut h, "feedback/without_the_flag_there_is_no_dismiss");
        });
    }
}

// ---------------------------------------------------------------------------
// data display: status badge, skeleton, spinner, number input, result row,
// action banner, empty panel
// ---------------------------------------------------------------------------

/// The accent colour a [`BannerKind`] maps to — shared by the tone-aware
/// data-display primitives below.
pub(crate) fn kind_accent(t: &Tokens, kind: BannerKind) -> Color32 {
    match kind {
        BannerKind::Success => t.success,
        BannerKind::Danger => t.danger,
        BannerKind::Warning => t.warning,
        BannerKind::Info => t.text_2,
        BannerKind::Accent => t.accent,
    }
}

/// A full-width, tone-tinted callout with an optional trailing action
/// button: leading icon, bold `title`, a muted `body`, and — when
/// `action` is `Some((icon, label))` — a primary [`icon_text_button`] on the
/// right. For one concise page-level state ("Sign in to see live prices")
/// that has a single fix; per-item states belong next to their item.
///
/// Returns `true` on the frame the action is clicked. [`action_banner_with`]
/// adds a secondary action and a dismiss button.
pub fn action_banner(
    ui: &mut Ui,
    t: &Tokens,
    kind: BannerKind,
    glyph: &str,
    title: &str,
    body: &str,
    action: Option<(&str, &str)>,
) -> bool {
    action_banner_with(
        ui,
        t,
        kind,
        glyph,
        title,
        body,
        BannerActions {
            primary: action,
            ..BannerActions::default()
        },
    )
    .primary
}

/// The trailing controls of an [`action_banner_with`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
#[must_use]
pub struct BannerActions<'a> {
    /// A primary [`icon_text_button`]: `(glyph, label)`.
    pub primary: Option<(&'a str, &'a str)>,
    /// A quieter [`text_button`] left of the primary one.
    pub secondary: Option<&'a str>,
    /// A trailing ✕ that dismisses the banner. The caller remembers the
    /// dismissal and stops drawing it.
    pub dismissible: bool,
}

/// What was clicked on an [`action_banner_with`] this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[must_use]
pub struct BannerResponse {
    pub primary: bool,
    pub secondary: bool,
    pub dismissed: bool,
}

/// [`action_banner`] with up to two actions and an optional dismiss ✕: a
/// page-level callout for a state that has a fix ("Sign in") and that the
/// person may put away once read.
///
/// The text wraps in what the actions leave (from the buttons' own sizing),
/// so a narrow window wraps the body instead of pushing the buttons
/// out of the banner, and the actions centre on the row the text made. The
/// banner is as tall as its text, whatever room it is given.
#[allow(clippy::too_many_arguments)]
pub fn action_banner_with(
    ui: &mut Ui,
    t: &Tokens,
    kind: BannerKind,
    glyph: &str,
    title: &str,
    body: &str,
    actions: BannerActions<'_>,
) -> BannerResponse {
    let accent = kind_accent(t, kind);
    let mut out = BannerResponse::default();
    egui::Frame::new()
        .fill(accent.gamma_multiply(if t.dark { 0.10 } else { 0.07 }))
        .stroke(Stroke::new(t.stroke, accent.gamma_multiply(0.45)))
        .corner_radius(t.rounding_md())
        .inner_margin(egui::Margin::symmetric(
            t.space_3_5 as i8,
            t.space_2_5 as i8,
        ))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            // How wide the actions are, so the text wraps before them.
            let actions_w = banner_actions_width(ui, t, actions);
            let has_actions = actions.primary.is_some() || actions.secondary.is_some();
            let gap = if has_actions || actions.dismissible {
                t.space_3
            } else {
                0.0
            };
            let spacing = ui.spacing().item_spacing.x;
            let text_w = (ui.available_width()
                - t.icon_button
                - t.space_1
                - spacing * 2.0
                - actions_w
                - gap)
                .max(80.0);
            // The row is as tall as the wrapped text or the buttons, and
            // everything centres in it.
            let title_job = RichText::new(title).strong().color(t.text);
            let body_job = RichText::new(body).size(t.typography.small).color(t.text_2);
            let wrapped = |text: RichText| {
                let galley = egui::WidgetText::from(text).into_galley(
                    ui,
                    Some(egui::TextWrapMode::Wrap),
                    text_w,
                    TextStyle::Body,
                );
                galley.size().y
            };
            let text_h = wrapped(title_job.clone())
                + if body.is_empty() {
                    0.0
                } else {
                    t.space_half + wrapped(body_job.clone())
                };
            let row_h = text_h.max(t.banner_button_height);
            ui.allocate_ui_with_layout(
                vec2(ui.available_width(), row_h),
                Layout::left_to_right(Align::Center),
                |ui| {
                    ui.label(icons::icon(glyph, t.icon_button, accent));
                    ui.add_space(t.space_1);
                    ui.allocate_ui_with_layout(
                        vec2(text_w, text_h),
                        Layout::top_down(Align::Min),
                        |ui| {
                            ui.set_max_width(text_w);
                            ui.spacing_mut().item_spacing.y = t.space_half;
                            ui.add(egui::Label::new(title_job).wrap_mode(egui::TextWrapMode::Wrap));
                            if !body.is_empty() {
                                ui.add(
                                    egui::Label::new(body_job).wrap_mode(egui::TextWrapMode::Wrap),
                                );
                            }
                        },
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        out = banner_actions(ui, t, actions);
                    });
                },
            );
        });
    out
}

#[cfg(all(test, feature = "testing"))]
mod keyed_toast_tests {
    use super::*;
    use egui_kittest::kittest::NodeT;
    use egui_kittest::kittest::Queryable;

    fn install_phosphor(ctx: &egui::Context) {
        ctx.set_fonts(crate::testing::fonts());
    }

    const COOLDOWN: Duration = Duration::from_secs(30);

    /// A re-push of a showing key updates it in place; it never stacks.
    #[test]
    fn a_showing_key_updates_in_place() {
        crate::testing::both(|| {
            let mut stack = ToastStack::default();
            assert!(stack.set_keyed_with_cooldown("sync:a", "one", ToastKind::Warning, COOLDOWN));
            assert!(stack.set_keyed_with_cooldown("sync:a", "two", ToastKind::Error, COOLDOWN));
            assert_eq!(stack.count(), 1);
            assert_eq!(stack.items[0].message, "two");
            assert_eq!(stack.items[0].kind, ToastKind::Error);
            crate::testing::picture(
                "feedback/a_showing_key_updates_in_place",
                [480.0, 400.0],
                |ui, t| {
                    toast_overlay(ui.ctx(), t, &mut stack);
                    if stack.is_empty() {
                        ui.label("No notifications");
                    }
                },
            );
        });
    }

    /// Dismissing a keyed toast silences its key for the cooldown; other
    /// keys are unaffected.
    #[test]
    fn a_dismissed_key_cannot_reshow_within_its_cooldown() {
        crate::testing::both(|| {
            let mut stack = ToastStack::default();
            stack.set_keyed_with_cooldown("k", "m", ToastKind::Warning, COOLDOWN);
            stack.clear_keyed("k");
            assert_eq!(stack.count(), 0);
            assert!(!stack.set_keyed_with_cooldown("k", "again", ToastKind::Warning, COOLDOWN));
            assert_eq!(stack.count(), 0, "the cooldown let a re-push through");
            assert!(stack.set_keyed_with_cooldown("other", "m", ToastKind::Warning, COOLDOWN));
            assert_eq!(stack.count(), 1);
            crate::testing::picture(
                "feedback/a_dismissed_key_cannot_reshow_within_its_cooldown",
                [480.0, 400.0],
                |ui, t| {
                    toast_overlay(ui.ctx(), t, &mut stack);
                    if stack.is_empty() {
                        ui.label("No notifications");
                    }
                },
            );
        });
    }

    /// Once the cooldown has elapsed the key shows again.
    #[test]
    fn a_key_shows_again_after_its_cooldown() {
        crate::testing::both(|| {
            let mut stack = ToastStack::default();
            stack.set_keyed_with_cooldown("k", "m", ToastKind::Warning, COOLDOWN);
            stack.clear_keyed("k");
            *stack.quiet.get_mut("k").expect("cooldown recorded") =
                std::time::Instant::now() - Duration::from_millis(1);
            assert!(stack.set_keyed_with_cooldown("k", "again", ToastKind::Warning, COOLDOWN));
            assert_eq!(stack.count(), 1);
            assert!(stack.quiet.is_empty(), "an elapsed cooldown lingered");
            crate::testing::picture(
                "feedback/a_key_shows_again_after_its_cooldown",
                [480.0, 400.0],
                |ui, t| {
                    toast_overlay(ui.ctx(), t, &mut stack);
                    if stack.is_empty() {
                        ui.label("No notifications");
                    }
                },
            );
        });
    }

    /// The overlay's ✕ retires by id, the same path `clear_keyed` takes.
    #[test]
    fn retiring_a_toast_by_id_starts_the_cooldown() {
        crate::testing::both(|| {
            let mut stack = ToastStack::default();
            stack.set_keyed_with_cooldown("k", "m", ToastKind::Warning, COOLDOWN);
            let id = stack.items[0].id;
            stack.retire(|t| t.id == id);
            assert!(!stack.set_keyed_with_cooldown("k", "m", ToastKind::Warning, COOLDOWN));
            crate::testing::picture(
                "feedback/retiring_a_toast_by_id_starts_the_cooldown",
                [480.0, 400.0],
                |ui, t| {
                    toast_overlay(ui.ctx(), t, &mut stack);
                    if stack.is_empty() {
                        ui.label("No notifications");
                    }
                },
            );
        });
    }

    /// A plain `set_keyed` has no cooldown, as before.
    #[test]
    fn set_keyed_has_no_cooldown() {
        crate::testing::both(|| {
            let mut stack = ToastStack::default();
            stack.set_keyed("k", "m", ToastKind::Info);
            stack.clear_keyed("k");
            stack.set_keyed("k", "m", ToastKind::Info);
            assert_eq!(stack.count(), 1);
            crate::testing::picture(
                "feedback/set_keyed_has_no_cooldown",
                [480.0, 400.0],
                |ui, t| {
                    toast_overlay(ui.ctx(), t, &mut stack);
                    if stack.is_empty() {
                        ui.label("No notifications");
                    }
                },
            );
        });
    }

    /// The cooldown table is bounded even when every key is distinct.
    #[test]
    fn the_cooldown_table_is_bounded() {
        crate::testing::both(|| {
            let mut stack = ToastStack::default();
            for i in 0..1_000 {
                let key = format!("k{i}");
                stack.set_keyed_with_cooldown(key.clone(), "m", ToastKind::Warning, COOLDOWN);
                stack.clear_keyed(&key);
            }
            assert!(stack.quiet.len() <= ToastStack::MAX_RETAINED);
            crate::testing::picture(
                "feedback/the_cooldown_table_is_bounded",
                [480.0, 400.0],
                |ui, t| {
                    toast_overlay(ui.ctx(), t, &mut stack);
                    if stack.is_empty() {
                        ui.label("No notifications");
                    }
                },
            );
        });
    }

    #[test]
    fn count_helpers_see_keys_by_prefix() {
        crate::testing::both(|| {
            let mut stack = ToastStack::default();
            stack.set_keyed("sync:a", "m", ToastKind::Warning);
            stack.set_keyed("sync:b", "m", ToastKind::Warning);
            stack.set_keyed("history:restore", "m", ToastKind::Info);
            stack.push_info("plain");
            assert_eq!(stack.count(), 4);
            assert_eq!(stack.count_for_prefix("sync:"), 2);
            assert_eq!(stack.count_for_prefix("nope:"), 0);
            crate::testing::picture(
                "feedback/count_helpers_see_keys_by_prefix",
                [480.0, 400.0],
                |ui, t| {
                    toast_overlay(ui.ctx(), t, &mut stack);
                    if stack.is_empty() {
                        ui.label("No notifications");
                    }
                },
            );
        });
    }

    /// The card has no "Error"/"Warning" header: the message is the title.
    #[test]
    fn a_card_toast_shows_the_message_without_a_header_word() {
        crate::testing::both(|| {
            let mut stack = ToastStack::default();
            stack.push_error("Couldn't save the part");
            stack.push_warning("Heads up");
            let mut fonts_ready = false;
            let mut h = crate::testing::case_builder()
                .with_size(vec2(800.0, 600.0))
                .build_ui_state(
                    |ui, stack: &mut ToastStack| {
                        if !fonts_ready {
                            // Fonts apply from the next frame.
                            install_phosphor(ui.ctx());
                            fonts_ready = true;
                            ui.ctx().request_repaint();
                            return;
                        }
                        let t = crate::testing::test_tokens();
                        crate::theme::apply(ui.ctx(), &t);
                        toast_overlay(&ui.ctx().clone(), &t, stack);
                    },
                    stack,
                );
            h.run_steps(3);
            crate::testing::capture(
                &mut h,
                "feedback/a_card_toast_shows_the_message_without_a_header_word-1-rest",
            );
            h.get_all_by_label("Couldn't save the part")
                .find(|n| n.accesskit_node().role() == egui::Role::Label)
                .expect("visible toast text");
            h.get_all_by_label("Heads up")
                .find(|n| n.accesskit_node().role() == egui::Role::Label)
                .expect("visible toast text");
            // The ✕ stays flush right even for a one-word message: a click on
            // the card's top-right corner dismisses the top (newest) toast.
            let area = h
                .ctx
                .memory(|m| m.area_rect(egui::Id::unique("tokito_ui_toasts")))
                .expect("toast area");
            let pos = egui::pos2(area.right() - 12.0 - 10.0, area.top() + 10.0 + 10.0);
            h.hover_at(pos);
            h.run_steps(1);
            crate::testing::capture(
                &mut h,
                "feedback/a_card_toast_shows_the_message_without_a_header_word-2-hover",
            );
            for pressed in [true, false] {
                h.event(egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: egui::Modifiers::NONE,
                });
                h.run_steps(1);
            }
            h.run_steps(2);
            assert!(
                h.query_all_by_label("Heads up")
                    .find(|n| n.accesskit_node().role() == egui::Role::Label)
                    .is_none(),
                "the ✕ was not at the card's right edge"
            );
            assert!(h
                .query_all_by_label("Couldn't save the part")
                .find(|n| n.accesskit_node().role() == egui::Role::Label)
                .is_some());
            for word in ["Error", "Warning", "Info", "Success"] {
                assert!(h.query_by_label(word).is_none(), "header word {word:?}");
            }
            crate::testing::capture(
                &mut h,
                "feedback/a_card_toast_shows_the_message_without_a_header_word",
            );
        });
    }
}

/// One calm line about something that didn't happen, such as "Can't move a
/// folder inside itself.": a glyph and `text_2` copy on a quiet `card` fill,
/// never red. With `dismissible`, a ✕ closes it: returns true when clicked.
pub fn inline_notice(ui: &mut Ui, t: &Tokens, glyph: &str, text: &str, dismissible: bool) -> bool {
    let mut dismissed = false;
    egui::Frame::new()
        .fill(t.card)
        .stroke(Stroke::new(t.stroke, t.border_soft))
        .corner_radius(t.rounding_sm())
        .inner_margin(egui::Margin::symmetric(t.space_3 as i8, t.space_2 as i8))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = t.space_2;
                ui.label(icons::icon(glyph, t.typography.body, t.text_3));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if dismissible {
                        dismissed = crate::components::icon_button(
                            ui,
                            t,
                            icons::ph::X,
                            t.space_5 - t.space_half,
                            t.text_3,
                        )
                        .on_hover_text("Dismiss")
                        .clicked();
                    }
                    ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(text)
                                    .text_style(TextStyle::Small)
                                    .color(t.text_2),
                            )
                            .wrap(),
                        );
                    });
                });
            });
        });
    dismissed
}
