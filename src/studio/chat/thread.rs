//! Conversation rows for the sidebar: one row, and a list that is a single
//! Tab stop.
//!
//! Reach for [`thread_list`] with [`ThreadRowOptions`] inside a
//! [`conversation_sidebar`](crate::studio::conversation_sidebar). Use
//! [`thread_row`] for a quick row with no list around it.

use crate::studio::labels::StudioLabels;
use crate::studio::roving::TabStop;
use crate::tokens::Tokens;
use crate::{icons, lerp_color};
use egui::{pos2, vec2, Color32, Response, Sense, Stroke, TextStyle, Ui, Vec2};

type Actions<'a> = Box<dyn FnOnce(&mut Ui) + 'a>;

/// Options for [`thread_row_with`] and [`ThreadList::row`]. Start with
/// [`ThreadRowOptions::new`] and chain the setters.
#[must_use]
#[non_exhaustive]
pub struct ThreadRowOptions<'a> {
    title: &'a str,
    preview: &'a str,
    time: &'a str,
    selected: bool,
    workshop: bool,
    unread: bool,
    busy: bool,
    disabled: bool,
    actions: Option<Actions<'a>>,
    /// `false` for a row that is not its list's Tab stop.
    tab_stop: bool,
}

impl<'a> ThreadRowOptions<'a> {
    /// Start a row with its `title` and nothing else: no preview, no time,
    /// not selected, not disabled.
    pub fn new(title: &'a str) -> Self {
        Self {
            title,
            preview: "",
            time: "",
            selected: false,
            workshop: false,
            unread: false,
            busy: false,
            disabled: false,
            actions: None,
            tab_stop: true,
        }
    }
    /// Set the muted one-line snippet under the title. Whitespace runs
    /// collapse to one space and a long snippet is cut with an ellipsis.
    pub fn preview(mut self, preview: &'a str) -> Self {
        self.preview = preview;
        self
    }
    /// Set the relative time ("2h") at the end of the title line. A busy row
    /// shows a spinner instead.
    pub fn time(mut self, time: &'a str) -> Self {
        self.time = time;
        self
    }
    /// The conversation that is open. Assistive technology hears it as the
    /// current item.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }
    /// The cross-design Workshop thread: a globe glyph before the title.
    pub fn workshop(mut self, workshop: bool) -> Self {
        self.workshop = workshop;
        self
    }
    /// Mark the conversation as having unread replies: an accent dot after
    /// the title, and the preview and time read as "unread" to assistive
    /// technology.
    pub fn unread(mut self, unread: bool) -> Self {
        self.unread = unread;
        self
    }
    /// A turn is running in this conversation: a spinner replaces the time.
    pub fn busy(mut self, busy: bool) -> Self {
        self.busy = busy;
        self
    }
    /// Make the row inert: it does not click, takes no focus, and is drawn
    /// dimmed.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    /// A slot at the row's end for its actions, such as a `...` menu button.
    /// It is a sibling of the row button, so the row stays one plain button.
    pub fn actions(mut self, actions: impl FnOnce(&mut Ui) + 'a) -> Self {
        self.actions = Some(Box::new(actions));
        self
    }
}

/// What [`thread_row_with`] returns.
#[must_use]
pub struct ThreadRowResponse {
    /// The row button: `clicked()` opens the conversation.
    pub response: Response,
}

/// Draw one row in the [`conversation_sidebar`](crate::studio::conversation_sidebar) list.
///
/// Two-line layout: title (bold when `selected`) + relative time on top,
/// muted preview snippet underneath. Set `workshop = true` to paint a globe
/// glyph beside the title for the cross-design Workshop thread. `clicked()`
/// on the returned [`Response`] opens the conversation. This is the short
/// form of [`thread_row_with`], which also covers unread, busy, disabled and
/// an actions slot; see it for keyboard and accessibility.
///
/// ```
/// # use tokito_ui::{studio::thread_row, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// let row = thread_row(ui, &t, "Power budget", "12 V rail looks tight", "2h", true, false);
/// assert!(!row.clicked());
/// # });
/// ```
pub fn thread_row(
    ui: &mut Ui,
    t: &Tokens,
    title: &str,
    preview: &str,
    time: &str,
    selected: bool,
    workshop: bool,
) -> Response {
    let id = ui.next_auto_id();
    thread_row_with(
        ui,
        t,
        id,
        ThreadRowOptions::new(title)
            .preview(preview)
            .time(time)
            .selected(selected)
            .workshop(workshop),
    )
    .response
}

