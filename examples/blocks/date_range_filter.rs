//! A date-range filter above a table: presets, a two-month calendar and a result count.
use std::sync::LazyLock;

use tokito_ui::components::*;
use tokito_ui::Tokens;

static LOCALE: LazyLock<CalendarLocale> = LazyLock::new(CalendarLocale::en_us);

/// The date the block treats as today, so snapshots never depend on the clock.
pub fn today() -> CivilDate {
    CivilDate::new(2026, 12, 16).expect("2026-12-16 is a real date")
}

/// What the filter tells its host.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// The range changed; `None` means all dates.
    Range(Option<DateRange>),
}

pub struct State {
    pub range: Option<DateRange>,
    pub sort: SortState,
}

impl Default for State {
    fn default() -> Self {
        let today = today();
        Self {
            range: Some(DateRange::new(today.add_days(-6), today)),
            sort: SortState::default(),
        }
    }
}

/// One order per day for thirty days, ending today.
const ORDER_DAYS: i32 = 30;

fn amount(day: i32) -> u32 {
    // A fixed pattern, so the same day always shows the same amount.
    120 + ((day * 37) % 11) as u32 * 15
}

struct Order {
    id: String,
    date: CivilDate,
    amount: u32,
}

fn orders() -> Vec<Order> {
    (0..ORDER_DAYS)
        .map(|i| Order {
            id: format!("PO-{}", 1001 + i),
            date: today().add_days(i - (ORDER_DAYS - 1)),
            amount: amount(i),
        })
        .collect()
}

pub fn show(ui: &mut egui::Ui, t: &Tokens, s: &mut State) -> Option<Action> {
    let today = today();
    let before = s.range;
    let presets = [
        ("Last 7 days", DateRange::new(today.add_days(-6), today)),
        ("Last 14 days", DateRange::new(today.add_days(-13), today)),
        ("Last 30 days", DateRange::new(today.add_days(-29), today)),
    ];
    egui::Frame::new()
        .fill(t.colors.background)
        .inner_margin(t.spacing.s4)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            let _ = Toolbar::new(ui, "order_filters")
                .accessible_label("Order filters")
                .show(
                    ui,
                    t,
                    |slot| {
                        let range = &mut s.range;
                        let _ = slot.add(|ui| {
                            DateRangePicker::new("orders_range", range, today)
                                .label("Order date")
                                .presets(&presets)
                                .calendar(CalendarOptions::default().locale(&LOCALE))
                                .show(ui, t)
                                .response
                        });
                    },
                    |_| {},
                );
            ui.add_space(t.spacing.s3);
            let all = orders();
            let mut shown: Vec<&Order> = all
                .iter()
                .filter(|order| match s.range {
                    Some(range) => range.contains(order.date),
                    None => true,
                })
                .collect();
            match (s.sort.column, s.sort.dir) {
                (0, SortDir::Desc) => shown.reverse(),
                (1, SortDir::Desc) => shown.reverse(),
                (2, SortDir::Asc) => shown.sort_by_key(|order| order.amount),
                (2, SortDir::Desc) => shown.sort_by_key(|order| std::cmp::Reverse(order.amount)),
                _ => {}
            }
            let span = match s.range {
                Some(range) => LOCALE.format_range(&range),
                None => "all dates".to_owned(),
            };
            ui.label(format!("{} orders, {span}", shown.len()));
            ui.add_space(t.spacing.s2);
            let columns = [
                DataColumn::new("Order", ColumnWidth::Flex(t.sizes.column_medium)),
                DataColumn::new("Date", ColumnWidth::Flex(t.sizes.column_wide)),
                DataColumn::numeric("Amount", ColumnWidth::Fixed(t.sizes.column_narrow)),
            ];
            let _ = data_table(
                ui,
                t,
                "orders",
                &columns,
                &mut s.sort,
                DataTable::new(shown.len(), t.sizes.control_md).name("Orders"),
                |row, i| {
                    let order = shown[i];
                    row.col(|ui| {
                        ui.label(&order.id);
                    });
                    row.col(|ui| {
                        ui.label(LOCALE.format_long(order.date));
                    });
                    row.col(|ui| {
                        ui.label(format!("${}", order.amount));
                    });
                },
            );
        });
    (s.range != before).then_some(Action::Range(s.range))
}
