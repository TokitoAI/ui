//! Layout: tabs, breadcrumbs, pagination, accordions and collapsibles.
use egui::Ui;
use tokito_ui::{components as c, Tokens};

/// What the demo remembers.
pub struct State {
    tab: String,
    page: usize,
    accordion: c::AccordionState,
    margins: bool,
}

impl Default for State {
    fn default() -> Self {
        State {
            tab: "overview".to_owned(),
            page: 2,
            accordion: c::AccordionState::single(Some("power".into())),
            margins: true,
        }
    }
}

/// Draws the demo.
pub fn show(ui: &mut Ui, t: &Tokens, s: &mut State) {
    // snippet:start
    let tabs = [
        c::TabDef::new("overview", "Overview"),
        c::TabDef::new("parts", "Parts"),
        c::TabDef::new("history", "History"),
    ];
    let _ = c::Tabs::new(ui, "demo-tabs").show(ui, t, &tabs, &mut s.tab, |ui, active| {
        ui.add_space(t.spacing.s2);
        ui.label(format!("The {active} tab is open."));
    });
    ui.add_space(t.spacing.s3);
    let crumbs = [
        c::BreadcrumbItem::new("Projects"),
        c::BreadcrumbItem::new("Shield"),
        c::BreadcrumbItem::new("Schematic"),
    ];
    let _ = c::Breadcrumb::new(ui, "demo-crumbs").show(ui, t, &crumbs);
    ui.add_space(t.spacing.s3);
    let _ = c::Pagination::new(ui, "demo-pages").show(ui, t, &mut s.page, 6);
    ui.add_space(t.spacing.s3);
    let _ = c::Accordion::new(ui, "demo-accordion")
        .variant(c::AccordionVariant::Bordered)
        .show_controlled(ui, t, &mut s.accordion, |acc| {
            acc.item("power", "Power", |ui| {
                ui.label("A 5 V rail from USB-C.");
            });
            acc.item("signals", "Signals", |ui| {
                ui.label("Twelve GPIO lines on the header.");
            });
            acc.item("notes", "Notes", |ui| {
                ui.label("Keep the antenna clear of copper.");
            });
        });
    ui.add_space(t.spacing.s3);
    let _ = c::Collapsible::new(ui, "demo-collapsible").show_controlled(
        ui,
        t,
        &mut s.margins,
        "Thermal design margins",
        |ui| {
            ui.label("The regulator stays below 85 C at full load.");
        },
    );
    // snippet:end
}
