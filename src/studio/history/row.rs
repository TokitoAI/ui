//! One row of a version list.
use crate::components::{Link, Tooltip};
use crate::studio::labels::StudioLabels;
use crate::studio::mirrored::paint_mirrored;
use crate::studio::presence::{paint_presence_avatar, set_bounds, PresenceMember};
use crate::tokens::Tokens;
use crate::{a11y, focus, icons, motion, theme};
use egui::accesskit::Role;
use egui::{pos2, vec2, Align, Color32, Rect, Response, Sense, Ui, UiBuilder, Vec2};
use std::hash::Hash;

/// What a history row shows at its start.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub enum HistoryMark<'a> {
    /// A person: their initials in a ring of `colour`, as in the presence stack.
    Person {
        /// The person's name.
        name: &'a str,
        /// Their presence colour.
        colour: Color32,
    },
    /// Tokito AI: the sparkle and dashed ring in `presence.ai`.
    Ai,
    /// The live version: a filled `colors.primary` dot.
    Current,
    /// A safety point: a shield with a check in a neutral disc.
    Safety,
    /// A named version: a bookmark in a neutral disc.
    Named,
    /// A restore: a counter-clockwise clock in a neutral disc.
    Restore,
    /// A change that was not added: an undo arrow in a neutral disc.
    NotAdded,
}

/// One row of a version list.
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
#[must_use]
pub struct HistoryRowView<'a> {
    /// What the row shows at its start.
    pub mark: HistoryMark<'a>,
    /// First line, `typography.label` in `colors.foreground`; semibold when `strong`.
    pub title: &'a str,
    /// Draw the title semibold.
    pub strong: bool,
    /// Second line, `typography.caption` in `colors.muted_foreground`, one line, elided.
    pub line: Option<&'a str>,
    /// Muted text at the end edge of the first line ("2:10–2:45 PM").
    pub meta: Option<&'a str>,
    /// One link-style action at the end edge of the second line ("Put it back").
    pub action: Option<&'a str>,
    /// The row being viewed: a `primary_soft` fill.
    pub selected: bool,
    /// Off: drawn at `opacity.disabled`, takes no click, `tooltip` explains.
    pub enabled: bool,
    /// Explains why the row is off. Shown only while the row is disabled, on
    /// hover.
    pub tooltip: Option<&'a str>,
    /// This row is the group's Tab stop. [`history_list`](super::history_list)
    /// sets it; set it yourself only when you run your own roving group.
    /// When false the row, and its action link, take clicks but no keyboard
    /// focus. It must follow focus: make the row you request focus for the tab
    /// stop in the same frame, because focus requested on a row that is not
    /// the tab stop is dropped.
    pub tab_stop: bool,
}

impl<'a> HistoryRowView<'a> {
    /// A row with a mark and a title; enabled, a Tab stop, nothing else.
    pub fn new(mark: HistoryMark<'a>, title: &'a str) -> Self {
        Self {
            mark,
            title,
            strong: false,
            line: None,
            meta: None,
            action: None,
            selected: false,
            enabled: true,
            tooltip: None,
            tab_stop: true,
        }
    }

    /// Draw the title semibold.
    pub fn strong(mut self, strong: bool) -> Self {
        self.strong = strong;
        self
    }

    /// Set the second line.
    pub fn line(mut self, line: Option<&'a str>) -> Self {
        self.line = line;
        self
    }

    /// Set the end-edge text of the first line.
    pub fn meta(mut self, meta: Option<&'a str>) -> Self {
        self.meta = meta;
        self
    }

    /// Set the action link on the second line.
    pub fn action(mut self, action: Option<&'a str>) -> Self {
        self.action = action;
        self
    }

    /// Mark the row as the one being viewed.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// Turn the row on or off.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Set the hover text.
    pub fn tooltip(mut self, tooltip: Option<&'a str>) -> Self {
        self.tooltip = tooltip;
        self
    }

    /// Make the row the group's Tab stop (or not).
    pub fn tab_stop(mut self, tab_stop: bool) -> Self {
        self.tab_stop = tab_stop;
        self
    }
}

/// What a history row did this frame.
#[derive(Clone, Debug)]
#[must_use]
pub struct HistoryRowResponse {
    /// The row itself (click = select; `id` is the row's focus id).
    pub row: Response,
    /// The action link was pressed.
    pub action: bool,
    /// The action link's id, for the list's roving group (`None` without an
    /// action).
    pub(crate) action_id: Option<egui::Id>,
}

