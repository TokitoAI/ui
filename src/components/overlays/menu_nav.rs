//! The state of the menu being built: its rows for arrow keys and
//! typeahead, the width it settles at, a pending keyboard focus and the
//! submenu it has open.
//!
//! A submenu is drawn inside its parent's content, so the frames form a stack.
use crate::Tokens;
use egui::{Context, Id, Rect, Ui};

/// How one menu being built behaves.
#[derive(Clone, Copy, Debug)]
pub(crate) struct MenuOptions {
    /// Lay the menu out at the widest row of the previous pass.
    pub grow: bool,
    /// A click on a row closes the menu.
    pub close_on_click: bool,
    /// A pointer moving over a row focuses it.
    pub hover_focus: bool,
    /// The widget that opened the menu, which also receives arrow keys that
    /// start navigation.
    pub trigger: Option<Id>,
    /// The most content width the menu may take: the room beside its anchor
    /// for a submenu, so it never covers its parent row.
    pub max_inner: Option<f32>,
}

/// A row that arrow keys and typeahead can reach.
#[derive(Clone, Debug)]
pub(super) struct RowRef {
    pub(super) id: Id,
    pub(super) label: String,
}

/// The menu being built, and what its rows measured.
#[derive(Clone, Debug)]
pub(super) struct MenuFrame {
    popup: Id,
    pub(super) options: MenuOptions,
    /// The widest natural row width seen so far this frame.
    pub(super) widest: f32,
    /// The content width this frame was laid out at.
    used: f32,
    pub(super) rows: Vec<RowRef>,
    /// A row the pointer moved over this pass.
    pub(super) hovered: Option<Id>,
}

/// Menus being built, innermost last: a submenu is drawn inside its parent.
fn frames_key() -> Id {
    Id::unique("tokito_ui.menu_frames")
}

pub(super) fn with_frame<R>(ctx: &Context, f: impl FnOnce(&mut MenuFrame) -> R) -> Option<R> {
    ctx.data_mut(|d| {
        d.get_temp_mut_or_default::<Vec<MenuFrame>>(frames_key())
            .last_mut()
            .map(f)
    })
}

fn menu_changed_key(popup: Id) -> Id {
    popup.with("tokito_ui_menu_changed")
}

fn menu_widest_key(popup: Id) -> Id {
    popup.with("tokito_ui_menu_widest")
}

/// A keyboard focus request for a menu that was just opened.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum MenuFocus {
    First,
    Last,
}

fn pending_key(popup: Id) -> Id {
    popup.with("tokito_ui.menu_pending_focus")
}

/// Ask the menu `popup` to focus its first or last row once it draws.
pub(crate) fn request_menu_focus(ctx: &Context, popup: Id, focus: MenuFocus) {
    ctx.data_mut(|d| d.insert_temp(pending_key(popup), focus));
    ctx.request_repaint();
}

/// The submenu a menu has open.
#[derive(Clone, Copy, Debug)]
pub(crate) struct SubSlot {
    pub sub: Id,
    pub trigger: Id,
    pub rect: Rect,
}

fn slot_key(popup: Id) -> Id {
    popup.with("tokito_ui.menu_open_sub")
}

pub(crate) fn open_sub(ctx: &Context, popup: Id) -> Option<SubSlot> {
    ctx.data(|d| d.get_temp(slot_key(popup)))
}

pub(crate) fn set_open_sub(ctx: &Context, popup: Id, slot: Option<SubSlot>) {
    ctx.data_mut(|d| match slot {
        Some(s) => {
            d.insert_temp(slot_key(popup), s);
        }
        None => {
            d.remove::<SubSlot>(slot_key(popup));
        }
    });
}

/// The pass in which a menu row last held keyboard focus.
pub(super) fn focus_pass_key() -> Id {
    Id::unique("tokito_ui.menu_focus_pass")
}

/// Whether a menu row holds keyboard focus now.
pub(crate) fn menu_has_focus(ctx: &Context) -> bool {
    ctx.data(|d| d.get_temp::<u64>(focus_pass_key())) == Some(ctx.cumulative_pass_nr())
}

