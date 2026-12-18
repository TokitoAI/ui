//! Categorical charts: area, bar, line, pie, donut, radar and radial.
//!
//! Call [`chart`] with a list of [`ChartDatum`] (the categories), a list of
//! [`ChartSeries`] (one value per category) and a [`ChartOptions`] that picks
//! the [`ChartKind`] and its look. Keep one [`ChartState`] between frames: it
//! holds the inspected point, the legend toggles and the visible range. The
//! same accessible explorer drives the plot renderer (area, bar, line) and the
//! polar renderer (pie, donut, radar, radial), so keyboard and screen reader
//! behaviour is the same for every kind.
use super::{table, ColumnWidth, DataColumn, DataStatus, Table};
use crate::components::{slider_field, Control, SliderOptions};
use crate::{a11y, focus, icons, keyboard, theme, Tokens};
use egui::{
    vec2, Align2, Color32, FontId, Id, Painter, Pos2, Rect, Response, Role, Sense, Stroke, Ui,
};
use std::{collections::HashSet, ops::Range};
mod cartesian;
mod label;
mod polar;

/// The shape a chart is drawn in.
///
/// Area, Bar and Line share Cartesian axes; the others are polar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ChartKind {
    /// A line per series with the space beneath it filled (see [`ChartOptions::fill`]).
    Area,
    /// One bar per category and series, side by side or stacked.
    Bar,
    /// A line per series through its values, one point per category.
    Line,
    /// A full disc split into slices; one series gives one slice per category.
    Pie,
    /// A pie with a hole in the middle; extra series become concentric rings.
    Donut,
    /// A polygon per series on one spoke per category. Needs at least three categories.
    Radar,
    /// Concentric rings, one per category, each sweeping an arc in proportion to its value.
    Radial,
}

/// How a Line or Area chart joins neighbouring points.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Curve {
    /// An eased S-shaped curve that is level at every point.
    Smooth,
    /// A straight segment from point to point.
    Linear,
    /// A level run that jumps to the next value at the next category.
    Step,
}

/// How the series of a Bar or Area chart combine at each category.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum StackMode {
    /// Series are independent: bars sit side by side and areas start at zero.
    None,
    /// Each series starts where the previous one ended, so heights add up.
    Stacked,
    /// Like `Stacked`, scaled so every category totals 100. Needs non-negative values.
    Percent,
}

/// The background grid behind a chart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ChartGrid {
    /// No grid.
    None,
    /// Horizontal and vertical lines on the plot; the default for Area, Bar and Line.
    Cartesian,
    /// Radar: four polygon rings with a spoke to each category; the default for Radar.
    Polygon,
    /// Radar: like `Polygon`, with alternating rings shaded.
    PolygonFill,
    /// Radar: four circular rings with a spoke to each category.
    Circle,
    /// Radar: like `Circle`, with alternating rings shaded.
    CircleFill,
    /// Radar: four circular rings and no spokes.
    CircleNoSpokes,
    /// Draw no built-in grid; the caller paints it with [`ChartOptions::paint_grid`].
    Custom,
}

/// Whether and how a dot is drawn on each sample.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Mark {
    /// No dots, except on a Line or Area sample with no neighbour to join, which would otherwise not show.
    None,
    /// A dot on every Area and Line sample, in its series colour. Bars have no dots.
    Dot,
    /// Colours each sample by its category instead of its series, and puts a dot on every Area
    /// and Line sample. Bars take the colour and have no dots.
    PerDatum,
    /// Every sample is painted by [`ChartOptions::paint_mark`].
    Custom,
}

/// Where a chart prints each sample's value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum LabelMode {
    /// No value labels.
    Hidden,
    /// The value is printed just above each sample.
    Value,
    /// Every visible sample is listed below the chart as category and value.
    List,
    /// Every sample's label is painted by [`ChartOptions::paint_label`]. Without a
    /// painter it prints like `Value`, using [`ChartOptions::label_format`] for the text.
    Custom,
}

/// The marker drawn beside each series row in a [`ChartTooltip`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Indicator {
    /// A filled dot.
    Dot,
    /// A solid vertical bar.
    Line,
    /// A dashed vertical bar.
    Dashed,
    /// No marker.
    Hidden,
}