/// A two-line (or one-line) version row: mark, title, meta, second line and
/// action. Height `history.row_two_line` with a line or an action, else
/// `history.row_one_line`. Text elides with "…", never wraps. It reports a
/// `ListBoxOption` named by the title, described by the mark, line and meta
/// and selected when `selected`. The action
/// is a link named "{action}, {title}"; it is a Tab stop only when the row is
/// (`tab_stop`). A disabled row's action is disabled too: it is not a Tab stop
/// and takes no click. A title cut short by its room shows whole in a tooltip.
///
/// This is the single-row building block. For a list use
/// [`history_list`](super::history_list), which sets `tab_stop`, moves focus
/// with the arrow keys, wraps the rows in a `ListBox` and numbers them.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// use tokito_ui::studio::{history_row, HistoryMark, HistoryRowView};
/// let t = tokito_ui::Tokens::dark();
/// let view = HistoryRowView::new(HistoryMark::Named, "Sent to fab v1")
///     .line(Some("Joel"))
///     .meta(Some("2:45 PM"));
/// let out = history_row(ui, &t, "row-1", &view);
/// assert!(!out.action);
/// # });
/// ```
pub fn history_row(
    ui: &mut Ui,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    view: &HistoryRowView<'_>,
) -> HistoryRowResponse {
    let ctx = ui.ctx().clone();
    let labels = StudioLabels::get(&ctx);
    let h = &t.studio.history;
    let rtl = theme::is_rtl(&ctx);
    let two = view.line.is_some() || view.action.is_some();
    let height = if two { h.row_two_line } else { h.row_one_line };
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    let id = ui.make_persistent_id(id_source);
    let sense = if !view.enabled {
        Sense::hover()
    } else if view.tab_stop {
        Sense::click()
    } else {
        Sense::CLICK
    };
    let row = ui.interact(rect, id, sense);

    let mark_word = match view.mark {
        HistoryMark::Current => Some(labels.history_mark_current.as_str()),
        HistoryMark::Safety => Some(labels.history_mark_safety.as_str()),
        HistoryMark::Named => Some(labels.history_mark_named.as_str()),
        HistoryMark::Restore => Some(labels.history_mark_restore.as_str()),
        HistoryMark::NotAdded => Some(labels.history_mark_not_added.as_str()),
        HistoryMark::Ai => Some(labels.history_ai.as_str()),
        HistoryMark::Person { .. } => None,
    };
    // A keyboard or screen-reader user cannot hover, so a disabled row's reason
    // is part of its description.
    let reason = view.tooltip.filter(|_| !view.enabled);
    let description = [mark_word, view.line, view.meta, reason]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(", ");
    row.widget_info(|| a11y::labelled(Role::ListBoxOption, view.enabled, view.title));
    a11y::selected(&row, view.selected);
    if !description.is_empty() {
        a11y::node(&row, |n| n.set_description(description.clone()));
    }
    set_bounds(&ctx, row.id, rect);

    let fade = if view.enabled {
        1.0
    } else {
        t.opacity.disabled
    };

    // Fill and focus ring.
    let wash = if view.selected {
        t.colors.primary_soft.gamma_multiply(fade)
    } else {
        let on = view.enabled && (row.hovered() || row.has_focus());
        t.colors
            .card_hover
            .gamma_multiply(motion::hover(ui, row.id.with("hover"), on))
    };
    if wash.a() > 0 {
        ui.painter().rect_filled(rect, t.radius.rounding_sm(), wash);
    }
    focus::ring_inset(ui, &row, rect);

    let mut p = ui.painter().clone();
    p.multiply_opacity(fade);

    // From the start edge, and from the end edge, mirrored under RTL.
    let pad = t.spacing.s2;
    let from_start = |offset: f32, w: f32| theme::start_x(rtl, rect, offset, w);
    let from_end = |offset: f32, w: f32| theme::end_x(rtl, rect, offset, w);

    // The mark.
    let side = h.mark;
    let centre = pos2(from_start(pad, side) + side / 2.0, rect.center().y);
    let mark_rect = Rect::from_center_size(centre, Vec2::splat(side));
    match view.mark {
        HistoryMark::Person { name, colour } => {
            paint_presence_avatar(
                ui,
                t,
                mark_rect,
                &PresenceMember::person(0, name, colour),
                fade,
            );
        }
        HistoryMark::Ai => {
            paint_presence_avatar(
                ui,
                t,
                mark_rect,
                &PresenceMember::ai(0, &labels.history_ai),
                fade,
            );
        }
        HistoryMark::Current => {
            p.circle_filled(centre, side * 0.2, t.colors.primary);
        }
        glyph_mark => {
            let glyph = match glyph_mark {
                HistoryMark::Safety => icons::ph::SHIELD_CHECK,
                HistoryMark::Named => icons::ph::BOOKMARK_SIMPLE,
                HistoryMark::Restore => icons::ph::CLOCK_COUNTER_CLOCKWISE,
                _ => icons::ph::ARROW_U_UP_LEFT,
            };
            p.circle_filled(centre, side / 2.0, t.colors.muted);
            if rtl && matches!(glyph_mark, HistoryMark::NotAdded) {
                // The undo arrow points the reading way, so it flips under RTL.
                // The mirrored mesh is added to the unfaded painter, so fade it here.
                paint_mirrored(
                    ui.painter(),
                    centre,
                    glyph,
                    icons::font(side * 0.6),
                    t.colors.muted_foreground.gamma_multiply(fade),
                );
            } else {
                p.text(
                    centre,
                    egui::Align2::CENTER_CENTER,
                    glyph,
                    icons::font(side * 0.6),
                    t.colors.muted_foreground,
                );
            }
        }
    }

    // The text column.
    let text_off = pad + side + t.spacing.s3;
    let room = (rect.width() - text_off - pad).max(1.0);
    // The meta takes at most 40% of the text room; the title gets the rest.
    let meta_g = view.meta.map(|m| {
        theme::elided_weighted_galley(
            ui,
            m,
            t.typography.caption,
            t.typography.weight_regular,
            t.colors.muted_foreground,
            room * 0.4,
        )
    });
    let meta_w = meta_g.as_ref().map_or(0.0, |g| g.size().x);
    let title_room = if meta_g.is_some() {
        (room - meta_w - t.spacing.s2).max(1.0)
    } else {
        room
    };
    let weight = if view.strong {
        t.typography.weight_semibold
    } else {
        t.typography.weight_medium
    };
    let title_g = theme::elided_weighted_galley(
        ui,
        view.title,
        t.typography.label,
        weight,
        t.colors.foreground,
        title_room,
    );
    let title_cut = title_g.elided;
    let second_h = if two {
        let sample = view.line.or(view.action).unwrap_or("");
        theme::weighted_galley(
            ui,
            sample,
            t.typography.caption,
            t.typography.weight_regular,
            t.colors.muted_foreground,
        )
        .size()
        .y
    } else {
        0.0
    };
    let title_h = title_g.size().y;
    let title_baseline = baseline(&title_g);
    let top = rect.center().y - (title_h + second_h) / 2.0;
    p.galley(
        pos2(from_start(text_off, title_g.size().x), top),
        title_g,
        t.colors.foreground,
    );
    if let Some(g) = meta_g {
        // Share the title's baseline rather than the centre line.
        let y = top + title_baseline - baseline(&g);
        p.galley(
            pos2(from_end(pad, g.size().x), y),
            g,
            t.colors.muted_foreground,
        );
    }

    // The second line and the action.
    let mut action = false;
    let mut action_id = None;
    if two {
        let line_top = top + title_h;
        let centre_y = line_top + second_h / 2.0;
        // The link allocates at least the target size, so room is made for that.
        let action_w = view.action.map_or(0.0, |a| {
            let size = theme::weighted_galley(
                ui,
                a,
                t.typography.label,
                t.typography.weight_regular,
                Color32::PLACEHOLDER,
            )
            .size();
            focus::target(t, size).x
        });
        let line_room = if view.action.is_some() {
            (room - action_w - t.spacing.s2).max(1.0)
        } else {
            room
        };
        if let Some(line) = view.line {
            let g = theme::elided_weighted_galley(
                ui,
                line,
                t.typography.caption,
                t.typography.weight_regular,
                t.colors.muted_foreground,
                line_room,
            );
            p.galley(
                pos2(from_start(text_off, g.size().x), line_top),
                g,
                t.colors.muted_foreground,
            );
        }
        if let Some(label) = view.action {
            let reach = t.sizes.target_size / 2.0;
            let area = Rect::from_min_max(
                pos2(rect.left() + pad, centre_y - reach),
                pos2(rect.right() - pad, centre_y + reach),
            );
            let mut child = ui.new_child(
                UiBuilder::new()
                    .max_rect(area)
                    .layout(theme::horizontal_end(&ctx, Align::Center)),
            );
            let a = Link::new(label)
                .nowrap()
                .disabled(!view.enabled)
                .focusable(view.tab_stop && view.enabled)
                .show(&mut child, t);
            let name = format!("{label}, {}", view.title);
            a.widget_info(|| a11y::labelled(Role::Link, view.enabled, &name));
            action = view.enabled && a.clicked();
            action_id = Some(a.id);
        }
    }

    if let Some(tip) = view.tooltip.filter(|_| !view.enabled) {
        let _ = Tooltip::new(tip).show(&row, t);
    } else if title_cut {
        // A cut title shows whole on hover and on keyboard focus.
        let _ = Tooltip::new(view.title).show(&row, t);
    }
    HistoryRowResponse {
        row,
        action,
        action_id,
    }
}

/// The y of the first text row's baseline inside `galley`.
fn baseline(galley: &egui::Galley) -> f32 {
    galley
        .rows
        .first()
        .and_then(|r| r.row.glyphs.first().map(|g| r.pos.y + g.pos.y))
        .unwrap_or(galley.size().y * 0.8)
}
