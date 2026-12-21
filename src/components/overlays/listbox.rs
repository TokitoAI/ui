//! The list that Select, Combobox and Command share: option rows, a virtual
//! highlight, keyboard steps, typeahead, and the width and scroll the
//! popup needs.
//!
//! Focus never enters the list. The widget that owns the keyboard (the select
//! trigger or the combobox field) stays focused, and the list moves a
//! highlight that assistive tech follows through `active_descendant`. A host
//! calls [`begin`] each pass the list is open, draws rows with
//! [`List::option`] inside [`List::surface`], then calls [`List::end`].
use crate::theme::{elided_weighted_galley, weighted_galley};
use crate::{icons, Tokens};
use egui::style::ScrollAnimation;
use egui::{
    pos2, vec2, Align2, Color32, Context, Id, Key, Modifiers, Rect, Response, Role, Sense, Ui,
};

/// A step the highlight takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Nav {
    Next,
    Prev,
    First,
    Last,
    PageUp,
    PageDown,
}

/// Where the highlight starts when a list opens.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum StartAt {
    #[default]
    Selected,
    First,
    Last,
}

/// Which keys a host hands to the list.
#[derive(Clone, Copy, Debug)]
pub(super) struct NavKeys {
    /// Home and End move the highlight to the first and last option (a text
    /// field keeps them for its caret).
    pub home_end: bool,
    /// PageUp and PageDown move the highlight by a page. A text field has no
    /// use for them, so a combobox can take these without taking Home and End.
    pub page: bool,
    /// Ctrl+N, Ctrl+P, Ctrl+J and Ctrl+K move it too (cmdk `vimBindings`).
    pub vim: bool,
}

/// Consume the navigation keys and return the step they ask for. Call it
/// before any widget that would read the same keys is created.
pub(super) fn take_nav(ctx: &Context, keys: NavKeys) -> Option<Nav> {
    if crate::keyboard::composing(ctx) {
        return None;
    }
    let nav = ctx.input_mut(|i| {
        let mut take = |m: Modifiers, k: Key| i.consume_key(m, k);
        if take(Modifiers::NONE, Key::ArrowDown)
            || (keys.vim && (take(Modifiers::CTRL, Key::N) || take(Modifiers::CTRL, Key::J)))
        {
            Some(Nav::Next)
        } else if take(Modifiers::NONE, Key::ArrowUp)
            || (keys.vim && (take(Modifiers::CTRL, Key::P) || take(Modifiers::CTRL, Key::K)))
        {
            Some(Nav::Prev)
        } else if keys.home_end && take(Modifiers::NONE, Key::Home) {
            Some(Nav::First)
        } else if keys.home_end && take(Modifiers::NONE, Key::End) {
            Some(Nav::Last)
        } else if keys.page && take(Modifiers::NONE, Key::PageUp) {
            Some(Nav::PageUp)
        } else if keys.page && take(Modifiers::NONE, Key::PageDown) {
            Some(Nav::PageDown)
        } else {
            None
        }
    });
    if nav.is_some() {
        // egui would also move widget focus on an arrow key.
        ctx.memory_mut(|m| m.move_focus(egui::FocusDirection::None));
    }
    nav
}

/// Whether a printable character was typed this pass.
pub(super) fn typed_text(ctx: &Context) -> bool {
    ctx.input(|i| {
        !i.modifiers.command
            && i.events
                .iter()
                .any(|e| matches!(e, egui::Event::Text(s) if !s.trim().is_empty()))
    })
}

fn step(nav: Nav, cur: usize, n: usize, wrap: bool, page: usize) -> usize {
    let last = n.saturating_sub(1);
    match nav {
        Nav::Next if cur >= last => {
            if wrap {
                0
            } else {
                last
            }
        }
        Nav::Next => cur + 1,
        Nav::Prev if cur == 0 => {
            if wrap {
                last
            } else {
                0
            }
        }
        Nav::Prev => cur - 1,
        Nav::First => 0,
        Nav::Last => last,
        Nav::PageUp => cur.saturating_sub(page),
        Nav::PageDown => (cur + page).min(last),
    }
}

/// How far to bring the highlighted row into view.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Reveal {
    #[default]
    Idle,
    Nearest,
}

/// The highlight, kept between passes while the list is open.
#[derive(Clone, Copy, Debug, Default)]
struct Cursor {
    hl: Option<usize>,
    reveal: Reveal,
    start: StartAt,
}