/// A conversation row with unread, busy, disabled and an actions slot.
///
/// The row is a button named by its title and described by its preview and
/// time; the open conversation is marked as the current item (WAI-ARIA
/// `aria-current`), not as a selection. Enter and Space open it. Inside a
/// [`thread_list`] the rows are one Tab stop with Up, Down, Home and End moving
/// focus.
///
/// ```
/// # use tokito_ui::studio::*;
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// let row = thread_row_with(ui, &t, "r1", ThreadRowOptions::new("Power budget").preview("12 V rail").selected(true));
/// assert!(!row.response.clicked());
/// # });
/// ```
pub fn thread_row_with(
    ui: &mut Ui,
    t: &Tokens,
    id_salt: impl std::hash::Hash + std::fmt::Debug,
    opts: ThreadRowOptions<'_>,
) -> ThreadRowResponse {
    let ThreadRowOptions {
        title,
        preview,
        time,
        selected,
        workshop,
        unread,
        busy,
        disabled,
        actions,
        tab_stop,
    } = opts;
    let id = ui.make_persistent_id(id_salt);
    let rtl = crate::theme::is_rtl(ui.ctx());
    let h = t.sizes.row_height_lg;
    let slot_w = if actions.is_some() {
        t.sizes.target_size + t.spacing.s1
    } else {
        0.0
    };
    let full = ui.available_width();
    let (outer, _) = ui.allocate_exact_size(crate::focus::target(t, vec2(full, h)), Sense::hover());
    let rect = if rtl {
        egui::Rect::from_min_max(pos2(outer.left() + slot_w, outer.top()), outer.max)
    } else {
        egui::Rect::from_min_max(outer.min, pos2(outer.right() - slot_w, outer.bottom()))
    };
    let sense = if disabled {
        Sense::hover()
    } else if tab_stop {
        Sense::click()
    } else {
        // Not the list's Tab stop: reached with the arrow keys.
        Sense::CLICK
    };
    let response = ui.interact(rect, id, sense);
    crate::focus::ring(ui, &response);
    let description = [preview, time]
        .iter()
        .filter(|s| !s.is_empty())
        .copied()
        .collect::<Vec<_>>()
        .join(", ");
    let description = if unread {
        crate::studio::labels::fill(
            &StudioLabels::get(ui.ctx()).unread,
            &[("description", &description)],
        )
    } else {
        description
    };
    response.widget_info(|| crate::a11y::labelled(egui::Role::Button, !disabled, title));
    crate::a11y::node(&response, |n| {
        if !description.is_empty() {
            n.set_description(crate::a11y::name(&description));
        }
        if selected {
            n.set_aria_current(egui::accesskit::AriaCurrent::True);
        }
        if busy {
            n.set_busy();
        }
    });
    let hv = crate::motion::hover(ui, response.id, response.hovered() && !disabled);
    let fill = if selected {
        t.colors.primary_soft
    } else {
        lerp_color(Color32::TRANSPARENT, t.colors.card_hover, hv)
    };
    ui.painter().rect_filled(rect, t.radius.rounding_sm(), fill);
    // Active row: 1 point accent border turns the soft wash into a defined card
    // instead of a muddy slab (matches the active tab pill).
    if selected {
        ui.painter().rect_stroke(
            rect,
            t.radius.rounding_sm(),
            Stroke::new(t.sizes.stroke, t.colors.primary),
            egui::StrokeKind::Inside,
        );
    }
    let dim = if disabled { t.opacity.disabled } else { 1.0 };

    let pad = t.spacing.s2;
    let inner = rect.shrink2(vec2(pad + t.spacing.s1, pad));
    let painter = ui.painter().with_clip_rect(inner);
    let title_y = inner.top() + t.spacing.s2;
    let preview_y = inner.top() + t.sizes.control_compact;
    let side = |x_from_start: f32| {
        if rtl {
            inner.right() - x_from_start
        } else {
            inner.left() + x_from_start
        }
    };
    let (start_align, end_align) = if rtl {
        (egui::Align2::RIGHT_CENTER, egui::Align2::LEFT_CENTER)
    } else {
        (egui::Align2::LEFT_CENTER, egui::Align2::RIGHT_CENTER)
    };
    let end_x = if rtl { inner.left() } else { inner.right() };

    let mut lead = 0.0;
    if workshop {
        painter.text(
            pos2(side(lead), title_y),
            start_align,
            icons::ph::GLOBE,
            icons::font(t.typography.label),
            if selected {
                t.colors.primary
            } else {
                t.colors.subtle_foreground
            },
        );
        lead += t.sizes.icon_button;
    }
    // The end of the top line: a spinner while busy, else the time.
    let time_font = TextStyle::Small.resolve(ui.style());
    let mut end_w = 0.0;
    if busy {
        let d = t.sizes.icon_sm;
        crate::components::paint_spinner(
            ui,
            t,
            pos2(end_x + if rtl { d * 0.5 } else { -d * 0.5 }, title_y),
            d,
            t.colors.primary,
        );
        end_w = d + t.spacing.s2;
    } else if !time.is_empty() {
        end_w = ui
            .painter()
            .layout_no_wrap(
                time.to_owned(),
                time_font.clone(),
                crate::tokens::TEXTURE_TINT,
            )
            .size()
            .x
            + t.spacing.s2;
        painter.text(
            pos2(end_x, title_y),
            end_align,
            time,
            time_font,
            t.colors.muted_foreground.gamma_multiply(dim),
        );
    }
    let dot = if unread {
        t.spacing.s2 + t.spacing.s1
    } else {
        0.0
    };
    let title_width = (inner.width() - end_w - lead - dot).max(0.0);
    let shown = truncate_for(ui, title, TextStyle::Body, title_width);
    let galley = ui.painter().layout_no_wrap(
        shown.clone(),
        TextStyle::Body.resolve(ui.style()),
        t.colors.foreground.gamma_multiply(dim),
    );
    painter.text(
        pos2(side(lead), title_y),
        start_align,
        shown,
        TextStyle::Body.resolve(ui.style()),
        t.colors.foreground.gamma_multiply(dim),
    );
    if unread {
        let dx = lead + galley.size().x + t.spacing.s2;
        painter.circle_filled(
            pos2(side(dx), title_y),
            t.spacing.half + t.sizes.stroke,
            t.colors.primary,
        );
    }
    // Preview -- single-line, hard truncate.
    painter.text(
        pos2(side(0.0), preview_y),
        start_align,
        truncate_for(ui, preview, TextStyle::Small, inner.width()),
        TextStyle::Small.resolve(ui.style()),
        if selected {
            t.colors.subtle_foreground
        } else {
            t.colors.muted_foreground
        }
        .gamma_multiply(dim),
    );
    if let Some(actions) = actions {
        // The slot is the target square at the row's end edge; the gap to the
        // row stays empty. A control that is wider than the slot is held to
        // it, so it never reaches into the row or past the list.
        let side = slot_w - t.spacing.s1;
        let slot = if rtl {
            egui::Rect::from_min_size(outer.min, vec2(side, outer.height()))
        } else {
            egui::Rect::from_min_max(pos2(outer.right() - side, outer.top()), outer.max)
        };
        ui.scope_builder(
            egui::UiBuilder::new()
                .max_rect(slot)
                .layout(egui::Layout::centered_and_justified(
                    egui::Direction::TopDown,
                )),
            |ui| {
                ui.set_clip_rect(slot.intersect(ui.clip_rect()));
                ui.spacing_mut().button_padding = Vec2::ZERO;
                ui.spacing_mut().interact_size = Vec2::splat(side);
                actions(ui)
            },
        );
    }
    ThreadRowResponse { response }
}

