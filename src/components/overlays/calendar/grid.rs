//! Painting and hit-testing of the month grids, captions and day cells.
use super::{
    day_id, CalendarLocale, CalendarOptions, CalendarSelection, CaptionLayout, CivilDate,
    DateRange, State, Weekday, DEFAULT_YEARS_AFTER, DEFAULT_YEARS_BEFORE,
};
use crate::tokens::Tokens;
use egui::accesskit::Live;
use egui::{
    pos2, vec2, Align, Color32, CornerRadius, Id, Layout, Rect, Response, Role, Sense, Ui,
    UiBuilder, Vec2,
};
use std::hash::Hash;

/// A read-only view of the selection, for painting.
pub(super) enum SelView<'s> {
    Single(Option<CivilDate>),
    Multiple(&'s [CivilDate]),
    Range(Option<DateRange>),
}

impl<'s> SelView<'s> {
    pub(super) fn of(selection: &'s CalendarSelection<'_>) -> Self {
        match selection {
            CalendarSelection::Single(d) => Self::Single(**d),
            CalendarSelection::Multiple(v) => Self::Multiple(v),
            CalendarSelection::Range(r) => Self::Range(**r),
        }
    }
}

#[derive(Default)]
pub(super) struct Drawn {
    pub(super) clicked: Option<CivilDate>,
    pub(super) hovered: Option<CivilDate>,
}

/// Everything painting a pass needs, so the cell code takes one argument.
pub(super) struct Look<'c> {
    pub(super) t: &'c Tokens,
    pub(super) locale: &'c CalendarLocale,
    pub(super) options: CalendarOptions<'c>,
    pub(super) today: CivilDate,
    pub(super) id: Id,
    pub(super) rtl: bool,
    pub(super) cell: f32,
    pub(super) active: CivilDate,
    pub(super) grid_focused: bool,
    pub(super) hover: Option<CivilDate>,
    pub(super) view: SelView<'c>,
}

/// How a day sits in a range band.
#[derive(Clone, Copy)]
struct Band {
    first: bool,
    last: bool,
    preview: bool,
}