/// Where the legend sits relative to the chart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum LegendPosition {
    /// No legend, so series cannot be toggled with the pointer.
    Hidden,
    /// Above the chart.
    Top,
    /// Below the chart.
    Bottom,
    /// Beside the chart on the leading edge; above it when the chart is narrow.
    Start,
    /// Beside the chart on the trailing edge; below it when the chart is narrow.
    End,
}

/// The height of the chart area.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ChartSize {
    /// `sizes.menu_width` tall (256 pt with the default tokens).
    Compact,
    /// `sizes.panel_width` tall (420 pt with the default tokens).
    Default,
    /// `sizes.panel_width + sizes.header_height` tall (472 pt with the default tokens).
    Large,
    /// All the height the parent has left, but never less than `sizes.menu_min_width`.
    Fit,
}

/// One sample of a chart: the series it belongs to and the category it sits in.
///
/// [`ChartResponse`] and [`ChartState::active`] name samples with this key.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ChartPoint {
    /// The [`ChartSeries::id`] of the series the sample belongs to.
    pub series: Id,
    /// The [`ChartDatum::id`] of the category the sample sits in.
    pub datum: Id,
}

/// The part of a chart that outlives one frame. Keep one per chart.
#[derive(Clone, Default)]
#[non_exhaustive]
pub struct ChartState {
    /// The sample whose tooltip is shown, set by hover, arrow keys or a click.
    pub active: Option<ChartPoint>,
    /// Ids switched off in the legend: series ids, or category ids for a one-series pie or donut.
    pub hidden: HashSet<Id>,
    /// The categories shown, as indices into the data list. `None` shows all of them.
    pub range: Option<Range<usize>>,
    pinned: bool,
}