/// The rows of a [`thread_list`], handed to its closure so each row can join
/// the list's keyboard group.
pub struct ThreadList<'u> {
    ui: &'u mut Ui,
    t: &'u Tokens,
    id: egui::Id,
    rows: Vec<(egui::Id, String, bool, bool)>,
}

impl ThreadList<'_> {
    /// Add the next row. Rows are numbered in the order added, which is the
    /// order Up and Down move through.
    pub fn row(&mut self, opts: ThreadRowOptions<'_>) -> ThreadRowResponse {
        let id = self.id.with(self.rows.len());
        let (title, selected, disabled) = (opts.title.to_owned(), opts.selected, opts.disabled);
        let widget = self.ui.make_persistent_id(id);
        let mut opts = opts;
        opts.tab_stop = TabStop::new(self.id).is_stop(self.ui.ctx(), widget);
        let out = thread_row_with(self.ui, self.t, id, opts);
        self.ui.add_space(self.t.spacing.half);
        self.rows
            .push((out.response.id, title, !disabled, selected));
        out
    }
    /// The list's `Ui`, for a divider or a label between rows.
    pub fn ui(&mut self) -> &mut Ui {
        self.ui
    }
}

/// A list of conversation rows: a named `Role::List` that is one Tab stop,
/// with Up, Down, Home and End moving focus between rows and Enter or Space
/// opening the focused one. Each row reports its place in the set. Focus moves
/// without opening a conversation, so arrowing through a list never switches
/// threads.
///
/// ```
/// # use tokito_ui::studio::*;
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// let opened = thread_list(ui, &t, "threads", "Conversations", |list| {
///     let a = list.row(ThreadRowOptions::new("Power budget").preview("12 V rail").selected(true));
///     let b = list.row(ThreadRowOptions::new("Connector choice"));
///     a.response.clicked() || b.response.clicked()
/// });
/// assert!(!opened);
/// # });
/// ```
pub fn thread_list<R>(
    ui: &mut Ui,
    t: &Tokens,
    id_salt: impl std::hash::Hash + std::fmt::Debug,
    label: &str,
    add: impl FnOnce(&mut ThreadList<'_>) -> R,
) -> R {
    let id = ui.make_persistent_id(id_salt);
    let mut out = None;
    crate::a11y::group(ui, id, egui::Role::List, label, |ui| {
        let mut list = ThreadList {
            ui,
            t,
            id,
            rows: Vec::new(),
        };
        out = Some(add(&mut list));
        let rows = std::mem::take(&mut list.rows);
        let items: Vec<(egui::Id, &str, bool)> = rows
            .iter()
            .map(|(i, l, e, _)| (*i, l.as_str(), *e))
            .collect();
        let selected = rows.iter().position(|r| r.3).unwrap_or(0);
        TabStop::new(id).finish(
            ui.ctx(),
            &items,
            selected,
            crate::keyboard::Axis::Vertical,
            false,
        );
        let total = rows.len();
        for (n, (row_id, ..)) in rows.iter().enumerate() {
            crate::a11y::node_by_id(ui.ctx(), *row_id, |nd| {
                nd.set_position_in_set(n + 1);
                nd.set_size_of_set(total);
            });
        }
    });
    out.expect("the list closure always runs")
}

fn truncate_for(ui: &Ui, s: &str, text_style: TextStyle, max_w: f32) -> String {
    if max_w <= 0.0 {
        return String::new();
    }
    let one_line = s.split_whitespace().collect::<Vec<_>>().join(" ");
    let s = one_line.trim();
    if s.is_empty() {
        return String::new();
    }
    let style = text_style.resolve(ui.style());
    let galley =
        ui.painter()
            .layout_no_wrap(s.to_string(), style.clone(), crate::tokens::TEXTURE_TINT);
    if galley.size().x <= max_w {
        return s.to_string();
    }
    let mut buf = String::new();
    for ch in s.chars() {
        buf.push(ch);
        let g = ui.painter().layout_no_wrap(
            format!("{buf}…"),
            style.clone(),
            crate::tokens::TEXTURE_TINT,
        );
        if g.size().x > max_w {
            buf.pop();
            buf.push('…');
            return buf;
        }
    }
    buf
}
