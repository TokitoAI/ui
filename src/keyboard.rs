//! Keyboard navigation, typeahead and Escape routing for composite widgets.
use egui::{Context, Id, Key, Modifiers};

/// Claim Escape while a field or an inner layer is active. The last claim
/// in drawing order wins. Remember it through the next pass because egui
/// surrenders keyboard focus before a widget sees Escape.
pub fn claim_escape(ctx: &Context, owner: Id) {
    let pass = ctx.cumulative_pass_nr();
    ctx.data_mut(|d| d.insert_temp(Id::unique("tokito_ui.escape"), (pass, owner)));
}

pub fn escape_owner(ctx: &Context) -> Option<Id> {
    let now = ctx.cumulative_pass_nr();
    ctx.data(|d| d.get_temp::<(u64, Id)>(Id::unique("tokito_ui.escape")))
        .filter(|(pass, _)| now.saturating_sub(*pass) <= 1)
        .map(|(_, id)| id)
}

/// Only a registered topmost owner can consume this press.
pub fn take_escape(ctx: &Context, owner: Id) -> bool {
    escape_owner(ctx) == Some(owner)
        && ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape))
}

/// Composite controls can navigate on one axis or both.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Axis {
    Horizontal,
    Vertical,
    Both,
}

/// Index-only roving for widgets with a virtual highlight.
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct Roving {
    axis: Axis,
    wrap: bool,
    page: Option<usize>,
}
impl Roving {
    pub fn new(axis: Axis) -> Self {
        Self {
            axis,
            wrap: true,
            page: None,
        }
    }
    pub fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }
    pub fn page_size(mut self, page: usize) -> Self {
        self.page = Some(page.max(1));
        self
    }
    /// Navigate an ordered list of enabled labels, including prefix matching.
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

/// Incremental prefix search driven by input time in seconds.
#[derive(Clone, Default, Debug)]
pub struct Typeahead {
    prefix: String,
    last: f64,
    extending: bool,
}

impl Typeahead {
    pub fn push(&mut self, key_text: &str, now: f64) -> &str {
        self.push_with_timeout(
            key_text,
            now,
            crate::tokens::Keyboard::default().typeahead_timeout,
        )
    }
    fn push_with_timeout(&mut self, key_text: &str, now: f64, timeout: f64) -> &str {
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

/// Match a case-insensitive prefix. Input time comes from egui, including
/// when the caller drives it with a test clock.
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
    let timeout = crate::theme::tokens(ctx).keyboard.typeahead_timeout;
    ctx.data_mut(|d| {
        let buffer = d.get_temp_mut_or_default::<Typeahead>(key);
        buffer.push_with_timeout(&typed, now, timeout);
        buffer.match_next(labels, current)
    })
}

/// Direction-aware navigation over a composite's enabled items. A caller can
/// select on movement or wait for an explicit activation with Enter or Space.
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct RovingFocus {
    id: Id,
    axis: Axis,
    wrap: bool,
}

impl RovingFocus {
    pub fn new(id: Id, axis: Axis) -> Self {
        Self {
            id,
            axis,
            wrap: true,
        }
    }
    pub fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }

    /// Pass an ordered slice of (widget id, accessible name, enabled).
    /// Returns the original index of the new focus target on navigation.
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

/// Whether the focused text editor owns Enter for IME composition. Call in
/// each pass before processing submit or navigation shortcuts. The commit
/// frame stays guarded even if the platform sends Enter with the final text.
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