impl Look<'_> {
    fn selected(&self, date: CivilDate) -> bool {
        match &self.view {
            SelView::Single(d) => *d == Some(date),
            SelView::Multiple(v) => v.contains(&date),
            SelView::Range(r) => r.is_some_and(|r| r.start == date || r.end == Some(date)),
        }
    }

    /// Whether `date` cannot be picked now.
    pub(super) fn disabled(&self, date: CivilDate) -> bool {
        let o = &self.options;
        if o.min.is_some_and(|min| date < min)
            || o.max.is_some_and(|max| date > max)
            || o.disabled.is_some_and(|f| f(date))
        {
            return true;
        }
        match &self.view {
            SelView::Multiple(v) => {
                o.max_selected.is_some_and(|max| v.len() >= max) && !v.contains(&date)
            }
            SelView::Range(Some(DateRange { start, end: None })) if date >= *start => {
                let days = date.days_since(*start) as u64 + 1;
                o.min_range_days.is_some_and(|min| days < u64::from(min))
                    || o.max_range_days.is_some_and(|max| days > u64::from(max))
            }
            _ => false,
        }
    }

    /// The span a range paints: the range, or a preview from the start to the
    /// pointer or the focused day.
    fn span(&self) -> Option<(CivilDate, CivilDate, bool)> {
        let SelView::Range(Some(range)) = &self.view else {
            return None;
        };
        match range.end {
            Some(end) => Some((range.start, end, false)),
            None => match self.hover.or(self.grid_focused.then_some(self.active)) {
                Some(p) if p > range.start && !self.disabled(p) => Some((range.start, p, true)),
                _ => Some((range.start, range.start, false)),
            },
        }
    }

    fn band(&self, date: CivilDate) -> Option<Band> {
        let (lo, hi, preview) = self.span()?;
        (lo != hi && date >= lo && date <= hi).then_some(Band {
            first: date == lo,
            last: date == hi,
            preview,
        })
    }

    fn corner(&self, band: Band) -> CornerRadius {
        let r = self.t.radius.rounding_sm();
        let (left, right) = if self.rtl {
            (band.last, band.first)
        } else {
            (band.first, band.last)
        };
        CornerRadius {
            nw: if left { r.nw } else { 0 },
            sw: if left { r.sw } else { 0 },
            ne: if right { r.ne } else { 0 },
            se: if right { r.se } else { 0 },
        }
    }

    fn month_rows(&self, first: CivilDate) -> usize {
        if self.options.fixed_weeks {
            6
        } else {
            (self.lead(first) + usize::from(CivilDate::days_in_month(first.year(), first.month())))
                .div_ceil(7)
        }
    }

    /// Cells before the first of the month in its first row.
    fn lead(&self, first: CivilDate) -> usize {
        (first.weekday().index() + 7 - self.locale.week_start.index()) % 7
    }

    fn column_x(&self, left: f32, width: f32, column: usize) -> f32 {
        if self.rtl {
            left + width - (column as f32 + 1.0) * self.cell
        } else {
            left + column as f32 * self.cell
        }
    }

    pub(super) fn draw(
        &self,
        ui: &mut Ui,
        st: &mut State,
        months: usize,
        out: &mut Drawn,
    ) -> Response {
        let (t, ctx) = (self.t, ui.ctx().clone());
        let week_cols = usize::from(self.options.week_numbers);
        let month_w = self.cell * (7 + week_cols) as f32;
        let gap = t.spacing.s4;
        let caption_h = t.sizes.control_md;
        let rows = (0..months)
            .map(|i| {
                self.month_rows(CivilDate::from_month_index(
                    st.shown.month_index() + i as i64,
                ))
            })
            .max()
            .unwrap_or(6);
        let total = vec2(
            month_w * months as f32 + gap * (months - 1) as f32,
            caption_h + self.cell * (1 + rows) as f32,
        );
        let (area, response) = ui.allocate_exact_size(total, Sense::hover());
        let month_rect = |i: usize| {
            let x = if self.rtl {
                area.right() - (i as f32 + 1.0) * month_w - i as f32 * gap
            } else {
                area.left() + i as f32 * (month_w + gap)
            };
            Rect::from_min_size(pos2(x, area.top()), vec2(month_w, total.y))
        };

        let first_month = st.shown;
        let first_idx = first_month.month_index();
        let caption = (0..months)
            .map(|i| {
                self.locale
                    .format_month(CivilDate::from_month_index(first_idx + i as i64))
            })
            .collect::<Vec<_>>()
            .join(" – ");
        crate::a11y::announce(&ctx, self.id.with("live"), Live::Polite, &caption);

        // Captions and month buttons first, so Tab meets them before the grid.
        let mut jump: Option<i64> = None;
        for i in 0..months {
            let mr = month_rect(i);
            let cap = Rect::from_min_size(mr.min, vec2(month_w, caption_h));
            let shown = CivilDate::from_month_index(first_idx + i as i64);
            jump = self
                .caption(ui, cap, shown, (i, months), first_idx)
                .or(jump);
        }
        if let Some(delta) = jump {
            st.shown = CivilDate::from_month_index(st.shown.month_index() + delta);
            st.pull_focus(months);
        }

        let mut ring: Option<Rect> = None;
        for i in 0..months {
            let first = CivilDate::from_month_index(first_idx + i as i64);
            let mr = month_rect(i);
            let grid_rect = Rect::from_min_max(pos2(mr.left(), mr.top() + caption_h), mr.max);
            let label = self.locale.format_month(first);
            self.grid(
                ui,
                grid_rect,
                first,
                (i, months),
                &label,
                st,
                out,
                &mut ring,
            );
        }
        if let Some(rect) = ring {
            crate::focus::paint_ring(ui, rect, t.radius.rounding_sm());
        }
        response
    }

    /// One month's caption row. Returns how many months to shift the view, from
    /// a previous or next press or a dropdown choice.
    fn caption(
        &self,
        ui: &mut Ui,
        cap: Rect,
        shown: CivilDate,
        (i, months): (usize, usize),
        first_idx: i64,
    ) -> Option<i64> {
        let t = self.t;
        let ctx = ui.ctx().clone();
        let side = crate::focus::target(t, Vec2::splat(t.sizes.control_compact)).x;
        let button = |ui: &mut Ui, leading: bool, glyph: &str, name: &str, on: bool| {
            let at_left = leading != self.rtl;
            let x = if at_left {
                cap.left()
            } else {
                cap.right() - side
            };
            let r = Rect::from_min_size(pos2(x, cap.center().y - side / 2.0), Vec2::splat(side));
            let glyph = crate::theme::directional_icon(&ctx, glyph);
            nav_button(ui, t, self.id.with(("nav", leading)), r, glyph, name, on)
        };
        let labels = &self.locale.labels;
        let mut shift = None;
        if i == 0 {
            let on = self
                .options
                .min
                .is_none_or(|min| first_idx > min.month_index());
            if button(
                ui,
                true,
                crate::icons::ph::CARET_LEFT,
                &labels.previous_month,
                on,
            ) {
                shift = Some(-1);
            }
        }
        if i + 1 == months {
            let last = first_idx + months as i64 - 1;
            let on = self.options.max.is_none_or(|max| last < max.month_index());
            if button(
                ui,
                false,
                crate::icons::ph::CARET_RIGHT,
                &labels.next_month,
                on,
            ) {
                shift = Some(1);
            }
        }
        let layout = self.options.caption;
        let (month_select, year_select) = match layout {
            CaptionLayout::Label => (false, false),
            CaptionLayout::Dropdown => (true, true),
            CaptionLayout::DropdownMonths => (true, false),
            CaptionLayout::DropdownYears => (false, true),
        };
        if !month_select && !year_select {
            let text = self.locale.format_month(shown);
            let galley = crate::theme::weighted_galley(
                ui,
                &text,
                t.typography.label,
                t.typography.weight_medium,
                Color32::PLACEHOLDER,
            );
            let pos = egui::Align2::CENTER_CENTER
                .anchor_size(cap.center(), galley.size())
                .min;
            ui.painter().galley(pos, galley, t.colors.foreground);
            return shift;
        }
        let month_w = super::super::select::trigger_width_for(
            ui,
            t,
            self.locale.month_short.iter().map(String::as_str),
        );
        let year_w =
            super::super::select::trigger_width_for(ui, t, [shown.year().to_string().as_str()]);
        let gap = t.spacing.s1;
        let text_w = |ui: &Ui, text: &str| {
            crate::theme::weighted_galley(
                ui,
                text,
                t.typography.label,
                t.typography.weight_medium,
                Color32::PLACEHOLDER,
            )
            .size()
            .x
        };
        let month_text = self.locale.month_short[usize::from(shown.month()) - 1].clone();
        let year_text = shown.year().to_string();
        let month_span = if month_select {
            month_w
        } else {
            text_w(ui, &month_text)
        };
        let year_span = if year_select {
            year_w
        } else {
            text_w(ui, &year_text)
        };
        let width = month_span + gap + year_span;
        let group = Rect::from_center_size(cap.center(), vec2(width, cap.height()));
        let layout = if self.rtl {
            Layout::right_to_left(Align::Center)
        } else {
            Layout::left_to_right(Align::Center)
        };
        let mut row = ui.new_child(UiBuilder::new().max_rect(group).layout(layout));
        row.spacing_mut().item_spacing.x = gap;
        let mut chosen: Option<CivilDate> = None;
        if month_select {
            crate::components::select(
                &mut row,
                t,
                (self.id, "month", i),
                &month_text,
                month_w,
                |ui| {
                    for m in 1..=12u8 {
                        let name = self.locale.month_name(m);
                        if crate::components::select_option(ui, t, name, m == shown.month()) {
                            chosen = CivilDate::new(shown.year(), m, 1);
                        }
                    }
                },
            );
        } else {
            paint_caption_text(&mut row, t, &month_text);
        }
        if year_select {
            let (lo, hi) = self.years();
            crate::components::select(
                &mut row,
                t,
                (self.id, "year", i),
                &year_text,
                year_w,
                |ui| {
                    for y in lo..=hi {
                        if crate::components::select_option(
                            ui,
                            t,
                            &y.to_string(),
                            y == shown.year(),
                        ) {
                            chosen = CivilDate::new(y, shown.month(), 1);
                        }
                    }
                },
            );
        } else {
            paint_caption_text(&mut row, t, &year_text);
        }
        chosen
            .map(|c| c.month_index() - shown.month_index())
            .or(shift)
    }

    fn years(&self) -> (i32, i32) {
        let (lo, hi) = self.options.year_range.unwrap_or((
            self.today.year() - DEFAULT_YEARS_BEFORE,
            self.today.year() + DEFAULT_YEARS_AFTER,
        ));
        let lo = self.options.min.map_or(lo, |m| lo.max(m.year()));
        let hi = self.options.max.map_or(hi, |m| hi.min(m.year()));
        (lo.min(hi), hi)
    }

    /// One month: the weekday header and the week rows, as a Grid.
    #[allow(clippy::too_many_arguments)]
    fn grid(
        &self,
        ui: &mut Ui,
        rect: Rect,
        first: CivilDate,
        (index, months): (usize, usize),
        label: &str,
        st: &State,
        out: &mut Drawn,
        ring: &mut Option<Rect>,
    ) {
        let t = self.t;
        let ctx = ui.ctx().clone();
        let week_cols = usize::from(self.options.week_numbers);
        let width = self.cell * (7 + week_cols) as f32;
        let mut grid = ui.new_child(
            UiBuilder::new()
                .id_salt((self.id, "grid", index))
                .max_rect(rect)
                .accessibility_role(Role::Grid),
        );
        ctx.accesskit_node_builder(grid.unique_id(), |n| n.set_label(label.to_owned()));

        // Weekday header.
        let row_rect = |r: usize| {
            Rect::from_min_size(
                pos2(rect.left(), rect.top() + self.cell * r as f32),
                vec2(width, self.cell),
            )
        };
        let head = row_ui(&mut grid, (self.id, "head", index), row_rect(0));
        for c in 0..7 {
            let weekday = self.locale.week_start.plus_days(c as i32);
            let x = self.column_x(rect.left(), width, c + week_cols);
            let r = Rect::from_min_size(pos2(x, rect.top()), Vec2::splat(self.cell));
            let resp = head.interact(r, self.id.with(("weekday", index, c)), Sense::hover());
            crate::a11y::describe(
                &resp,
                Role::ColumnHeader,
                &self.locale.weekday_long[weekday.index()],
            );
            let galley = crate::theme::weighted_galley(
                &head,
                &self.locale.weekday_short[weekday.index()],
                t.typography.caption,
                t.typography.weight_medium,
                Color32::PLACEHOLDER,
            );
            let pos = egui::Align2::CENTER_CENTER
                .anchor_size(r.center(), galley.size())
                .min;
            head.painter()
                .galley(pos, galley, t.colors.muted_foreground);
        }

        let lead = self.lead(first) as i64;
        let start = first.add_days(-(lead as i32));
        let rows = self.month_rows(first);
        for r in 0..rows {
            let mut row = row_ui(&mut grid, (self.id, "row", index, r), row_rect(r + 1));
            let row_first = start.add_days(7 * r as i32);
            if week_cols > 0 {
                let thursday = row_first.add_days(
                    (Weekday::Thu.index() + 7 - self.locale.week_start.index()) as i32 % 7,
                );
                let week = thursday.iso_week().1;
                let x = self.column_x(rect.left(), width, 0);
                let cell = Rect::from_min_size(
                    pos2(x, rect.top() + self.cell * (r + 1) as f32),
                    Vec2::splat(self.cell),
                );
                let resp = row.interact(cell, self.id.with(("week", index, r)), Sense::hover());
                crate::a11y::describe(
                    &resp,
                    Role::RowHeader,
                    &format!("{} {week}", self.locale.labels.week),
                );
                let galley = crate::theme::weighted_galley(
                    &row,
                    &week.to_string(),
                    t.typography.caption,
                    t.typography.weight_regular,
                    Color32::PLACEHOLDER,
                );
                let pos = egui::Align2::CENTER_CENTER
                    .anchor_size(cell.center(), galley.size())
                    .min;
                row.painter()
                    .galley(pos, galley, t.colors.subtle_foreground);
            }
            for c in 0..7 {
                let date = row_first.add_days(c as i32);
                let inside = date.month_index() == first.month_index();
                if !inside && !self.outside_visible(date, first, index, months) {
                    continue;
                }
                let x = self.column_x(rect.left(), width, c + week_cols);
                let cell = Rect::from_min_size(
                    pos2(x, rect.top() + self.cell * (r + 1) as f32),
                    Vec2::splat(self.cell),
                );
                self.day(&mut row, cell, date, inside, st, out, ring);
            }
        }
    }

    /// Outside days show only at the outer ends of the months in view.
    fn outside_visible(
        &self,
        date: CivilDate,
        first: CivilDate,
        index: usize,
        months: usize,
    ) -> bool {
        self.options.outside_days
            && if date < first {
                index == 0
            } else {
                index + 1 == months
            }
    }

    #[allow(clippy::too_many_arguments)]
    fn day(
        &self,
        ui: &mut Ui,
        cell: Rect,
        date: CivilDate,
        inside: bool,
        st: &State,
        out: &mut Drawn,
        ring: &mut Option<Rect>,
    ) {
        let t = self.t;
        let id = if inside {
            day_id(self.id, date)
        } else {
            self.id.with(("outside", date.days_since_epoch()))
        };
        // Only the roving day is a Tab stop; the rest are reached by arrow keys,
        // a click or an assistive-technology focus request.
        let sense = if inside && date == st.focused {
            Sense::click()
        } else {
            Sense::CLICK
        };
        let resp = ui.interact(cell, id, sense);
        let name = self.locale.format_full(date);
        crate::a11y::describe(&resp, Role::Cell, &name);
        let disabled = self.disabled(date);
        let selected = self.selected(date);
        let is_today = date == self.today;
        crate::a11y::selected(&resp, selected);
        if disabled {
            crate::a11y::set_disabled(ui.ctx(), resp.id);
        }
        if is_today {
            let today = self.locale.labels.today.clone();
            crate::a11y::node(&resp, |n| n.set_description(today));
        }
        if resp.clicked() {
            out.clicked = Some(date);
        }
        if resp.hovered() {
            out.hovered = Some(date);
            if !disabled {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
        }
        let hv = crate::motion::hover(ui, resp.id, resp.hovered() && !disabled);
        let painter = ui.painter();
        let band = self.band(date);
        if let Some(b) = band {
            let fill = if b.preview {
                t.colors.primary_soft.gamma_multiply(t.opacity.selection)
            } else {
                t.colors.primary_soft
            };
            painter.rect_filled(cell, self.corner(b), fill);
        }
        let solid = selected && !band.is_some_and(|b| b.preview && b.last);
        let face = cell.shrink(t.sizes.stroke);
        let radius = t.radius.rounding_sm();
        if solid {
            painter.rect_filled(face, radius, t.colors.primary);
        } else if is_today {
            painter.rect_filled(face, radius, t.colors.muted);
        } else if hv > 0.0 {
            painter.rect_filled(face, radius, t.colors.row_hover.gamma_multiply(hv));
        }
        let ink = if solid {
            t.colors.primary_foreground
        } else if disabled {
            t.colors.disabled_foreground
        } else if !inside {
            t.colors.muted_foreground
        } else {
            t.colors.foreground
        };
        let weight = if solid || is_today {
            t.typography.weight_semibold
        } else {
            t.typography.weight_medium
        };
        let galley = crate::theme::weighted_galley(
            ui,
            &date.day().to_string(),
            t.typography.label,
            weight,
            Color32::PLACEHOLDER,
        );
        let size = galley.size();
        let pos = egui::Align2::CENTER_CENTER
            .anchor_size(cell.center(), size)
            .min;
        let painter = ui.painter();
        painter.galley(pos, galley, ink);
        if disabled {
            let y = cell.center().y;
            painter.line_segment(
                [
                    pos2(cell.center().x - size.x / 2.0, y),
                    pos2(cell.center().x + size.x / 2.0, y),
                ],
                egui::Stroke::new(t.sizes.stroke, ink),
            );
        }
        if crate::focus::is_focus_visible(ui, &resp) {
            *ring = Some(face);
        }
    }
}