/// One row the list drew this pass.
#[derive(Clone, Debug)]
pub(super) struct RowRec {
    pub id: Id,
    pub label: String,
    pub enabled: bool,
    pub selected: bool,
}

/// What one pass of the list gathered.
#[derive(Clone, Debug, Default)]
struct Frame {
    hl: Option<usize>,
    reveal: Reveal,
    activate: bool,
    pointer_moved: bool,
    nav: Option<Nav>,
    rows: Vec<RowRec>,
    widest: f32,
    picked: Option<usize>,
    hover: Option<usize>,
    selected_centre: Option<f32>,
    scrolled_to_selected: bool,
}

/// What a finished pass decided.
#[derive(Clone, Debug, Default)]
pub(super) struct Outcome {
    /// The row chosen by a click or by an activation key.
    pub picked: Option<usize>,
    /// The highlighted row.
    pub highlighted: Option<usize>,
    pub rows: Vec<RowRec>,
    /// Centre of the selected row, relative to the top of the surface.
    pub selected_centre: Option<f32>,
}

/// What a row shows.
#[derive(Clone, Copy, Debug)]
pub(super) struct OptionSpec<'a> {
    pub label: &'a str,
    pub icon: Option<&'a str>,
    pub description: Option<&'a str>,
    pub selected: bool,
    pub enabled: bool,
    /// Reserve and paint the check mark column.
    pub check: bool,
    /// A muted hint at the end of the row (a keyboard shortcut).
    pub hint: Option<&'a str>,
}

/// What drawing a row returned.
pub(super) struct RowOut {
    pub response: Response,
    pub picked: bool,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct List {
    pub id: Id,
}

fn cursor_key(id: Id) -> Id {
    id.with("tokito_ui.list_cursor")
}

fn frame_key(id: Id) -> Id {
    id.with("tokito_ui.list_frame")
}

fn current_key() -> Id {
    Id::unique("tokito_ui.current_list")
}

/// Forget the highlight, so the next time the list opens it starts afresh.
pub(super) fn reset(ctx: &Context, id: Id) {
    ctx.data_mut(|d| d.remove::<Cursor>(cursor_key(id)));
}

/// Choose where the highlight starts the next time the list is shown.
pub(super) fn open_at(ctx: &Context, id: Id, start: StartAt) {
    ctx.data_mut(|d| {
        d.insert_temp(
            cursor_key(id),
            Cursor {
                start,
                ..Default::default()
            },
        )
    });
}

/// Start the highlight afresh on the first option and scroll it into view
/// once it is placed: the rows changed under it (a search query changed).
pub(super) fn restart_at_first(ctx: &Context, id: Id) {
    ctx.data_mut(|d| {
        d.insert_temp(
            cursor_key(id),
            Cursor {
                hl: None,
                reveal: Reveal::Nearest,
                start: StartAt::First,
            },
        )
    });
}

/// Start a pass over the open list `id`. `nav` and `activate` are what the
/// host consumed this pass.
pub(super) fn begin(ctx: &Context, id: Id, nav: Option<Nav>, activate: bool) -> List {
    let cursor = ctx
        .data(|d| d.get_temp::<Cursor>(cursor_key(id)))
        .unwrap_or_default();
    let moved = ctx.input(|i| i.pointer.delta() != egui::Vec2::ZERO);
    let frame = Frame {
        hl: cursor.hl,
        reveal: cursor.reveal,
        activate,
        pointer_moved: moved,
        nav,
        ..Default::default()
    };
    ctx.data_mut(|d| d.insert_temp(frame_key(id), frame));
    List { id }
}

/// The list the legacy option functions draw into, if one is being built.
pub(super) fn current(ctx: &Context) -> Option<List> {
    ctx.data(|d| d.get_temp::<Id>(current_key()))
        .map(|id| List { id })
}

/// The outer width of a popup for this list: at least `min`, as wide as the
/// widest row of the previous pass, never past the cap.
pub(super) fn width(ctx: &Context, t: &Tokens, id: Id, min: f32, inset_x: f32) -> f32 {
    let now = ctx.cumulative_pass_nr();
    let widest = ctx
        .data(|d| d.get_temp::<(f32, u64)>(id.with("tokito_ui.list_widest")))
        .filter(|(_, pass)| now.saturating_sub(*pass) <= 2)
        .map_or(0.0, |(w, _)| w);
    let gutter = 2.0 * (t.spacing.s2 + t.sizes.stroke);
    let cap = t
        .sizes
        .menu_max_width
        .min(ctx.content_rect().width() - gutter)
        .max(min);
    (widest + inset_x).clamp(min, cap)
}

impl List {
    fn with<R>(&self, ctx: &Context, edit: impl FnOnce(&mut Frame) -> R) -> R {
        ctx.data_mut(|d| edit(d.get_temp_mut_or_default::<Frame>(frame_key(self.id))))
    }