/// One category of a chart, such as a month or a product. It labels a slot on the shared axis.
#[must_use]
#[non_exhaustive]
pub struct ChartDatum<'a> {
    /// A stable id for the category; it must be unique within one chart.
    pub id: Id,
    /// The category's name, used on the axis, in tooltips, in the legend of a one-series pie and in the data table.
    pub label: &'a str,
    slot: Option<usize>,
    icon: &'a str,
}
impl<'a> ChartDatum<'a> {
    /// Create a category with the given id and label, coloured by its position.
    pub fn new(id: Id, label: &'a str) -> Self {
        Self {
            id,
            label,
            slot: None,
            icon: "",
        }
    }
    /// Pin the category's colour to palette slot `slot` (0 is `chart_1`, wrapping after 8)
    /// so it keeps its hue when other categories are hidden. Defaults to the category's position.
    pub fn slot(mut self, slot: usize) -> Self {
        self.slot = Some(slot);
        self
    }
    setters!(
        /// Set an icon glyph shown before the label on a radar axis and in place of the marker in the legend of a one-series pie or donut.
        icon: &'a str
    );
}
/// One data series: a named list of values, one per category.
#[must_use]
#[non_exhaustive]
pub struct ChartSeries<'a> {
    /// A stable id for the series; it must be unique within one chart.
    pub id: Id,
    /// The series name, used in the legend, in tooltips and as a column in the data table.
    pub name: &'a str,
    /// One value per category, in the order of the data list. `None` marks a gap and splits a line there.
    pub values: &'a [Option<f64>],
    slot: Option<usize>,
    icon: &'a str,
}
impl<'a> ChartSeries<'a> {
    /// Create a series. `values` must have one entry per [`ChartDatum`]; the chart shows an error otherwise.
    pub fn new(id: Id, name: &'a str, values: &'a [Option<f64>]) -> Self {
        Self {
            id,
            name,
            values,
            slot: None,
            icon: "",
        }
    }
    /// Pin the series colour to palette slot `slot` (0 is `chart_1`, wrapping after 8)
    /// so it keeps its hue when other series are hidden. Defaults to the series' position.
    pub fn slot(mut self, slot: usize) -> Self {
        self.slot = Some(slot);
        self
    }
    setters!(
        /// Set an icon glyph shown in the legend and, when [`ChartTooltip::icons`] is on, in the tooltip.
        icon: &'a str
    );
}
type FormatValue<'a> = &'a dyn Fn(ChartPoint, f64) -> String;
type Paint<'a> = &'a dyn Fn(&Painter, Rect, ChartPoint, &Tokens);
type PaintGrid<'a> = &'a dyn Fn(&Painter, Rect, &Tokens);
/// What the tooltip of the active sample shows. Pass it to [`ChartOptions::tooltip`].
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
    /// Create a tooltip with a dot indicator, a category heading and series icons.
    pub fn new() -> Self {
        Self {
            indicator: Indicator::Dot,
            label: true,
            icons: true,
            title: None,
            value: None,
        }
    }
    setters!(
        /// Set the marker drawn beside each series row. Default: [`Indicator::Dot`].
        indicator: Indicator,
        /// Set whether the tooltip starts with a heading naming the category. Default: `true`.
        label: bool,
        /// Set whether a series icon replaces the indicator on rows whose series has one. Default: `true`.
        icons: bool,
    );
    /// Set a function that turns the category label into the tooltip heading.
    pub fn title(mut self, f: &'a dyn Fn(&str) -> String) -> Self {
        self.title = Some(f);
        self
    }
    /// Set a function that turns a sample and its value into the text shown for it.
    /// By default the value prints as a plain number.
    pub fn value(mut self, f: FormatValue<'a>) -> Self {
        self.value = Some(f);
        self
    }
}
/// The look and behaviour of one chart. Start with [`ChartOptions::new`] and chain setters.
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
    paint_label: Option<Paint<'a>>,
    paint_grid: Option<PaintGrid<'a>>,
    paint_shape: Option<Paint<'a>>,
}
impl<'a> ChartOptions<'a> {
    /// Create options for a chart of the given kind.
    ///
    /// `name` is the visible heading and the accessible name of the figure.
    /// `summary` is its accessible description: say what the data shows.
    /// Defaults: [`ChartSize::Default`], [`Curve::Smooth`], [`StackMode::None`],
    /// both axes shown, a grid fitting the kind, filled areas, no dots, no
    /// labels, no legend, a default tooltip and no range controls.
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
            paint_label: None,
            paint_grid: None,
            paint_shape: None,
        }
    }
    setters!(
        /// Set the height of the chart area. Default: [`ChartSize::Default`].
        size: ChartSize,
        /// Set how Line and Area charts join points. Bars and polar kinds ignore it. Default: [`Curve::Smooth`].
        curve: Curve,
        /// Set how series combine in Bar and Area charts, and how a Radial chart scales its rings.
        /// With `Percent` each Radial ring is a share of its own total instead of the largest total. Default: [`StackMode::None`].
        stack: StackMode,
        /// Set whether a Bar chart draws horizontal bars, with categories down the vertical axis. Other kinds ignore it. Default: `false`.
        horizontal: bool,
        /// Set the background grid. On a Radial chart any value except `None` draws a faint track behind each ring.
        /// Default: [`ChartGrid::Polygon`] for Radar and [`ChartGrid::Cartesian`] otherwise.
        grid: ChartGrid,
        /// Set whether Area charts fill the space under each line and Radar charts fill each polygon. Default: `true`.
        fill: bool,
        /// Set whether an Area fill fades from faint at the baseline to stronger at the line, instead of one flat tint.
        /// It has no effect when `fill` is off. Default: `false`.
        gradient: bool,
        /// Set whether and how each sample gets a dot. Default: [`Mark::None`].
        mark: Mark,
        /// Set where sample values are printed. Default: [`LabelMode::Hidden`].
        labels: LabelMode,
        /// Set whether Pie, Donut and Radial charts leave a thin gap between neighbouring slices. Default: `true`.
        separator: bool,
        /// Set text drawn in the middle of a Pie, Donut or Radial chart, such as a total. Empty draws nothing.
        center: &'a str,
        /// Set the share of the available radius that Pie, Donut, Radial and Radar charts use, clamped to 0..=1. A value that is not finite makes the chart show an error. Default: `1.0`.
        radius_fraction: f32,
        /// Set where the legend sits. A visible legend lets pointer users hide series, or slices of a one-series Pie or Donut. Default: [`LegendPosition::Hidden`].
        legend: LegendPosition,
        /// Set the tooltip for the active sample, or `None` for no tooltip. Default: [`ChartTooltip::new`].
        tooltip: Option<ChartTooltip<'a>>,
        /// Set whether two sliders above the chart let the user choose the first and last category shown. Default: `false`.
        interactive: bool,
        /// Set the loading, empty or error state. Anything but `Ready` replaces the plot with a message. Default: [`DataStatus::Ready`].
        status: DataStatus<'a>,
    );
    /// Show or hide each axis: `x` for the category axis, `y` for the value axis.
    /// It only affects Area, Bar and Line charts. Both are shown by default.
    pub fn axes(mut self, x: bool, y: bool) -> Self {
        self.axes = [x, y];
        self
    }
    /// Set a function that turns a sample and its value into the text printed by
    /// [`LabelMode::Value`], [`LabelMode::List`] and [`LabelMode::Custom`].
    pub fn label_format(mut self, f: FormatValue<'a>) -> Self {
        self.label_format = Some(f);
        self
    }
    /// Set the painter used for each sample when the mark mode is [`Mark::Custom`]. It gets a small
    /// square centred on the sample.
    pub fn paint_mark(mut self, f: Paint<'a>) -> Self {
        self.paint_mark = Some(f);
        self
    }
    /// Set the painter used for each sample's label when the label mode is [`LabelMode::Custom`].
    /// It gets a square of `sizes.target_size` centred where the label would print, and the
    /// sample's key. The painter replaces the default label, so draw the text yourself.
    pub fn paint_label(mut self, f: Paint<'a>) -> Self {
        self.paint_label = Some(f);
        self
    }
    /// Set a painter for a grid of your own, given the whole chart area. It runs after the
    /// plot on Area, Bar and Line charts and before the shapes on polar charts. Use it with
    /// [`ChartGrid::Custom`].
    pub fn paint_grid(mut self, f: PaintGrid<'a>) -> Self {
        self.paint_grid = Some(f);
        self
    }
    /// Set a painter called once per slice or ring segment in Pie, Donut and Radial
    /// charts, with a square centred on the segment.
    pub fn paint_shape(mut self, f: Paint<'a>) -> Self {
        self.paint_shape = Some(f);
        self
    }
}
/// What happened in a chart this frame, returned by [`chart`].
#[must_use]
pub struct ChartResponse {
    /// The response of the whole figure.
    pub response: Response,
    /// The sample nearest the pointer while it is over the chart.
    pub hovered: Option<ChartPoint>,
    /// The sample that was clicked, or activated with Enter, this frame.
    pub activated: Option<ChartPoint>,
    /// Whether the visible category range changed this frame.
    pub range_changed: bool,
    /// Whether a legend entry was toggled this frame.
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
    /// The position of the sample's category among the visible ones.
    x: usize,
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
            // Reserve one step of category colour for the innermost ring.
            // Use all series so hiding a ring never recolours the others.
            let step = self.t.opacity.ring_step.min(1. / self.series.len() as f32);
            crate::lerp_color(color, self.t.colors.card, s as f32 * step)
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
            x: self.rows.iter().position(|row| *row == d).unwrap_or(0),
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
    /// The names the legend lists: the categories of a one-series pie or donut, else the series.
    /// Whether any visible sample has something to draw: a value, and for the polar kinds a
    /// positive one.
    fn has_values(&self) -> bool {
        let polar = !matches!(
            self.opts.kind,
            ChartKind::Area | ChartKind::Line | ChartKind::Bar
        );
        self.cols.iter().any(|&s| {
            self.rows
                .iter()
                .any(|&d| self.series[s].values[d].is_some_and(|value| !polar || value > 0.))
        })
    }
    fn legend_names(&self) -> Vec<&str> {
        if self.slices {
            self.data.iter().map(|d| d.label).collect()
        } else {
            self.series.iter().map(|s| s.name).collect()
        }
    }
    /// The size of the legend entry for `name`: its marker, the name and a gap, at least a target.
    fn legend_item_size(&self, ui: &Ui, name: &str) -> egui::Vec2 {
        let t = self.t;
        let text = ui.painter().layout_no_wrap(
            name.to_owned(),
            FontId::proportional(t.typography.body),
            Color32::PLACEHOLDER,
        );
        let width = t.sizes.icon_base + t.spacing.s1_5 + text.size().x + t.spacing.s2;
        focus::target(t, vec2(width, t.sizes.control_sm))
    }
    /// How wide a legend column must be to hold its widest entry.
    fn legend_column_width(&self, ui: &Ui) -> f32 {
        self.legend_names()
            .into_iter()
            .map(|name| self.legend_item_size(ui, name).x)
            .fold(self.t.sizes.menu_min_width, f32::max)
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
            let (rect, _) = ui.allocate_exact_size(self.legend_item_size(ui, name), Sense::hover());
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
                        // A triangle's points reach `radius` up but only half as far down; lower
                        // it so that the box around it is centred on the entry.
                        let center = if sides == 3 {
                            center + vec2(0., radius * 0.25)
                        } else {
                            center
                        };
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
            theme::vertical(ui.ctx())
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
    let t = v.t;
    let len = v.data.len();
    let min = if v.opts.kind == ChartKind::Radar {
        3
    } else {
        1
    };
    let mut range = state.range.clone().unwrap_or(0..len);
    range.end = range.end.clamp(min, len);
    range.start = range.start.min(range.end - min);
    // Both captions take the width of the widest one so the rails line up.
    let font = FontId::proportional(t.typography.body);
    let caption = v
        .data
        .iter()
        .map(|d| {
            ui.painter()
                .layout_no_wrap(
                    format!("Through {}", d.label),
                    font.clone(),
                    t.colors.foreground,
                )
                .size()
                .x
        })
        .fold(0., f32::max);
    ui.add_enabled_ui(len > min, |ui| {
        let mut last = range.end - 1;
        let last_min = range.start + min - 1;
        for (name, value, limits) in [
            ("From", &mut range.start, 0..=range.end - min),
            ("Through", &mut last, last_min..=len - 1),
        ] {
            // A rail with one reachable value has nothing to choose.
            if limits.start() == limits.end() {
                continue;
            }
            let endpoint = v.data[(*value).min(len - 1)].label;
            ui.allocate_ui_with_layout(
                vec2(ui.available_width(), t.sizes.control_sm),
                theme::horizontal(ui.ctx(), egui::Align::Center),
                |ui| {
                    ui.allocate_ui_with_layout(
                        vec2(caption, t.sizes.control_sm),
                        theme::horizontal(ui.ctx(), egui::Align::Center),
                        |ui| ui.label(format!("{name} {endpoint}")),
                    );
                    let mut position = *value as f64;
                    let id = ui.make_persistent_id(("range", name));
                    let r = slider_field(
                        ui,
                        t,
                        SliderOptions::new(
                            Control::new(id, name),
                            *limits.start() as f64..=*limits.end() as f64,
                        )
                        .step(1.),
                        &mut position,
                    );
                    if r.changed() {
                        *value = position.round() as usize;
                    }
                },
            );
        }
        range.end = (last + 1).max(range.start + min);
    });
    if range != (0..len) || state.range.is_some() {
        state.range = Some(range);
    }
}
/// Draw a chart as an accessible figure and return what the user did to it.
///
/// `id` scopes the chart's widget ids; keep it stable and unique on the page.
/// `data` lists the categories and `series` gives one value per category.
/// Keep one [`ChartState`] across frames. If the data is invalid (duplicate ids,
/// a series of the wrong length, a value that is not finite, a negative value in
/// a Pie, Donut, Radial or Radar chart or in a `Percent` stack, or fewer than
/// three Radar categories) the chart shows an error instead. A `None` value
/// leaves a gap and splits a connected path there.
///
/// # Keyboard
///
/// Tab moves focus to the chart's value list. Up and Down step through all
/// samples, and Home, End, PageUp and PageDown jump through them; none of these
/// wrap. Left and Right step through the samples of the current series.
/// Enter or Space pins the tooltip on the active sample, and Escape unpins it
/// and clears the active sample. With [`ChartOptions::interactive`] on, Home and
/// End on a focused "From" or "Through" slider jump it to its limit.
///
/// # Accessibility
///
/// The figure has the `Figure` role, the `name` given to [`ChartOptions::new`]
/// as its name and `summary` as its description. The value list has the
/// `ListBox` role, named "{name} values"; each sample is a `ListBoxOption`
/// named "category · series · value", with its position in the set and a
/// selected state, and the list points at the active one as its active
/// descendant. Each legend entry is a `CheckBox` that reports whether its
/// series is shown. A loading status marks the figure busy and an error status
/// marks it invalid. A collapsed "Show data" table repeats every value as text.
///
/// ```
/// # use tokito_ui::{components::*, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// let data = [
///     ChartDatum::new(egui::Id::new("q1"), "Q1"),
///     ChartDatum::new(egui::Id::new("q2"), "Q2"),
///     ChartDatum::new(egui::Id::new("q3"), "Q3"),
/// ];
/// let orders = [Some(45.), Some(62.), None];
/// let series = [ChartSeries::new(egui::Id::new("orders"), "Orders", &orders)];
/// // Keep the state between frames, for example in your app struct.
/// let mut state = ChartState::default();
/// let out = chart(
///     ui,
///     &t,
///     "orders",
///     &data,
///     &series,
///     &mut state,
///     ChartOptions::new(ChartKind::Line, "Orders", "Orders per quarter, no data for Q3")
///         .legend(LegendPosition::Bottom)
///         .mark(Mark::Dot),
/// );
/// if out.legend_changed {
///     // `state.hidden` now holds the series the user switched off.
/// }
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
        ui.with_layout(theme::vertical(ui.ctx()), |ui| ui.strong(opts.name));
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
        let legend_width = view.legend_column_width(ui);
        let side = matches!(opts.legend, LegendPosition::Start | LegendPosition::End)
            && ui.available_width() - legend_width - ui.spacing().item_spacing.x
                >= t.sizes.menu_min_width;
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
            ChartSize::Fit => {
                // The rows below the plot: the value list, a legend under it, the data disclosure.
                let row = |h: f32| h + ui.spacing().item_spacing.y;
                let below = row(ui.spacing().interact_size.y.max(t.sizes.target_size))
                    + if opts.labels == LabelMode::List {
                        row(ui.spacing().interact_size.y)
                    } else {
                        0.
                    }
                    + if opts.legend == LegendPosition::Bottom
                        || (!side && opts.legend == LegendPosition::End)
                    {
                        row(focus::target(t, vec2(0., t.sizes.control_sm)).y)
                    } else {
                        0.
                    };
                (ui.available_height() - below).max(t.sizes.menu_min_width)
            }
        };
        let mut samples = Vec::new();
        let mut draw = |ui: &mut Ui, state: &mut ChartState| {
            let mut plot_rect = None;
            if !view.cols.is_empty() && !view.rows.is_empty() {
                if view.has_values() {
                    let (rect, ring) = match opts.kind {
                        ChartKind::Area | ChartKind::Line | ChartKind::Bar => {
                            cartesian::paint(ui, id, height, &view, &mut samples)
                        }
                        _ => {
                            let rect = polar::paint(ui, height, &view, &mut samples);
                            (rect, rect)
                        }
                    };
                    plot_rect = Some(rect);
                    if !samples.is_empty() {
                        (hovered, activated) =
                            explore(ui, id, (rect, ring), &view, state, &samples);
                    }
                } else {
                    // Nothing to draw: the message takes the place of the plot.
                    let (rect, _) =
                        ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
                    plot_rect = Some(rect);
                }
            }
            if samples.is_empty() {
                match plot_rect {
                    Some(rect) => {
                        ui.scope_builder(
                            egui::UiBuilder::new().max_rect(rect).layout(
                                egui::Layout::centered_and_justified(egui::Direction::TopDown),
                            ),
                            |ui| ui.colored_label(t.colors.muted_foreground, "No visible values"),
                        );
                    }
                    None => {
                        ui.colored_label(t.colors.muted_foreground, "No visible values");
                    }
                }
                state.active = None;
                state.pinned = false;
            }
        };
        if side {
            let width = ui.available_width() - legend_width - ui.spacing().item_spacing.x;
            let legend = |ui: &mut Ui, state: &mut ChartState| {
                ui.allocate_ui_with_layout(
                    vec2(legend_width, height),
                    theme::vertical(ui.ctx()),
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
            ui.allocate_ui_with_layout(
                vec2(ui.available_width(), ui.spacing().interact_size.y),
                theme::horizontal(ui.ctx(), egui::Align::Center).with_main_wrap(true),
                |ui| {
                    for s in &samples {
                        ui.colored_label(
                            s.color,
                            format!("{}  {}", data[s.d].label, view.label(s)),
                        );
                    }
                },
            );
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
    (rect, ring): (Rect, Rect),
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
    focus::ring_inset(ui, &r, ring);
    let hover = r
        .hover_pos()
        .filter(|p| rect.contains(*p))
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
    // Pointer clicks need a painted target. Keyboard and accessibility
    // activations use the focused sample regardless of pointer position.
    let pointer_click = r.clicked_by(egui::PointerButton::Primary);
    if r.clicked() && (!pointer_click || hover.is_some()) {
        let chosen = if pointer_click { hover } else { state.active };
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
    let axis_labels = if opts.kind == ChartKind::Radar {
        polar::radar_layout(&painter, rect, v)
            .labels
            .into_iter()
            .map(|(label, _)| label)
            .collect()
    } else {
        Vec::new()
    };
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
        } else if opts.kind != ChartKind::Bar
            && (opts.mark != Mark::None || lone(samples, i, opts.kind))
        {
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
            let custom = opts
                .paint_label
                .filter(|_| opts.labels == LabelMode::Custom);
            let text = v.label(s);
            let ink = if matches!(
                opts.kind,
                ChartKind::Pie | ChartKind::Donut | ChartKind::Radial
            ) {
                label::ink_on(t, s.color)
            } else {
                t.colors.foreground
            };
            let galley =
                painter.layout_no_wrap(text, FontId::proportional(t.typography.small), ink);
            let size = if custom.is_some() {
                vec2(t.sizes.target_size, t.sizes.target_size)
            } else {
                galley.size()
            };
            let pos = label_centre(v, rect, samples, i, size, &axis_labels);
            if let Some(paint) = custom {
                paint(&painter, Rect::from_center_size(pos, size), s.key, t);
            } else {
                painter.galley(Rect::from_center_size(pos, size).min, galley, ink);
            }
        }
    }
    (hover, activated)
}
/// Whether sample `i` of a Line or Area chart has no neighbour in its series to join, so
/// nothing but a dot would show it.
fn lone(samples: &[Sample], i: usize, kind: ChartKind) -> bool {
    let next_to = |other: Option<&Sample>| {
        other.is_some_and(|o| o.s == samples[i].s && o.x.abs_diff(samples[i].x) == 1)
    };
    matches!(kind, ChartKind::Area | ChartKind::Line)
        && !next_to(i.checked_sub(1).and_then(|j| samples.get(j)))
        && !next_to(samples.get(i + 1))
}
/// The centre of the value label of sample `i`.
///
/// A bar's label sits just above its top. A slice's label sits in the middle of the slice. A
/// line's or radar polygon's label moves off the line, to the outside of its bend, until its
/// box clears the segments of the series (and, on a radar, the axis labels).
fn label_centre(
    v: &View<'_>,
    rect: Rect,
    samples: &[Sample],
    i: usize,
    size: egui::Vec2,
    axes: &[Rect],
) -> Pos2 {
    let t = v.t;
    let s = &samples[i];
    let bounds = rect.shrink(t.spacing.s3);
    let up = vec2(0., -1.);
    let neighbour = |j: Option<usize>| {
        j.and_then(|j| samples.get(j))
            .filter(|o| o.s == s.s && o.x.abs_diff(s.x) == 1)
            .map(|o| o.at)
    };
    let same_series: Vec<&Sample> = samples.iter().filter(|o| o.s == s.s).collect();
    let mut segments: Vec<(Pos2, Pos2)> = same_series
        .windows(2)
        .filter(|w| w[0].x.abs_diff(w[1].x) == 1)
        .map(|w| (w[0].at, w[1].at))
        .collect();
    match v.opts.kind {
        ChartKind::Bar => bounds.clamp(s.at - vec2(0., t.spacing.s3)),
        ChartKind::Pie | ChartKind::Donut | ChartKind::Radial => bounds.clamp(s.at),
        ChartKind::Radar => {
            if let (Some(first), Some(last)) = (same_series.first(), same_series.last()) {
                segments.push((last.at, first.at));
            }
            let outward = (s.at - rect.center()).normalized();
            let outward = if outward.is_finite() { outward } else { up };
            let sideways = outward.rot90();
            label::clear_spot(
                s.at,
                size,
                &[outward, -outward, sideways, -sideways, up, -up],
                t.spacing.s1,
                bounds,
                &label::Obstacles {
                    segments: &segments,
                    rects: axes,
                },
            )
        }
        _ => {
            let before = neighbour(i.checked_sub(1));
            let after = neighbour(Some(i + 1));
            let tangent = after.unwrap_or(s.at) - before.unwrap_or(s.at);
            let normal = vec2(tangent.y, -tangent.x).normalized();
            let normal = if !normal.is_finite() {
                up
            } else if normal.y > 0. {
                -normal
            } else {
                normal
            };
            // The label goes on the outside of the bend: above a peak, below a trough.
            let peak = match (before, after) {
                (Some(a), Some(b)) => s.at.y <= (a.y + b.y) * 0.5,
                _ => true,
            };
            let (near, far) = if peak {
                ([normal, up], [-normal, -up])
            } else {
                ([-normal, -up], [normal, up])
            };
            label::clear_spot(
                s.at,
                size,
                &[near[0], near[1], far[0], far[1]],
                t.spacing.s1,
                bounds,
                &label::Obstacles {
                    segments: &segments,
                    rects: &[],
                },
            )
        }
    }
}
fn tooltip(ui: &Ui, id: Id, s: &Sample, v: &View<'_>, tip: &ChartTooltip<'_>, samples: &[Sample]) {
    let t = v.t;
    egui::Tooltip::always_open(ui.ctx().clone(), ui.layer_id(), id.with("tip"), s.at).show(|ui| {
        let label = v.data[s.d].label;
        let rows: Vec<&Sample> = samples.iter().filter(|x| x.d == s.d).collect();
        let value = |sample: &Sample| {
            tip.value
                .map_or_else(|| sample.value.to_string(), |f| f(sample.key, sample.value))
        };
        let font = egui::TextStyle::Body.resolve(ui.style());
        let wide = |text: String, font: &FontId| {
            ui.painter()
                .layout_no_wrap(text, font.clone(), Color32::PLACEHOLDER)
                .size()
                .x
        };
        let gap = ui.spacing().item_spacing.x;
        let heading = tip
            .label
            .then(|| tip.title.map_or_else(|| label.to_owned(), |f| f(label)));
        // The name column, the value column and what leads each row set the width of all rows.
        let lead = |sample: &Sample| {
            let series = &v.series[sample.s];
            if tip.icons && !series.icon.is_empty() {
                wide(series.icon.to_owned(), &icons::font(t.sizes.icon_base)) + gap
            } else if tip.indicator != Indicator::Hidden {
                t.sizes.icon_sm + gap
            } else {
                0.
            }
        };
        let width = rows
            .iter()
            .map(|r| {
                lead(r)
                    + wide(v.series[r.s].name.to_owned(), &font)
                    + t.spacing.s4
                    + wide(value(r), &font)
            })
            .chain(
                heading
                    .as_ref()
                    .map(|h| wide(h.clone(), &egui::TextStyle::Body.resolve(ui.style()))),
            )
            .fold(0., f32::max);
        if let Some(heading) = heading {
            ui.strong(heading);
        }
        for sample in rows {
            let series = &v.series[sample.s];
            ui.allocate_ui_with_layout(
                vec2(width, t.sizes.control_sm),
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
                    ui.with_layout(theme::horizontal_end(ui.ctx(), egui::Align::Center), |ui| {
                        ui.label(value(sample))
                    });
                },
            );
        }
    });
}
