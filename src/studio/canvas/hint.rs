//! A small card anchored to a canvas item, for a hint the host must show.
use crate::components::engine::{surface_frame, Surface};
use crate::components::{Dismiss, InitialFocus, Link, Placement, Popover, PopoverWidth, Side};
use crate::tokens::Tokens;
use egui::{Context, Id, Margin, Rect};
use std::hash::{DefaultHasher, Hash, Hasher};

/// What [`canvas_hint`] shows: one line and at most one action.
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
#[must_use]
pub struct CanvasHintView<'a> {
    /// The message, from the host ("Afnan moved this").
    pub text: &'a str,
    /// One link-style action ("Put it back"), or none.
    pub action: Option<&'a str>,
    /// Close by itself after this long; `None` waits for a click elsewhere.
    pub ttl: Option<std::time::Duration>,
    /// Which hint this is. A new `key` is a new hint even with the same text:
    /// give each new hint a new `key` (a counter on the host).
    pub key: u64,
}

impl<'a> CanvasHintView<'a> {
    /// A hint with `text`, no action and no timer.
    pub fn new(text: &'a str) -> Self {
        Self {
            text,
            action: None,
            ttl: None,
            key: 0,
        }
    }

    /// Set the action.
    pub fn action(mut self, action: Option<&'a str>) -> Self {
        self.action = action;
        self
    }

    /// Set the key. Default 0.
    pub fn key(mut self, key: u64) -> Self {
        self.key = key;
        self
    }

    /// Set the timer.
    pub fn ttl(mut self, ttl: Option<std::time::Duration>) -> Self {
        self.ttl = ttl;
        self
    }
}

/// What [`canvas_hint`] did this frame.
#[derive(Clone, Copy, Debug, Default)]
#[must_use]
pub struct CanvasHintResponse {
    /// The action was pressed (the hint closes).
    pub action: bool,
    /// It closed this frame: its time ran out, a press landed elsewhere, or
    /// Escape.
    pub dismissed: bool,
    /// It is on screen at the end of this frame.
    pub open: bool,
}

#[derive(Clone, Copy)]
struct HintState {
    /// The host's key: a new key is a new hint.
    key: u64,
    /// Hash of the text: a new text is a new hint.
    text: u64,
    /// Counts the hints shown under one `id_source`, so each gets a fresh popover.
    generation: u32,
    since: f64,
    closed: bool,
}

/// A small card anchored to a canvas item, for a hint the host must show. One
/// at a time: use the same `id_source` for every hint; give each new hint a
/// new `key`. A new `key` or new text replaces the old hint, and reopens one
/// that was dismissed. Call it every frame while the hint should exist; once it reports
/// `dismissed`, stop calling it. It never takes focus, and it only reads a
/// press or Escape, so a press outside closes it and still reaches the
/// canvas, and Escape is left for the host. A press or Escape in the frame the hint first appears is not a
/// dismissal; counting starts the next frame.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// let anchor = egui::Rect::from_min_size(egui::pos2(100.0, 80.0), egui::vec2(40.0, 20.0));
/// let view = tokito_ui::studio::CanvasHintView::new("Afnan moved this")
///     .action(Some("Put it back"));
/// let response = tokito_ui::studio::canvas_hint(ui.ctx(), &t, "hint", anchor, &view);
/// assert!(!response.dismissed);
/// # });
/// ```
pub fn canvas_hint(
    ctx: &Context,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    anchor: Rect,
    view: &CanvasHintView<'_>,
) -> CanvasHintResponse {
    let id = Id::unique(id_source);
    let key = id.with("state");
    let now = ctx.input(|i| i.time);
    let mut hasher = DefaultHasher::new();
    view.text.hash(&mut hasher);
    let text = hasher.finish();
    let previous = ctx.data_mut(|d| d.get_temp::<HintState>(key));
    let mut st = match previous {
        Some(s) if s.text == text && s.key == view.key => s,
        other => HintState {
            key: view.key,
            text,
            generation: other.map_or(0, |s| s.generation + 1),
            since: now,
            closed: false,
        },
    };
    let first = !matches!(previous, Some(s) if s.text == text && s.key == view.key);
    if st.closed {
        ctx.data_mut(|d| d.insert_temp(key, st));
        return CanvasHintResponse::default();
    }

    let mut timed_out = false;
    if let Some(d) = view.ttl {
        let elapsed = now - st.since;
        if elapsed >= d.as_secs_f64() {
            timed_out = true;
        } else {
            ctx.request_repaint_after(std::time::Duration::from_secs_f64(
                d.as_secs_f64() - elapsed,
            ));
        }
    }

    let (mut action, mut engine_closed) = (false, false);
    if !timed_out {
        let mut open = true;
        let card = surface_frame(t, Surface::Popover)
            .inner_margin(Margin::symmetric(t.spacing.s3 as i8, t.spacing.s2 as i8));
        let shown = Popover::new(id.with(("hint", st.generation)))
            .placement(Placement::below(t).side(Side::Top))
            .width(PopoverWidth::Fit)
            .initial_focus(InitialFocus::None)
            .dismiss(Dismiss::default().escape(false))
            .frame(card)
            .owns_keys(false)
            .accessible_name(view.text)
            .open(&mut open)
            .show_at(ctx, anchor, t, |ui| {
                ui.set_max_width(t.studio.presence.hint_max_width);
                ui.horizontal(|ui| {
                    ui.add(egui::Label::new(view.text).wrap());
                    view.action
                        .is_some_and(|a| Link::new(a).nowrap().show(ui, t).clicked())
                })
                .inner
            });
        action = shown.inner == Some(true);
        engine_closed = shown.closed.is_some();
    }
    let esc = !first && !timed_out && ctx.input(|i| i.key_pressed(egui::Key::Escape));
    let dismissed = action || engine_closed || timed_out || esc;
    st.closed = dismissed;
    ctx.data_mut(|d| d.insert_temp(key, st));
    CanvasHintResponse {
        action,
        dismissed,
        open: !dismissed,
    }
}
