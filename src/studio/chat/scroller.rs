//! The message scroller: the scroll viewport of a chat transcript.
//!
//! Reach for [`MessageScroller`] around the rows of a conversation when new
//! messages should keep the end in view, a new turn should anchor near the
//! top, and a long history must stay cheap to draw. Use
//! [`MessageScroller::handle`] to scroll it from elsewhere in the app.

use crate::components::ScrollAreaExt as _;
use crate::studio::labels::StudioLabels;
use crate::tokens::Tokens;
use crate::{icons, lerp_color};
use egui::{pos2, vec2, Align2, Id, Rect, Response, Role, Sense, Stroke, Ui, UiBuilder};
use std::collections::HashMap;
use std::hash::Hash;

/// Where a [`MessageScroller`] opens on its first non-empty frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum ScrollPosition {
    /// The oldest message.
    Start,
    /// The newest message.
    #[default]
    End,
    /// The last anchor row, with its reply below. It falls back to `End`
    /// when no row is an anchor or the last turn already fits.
    LastAnchor,
}

/// How a target row aligns in the viewport.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum ScrollAlign {
    /// The row's top edge at the top of the viewport. This is the default.
    #[default]
    Start,
    /// The row centred in the viewport.
    Center,
    /// The row's bottom edge at the bottom of the viewport.
    End,
    /// The least movement that shows the row.
    Nearest,
}

/// Options for [`MessageScrollerHandle`] commands.
#[derive(Clone, Copy, Debug, Default)]
#[non_exhaustive]
pub struct ScrollToOptions {
    /// How the target row aligns in the viewport.
    pub align: ScrollAlign,
    /// Extra margin at the aligned edge. Defaults to the scroller's margin.
    pub margin: Option<f32>,
}

impl ScrollToOptions {
    /// Start with [`ScrollAlign::Start`] and the scroller's own margin.
    pub fn new() -> Self {
        Self::default()
    }
    /// Set how the target row aligns in the viewport.
    pub fn align(mut self, align: ScrollAlign) -> Self {
        self.align = align;
        self
    }
    /// Set the extra margin, in points, at the aligned edge.
    pub fn margin(mut self, margin: f32) -> Self {
        self.margin = Some(margin);
        self
    }
}

#[derive(Clone, Copy, Debug)]
struct Row {
    id: Id,
    y: f32,
    h: f32,
    anchor: bool,
}

/// How far the scroller has got in opening a conversation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Phase {
    #[default]
    Fresh,
    Positioned,
    Open,
}

#[derive(Clone, Debug, Default)]
struct State {
    /// `Fresh` until the opening position is computed, then `Positioned`
    /// until it is applied, then `Open`.
    phase: Phase,
    rows: Vec<Row>,
    heights: HashMap<Id, f32>,
    offset: f32,
    max_offset: f32,
    view_h: f32,
    following: bool,
    pending: Option<f32>,
    jump: Option<(Id, ScrollToOptions)>,
    to_end: bool,
    to_start: bool,
    anchor_target: Option<f32>,
    last_anchor: Option<Id>,
    reference: Option<(Id, f32)>,
    laid_out: usize,
    margin: f32,
}

/// Closer than this to an edge counts as being on it.
const EDGE_EPSILON: f32 = 0.5;

fn load(ctx: &egui::Context, id: Id) -> State {
    ctx.data(|d| d.get_temp::<State>(id)).unwrap_or_default()
}
fn store(ctx: &egui::Context, id: Id, state: State) {
    ctx.data_mut(|d| d.insert_temp(id, state));
}

/// Commands for a [`MessageScroller`] from anywhere in the app: a search
/// result, a permalink, a toolbar button.
pub struct MessageScrollerHandle {
    ctx: egui::Context,
    id: Id,
}