/// Start the content of the popup `popup` whose least content width is
/// `inner_w`. The menu is laid out at the widest row of the *previous* frame,
/// clamped to the menu and viewport bounds, so it grows for a long label, shrinks when the
/// label goes, and is the same width from the first frame it is drawn (no
/// frame at the old size). A width remembered from a popup that has since
/// closed is dropped. Pair with [`menu_end`].
pub(crate) fn begin(ui: &mut Ui, t: &Tokens, popup: Id, inner_w: f32, options: MenuOptions) {
    let ctx = ui.ctx().clone();
    let mut used = inner_w;
    if options.grow {
        let now = ctx.cumulative_pass_nr();
        let prev = ctx
            .data(|d| d.get_temp::<(f32, u64)>(menu_widest_key(popup)))
            .filter(|(_, pass)| now.saturating_sub(*pass) <= 2)
            .map_or(0.0, |(w, _)| w);
        used = prev.clamp(inner_w, width_cap(&ctx, t, inner_w, &options));
        ui.set_width(used);
    }
    ctx.data_mut(|d| {
        d.get_temp_mut_or_default::<Vec<MenuFrame>>(frames_key())
            .push(MenuFrame {
                popup,
                options,
                widest: 0.0,
                used,
                rows: Vec::new(),
                hovered: None,
            });
    });
}

/// The widest a menu lays out: the token maximum, less the viewport gutters
/// and menu frame, and no wider than `options.max_inner`; never under `inner_w`.
fn width_cap(ctx: &Context, t: &Tokens, inner_w: f32, options: &MenuOptions) -> f32 {
    super::popup::menu_inner_width(t.sizes.menu_max_width, t)
        .min(ctx.content_rect().width() - 2.0 * (t.spacing.s2 + t.spacing.s1 + t.sizes.stroke))
        .min(options.max_inner.unwrap_or(f32::INFINITY))
        .max(inner_w)
}

/// Finish the popup `popup` started with `begin`: move focus by arrow
/// keys, Home/End and typeahead, close a submenu the pointer left, and
/// remember the widest row for the next frame. When the width it would now use differs from the
/// width this frame used, redo the pass at the new width (`request_discard`),
/// so the first frame anyone sees is already right: a reopened popup is
/// positioned from its stored size, and a frame drawn at the old width would
/// show a cut label, or stick out past a right-aligned trigger. If egui will not
/// redo the pass (its last allowed one), ask for another frame instead.
pub(crate) fn menu_end(ui: &mut Ui, t: &Tokens, popup: Id, inner_w: f32) {
    let ctx = ui.ctx().clone();
    let Some(frame) = ctx.data_mut(|d| {
        d.get_temp_mut_or_default::<Vec<MenuFrame>>(frames_key())
            .pop()
    }) else {
        return;
    };
    debug_assert_eq!(frame.popup, popup);
    if frame.options.grow {
        settle_width(ui, t, &frame, inner_w);
    }
    // A submenu's trigger is a row of the menu around it: Up/Down there move
    // through that menu (APG), so only a top-level menu takes them from its
    // trigger.
    let trigger_is_parent_row = frame.options.trigger.is_some_and(|trigger| {
        ctx.data_mut(|d| {
            d.get_temp_mut_or_default::<Vec<MenuFrame>>(frames_key())
                .last()
                .is_some_and(|parent| parent.rows.iter().any(|r| r.id == trigger))
        })
    });
    // A pass egui redoes sees the same keys again: navigate in the last one.
    if !ctx.will_discard() {
        navigate(&ctx, &frame, trigger_is_parent_row);
        close_unwanted_submenu(&ctx, &frame);
    }
}

/// Remember the widest row, and redo the pass when the width changed.
fn settle_width(ui: &mut Ui, t: &Tokens, frame: &MenuFrame, inner_w: f32) {
    let ctx = ui.ctx().clone();
    let popup = frame.popup;
    let mut want = frame
        .widest
        .clamp(inner_w, width_cap(&ctx, t, inner_w, &frame.options));
    let now = ctx.cumulative_pass_nr();
    // Two menus sharing one id in one pass (two triggers) agree on the wider.
    ctx.data_mut(|d| {
        if let Some((w, pass)) = d.get_temp::<(f32, u64)>(menu_widest_key(popup)) {
            if pass == now {
                want = want.max(w);
            }
        }
        d.insert_temp(menu_widest_key(popup), (want, now));
    });
    if (want - frame.used).abs() > 0.5 {
        // A width that flips back on the very next pass (a label that changes
        // with every pass) would redo forever: change it at most once in two
        // passes, and keep the width in use meanwhile.
        let last = ctx
            .data(|d| d.get_temp::<u64>(menu_changed_key(popup)))
            .unwrap_or(0);
        if last != 0 && now.saturating_sub(last) <= 1 {
            ctx.data_mut(|d| d.insert_temp(menu_widest_key(popup), (frame.used, now)));
            return;
        }
        ctx.data_mut(|d| d.insert_temp(menu_changed_key(popup), now));
        if want > frame.used {
            // Size the area at the new width now, so the redone pass is placed for it.
            ui.set_min_width(want);
        }
        ctx.request_discard("menu width");
        if !ctx.will_discard() {
            ctx.request_repaint();
        }
    }
}