    /// Lay out `add` in a column of rows that scrolls past `max_height`, and
    /// remember the widest row for the popup's next width.
    pub fn surface<R>(
        self,
        ui: &mut Ui,
        t: &Tokens,
        max_height: f32,
        add: impl FnOnce(&mut Ui) -> R,
    ) -> R {
        let ctx = ui.ctx().clone();
        ctx.data_mut(|d| d.insert_temp(current_key(), self.id));
        ui.spacing_mut().item_spacing.y = 0.0;
        let out = ui
            .scope(|ui| {
                ui.spacing_mut().scroll = egui::style::ScrollStyle {
                    bar_width: t.sizes.scrollbar_width,
                    dormant_handle_opacity: t.opacity.scroll_handle,
                    dormant_background_opacity: 0.0,
                    ..egui::style::ScrollStyle::thin()
                };
                let w = &mut ui.visuals_mut().widgets;
                w.inactive.bg_fill = t.colors.border_strong;
                w.hovered.bg_fill = t.colors.muted_foreground;
                w.active.bg_fill = t.colors.muted_foreground;
                egui::ScrollArea::vertical()
                    .id_salt(self.id.with("scroll"))
                    .max_height(max_height)
                    .auto_shrink([false, true])
                    .scroll_bar_visibility(
                        egui::scroll_area::ScrollBarVisibility::VisibleWhenNeeded,
                    )
                    .show(ui, add)
                    .inner
            })
            .inner;
        ctx.data_mut(|d| d.remove::<Id>(current_key()));
        let widest = self.with(&ctx, |f| f.widest);
        let now = ctx.cumulative_pass_nr();
        let key = self.id.with("tokito_ui.list_widest");
        let known = ctx.data(|d| d.get_temp::<(f32, u64)>(key));
        if known.is_none_or(|(w, _)| (w - widest).abs() > 0.5) {
            ctx.request_repaint();
        }
        ctx.data_mut(|d| d.insert_temp(key, (widest, now)));
        out
    }