impl MessageScrollerHandle {
    /// Scroll to the row whose `message_id` was given to
    /// [`Transcript::item`]. Returns `true` when the scroll will run, now or
    /// when the row mounts, and `false` when the scroller has laid out its rows
    /// and the id is not among them.
    pub fn scroll_to_message(
        &self,
        message_id: impl Hash + std::fmt::Debug,
        options: ScrollToOptions,
    ) -> bool {
        let target = Id::NULL.with(message_id);
        let mut state = load(&self.ctx, self.id);
        if !state.rows.is_empty() && !state.rows.iter().any(|r| r.id == target) {
            return false;
        }
        state.jump = Some((target, options));
        state.following = false;
        store(&self.ctx, self.id, state);
        self.ctx.request_repaint();
        true
    }
    /// Scroll to the newest message and resume following. Returns `true` when
    /// the view will move, and `false` when it is already at the end, so a
    /// caller can tell a button that did something from one that did not. The
    /// scroller resumes following either way.
    pub fn scroll_to_end(&self) -> bool {
        let mut state = load(&self.ctx, self.id);
        let moves = state.offset < state.max_offset - EDGE_EPSILON;
        state.to_end = true;
        store(&self.ctx, self.id, state);
        self.ctx.request_repaint();
        moves
    }
    /// Scroll to the oldest message. Returns `true` when the view will move,
    /// and `false` when it is already at the start.
    pub fn scroll_to_start(&self) -> bool {
        let mut state = load(&self.ctx, self.id);
        let moves = state.offset > EDGE_EPSILON;
        state.to_start = true;
        state.following = false;
        store(&self.ctx, self.id, state);
        self.ctx.request_repaint();
        moves
    }
}

/// A chat transcript's scroll viewport, after shadcn's Message Scroller. It
/// owns scrolling only: you own the messages. Build it with
/// [`MessageScroller::new`], set options, and call [`MessageScroller::show`]
/// with a closure that adds one [`Transcript::item`] per row.
///
/// - **Anchoring.** A row marked `scroll_anchor` that is appended at the end
///   moves near the top, leaving a peek of the previous row above it, and the
///   reply streams into the room below.
/// - **Following.** With [`auto_scroll`](Self::auto_scroll), new height keeps the
///   end in view while the reader is at the live edge. Wheel or touch scroll,
///   scroll keys, the scrollbar, a jump and a drag away release it.
/// - **Opening position**, applied once on the first non-empty frame; the rows
///   are drawn invisible for that frame so there is no jump.
/// - **History** prepended above keeps the reader's row where it was, and a
///   row that changes height above the reading line does the same.
/// - **Long threads.** Rows far outside the viewport are replaced by their
///   cached height and [`Transcript::item`] returns `None` for them.
///
/// # Keyboard
///
/// The viewport takes Tab focus and shows a focus ring. With it focused, Up
/// and Down scroll by `t.studio.kit.scroller_line_scroll` points, PageUp and
/// PageDown by a page (the view height less the peek), and Home and End jump
/// to either end. Any of these releases following. The *Jump to latest*
/// button is drawn only when there is something below, so it never adds an
/// idle Tab stop; Enter or Space presses it.
///
/// # Accessibility
///
/// The viewport is a focusable `Role::Region` named by the label ("Messages"
/// unless [`label`](Self::label) says otherwise); the content is a `Role::Log`
/// live region (polite, busy while [`busy`](Self::busy)); each row reports its
/// position in the set, counting culled rows. The jump button is a
/// `Role::Button` named by its text.
///
/// ```
/// # use tokito_ui::studio::*;
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// let out = MessageScroller::new("chat").auto_scroll(true).show(ui, &t, |rows| {
///     rows.item("m1", true, |ui| ui.label("Hello"));
///     rows.item("m2", false, |ui| ui.label("Hi there"));
/// });
/// assert!(!out.can_scroll_end || out.can_scroll_start);
/// # });
/// ```
#[must_use]
pub struct MessageScroller<'a> {
    id_salt: Id,
    auto_scroll: bool,
    position: ScrollPosition,
    edge_threshold: Option<f32>,
    margin: f32,
    peek: Option<f32>,
    preserve_on_prepend: bool,
    busy: bool,
    cull: bool,
    label: Option<&'a str>,
    jump_button: bool,
    jump_label: Option<&'a str>,
}