fn row_ui(grid: &mut Ui, salt: impl Hash + std::fmt::Debug, rect: Rect) -> Ui {
    grid.new_child(
        UiBuilder::new()
            .id_salt(salt)
            .max_rect(rect)
            .accessibility_role(Role::Row),
    )
}

fn paint_caption_text(ui: &mut Ui, t: &Tokens, text: &str) {
    let galley = crate::theme::weighted_galley(
        ui,
        text,
        t.typography.label,
        t.typography.weight_medium,
        Color32::PLACEHOLDER,
    );
    let (rect, _) = ui.allocate_exact_size(galley.size(), Sense::hover());
    ui.painter().galley(rect.min, galley, t.colors.foreground);
}

/// A month navigation button: a ghost icon button named for assistive tech.
fn nav_button(
    ui: &mut Ui,
    t: &Tokens,
    id: Id,
    rect: Rect,
    glyph: &str,
    name: &str,
    enabled: bool,
) -> bool {
    let resp = ui.interact(
        rect,
        id,
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    crate::a11y::describe(&resp, Role::Button, name);
    if enabled {
        crate::focus::ring(ui, &resp);
    } else {
        crate::a11y::set_disabled(ui.ctx(), resp.id);
    }
    let hv = crate::motion::hover(ui, resp.id, resp.hovered() && enabled);
    if hv > 0.001 {
        ui.painter().rect_filled(
            rect,
            t.radius.rounding_sm(),
            t.colors.row_hover.gamma_multiply(hv),
        );
    }
    let ink = if enabled {
        crate::lerp_color(t.colors.muted_foreground, t.colors.foreground, hv)
    } else {
        t.colors.disabled_foreground
    };
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        glyph,
        crate::icons::font(t.sizes.icon_md),
        ink,
    );
    if resp.hovered() && enabled {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp.clicked()
}
