//! Categorical charts. The same accessible explorer drives plot and polar renderers.
use super::{table, ColumnWidth, DataColumn, DataStatus, Table};
use crate::{a11y, focus, icons, keyboard, theme, Tokens};
use egui::{
    vec2, Align2, Color32, FontId, Id, Key, Painter, Pos2, Rect, Response, Role, Sense, Stroke, Ui,
};
use std::{collections::HashSet, ops::Range};
mod cartesian;
mod polar;

macro_rules! choices {
    ($($ty:ident { $($name:ident),+ })*) => {
        $(
            #[derive(Clone, Copy, Debug, PartialEq, Eq)]
            #[non_exhaustive]
            pub enum $ty { $($name),+ }
        )*
    };
}
choices! {
    ChartKind { Area, Bar, Line, Pie, Donut, Radar, Radial }
    Curve { Smooth, Linear, Step }
    StackMode { None, Stacked, Percent }
    ChartGrid { None, Cartesian, Polygon, PolygonFill, Circle, CircleFill, CircleNoSpokes, Custom }
    Mark { None, Dot, PerDatum, Custom }
    LabelMode { Hidden, Value, List, Custom }
    Indicator { Dot, Line, Dashed, Hidden }
    LegendPosition { Hidden, Top, Bottom, Start, End }
    ChartSize { Compact, Default, Large, Fit }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ChartPoint {
    pub series: Id,
    pub datum: Id,
}
#[derive(Clone, Default)]
#[non_exhaustive]
pub struct ChartState {
    pub active: Option<ChartPoint>,
    pub hidden: HashSet<Id>,
    pub range: Option<Range<usize>>,
    pinned: bool,
}
#[must_use]
#[non_exhaustive]
pub struct ChartDatum<'a> {
    pub id: Id,
    pub label: &'a str,
    slot: Option<usize>,
    icon: &'a str,
}
impl<'a> ChartDatum<'a> {
    pub fn new(id: Id, label: &'a str) -> Self {
        Self {
            id,
            label,
            slot: None,
            icon: "",
        }
    }
    pub fn slot(mut self, slot: usize) -> Self {
        self.slot = Some(slot);
        self
    }
    setters!(icon: &'a str);
}
#[must_use]
#[non_exhaustive]
pub struct ChartSeries<'a> {
    pub id: Id,
    pub name: &'a str,
    pub values: &'a [Option<f64>],
    slot: Option<usize>,
    icon: &'a str,
}
impl<'a> ChartSeries<'a> {
    pub fn new(id: Id, name: &'a str, values: &'a [Option<f64>]) -> Self {
        Self {
            id,
            name,
            values,
            slot: None,
            icon: "",
        }
    }
    pub fn slot(mut self, slot: usize) -> Self {
        self.slot = Some(slot);
        self
    }
    setters!(icon: &'a str);
}
type FormatValue<'a> = &'a dyn Fn(ChartPoint, f64) -> String;
type Paint<'a> = &'a dyn Fn(&Painter, Rect, ChartPoint, &Tokens);
type PaintGrid<'a> = &'a dyn Fn(&Painter, Rect, &Tokens);
#[must_use]
#[non_exhaustive]
pub struct ChartTooltip<'a> {
    indicator: Indicator,
    label: bool,
    icons: bool,
    title: Option<&'a dyn Fn(&str) -> String>,
    value: Option<FormatValue<'a>>,
}
impl Default for ChartTooltip<'_> {
    fn default() -> Self {
        Self::new()
    }
}
impl<'a> ChartTooltip<'a> {
    pub fn new() -> Self {
        Self {
            indicator: Indicator::Dot,
            label: true,
            icons: true,
            title: None,
            value: None,
        }
    }
    setters!(indicator: Indicator, label: bool, icons: bool);
    pub fn title(mut self, f: &'a dyn Fn(&str) -> String) -> Self {
        self.title = Some(f);
        self
    }
    pub fn value(mut self, f: FormatValue<'a>) -> Self {
        self.value = Some(f);
        self
    }
}
#[must_use]
#[non_exhaustive]
pub struct ChartOptions<'a> {
    kind: ChartKind,
    name: &'a str,
    summary: &'a str,
    size: ChartSize,
    curve: Curve,
    stack: StackMode,
    horizontal: bool,
    axes: [bool; 2],
    grid: ChartGrid,
    fill: bool,
    gradient: bool,
    mark: Mark,
    labels: LabelMode,
    separator: bool,
    center: &'a str,
    radius_fraction: f32,
    legend: LegendPosition,
    tooltip: Option<ChartTooltip<'a>>,
    interactive: bool,
    status: DataStatus<'a>,
    label_format: Option<FormatValue<'a>>,
    paint_mark: Option<Paint<'a>>,
    paint_grid: Option<PaintGrid<'a>>,
    paint_shape: Option<Paint<'a>>,
}
impl<'a> ChartOptions<'a> {
    pub fn new(kind: ChartKind, name: &'a str, summary: &'a str) -> Self {
        Self {
            kind,
            name,
            summary,
            size: ChartSize::Default,
            curve: Curve::Smooth,
            stack: StackMode::None,
            horizontal: false,
            axes: [true, true],
            grid: if kind == ChartKind::Radar {
                ChartGrid::Polygon
            } else {
                ChartGrid::Cartesian
            },
            fill: true,
            gradient: false,
            mark: Mark::None,
            labels: LabelMode::Hidden,
            separator: true,
            center: "",
            radius_fraction: 1.,
            legend: LegendPosition::Hidden,
            tooltip: Some(ChartTooltip::new()),
            interactive: false,
            status: DataStatus::Ready,
            label_format: None,
            paint_mark: None,
            paint_grid: None,
            paint_shape: None,
        }
    }
    setters!(
        size: ChartSize,
        curve: Curve,
        stack: StackMode,
        horizontal: bool,
        grid: ChartGrid,
        fill: bool,
        gradient: bool,
        mark: Mark,
        labels: LabelMode,
        separator: bool,
        center: &'a str,
        radius_fraction: f32,
        legend: LegendPosition,
        tooltip: Option<ChartTooltip<'a>>,
        interactive: bool,
        status: DataStatus<'a>,
    );
    pub fn axes(mut self, x: bool, y: bool) -> Self {
        self.axes = [x, y];
        self
    }
    pub fn label_format(mut self, f: FormatValue<'a>) -> Self {
        self.label_format = Some(f);
        self
    }
    pub fn paint_mark(mut self, f: Paint<'a>) -> Self {
        self.paint_mark = Some(f);
        self
    }
    pub fn paint_grid(mut self, f: PaintGrid<'a>) -> Self {
        self.paint_grid = Some(f);
        self
    }
    pub fn paint_shape(mut self, f: Paint<'a>) -> Self {
        self.paint_shape = Some(f);
        self
    }
}
#[must_use]
pub struct ChartResponse {
    pub response: Response,
    pub hovered: Option<ChartPoint>,
    pub activated: Option<ChartPoint>,
    pub range_changed: bool,
    pub legend_changed: bool,
}