impl<'a> MessageScroller<'a> {
    /// Start a scroller with the id that keeps its scroll state. It opens at
    /// the end, does not follow new content, culls far rows, preserves the
    /// reader's place on prepend and draws the jump button.
    pub fn new(id_salt: impl Hash + std::fmt::Debug) -> Self {
        Self {
            id_salt: Id::NULL.with(id_salt),
            auto_scroll: false,
            position: ScrollPosition::End,
            edge_threshold: None,
            margin: 0.0,
            peek: None,
            preserve_on_prepend: true,
            busy: false,
            cull: true,
            label: None,
            jump_button: true,
            jump_label: None,
        }
    }
    /// A handle for commands, for the scroller created with the same id.
    pub fn handle(
        ctx: &egui::Context,
        id_salt: impl Hash + std::fmt::Debug,
    ) -> MessageScrollerHandle {
        MessageScrollerHandle {
            ctx: ctx.clone(),
            id: Id::NULL.with(id_salt).with("message_scroller"),
        }
    }
    /// Keep the end in view as the content grows while the reader is at the
    /// live edge. Off by default.
    pub fn auto_scroll(mut self, on: bool) -> Self {
        self.auto_scroll = on;
        self
    }
    /// Set where the scroller opens on its first non-empty frame. The default
    /// is [`ScrollPosition::End`].
    pub fn default_scroll_position(mut self, position: ScrollPosition) -> Self {
        self.position = position;
        self
    }
    /// Set how close to either end, in points, still counts as being on it.
    /// The default is `t.studio.kit.scroller_edge_threshold`.
    pub fn scroll_edge_threshold(mut self, points: f32) -> Self {
        self.edge_threshold = Some(points);
        self
    }
    /// Set the extra margin, in points, at the aligned edge of a row the
    /// scroller moves to. The default is `0.0`.
    pub fn scroll_margin(mut self, points: f32) -> Self {
        self.margin = points;
        self
    }
    /// Set how much of the previous row, in points, stays visible above a new
    /// anchor row. The default is `t.studio.kit.scroller_peek`.
    pub fn scroll_previous_item_peek(mut self, points: f32) -> Self {
        self.peek = Some(points);
        self
    }
    /// Keep the reader's row where it was when history is added above it or a
    /// row above the reading line changes height. On by default.
    pub fn preserve_scroll_on_prepend(mut self, on: bool) -> Self {
        self.preserve_on_prepend = on;
        self
    }
    /// A turn is streaming: the log is marked busy so a reader hears the
    /// finished message once.
    pub fn busy(mut self, busy: bool) -> Self {
        self.busy = busy;
        self
    }
    /// Replace rows far outside the viewport with their cached height, so
    /// [`Transcript::item`] returns `None` for them. On by default.
    pub fn cull_offscreen(mut self, on: bool) -> Self {
        self.cull = on;
        self
    }
    /// The viewport's accessible name. Default [`StudioLabels::messages`].
    pub fn label(mut self, label: &'a str) -> Self {
        self.label = Some(label);
        self
    }
    /// Draw the *Jump to latest* button when there is content below the view.
    /// On by default.
    pub fn jump_button(mut self, on: bool) -> Self {
        self.jump_button = on;
        self
    }
    /// The jump button's text and name. Default [`StudioLabels::jump_to_latest`].
    pub fn jump_label(mut self, label: &'a str) -> Self {
        self.jump_label = Some(label);
        self
    }
}

/// Rows of a [`MessageScroller`]. Wrap every message, marker or typing row in
/// [`item`](Self::item).
pub struct Transcript<'u> {
    ui: &'u mut Ui,
    rows: Vec<Row>,
    heights: HashMap<Id, f32>,
    prev: &'u HashMap<Id, f32>,
    origin: f32,
    cull: Option<Rect>,
    laid_out: usize,
    index: usize,
    /// The accessibility node of each laid-out row, for the set size.
    nodes: Vec<Id>,
}

