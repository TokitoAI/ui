//! A project dashboard: key figures, an alert to act on and a sortable table of recent builds.
use tokito_ui::components::*;
use tokito_ui::icons::ph;
use tokito_ui::Tokens;

/// What the dashboard tells its host.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    NewDesign,
    ReviewParts,
}

#[derive(Default)]
pub struct State {
    pub reviewed: bool,
    pub builds: SortState,
}

struct Build {
    number: &'static str,
    board: &'static str,
    passed: Option<bool>,
    seconds: u32,
}

const BUILDS: [Build; 5] = [
    Build {
        number: "#128",
        board: "Rev C",
        passed: Some(true),
        seconds: 252,
    },
    Build {
        number: "#127",
        board: "Rev C",
        passed: Some(false),
        seconds: 238,
    },
    Build {
        number: "#126",
        board: "Rev B",
        passed: Some(true),
        seconds: 241,
    },
    Build {
        number: "#125",
        board: "Rev B",
        passed: Some(true),
        seconds: 227,
    },
    Build {
        number: "#124",
        board: "Rev B",
        passed: None,
        seconds: 40,
    },
];

fn duration(seconds: u32) -> String {
    format!("{}m {:02}s", seconds / 60, seconds % 60)
}

fn status(build: &Build) -> (BannerKind, &'static str, &'static str) {
    match build.passed {
        Some(true) => (BannerKind::Success, ph::CHECK_CIRCLE, "Passed"),
        Some(false) => (BannerKind::Danger, ph::X_CIRCLE, "Failed"),
        None => (BannerKind::Info, ph::PROHIBIT, "Cancelled"),
    }
}

/// Rows in display order for the chosen sort.
fn ordered(sort: SortState) -> Vec<&'static Build> {
    let mut rows: Vec<&Build> = BUILDS.iter().collect();
    let key = |b: &Build| -> (String, u32) {
        match sort.column {
            0 => (b.number.to_owned(), 0),
            1 => (b.board.to_owned(), 0),
            2 => (status(b).2.to_owned(), 0),
            _ => (String::new(), b.seconds),
        }
    };
    match sort.dir {
        SortDir::Asc => rows.sort_by_key(|b| key(b)),
        SortDir::Desc => rows.sort_by_key(|b| std::cmp::Reverse(key(b))),
        _ => {}
    }
    rows
}

pub fn show(ui: &mut egui::Ui, t: &Tokens, s: &mut State) -> Option<Action> {
    let mut action = None;
    egui::Frame::new()
        .fill(t.colors.background)
        .inner_margin(t.spacing.s4)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            let _ = app_header(
                ui,
                t,
                "dashboard_header",
                "Dashboard header",
                |ui| {
                    ui.strong("Buck converter rev C");
                },
                |_| {},
                |ui| {
                    if Button::new("New design")
                        .leading_icon(ph::PLUS)
                        .show(ui, t)
                        .clicked()
                    {
                        action = Some(Action::NewDesign);
                    }
                },
            );
            ui.add_space(t.spacing.s3);
            let tile_width = (ui.available_width() - t.spacing.s3 * 3.0) / 4.0;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = t.spacing.s3;
                let tiles = [
                    ("Open designs", "12", "3 shared with you", false),
                    ("Parts in BOM", "248", "9 added this week", false),
                    ("ERC warnings", "3", "1 needs a fix", true),
                    ("Unit cost", "$14.20", "At 100 units", false),
                ];
                for (caption, value, description, highlighted) in tiles {
                    let _ = stat_tile_with(
                        ui,
                        t,
                        caption,
                        StatTile::new(caption, value)
                            .description(description)
                            .highlighted(highlighted)
                            .width(tile_width),
                    );
                }
            });
            ui.add_space(t.spacing.s4);
            if !s.reviewed {
                let response = alert(
                    ui,
                    t,
                    "eol_parts",
                    Alert::new("Two parts in the BOM are end-of-life.")
                        .title("Parts need attention")
                        .action("Review"),
                );
                if response.action_clicked {
                    s.reviewed = true;
                    action = Some(Action::ReviewParts);
                }
                ui.add_space(t.spacing.s4);
            }
            let _ = Card::new()
                .id(ui, "recent_builds")
                .show(ui, t, |ui, slots| {
                    slots.header_simple(ui, "Recent builds", None, |_| {});
                    slots.content(ui, |ui| {
                        let columns = [
                            DataColumn::new("Build", ColumnWidth::Fixed(t.sizes.column_narrow)),
                            DataColumn::new("Board", ColumnWidth::Flex(t.sizes.column_narrow)),
                            DataColumn::new("Status", ColumnWidth::Flex(t.sizes.column_narrow)),
                            DataColumn::numeric(
                                "Duration",
                                ColumnWidth::Fixed(t.sizes.column_medium),
                            ),
                        ];
                        let rows = ordered(s.builds);
                        let _ = data_table(
                            ui,
                            t,
                            "builds",
                            &columns,
                            &mut s.builds,
                            DataTable::new(rows.len(), t.sizes.control_md)
                                .name("Recent builds")
                                .scroll(false)
                                .framed(false),
                            |row, i| {
                                let build = rows[i];
                                row.col(|ui| {
                                    ui.label(build.number);
                                });
                                row.col(|ui| {
                                    ui.label(build.board);
                                });
                                row.col(|ui| {
                                    let (kind, glyph, text) = status(build);
                                    let _ = status_badge(ui, t, kind, Some(glyph), text);
                                });
                                row.col(|ui| {
                                    ui.label(duration(build.seconds));
                                });
                            },
                        );
                    });
                });
        });
    action
}