fn ink(t: &Tokens, i: usize) -> Color32 {
    let c = &t.colors;
    [
        c.chart_1, c.chart_2, c.chart_3, c.chart_4, c.chart_5, c.chart_6, c.chart_7, c.chart_8,
    ][i % 8]
}
struct Sample {
    key: ChartPoint,
    s: usize,
    d: usize,
    value: f64,
    at: Pos2,
    color: Color32,
    hit: Option<polar::Sector>,
}
struct View<'a> {
    t: &'a Tokens,
    opts: &'a ChartOptions<'a>,
    data: &'a [ChartDatum<'a>],
    series: &'a [ChartSeries<'a>],
    rows: Vec<usize>,
    cols: Vec<usize>,
    slices: bool,
}
impl View<'_> {
    fn color(&self, s: usize, d: usize) -> Color32 {
        if matches!(self.opts.kind, ChartKind::Pie | ChartKind::Donut) {
            // Keep a category's hue across rings and across legend toggles.
            let color = ink(self.t, self.data[d].slot.unwrap_or(d));
            let depth = s as f32 / self.series.len().saturating_sub(1).max(1) as f32;
            crate::lerp_color(color, self.t.colors.card, depth * self.t.opacity.stat_dim)
        } else if self.opts.mark == Mark::PerDatum
            || self.opts.kind == ChartKind::Radial && self.series.len() == 1
        {
            ink(self.t, self.data[d].slot.unwrap_or(d))
        } else {
            ink(self.t, self.series[s].slot.unwrap_or(s))
        }
    }
    fn sample(&self, s: usize, d: usize, value: f64, at: Pos2) -> Sample {
        Sample {
            key: ChartPoint {
                series: self.series[s].id,
                datum: self.data[d].id,
            },
            s,
            d,
            value,
            at,
            color: self.color(s, d),
            hit: None,
        }
    }
    fn label(&self, s: &Sample) -> String {
        self.opts
            .label_format
            .map_or_else(|| s.value.to_string(), |f| f(s.key, s.value))
    }
    fn legend(&self, ui: &mut Ui, state: &mut ChartState) {
        let mut item = |ui: &mut Ui, id: Id, name: &str, icon: &str, slot: usize| {
            let t = self.t;
            let shown = !state.hidden.contains(&id);
            let ink = if shown {
                ink(t, slot)
            } else {
                t.colors.muted_foreground
            };
            let text = ui.painter().layout_no_wrap(
                name.to_owned(),
                FontId::proportional(t.typography.body),
                if shown {
                    t.colors.foreground
                } else {
                    t.colors.muted_foreground
                },
            );
            let width = t.sizes.icon_base + t.spacing.s1_5 + text.size().x + t.spacing.s2;
            let (rect, _) = ui.allocate_exact_size(
                focus::target(t, vec2(width, t.sizes.control_sm)),
                Sense::hover(),
            );
            let r = ui.interact(rect, ui.make_persistent_id(("legend", id)), Sense::click());
            a11y::describe(&r, Role::CheckBox, name);
            a11y::checked(&r, shown);
            focus::ring(ui, &r);
            let hover = crate::motion::hover(ui, r.id, r.hovered());
            ui.painter().rect_filled(
                rect,
                t.radius.rounding_sm(),
                t.colors.card_hover.gamma_multiply(hover),
            );
            let rtl = theme::is_rtl(ui.ctx());
            let icon_x = if rtl {
                rect.right() - t.spacing.s1 - t.sizes.icon_base / 2.
            } else {
                rect.left() + t.spacing.s1 + t.sizes.icon_base / 2.
            };
            let center = egui::pos2(icon_x, rect.center().y);
            let radius = t.sizes.icon_sm / 2.;
            let p = ui.painter_at(rect);
            if !icon.is_empty() {
                p.text(
                    center,
                    Align2::CENTER_CENTER,
                    icon,
                    icons::font(t.sizes.icon_base),
                    ink,
                );
            } else if !shown {
                p.circle_stroke(center, radius, (t.sizes.stroke, ink));
            } else {
                match slot % 4 {
                    0 => {
                        p.circle_filled(center, radius, ink);
                    }
                    1 => {
                        p.rect_filled(
                            Rect::from_center_size(center, egui::Vec2::splat(radius * 2.)),
                            t.radius.rounding_xs(),
                            ink,
                        );
                    }
                    shape => {
                        let sides = if shape == 2 { 3 } else { 4 };
                        let points = (0..sides)
                            .map(|i| {
                                center
                                    + egui::Vec2::angled(
                                        std::f32::consts::TAU * i as f32 / sides as f32
                                            - std::f32::consts::FRAC_PI_2,
                                    ) * radius
                            })
                            .collect();
                        p.add(egui::Shape::convex_polygon(points, ink, Stroke::NONE));
                    }
                }
            }
            let left = if rtl {
                rect.left() + t.spacing.s1
            } else {
                rect.right() - t.spacing.s1 - text.size().x
            };
            let text_width = text.size().x;
            p.galley(
                egui::pos2(left, rect.center().y - text.size().y / 2.),
                text,
                t.colors.foreground,
            );
            if !shown {
                p.hline(
                    left..=left + text_width,
                    rect.center().y,
                    (t.sizes.stroke, t.colors.muted_foreground),
                );
            }
            if r.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                if shown {
                    state.hidden.insert(id);
                } else {
                    state.hidden.remove(&id);
                }
            }
        };
        let layout = if matches!(
            self.opts.legend,
            LegendPosition::Start | LegendPosition::End
        ) {
            egui::Layout::top_down(egui::Align::Min)
        } else {
            theme::horizontal(ui.ctx(), egui::Align::Center).with_main_wrap(true)
        };
        ui.allocate_ui_with_layout(
            vec2(ui.available_width(), self.t.sizes.control_sm),
            layout,
            |ui| {
                if self.slices {
                    for (i, d) in self.data.iter().enumerate() {
                        item(ui, d.id, d.label, d.icon, d.slot.unwrap_or(i));
                    }
                } else {
                    for (i, s) in self.series.iter().enumerate() {
                        item(ui, s.id, s.name, s.icon, s.slot.unwrap_or(i));
                    }
                }
            },
        );
    }
}
fn valid(data: &[ChartDatum<'_>], series: &[ChartSeries<'_>], opts: &ChartOptions<'_>) -> bool {
    let positive = matches!(
        opts.kind,
        ChartKind::Pie | ChartKind::Donut | ChartKind::Radial | ChartKind::Radar
    ) || opts.stack == StackMode::Percent;
    let mut ids = HashSet::new();
    data.iter().all(|d| ids.insert(d.id))
        && {
            ids.clear();
            series.iter().all(|s| {
                ids.insert(s.id)
                    && s.values.len() == data.len()
                    && s.values
                        .iter()
                        .flatten()
                        .all(|v| v.is_finite() && (!positive || *v >= 0.))
                    && s.values
                        .iter()
                        .flatten()
                        .map(|v| v.abs())
                        .sum::<f64>()
                        .is_finite()
            })
        }
        && opts.radius_fraction.is_finite()
        && (opts.kind != ChartKind::Radar || data.len() >= 3)
}
fn source_table(ui: &mut Ui, v: &View<'_>) {
    let head = std::iter::once(DataColumn::new(
        "Category",
        ColumnWidth::Flex(v.t.sizes.control_lg),
    ))
    .chain(
        v.series
            .iter()
            .map(|s| DataColumn::numeric(s.name, ColumnWidth::Flex(v.t.sizes.control_lg))),
    )
    .collect::<Vec<_>>();
    ui.collapsing("Show data", |ui| {
        table(
            ui,
            v.t,
            "source",
            &head,
            Table::new("Chart values", v.data.len()),
            |row, i| {
                row.col(|ui| {
                    ui.label(v.data[i].label);
                });
                for s in v.series {
                    row.col(|ui| {
                        ui.label(s.values[i].map_or_else(|| "—".into(), |x| x.to_string()));
                    });
                }
            },
        );
    });
}
fn range_controls(ui: &mut Ui, v: &View<'_>, state: &mut ChartState) {
    let len = v.data.len();
    let min = if v.opts.kind == ChartKind::Radar {
        3
    } else {
        1
    };
    let mut range = state.range.clone().unwrap_or(0..len);
    range.end = range.end.clamp(min, len);
    range.start = range.start.min(range.end - min);
    ui.add_enabled_ui(len > min, |ui| {
        let mut last = range.end - 1;
        let last_min = range.start + min - 1;
        for (name, value, limits) in [
            ("From", &mut range.start, 0..=range.end - min),
            ("Through", &mut last, last_min..=len - 1),
        ] {
            let endpoint = v.data[(*value).min(len - 1)].label;
            let r = ui.add(
                egui::Slider::new(value, limits.clone())
                    .show_value(false)
                    .text(format!("{name} {endpoint}"))
                    .custom_formatter(|n, _| v.data[n as usize].label.to_string()),
            );
            a11y::describe(&r, Role::Slider, name);
            focus::ring(ui, &r);
            if r.has_focus() {
                ui.input_mut(|i| {
                    if i.consume_key(egui::Modifiers::NONE, Key::Home) {
                        *value = *limits.start();
                    }
                    if i.consume_key(egui::Modifiers::NONE, Key::End) {
                        *value = *limits.end();
                    }
                });
            }
        }
        range.end = (last + 1).max(range.start + min);
    });
    if range != (0..len) || state.range.is_some() {
        state.range = Some(range);
    }
}
/// Render an accessible figure. Use arrow keys to inspect values, Enter to pin
/// a tooltip and Escape to dismiss it. Missing samples split connected paths.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// # use tokito_ui::components::*;
/// let t=tokito_ui::theme::tokens(ui.ctx());
/// let data=[ChartDatum::new(egui::Id::unique("q1"),"Q1")];
/// let series=[ChartSeries::new(egui::Id::unique("n"),"Orders",&[Some(45.)])];
/// let _=chart(ui,&t,"orders",&data,&series,&mut ChartState::default(),
///     ChartOptions::new(ChartKind::Bar,"Orders","45 in the first quarter"));
/// # });
/// ```
pub fn chart(
    ui: &mut Ui,
    t: &Tokens,
    id: impl std::hash::Hash + std::fmt::Debug,
    data: &[ChartDatum<'_>],
    series: &[ChartSeries<'_>],
    state: &mut ChartState,
    opts: ChartOptions<'_>,
) -> ChartResponse {
    let id = ui.make_persistent_id(id);
    let mut hovered = None;
    let mut activated = None;
    let old_hidden = state.hidden.clone();
    let old_range = state.range.clone();
    let mut status = opts.status;
    let response = a11y::group(ui, id, Role::Figure, opts.name, |ui| {
        a11y::node_by_id(ui.ctx(), ui.unique_id(), |n| {
            n.set_description(opts.summary)
        });
        ui.strong(opts.name);
        if status == DataStatus::Ready && !data.is_empty() && !valid(data, series, &opts) {
            status = DataStatus::Error("Invalid chart data");
        }
        if status.show(ui, t, data.is_empty() || series.is_empty()) {
            return;
        }
        let slices = matches!(opts.kind, ChartKind::Pie | ChartKind::Donut) && series.len() == 1;
        let mut view = View {
            t,
            opts: &opts,
            data,
            series,
            rows: Vec::new(),
            cols: Vec::new(),
            slices,
        };
        if opts.interactive {
            range_controls(ui, &view, state);
        }
        let side = matches!(opts.legend, LegendPosition::Start | LegendPosition::End)
            && ui.available_width() >= t.sizes.menu_min_width * 2.;
        if opts.legend == LegendPosition::Top || (!side && opts.legend == LegendPosition::Start) {
            view.legend(ui, state);
        }
        let range = state.range.clone().unwrap_or(0..data.len());
        view.rows = (range.start..range.end.min(data.len()))
            .filter(|i| !slices || !state.hidden.contains(&data[*i].id))
            .collect();
        view.cols = (0..series.len())
            .filter(|s| slices || !state.hidden.contains(&series[*s].id))
            .collect();
        let height = match opts.size {
            ChartSize::Compact => t.sizes.menu_width,
            ChartSize::Default => t.sizes.panel_width,
            ChartSize::Large => t.sizes.panel_width + t.sizes.header_height,
            ChartSize::Fit => ui.available_height().max(t.sizes.menu_min_width),
        };
        let mut samples = Vec::new();
        let mut draw = |ui: &mut Ui, state: &mut ChartState| {
            if !view.cols.is_empty() && !view.rows.is_empty() {
                let rect = match opts.kind {
                    ChartKind::Area | ChartKind::Line | ChartKind::Bar => {
                        cartesian::paint(ui, id, height, &view, &mut samples)
                    }
                    _ => polar::paint(ui, height, &view, &mut samples),
                };
                if !samples.is_empty() {
                    (hovered, activated) = explore(ui, id, rect, &view, state, &samples);
                }
            }
            if samples.is_empty() {
                ui.colored_label(t.colors.muted_foreground, "No visible values");
                state.active = None;
                state.pinned = false;
            }
        };
        if side {
            let legend_width = t.sizes.menu_min_width;
            let width = ui.available_width() - legend_width - ui.spacing().item_spacing.x;
            let legend = |ui: &mut Ui, state: &mut ChartState| {
                ui.allocate_ui_with_layout(
                    vec2(legend_width, height),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| view.legend(ui, state),
                );
            };
            ui.allocate_ui_with_layout(
                vec2(ui.available_width(), height),
                theme::horizontal(ui.ctx(), egui::Align::Min),
                |ui| {
                    if opts.legend == LegendPosition::Start {
                        legend(ui, state);
                    }
                    ui.allocate_ui_with_layout(
                        vec2(width, height),
                        egui::Layout::top_down(egui::Align::Min),
                        |ui| draw(ui, state),
                    );
                    if opts.legend == LegendPosition::End {
                        legend(ui, state);
                    }
                },
            );
        } else {
            draw(ui, state);
        }
        if opts.labels == LabelMode::List {
            ui.horizontal_wrapped(|ui| {
                for s in &samples {
                    ui.colored_label(s.color, format!("{}  {}", data[s.d].label, view.label(s)));
                }
            });
        }
        if opts.legend == LegendPosition::Bottom || (!side && opts.legend == LegendPosition::End) {
            view.legend(ui, state);
        }
        source_table(ui, &view);
    })
    .response;
    status.describe(&response);
    ChartResponse {
        response,
        hovered,
        activated,
        range_changed: old_range != state.range,
        legend_changed: old_hidden != state.hidden,
    }
}
fn explore(
    ui: &mut Ui,
    id: Id,
    rect: Rect,
    v: &View<'_>,
    state: &mut ChartState,
    samples: &[Sample],
) -> (Option<ChartPoint>, Option<ChartPoint>) {
    let t = v.t;
    let opts = v.opts;
    let owner = id.with("explorer");
    let r = ui.interact(rect, owner, Sense::click());
    a11y::describe(&r, Role::ListBox, &format!("{} values", opts.name));
    a11y::node(&r, |n| n.set_size_of_set(samples.len()));
    focus::ring(ui, &r);
    let hover = r
        .hover_pos()
        .and_then(|p| {
            samples
                .iter()
                .filter(|s| s.hit.as_ref().is_none_or(|sector| sector.contains(p)))
                .min_by(|a, b| a.at.distance_sq(p).total_cmp(&b.at.distance_sq(p)))
        })
        .map(|s| s.key);
    let mut active = samples
        .iter()
        .position(|s| Some(s.key) == state.active)
        .unwrap_or(0);
    let mut activated = None;
    let mut moved = false;
    if state.active.is_some() && !samples.iter().any(|s| Some(s.key) == state.active) {
        state.active = None;
        state.pinned = false;
    }
    if r.has_focus() {
        keyboard::claim_escape(ui.ctx(), owner);
        if let Some(i) = keyboard::Roving::new(keyboard::Axis::Vertical)
            .wrap(false)
            .navigate(ui.ctx(), samples.len(), active)
        {
            active = i;
            moved = true;
        }
        let series = samples[active].s;
        let within = samples
            .iter()
            .enumerate()
            .filter(|(_, s)| s.s == series)
            .map(|(i, _)| i)
            .collect::<Vec<_>>();
        let current = within.iter().position(|i| *i == active).unwrap_or(0);
        if let Some(i) = keyboard::Roving::new(keyboard::Axis::Horizontal)
            .wrap(false)
            .navigate(ui.ctx(), within.len(), current)
        {
            active = within[i];
            moved = true;
        }
        state.active = Some(samples[active].key);
    }
    if !state.pinned
        && hover.is_some()
        && !moved
        && (!r.has_focus() || ui.input(|i| i.pointer.delta() != egui::Vec2::ZERO))
    {
        state.active = hover;
    }
    if r.clicked() {
        let chosen = if r.clicked_by(egui::PointerButton::Primary) && hover.is_some() {
            hover
        } else {
            state.active
        };
        state.pinned = !state.pinned || state.active != chosen;
        state.active = chosen;
        activated = chosen;
        r.request_focus();
    }
    if keyboard::take_escape(ui.ctx(), owner) {
        state.pinned = false;
        state.active = None;
    }
    let painter = ui.painter_at(rect);
    let parent = ui.new_child(a11y::parent(egui::UiBuilder::new().max_rect(rect), owner));
    for (i, s) in samples.iter().enumerate() {
        let selected = state.active == Some(s.key);
        let node = parent.interact(
            Rect::from_center_size(s.at, vec2(t.sizes.target_size, t.sizes.target_size)),
            owner.with(s.key),
            Sense::hover(),
        );
        a11y::describe(
            &node,
            Role::ListBoxOption,
            &format!(
                "{} · {} · {}",
                v.data[s.d].label, v.series[s.s].name, s.value
            ),
        );
        a11y::selected(&node, selected);
        a11y::node(&node, |n| n.set_position_in_set(i));
        if selected {
            a11y::set_active_descendant(ui.ctx(), owner, node.id);
        }
        let dot = Rect::from_center_size(s.at, vec2(t.sizes.icon_sm, t.sizes.icon_sm));
        if let Some(mark) = opts.paint_mark.filter(|_| opts.mark == Mark::Custom) {
            mark(&painter, dot, s.key, t);
        } else if opts.mark != Mark::None || samples.len() == 1 {
            painter.circle_filled(s.at, t.sizes.slider_marker_radius, s.color);
        }
        if selected {
            painter.circle_stroke(
                s.at,
                t.sizes.slider_thumb_radius,
                Stroke::new(t.sizes.stroke_heavy, s.color),
            );
            if let Some(tip) = opts
                .tooltip
                .as_ref()
                .filter(|_| hover.is_some() || r.has_focus() || state.pinned)
            {
                tooltip(ui, owner, s, v, tip, samples);
            }
        }
        if matches!(opts.labels, LabelMode::Value | LabelMode::Custom) {
            let pos = rect
                .shrink(t.spacing.s3)
                .clamp(s.at - vec2(0., t.spacing.s3));
            painter.text(
                pos,
                Align2::CENTER_CENTER,
                v.label(s),
                FontId::proportional(t.typography.small),
                t.colors.foreground,
            );
        }
    }
    (hover, activated)
}
fn tooltip(ui: &Ui, id: Id, s: &Sample, v: &View<'_>, tip: &ChartTooltip<'_>, samples: &[Sample]) {
    let t = v.t;
    egui::Tooltip::always_open(ui.ctx().clone(), ui.layer_id(), id.with("tip"), s.at).show(|ui| {
        let label = v.data[s.d].label;
        if tip.label {
            ui.strong(tip.title.map_or_else(|| label.into(), |f| f(label)));
        }
        for sample in samples.iter().filter(|x| x.d == s.d) {
            let series = &v.series[sample.s];
            ui.allocate_ui_with_layout(
                vec2(ui.available_width(), t.sizes.target_size),
                theme::horizontal(ui.ctx(), egui::Align::Center),
                |ui| {
                    if tip.icons && !series.icon.is_empty() {
                        ui.label(
                            egui::RichText::new(series.icon)
                                .font(icons::font(t.sizes.icon_base))
                                .color(sample.color),
                        );
                    } else if tip.indicator != Indicator::Hidden {
                        let (r, _) = ui.allocate_exact_size(
                            vec2(t.sizes.icon_sm, t.sizes.icon_sm),
                            Sense::hover(),
                        );
                        let p = ui.painter();
                        match tip.indicator {
                            Indicator::Dot => {
                                p.circle_filled(
                                    r.center(),
                                    t.sizes.slider_marker_radius,
                                    sample.color,
                                );
                            }
                            Indicator::Line => {
                                p.vline(
                                    r.center().x,
                                    r.y_range(),
                                    (t.sizes.stroke_heavy, sample.color),
                                );
                            }
                            Indicator::Dashed => {
                                for y in [r.top(), r.center().y] {
                                    p.vline(
                                        r.center().x,
                                        y..=y + r.height() / 3.,
                                        (t.sizes.stroke_heavy, sample.color),
                                    );
                                }
                            }
                            Indicator::Hidden => {}
                        }
                    }
                    ui.label(series.name);
                    ui.monospace(
                        tip.value.map_or_else(
                            || sample.value.to_string(),
                            |f| f(sample.key, sample.value),
                        ),
                    );
                },
            );
        }
    });
}