    /// Draw one option row.
    pub fn option(self, ui: &mut Ui, t: &Tokens, spec: OptionSpec<'_>) -> RowOut {
        let ctx = ui.ctx().clone();
        let idx = self.with(&ctx, |f| f.rows.len());
        let id = self.id.with(("option", idx));
        let rtl = crate::theme::is_rtl(&ctx);
        let label_g = weighted_galley(
            ui,
            spec.label,
            t.typography.label,
            t.typography.weight_regular,
            Color32::PLACEHOLDER,
        );
        let desc_g = spec.description.map(|d| {
            weighted_galley(
                ui,
                d,
                t.typography.small,
                t.typography.weight_regular,
                Color32::PLACEHOLDER,
            )
        });
        let hint_g = spec.hint.map(|h| {
            weighted_galley(
                ui,
                h,
                t.typography.small,
                t.typography.weight_regular,
                Color32::PLACEHOLDER,
            )
        });
        let lead = spec.icon.map_or(0.0, |_| t.sizes.icon_md + t.spacing.s2_5);
        let check_w = if spec.check {
            t.spacing.s2_5 + t.sizes.icon_md
        } else {
            0.0
        };
        let tail = check_w + hint_g.as_ref().map_or(0.0, |g| t.spacing.s2_5 + g.size().x);
        let text_w = label_g
            .size()
            .x
            .max(desc_g.as_ref().map_or(0.0, |g| g.size().x));
        let natural = t.spacing.s2 * 2.0 + lead + text_w + tail;
        let height =
            t.sizes.menu_row_height + desc_g.as_ref().map_or(0.0, |g| g.size().y + t.spacing.half);
        let (rect, _) = ui.allocate_exact_size(
            crate::focus::target(t, vec2(ui.available_width(), height)),
            Sense::hover(),
        );
        let sense = if spec.enabled {
            Sense::CLICK
        } else {
            Sense::hover()
        };
        let response = ui.interact(rect, id, sense);
        crate::a11y::describe(&response, Role::ListBoxOption, spec.label);
        crate::a11y::node(&response, |n| {
            n.set_selected(spec.selected);
            if let Some(d) = spec.description {
                n.set_description(crate::a11y::name(d));
            }
        });
        if !spec.enabled {
            crate::a11y::disabled(&response);
        }
        let (hl, reveal, activate, moved) =
            self.with(&ctx, |f| (f.hl, f.reveal, f.activate, f.pointer_moved));
        let highlighted = spec.enabled && hl.map_or(spec.selected, |h| h == idx);
        if spec.enabled {
            match hl {
                Some(h) if h == idx && reveal == Reveal::Nearest => {
                    // At once, and before anything is shown: the area takes the
                    // new offset after its rows are drawn, so a pass that is
                    // shown now would leave the highlight a row off the list.
                    response.scroll_to_me_animation(None, ScrollAnimation::none());
                    ctx.request_discard("the list scrolled to its highlight");
                    self.with(&ctx, |f| f.reveal = Reveal::Idle);
                }
                None if spec.selected
                    && !self.with(&ctx, |f| {
                        std::mem::replace(&mut f.scrolled_to_selected, true)
                    }) =>
                {
                    // Bring the selection near the middle, with a row's top on
                    // the viewport's top edge: a row cut off there reads as a
                    // blank band, where a row cut off at the bottom still shows.
                    let view = ui.clip_rect().height();
                    let above = (((view - rect.height()) / 2.0) / rect.height())
                        .floor()
                        .max(0.0);
                    ui.scroll_to_rect_animation(
                        rect.translate(vec2(0.0, -above * rect.height())),
                        Some(egui::Align::TOP),
                        ScrollAnimation::none(),
                    );
                }
                _ => {}
            }
        }
        let picked =
            spec.enabled && (response.clicked() || (activate && hl.is_some_and(|h| h == idx)));
        let hover = spec.enabled && moved && response.hovered();
        self.with(&ctx, |f| {
            if hover {
                f.hover = Some(idx);
            }
            if picked {
                f.picked = Some(idx);
            }
            if spec.selected && f.selected_centre.is_none() {
                f.selected_centre = Some(rect.center().y);
            }
            f.widest = f.widest.max(natural);
            f.rows.push(RowRec {
                id,
                label: spec.label.to_owned(),
                enabled: spec.enabled,
                selected: spec.selected,
            });
        });

        let flow = Flow::new(rect, rtl);
        if highlighted {
            let fill = if response.is_pointer_button_down_on() {
                t.colors.row_selected
            } else {
                t.colors.row_hover
            };
            ui.painter().rect_filled(rect, t.radius.rounding_sm(), fill);
        }
        let ink = if spec.enabled {
            t.colors.foreground
        } else {
            t.colors.disabled_foreground
        };
        let muted = if spec.enabled {
            t.colors.muted_foreground
        } else {
            t.colors.disabled_foreground
        };
        let mut x = t.spacing.s2;
        let cy = rect.center().y;
        if let Some(glyph) = spec.icon {
            ui.painter().text(
                pos2(flow.at(x + t.sizes.icon_md / 2.0), cy),
                Align2::CENTER_CENTER,
                glyph,
                icons::font(t.sizes.icon_md),
                if spec.enabled {
                    t.colors.subtle_foreground
                } else {
                    t.colors.disabled_foreground
                },
            );
            x += t.sizes.icon_md + t.spacing.s2_5;
        }
        let room = rect.width() - x - t.spacing.s2 - tail;
        let cut = label_g.size().x > room + 0.5;
        let label_g = if cut {
            elided_weighted_galley(
                ui,
                spec.label,
                t.typography.label,
                t.typography.weight_regular,
                Color32::PLACEHOLDER,
                room,
            )
        } else {
            label_g
        };
        let block = label_g.size().y + desc_g.as_ref().map_or(0.0, |g| g.size().y + t.spacing.half);
        let top = cy - block / 2.0;
        let label_h = label_g.size().y;
        paint_galley(ui, &flow, x, top, label_g, ink);
        if let Some(g) = desc_g {
            paint_galley(ui, &flow, x, top + label_h + t.spacing.half, g, muted);
        }
        if let Some(g) = hint_g {
            let off = t.spacing.s2 + check_w;
            let y = cy - g.size().y / 2.0;
            let x = if rtl {
                flow.at_end(off)
            } else {
                flow.at_end(off) - g.size().x
            };
            ui.painter().galley(pos2(x, y), g, muted);
        }
        if spec.check && spec.selected {
            ui.painter().text(
                pos2(flow.at_end(t.spacing.s2 + t.sizes.icon_md / 2.0), cy),
                Align2::CENTER_CENTER,
                icons::ph::CHECK,
                icons::font(t.sizes.icon_md),
                t.colors.primary,
            );
        }
        if spec.enabled && response.hovered() {
            ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        let response = if cut {
            response.on_hover_text(spec.label)
        } else {
            response
        };
        RowOut { response, picked }
    }

    /// Finish the pass: move the highlight, point the owner at it and report
    /// what was chosen. `owner` is the widget that keeps focus.
    pub fn end(self, ctx: &Context, t: &Tokens, owner: Id, wrap: bool, typeahead: bool) -> Outcome {
        let frame = ctx
            .data_mut(|d| d.remove_temp::<Frame>(frame_key(self.id)))
            .unwrap_or_default();
        let start = ctx
            .data(|d| d.get_temp::<Cursor>(cursor_key(self.id)))
            .map_or(StartAt::Selected, |c| c.start);
        let enabled: Vec<usize> = frame
            .rows
            .iter()
            .enumerate()
            .filter_map(|(i, r)| r.enabled.then_some(i))
            .collect();
        let selected = frame.rows.iter().position(|r| r.selected && r.enabled);
        let current = frame.hl.filter(|h| enabled.contains(h)).or(match start {
            StartAt::Selected => selected.or_else(|| enabled.first().copied()),
            StartAt::First => enabled.first().copied(),
            StartAt::Last => enabled.last().copied(),
        });
        // An activation key in the same pass as a restart (text typed, then
        // Enter): the first row is on screen, so it is the one picked.
        let picked = frame.picked.or_else(|| {
            (frame.activate && frame.hl.is_none() && start == StartAt::First)
                .then_some(current)
                .flatten()
        });
        let mut hl = current;
        let mut reveal = frame.reveal;
        if let Some(pos) = current.and_then(|c| enabled.iter().position(|&i| i == c)) {
            let labels: Vec<&str> = enabled
                .iter()
                .map(|&i| frame.rows[i].label.as_str())
                .collect();
            let next = frame
                .nav
                .map(|nav| step(nav, pos, enabled.len(), wrap, t.keyboard.page_size))
                .or_else(|| {
                    typeahead
                        .then(|| crate::keyboard::typeahead(ctx, self.id, &labels, pos))
                        .flatten()
                });
            if let Some(next) = next {
                hl = Some(enabled[next]);
                reveal = Reveal::Nearest;
            }
        }
        if let Some(h) = frame.hover {
            hl = Some(h);
        }
        if hl != frame.hl || reveal != frame.reveal {
            ctx.request_repaint();
        }
        ctx.data_mut(|d| d.insert_temp(cursor_key(self.id), Cursor { hl, reveal, start }));
        if let Some(row) = hl.and_then(|h| frame.rows.get(h)) {
            crate::a11y::set_active_descendant(ctx, owner, row.id);
        }
        Outcome {
            picked,
            highlighted: hl,
            rows: frame.rows,
            selected_centre: frame.selected_centre,
        }
    }
}

/// Horizontal placement that mirrors under right-to-left.
pub(super) struct Flow {
    rect: Rect,
    rtl: bool,
}

impl Flow {
    pub fn new(rect: Rect, rtl: bool) -> Self {
        Self { rect, rtl }
    }
    /// The x that lies `offset` in from the start edge.
    pub fn at(&self, offset: f32) -> f32 {
        if self.rtl {
            self.rect.right() - offset
        } else {
            self.rect.left() + offset
        }
    }
    /// The x that lies `offset` in from the end edge.
    pub fn at_end(&self, offset: f32) -> f32 {
        if self.rtl {
            self.rect.left() + offset
        } else {
            self.rect.right() - offset
        }
    }
}

pub(super) fn paint_galley(
    ui: &Ui,
    flow: &Flow,
    offset: f32,
    top: f32,
    galley: std::sync::Arc<egui::Galley>,
    ink: Color32,
) {
    let x = if flow.rtl {
        flow.at(offset) - galley.size().x
    } else {
        flow.at(offset)
    };
    ui.painter().galley(pos2(x, top), galley, ink);
}
