//! A category axis labels as many categories as fit, evenly, never on top of each other.
use egui::{vec2, Id};
use tokito_ui::{components::*, testing};

const NAMES: [&str; 8] = [
    "Resistors",
    "Capacitors",
    "Inductors",
    "Connectors",
    "Diodes",
    "Switches",
    "Crystals",
    "Sensors",
];

fn labels(
    tag: &str,
    kind: ChartKind,
    names: &[&'static str],
    size: egui::Vec2,
    horizontal: bool,
) -> Vec<(usize, egui::Rect)> {
    let mut found = Vec::new();
    testing::steps(|case| {
        let t = case.tokens;
        let data: Vec<_> = names
            .iter()
            .map(|n| ChartDatum::new(Id::unique(("axis-datum", *n)), n))
            .collect();
        let values: Vec<_> = (0..names.len()).map(|i| Some(10.0 + i as f64)).collect();
        let series = [ChartSeries::new(
            Id::unique("axis-series"),
            "Count",
            &values,
        )];
        let mut state = ChartState::default();
        let mut h = testing::builder(t).with_size(size).build_ui(move |ui| {
            let mut options = ChartOptions::new(kind, "Parts", "Part counts by category")
                .size(ChartSize::Compact);
            if horizontal {
                options = options.horizontal(true);
            }
            let _ = chart(ui, &t, "axis", &data, &series, &mut state, options);
        });
        h.run_steps(4);
        testing::assert_all_visible(&h, &["Show data"]);
        found.clear();
        for (text, pos, width) in testing::painted_text(&h) {
            let whole = |n: &&str| *n == text;
            let shortened = |n: &&str| {
                text.strip_suffix('…')
                    .is_some_and(|prefix| !prefix.is_empty() && n.starts_with(prefix))
            };
            if let Some(index) = names.iter().position(|n| whole(n) || shortened(n)) {
                let height = t.typography.body;
                found.push((index, egui::Rect::from_min_size(pos, vec2(width, height))));
            }
        }
        case.snapshot(&mut h, &format!("data/category-axis-{tag}"));
    });
    found
}

fn assert_even_and_apart(found: &[(usize, egui::Rect)], total: usize) {
    assert!(!found.is_empty(), "no category label was drawn");
    assert_eq!(found[0].0, 0, "the first category is always labelled");
    let step = found.get(1).map_or(1, |second| second.0 - found[0].0);
    for pair in found.windows(2) {
        assert_eq!(pair[1].0 - pair[0].0, step, "labels are evenly spaced");
        assert!(
            !pair[0].1.expand(1.0).intersects(pair[1].1),
            "labels {} and {} overlap",
            pair[0].0,
            pair[1].0
        );
    }
    assert!(found.last().unwrap().0 < total);
}

#[test]
fn every_category_is_labelled_when_the_labels_fit() {
    let found = labels(
        "bars-fit",
        ChartKind::Bar,
        &NAMES[..4],
        vec2(640.0, 420.0),
        false,
    );
    assert_eq!(found.len(), 4, "all four labels fit and are drawn");
    assert_even_and_apart(&found, 4);
}

#[test]
fn crowded_labels_are_shortened_before_any_is_dropped() {
    let found = labels(
        "bars-crowded",
        ChartKind::Bar,
        &NAMES,
        vec2(420.0, 420.0),
        false,
    );
    assert_eq!(found.len(), NAMES.len(), "every category keeps a label");
    assert_even_and_apart(&found, NAMES.len());
}

#[test]
fn labels_too_crowded_even_when_shortened_are_thinned_evenly() {
    let found = labels(
        "bars-very-crowded",
        ChartKind::Bar,
        &NAMES,
        vec2(200.0, 420.0),
        false,
    );
    assert!(found.len() < NAMES.len() && found.len() >= 2, "{found:?}");
    assert_even_and_apart(&found, NAMES.len());
}

#[test]
fn a_line_chart_labels_more_than_its_first_point() {
    let numbers: [&'static str; 8] = ["#1", "#2", "#3", "#4", "#5", "#6", "#7", "#8"];
    let found = labels("line", ChartKind::Line, &numbers, vec2(420.0, 420.0), false);
    assert_eq!(found.len(), 8, "short labels all fit");
    assert_even_and_apart(&found, 8);
}

#[test]
fn horizontal_bars_label_each_row() {
    let found = labels(
        "bars-horizontal",
        ChartKind::Bar,
        &NAMES[..4],
        vec2(420.0, 420.0),
        true,
    );
    assert_eq!(found.len(), 4);
    assert_even_and_apart(&found, 4);
}