impl Transcript<'_> {
    /// One transcript row. `message_id` must be stable; `scroll_anchor` marks
    /// the row that starts a turn. Returns `None` when the row is culled.
    pub fn item<R>(
        &mut self,
        message_id: impl Hash + std::fmt::Debug,
        scroll_anchor: bool,
        add: impl FnOnce(&mut Ui) -> R,
    ) -> Option<R> {
        let id = Id::NULL.with(message_id);
        self.index += 1;
        let top = self.ui.cursor().top();
        let width = self.ui.available_width();
        if let (Some(view), Some(h)) = (self.cull, self.prev.get(&id)) {
            let rect = Rect::from_min_size(pos2(self.ui.cursor().left(), top), vec2(width, *h));
            if !rect.intersects(view) {
                self.ui.allocate_space(vec2(width, *h));
                self.rows.push(Row {
                    id,
                    y: top - self.origin,
                    h: *h,
                    anchor: scroll_anchor,
                });
                self.heights.insert(id, *h);
                return None;
            }
        }
        self.laid_out += 1;
        let n = self.index;
        let mut node_out = None;
        let out = self.ui.scope_builder(UiBuilder::new().id_salt(id), |ui| {
            let node = ui.unique_id();
            crate::a11y::node_by_id(ui.ctx(), node, |nd| {
                nd.set_role(Role::GenericContainer);
                nd.set_position_in_set(n);
            });
            node_out = Some(node);
            add(ui)
        });
        self.nodes.extend(node_out);
        let h = out.response.rect.height();
        self.rows.push(Row {
            id,
            y: top - self.origin,
            h,
            anchor: scroll_anchor,
        });
        self.heights.insert(id, h);
        Some(out.inner)
    }

    /// The scroller's `Ui`, for content that is not a row.
    pub fn ui(&mut self) -> &mut Ui {
        self.ui
    }
}

/// What [`MessageScroller::show`] returns.
#[must_use]
pub struct MessageScrollerOutput<R> {
    /// What the `add_rows` closure returned.
    pub inner: R,
    /// The focusable viewport.
    pub response: Response,
    /// Content is hidden above the viewport.
    pub can_scroll_start: bool,
    /// Content is hidden below the viewport.
    pub can_scroll_end: bool,
    /// The reader is at the live edge and the scroller is following.
    pub following: bool,
    /// The last anchor row at or above the reading line.
    pub current_anchor: Option<Id>,
    /// Rows intersecting the viewport, in document order.
    pub visible: Vec<Id>,
    /// The jump button, when drawn.
    pub jump: Option<Response>,
    /// How many rows were laid out (the others were culled).
    pub laid_out: usize,
}

fn align_offset(row: &Row, view_h: f32, offset: f32, align: ScrollAlign, margin: f32) -> f32 {
    match align {
        ScrollAlign::Start => row.y - margin,
        ScrollAlign::Center => row.y + row.h * 0.5 - view_h * 0.5,
        ScrollAlign::End => row.y + row.h - view_h + margin,
        ScrollAlign::Nearest => {
            if row.y - margin < offset {
                row.y - margin
            } else if row.y + row.h + margin > offset + view_h {
                row.y + row.h - view_h + margin
            } else {
                offset
            }
        }
    }
}