/// Arrow keys, Home/End and typeahead over the rows of `frame`; a pending
/// focus request from a keyboard open; and Up/Down from no row, or from the
/// trigger unless it is a row of a parent menu.
fn navigate(ctx: &Context, frame: &MenuFrame, trigger_is_parent_row: bool) {
    let rows = &frame.rows;
    let pending = ctx.data(|d| d.get_temp::<MenuFocus>(pending_key(frame.popup)));
    if rows.is_empty() {
        return;
    }
    let focus = |i: usize| ctx.memory_mut(|m| m.request_focus(rows[i].id));
    if let Some(pending) = pending {
        let want = rows[if pending == MenuFocus::First {
            0
        } else {
            rows.len() - 1
        }]
        .id;
        // Keep asking until focus lands on that row: a pass egui redoes for
        // the menu's width forgets the request made in it, and egui's own
        // arrow-key focus move may have picked another row.
        if ctx.memory(|m| m.focused()) == Some(want) {
            clear_menu_focus(ctx, frame.popup);
        } else {
            ctx.memory_mut(|m| m.request_focus(want));
            ctx.request_repaint();
        }
        return;
    }
    let focused = ctx.memory(|m| m.focused());
    if let Some(index) = focused.and_then(|id| rows.iter().position(|r| r.id == id)) {
        let labels: Vec<_> = rows.iter().map(|r| r.label.as_str()).collect();
        if let Some(next) = crate::keyboard::Roving::new(crate::keyboard::Axis::Vertical)
            .navigate_labels(ctx, frame.popup, &labels, index)
        {
            focus(next);
            // Focus left the row whose submenu is open: the submenu closes.
            if let Some(slot) = open_sub(ctx, frame.popup).filter(|s| s.trigger != rows[next].id) {
                super::engine::set_open(ctx, slot.sub, false);
                set_open_sub(ctx, frame.popup, None);
            }
        }
    } else if (focused.is_none() || (focused == frame.options.trigger && !trigger_is_parent_row))
        && !crate::keyboard::composing(ctx)
    {
        let key = ctx.input_mut(|i| {
            use egui::{Key, Modifiers};
            if i.consume_key(Modifiers::NONE, Key::ArrowDown) {
                Some(0)
            } else if i.consume_key(Modifiers::NONE, Key::ArrowUp) {
                Some(rows.len() - 1)
            } else {
                None
            }
        });
        if let Some(i) = key {
            focus(i);
        }
    }
}

/// Close the open submenu when the pointer moved onto another row and is
/// not heading for the submenu (the safe triangle).
fn close_unwanted_submenu(ctx: &Context, frame: &MenuFrame) {
    let Some(slot) = open_sub(ctx, frame.popup) else {
        return;
    };
    let Some(hovered) = frame.hovered else {
        return;
    };
    if hovered != slot.trigger && !ctx.input(|i| i.pointer.is_moving_towards_rect(&slot.rect)) {
        super::engine::set_open(ctx, slot.sub, false);
        set_open_sub(ctx, frame.popup, None);
    }
}

/// Record a row's natural width for the menu being built, if any.
pub(super) fn menu_measure(ctx: &Context, natural: f32) {
    with_frame(ctx, |f| f.widest = f.widest.max(natural));
}

/// Whether keyboard focus is on a row of the menu being built.
pub(super) fn frame_focused(ctx: &Context) -> bool {
    let focused = ctx.memory(|m| m.focused());
    with_frame(ctx, |f| f.rows.iter().any(|r| Some(r.id) == focused)).unwrap_or(false)
}

/// Forget a keyboard focus request for a menu that did not draw.
pub(crate) fn clear_menu_focus(ctx: &Context, popup: Id) {
    ctx.data_mut(|d| d.remove::<MenuFocus>(pending_key(popup)));
}
