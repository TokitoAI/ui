//! Shared by the gallery and visual fixtures. This file is excluded from the library.
use egui::{Id, Ui};
use tokito_ui::{components::*, icons::ph, Tokens};
pub const PRESETS:&[(&str,&str)]=&[
    ("area","default interactive linear step legend stacked stacked-expand icons gradient axes"),
    ("bar","default interactive horizontal multiple stacked label label-custom mixed active negative"),
    ("line","default interactive linear step multiple dots dots-custom dots-colors label label-custom"),
    ("pie","simple separator-none label label-custom label-list legend donut donut-active donut-text stacked interactive"),
    ("radar","default dots lines-only label-custom grid-custom grid-none grid-circle grid-circle-no-lines grid-circle-fill grid-fill multiple legend icons radius"),
    ("radial","simple label grid text custom-shape stacked"),
    ("tooltip","default indicator-line indicator-none label-custom label-formatter label-none formatter icons advanced dashed off"),
];
pub fn render(
    ui: &mut Ui,
    t: &Tokens,
    family: &str,
    preset: &str,
    state: &mut ChartState,
    size: ChartSize,
) -> ChartResponse {
    let kind = match family {
        "area" | "tooltip" => ChartKind::Area,
        "bar" => ChartKind::Bar,
        "line" => ChartKind::Line,
        "pie" if preset.starts_with("donut") => ChartKind::Donut,
        "pie" => ChartKind::Pie,
        "radar" => ChartKind::Radar,
        _ => ChartKind::Radial,
    };
    let mut data =
        ["Jan", "Feb", "Mar", "Apr", "May", "Jun"].map(|m| ChartDatum::new(Id::unique(m), m));
    let values = if preset == "negative" {
        [18., -21., 11., -4., 21., -12.]
    } else {
        [18., 31., 22., 14., 26., 20.]
    }
    .map(Some);
    let secondary = [12., 14., 16., 22., 11., 17.].map(Some);
    let mut series = [
        ChartSeries::new(Id::unique("boards"), "Boards", &values),
        ChartSeries::new(Id::unique("modules"), "Modules", &secondary).slot(2),
    ];
    if matches!(preset, "icons" | "advanced") {
        for d in &mut data {
            *d = ChartDatum::new(d.id, d.label).icon(ph::CHECK);
        }
        series = [
            ChartSeries::new(Id::unique("boards"), "Boards", &values).icon(ph::CHECK),
            ChartSeries::new(Id::unique("modules"), "Modules", &secondary)
                .slot(2)
                .icon(ph::INFO),
        ];
    }
    let multi = family == "tooltip"
        || matches!(preset, "multiple" | "stacked" | "stacked-expand" | "icons")
        || (family != "pie" && matches!(preset, "legend" | "interactive"));
    if matches!(preset, "active" | "donut-active") || family == "tooltip" {
        state.active = Some(ChartPoint {
            series: series[0].id,
            datum: data[2].id,
        });
    }
    let mut opts =
        ChartOptions::new(kind, "Production", "Monthly production by product").size(size);
    if family == "area" && preset != "axes" {
        opts = opts.axes(true, false);
    }
    if family == "radial" && preset != "grid" {
        opts = opts.grid(ChartGrid::None);
    }
    if family == "tooltip" {
        let tooltip = match preset {
            "off" => None,
            "indicator-line" => Some(ChartTooltip::new().indicator(Indicator::Line)),
            "indicator-none" => Some(ChartTooltip::new().indicator(Indicator::Hidden)),
            "label-custom" => Some(ChartTooltip::new().title(&|_| "Monthly output".into())),
            "label-formatter" => Some(ChartTooltip::new().title(&|label| format!("{label} 2026"))),
            "label-none" => Some(ChartTooltip::new().label(false)),
            "formatter" => Some(ChartTooltip::new().value(&|_, v| format!("{v} units"))),
            "advanced" => Some(
                ChartTooltip::new()
                    .title(&|s| format!("Output · {s}"))
                    .value(&|_, v| format!("{v} pcs")),
            ),
            "dashed" => Some(ChartTooltip::new().indicator(Indicator::Dashed)),
            _ => Some(ChartTooltip::new()),
        };
        opts = opts.tooltip(tooltip);
    } else {
        opts = match preset {
            "interactive" => opts.interactive(true).legend(LegendPosition::Top),
            "linear" => opts.curve(Curve::Linear),
            "step" => opts.curve(Curve::Step),
            "legend" | "icons" => opts.legend(LegendPosition::Bottom),
            "stacked" => opts.stack(StackMode::Stacked),
            "stacked-expand" => opts.stack(StackMode::Percent),
            "gradient" => opts.gradient(true),
            "horizontal" => opts.horizontal(true),
            "label" => opts.labels(LabelMode::Value),
            "label-custom" => opts
                .labels(LabelMode::Custom)
                .label_format(&|_, v| format!("{v} u")),
            "mixed" | "dots-colors" => opts.mark(Mark::PerDatum),
            "dots" => opts.mark(Mark::Dot),
            "dots-custom" => opts.mark(Mark::Custom).paint_mark(&|p, r, _, t| {
                p.rect_filled(r, t.radius.rounding_xs(), t.colors.chart_3);
            }),
            "separator-none" => opts.separator(false),
            "label-list" => opts.labels(LabelMode::List),
            "donut-text" | "text" => opts.center("131"),
            "lines-only" => opts.fill(false),
            "grid-custom" => opts.grid(ChartGrid::Custom).paint_grid(&|p, r, t| {
                p.circle_stroke(
                    r.center(),
                    r.height() / 3.,
                    (t.sizes.stroke_heavy, t.colors.border_strong),
                );
            }),
            "grid-none" => opts.grid(ChartGrid::None),
            "grid-circle" => opts.grid(ChartGrid::Circle),
            "grid-circle-no-lines" => opts.grid(ChartGrid::CircleNoSpokes),
            "grid-circle-fill" => opts.grid(ChartGrid::CircleFill),
            "grid-fill" => opts.grid(ChartGrid::PolygonFill),
            "radius" => opts.radius_fraction(0.75),
            "custom-shape" => opts.paint_shape(&|p, r, _, t| {
                p.circle_filled(
                    r.center(),
                    t.sizes.slider_marker_radius,
                    t.colors.background,
                );
            }),
            _ => opts,
        };
    }
    chart(
        ui,
        t,
        (family, preset),
        &data,
        &series[..if multi { 2 } else { 1 }],
        state,
        opts,
    )
}