impl MessageScroller<'_> {
    /// Draw the viewport and its rows. `add_rows` receives a [`Transcript`]
    /// and wraps each message in [`Transcript::item`]. The output says what is
    /// in view and whether the reader can scroll further.
    pub fn show<R>(
        self,
        ui: &mut Ui,
        t: &Tokens,
        add_rows: impl FnOnce(&mut Transcript<'_>) -> R,
    ) -> MessageScrollerOutput<R> {
        let k = t.studio.kit;
        let id = self.id_salt.with("message_scroller");
        let ctx = ui.ctx().clone();
        let mut state = load(&ctx, id);
        let threshold = self.edge_threshold.unwrap_or(k.scroller_edge_threshold);
        let peek = self.peek.unwrap_or(k.scroller_peek);
        let area = ui.available_rect_before_wrap();
        let viewport = ui.interact(area, id.with("viewport"), Sense::focusable_noninteractive());
        let labels = StudioLabels::get(ui.ctx());
        crate::a11y::describe(
            &viewport,
            Role::Region,
            self.label.unwrap_or(&labels.messages),
        );

        // Keys while the viewport is focused.
        let mut target: Option<f32> = None;
        if viewport.has_focus() && state.phase == Phase::Open {
            let page = (state.view_h - peek).max(k.scroller_line_scroll);
            let mut delta = None;
            ui.input_mut(|i| {
                use egui::{Key, Modifiers};
                if i.consume_key(Modifiers::NONE, Key::ArrowDown) {
                    delta = Some(k.scroller_line_scroll);
                } else if i.consume_key(Modifiers::NONE, Key::ArrowUp) {
                    delta = Some(-k.scroller_line_scroll);
                } else if i.consume_key(Modifiers::NONE, Key::PageDown) {
                    delta = Some(page);
                } else if i.consume_key(Modifiers::NONE, Key::PageUp) {
                    delta = Some(-page);
                } else if i.consume_key(Modifiers::NONE, Key::Home) {
                    delta = Some(f32::NEG_INFINITY);
                } else if i.consume_key(Modifiers::NONE, Key::End) {
                    delta = Some(f32::INFINITY);
                }
            });
            if let Some(d) = delta {
                let next = (state.offset + d).clamp(0.0, state.max_offset.max(0.0));
                target = Some(next);
                state.following = false;
                state.anchor_target = None;
            }
        }
        // Commands and pending positions.
        if state.to_start {
            target = Some(0.0);
            state.to_start = false;
            state.anchor_target = None;
        }
        if state.to_end {
            target = Some(state.max_offset.max(0.0));
            state.to_end = false;
            state.following = self.auto_scroll;
            state.anchor_target = None;
        }
        if let Some((row_id, opts)) = state.jump {
            if let Some(row) = state.rows.iter().find(|r| r.id == row_id) {
                let margin = opts.margin.unwrap_or(self.margin);
                target = Some(
                    align_offset(row, state.view_h, state.offset, opts.align, margin)
                        .clamp(0.0, state.max_offset.max(0.0).max(row.y)),
                );
                state.jump = None;
                state.anchor_target = None;
            }
        }
        if let Some(p) = state.pending.take() {
            target = Some(p);
            if state.phase == Phase::Positioned {
                state.phase = Phase::Open;
            }
        }

        let hide = state.phase == Phase::Fresh;
        let mut sa = egui::ScrollArea::vertical()
            .id_salt(id.with("scroll"))
            .auto_shrink([false, false])
            .stick_to_bottom(state.following && self.auto_scroll && state.anchor_target.is_none());
        if let Some(y) = target {
            sa = sa.vertical_scroll_offset(y.max(0.0));
        }
        let scrolled_input = ui.rect_contains_pointer(area)
            && ui.input(|i| i.smooth_scroll_delta != egui::Vec2::ZERO);
        let view_hint = state.view_h;
        let anchor_target = state.anchor_target;
        let prev_heights = state.heights.clone();
        let cull = self.cull;
        let overscan = k.scroller_cull_overscan;
        let busy = self.busy;
        let mut inner = None;
        let mut rows_out: Vec<Row> = Vec::new();
        let mut heights_out = HashMap::new();
        let mut laid_out = 0;
        let mut spacer_out = 0.0;
        // The transcript keeps off the viewport's edge by the focus ring's
        // reach, so the ring has its own gutter and no row runs under it.
        let mut scroll_ui = ui.new_child(
            UiBuilder::new()
                .max_rect(area.shrink(crate::focus::reach(t)))
                .layout(*ui.layout()),
        );
        let out = sa.show_themed(&mut scroll_ui, t, |ui| {
            if hide {
                ui.set_opacity(0.0);
            }
            let origin = ui.cursor().top();
            let content_id = ui.unique_id();
            crate::a11y::node_by_id(ui.ctx(), content_id, |n| {
                n.set_role(Role::Log);
                n.set_live(egui::accesskit::Live::Polite);
                if busy {
                    n.set_busy();
                }
            });
            let clip = ui.clip_rect();
            let cull_rect = cull
                .then(|| clip.expand2(vec2(0.0, overscan)))
                .filter(|_| !hide);
            let mut tr = Transcript {
                ui,
                rows: Vec::new(),
                heights: HashMap::new(),
                prev: &prev_heights,
                origin,
                cull: cull_rect,
                laid_out: 0,
                index: 0,
                nodes: Vec::new(),
            };
            inner = Some(add_rows(&mut tr));
            // Every row reports the size of the set it is in, culled rows
            // included, so a reader hears "3 of 120" for what is on screen.
            let total = tr.index;
            for node in std::mem::take(&mut tr.nodes) {
                crate::a11y::node_by_id(tr.ui.ctx(), node, |nd| nd.set_size_of_set(total));
            }
            let spacer = anchor_target
                .map(|a| {
                    let used = tr.ui.cursor().top() - origin;
                    (a + view_hint.max(0.0) - used).max(0.0)
                })
                .unwrap_or(0.0);
            if spacer > 0.0 {
                tr.ui.allocate_space(vec2(tr.ui.available_width(), spacer));
            }
            spacer_out = spacer;
            rows_out = tr.rows;
            heights_out = tr.heights;
            laid_out = tr.laid_out;
        });
        ui.advance_cursor_after_rect(area);

        let offset = out.state.clamped_offset().y;
        let view_h = out.inner_rect.height();
        let content_h = out.content_size.y;
        let max_offset = (content_h - view_h).max(0.0);
        // The anchoring spacer is room, not content: the end is where the
        // last row ends.
        let end_offset = (max_offset - spacer_out).max(0.0);
        let at_end = offset >= end_offset - threshold;
        let applied = target.is_some();
        let released = !applied && (scrolled_input || offset < state.offset - EDGE_EPSILON);
        let was_open = state.phase == Phase::Open;

        // Opening position.
        if state.phase == Phase::Fresh && !rows_out.is_empty() {
            let pos = match self.position {
                ScrollPosition::Start => 0.0,
                ScrollPosition::End => max_offset,
                ScrollPosition::LastAnchor => rows_out
                    .iter()
                    .rev()
                    .find(|r| r.anchor)
                    .map(|r| r.y)
                    .filter(|y| content_h - y > view_h)
                    .map_or(max_offset, |y| y.min(max_offset)),
            };
            state.pending = Some(pos);
            state.phase = Phase::Positioned;
            ctx.request_repaint();
        }

        // New anchor appended at the end: bring it near the top.
        let last_anchor = rows_out.iter().rev().find(|r| r.anchor).map(|r| r.id);
        if was_open {
            if let (Some(new), Some(old)) = (last_anchor, state.last_anchor) {
                let appended = new != old && state.rows.iter().all(|r| r.id != new);
                if appended {
                    if let Some(row) = rows_out.iter().find(|r| r.id == new) {
                        let prev_h = rows_out
                            .iter()
                            .rev()
                            .skip_while(|r| r.id != new)
                            .nth(1)
                            .map_or(0.0, |r| r.h);
                        let gap = peek.min(prev_h);
                        let y = (row.y - gap - self.margin).max(0.0);
                        state.anchor_target = Some(y);
                        state.pending = Some(y);
                        state.following = false;
                        ctx.request_repaint();
                    }
                }
            }
        }
        state.last_anchor = last_anchor;
        if let Some(a) = state.anchor_target {
            // The turn fills the viewport: hand over to following.
            if content_h - a - view_h > EDGE_EPSILON && !state.rows.is_empty() && was_open {
                let grown_past = rows_out.last().is_some_and(|r| r.y + r.h - a >= view_h);
                if grown_past {
                    state.anchor_target = None;
                    state.following = self.auto_scroll;
                }
            }
        }

        // Keep the reader's place when rows above the reading line change.
        if was_open && self.preserve_on_prepend && !applied && state.anchor_target.is_none() {
            if let Some((ref_id, ref_screen)) = state.reference {
                if let Some(row) = rows_out.iter().find(|r| r.id == ref_id) {
                    let now = row.y - offset;
                    let drift = now - ref_screen;
                    let following = state.following && self.auto_scroll;
                    if drift.abs() > EDGE_EPSILON && !following && !released && !at_end {
                        state.pending = Some((offset + drift).clamp(0.0, max_offset));
                        ctx.request_repaint();
                    }
                }
            }
        }
        let first_visible = rows_out
            .iter()
            .find(|r| r.y + r.h > offset)
            .map(|r| (r.id, r.y - offset));
        state.reference = first_visible;

        // Following state.
        if self.auto_scroll {
            if released {
                state.following = false;
            } else if at_end && state.anchor_target.is_none() {
                state.following = true;
            }
        } else {
            state.following = false;
        }

        state.rows = rows_out.clone();
        state.heights = heights_out;
        state.offset = offset;
        state.max_offset = end_offset;
        state.view_h = view_h;
        state.laid_out = laid_out;
        state.margin = self.margin;

        let can_scroll_end = offset < end_offset - threshold;
        let can_scroll_start = offset > threshold;
        let reading = offset + peek;
        let current_anchor = rows_out
            .iter()
            .rfind(|r| r.anchor && r.y <= reading)
            .map(|r| r.id);
        let visible = rows_out
            .iter()
            .filter(|r| r.y + r.h > offset && r.y < offset + view_h)
            .map(|r| r.id)
            .collect();

        let mut jump = None;
        if self.jump_button && can_scroll_end && state.phase == Phase::Open {
            let label = self.jump_label.unwrap_or(&labels.jump_to_latest);
            let font = egui::FontId::new(t.typography.label, egui::FontFamily::Proportional);
            let galley = super::shimmer::one_line(ui, label, font, area.width());
            let w = galley.size().x + t.sizes.icon_base + t.spacing.s3 * 3.0;
            let h = crate::focus::target(t, vec2(0.0, t.sizes.control_sm)).y;
            let rect = Rect::from_min_size(
                pos2(area.center().x - w * 0.5, area.bottom() - h - k.help_offset),
                vec2(w, h),
            );
            let r = ui.interact(rect, id.with("jump"), Sense::click());
            let hv = crate::motion::hover(ui, r.id, r.hovered());
            ui.painter()
                .add(t.elevation.sm.as_shape(rect, t.radius.full));
            ui.painter().rect_filled(
                rect,
                t.radius.full,
                lerp_color(t.colors.card, t.colors.card_hover, hv),
            );
            ui.painter().rect_stroke(
                rect,
                t.radius.full,
                Stroke::new(t.sizes.stroke, t.colors.border),
                egui::StrokeKind::Inside,
            );
            let rtl = crate::theme::is_rtl(ui.ctx());
            let mut run = crate::theme::Run::new(rtl, rect, t.spacing.s3);
            run.advance(t.sizes.icon_base * 0.5);
            ui.painter().text(
                pos2(run.x(), rect.center().y),
                Align2::CENTER_CENTER,
                icons::ph::ARROW_DOWN,
                icons::font(t.sizes.icon_base),
                t.colors.foreground,
            );
            ui.painter().galley(
                pos2(
                    {
                        let mut run = crate::theme::Run::new(rtl, rect, t.spacing.s3 * 2.0);
                        run.advance(t.sizes.icon_base);
                        run.left(galley.size().x)
                    },
                    rect.center().y - galley.size().y * 0.5,
                ),
                galley,
                t.colors.foreground,
            );
            crate::a11y::button(&r, label);
            crate::focus::ring(ui, &r);
            if r.clicked() {
                state.to_end = true;
                state.following = self.auto_scroll;
                ctx.request_repaint();
            }
            jump = Some(r);
        }
        if crate::focus::is_focus_visible(ui, &viewport) {
            crate::focus::paint_ring_inset(ui, area, t.radius.rounding_sm());
        }
        let following = state.following;
        store(&ctx, id, state);
        MessageScrollerOutput {
            inner: inner.expect("the transcript closure always runs"),
            response: viewport,
            can_scroll_start,
            can_scroll_end,
            following,
            current_anchor,
            visible,
            jump,
            laid_out,
        }
    }
}
