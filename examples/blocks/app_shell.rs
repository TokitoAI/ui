//! An app shell: a sidebar that collapses to an icon rail, a header with a breadcrumb and a page of items.
use tokito_ui::components::*;
use tokito_ui::icons::ph;
use tokito_ui::{focus, theme, Tokens};

use super::command_palette::{Command, Palette};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Route {
    Home,
    Designs,
    Parts,
    Builds,
    Settings,
}

impl Route {
    const WORKSPACE: [Route; 4] = [Route::Home, Route::Designs, Route::Parts, Route::Builds];

    pub fn title(self) -> &'static str {
        match self {
            Route::Home => "Home",
            Route::Designs => "Designs",
            Route::Parts => "Parts",
            Route::Builds => "Builds",
            Route::Settings => "Settings",
        }
    }

    fn glyph(self) -> &'static str {
        match self {
            Route::Home => ph::HOUSE,
            Route::Designs => ph::CPU,
            Route::Parts => ph::PACKAGE,
            Route::Builds => ph::HAMMER,
            Route::Settings => ph::GEAR_SIX,
        }
    }

    fn subtitle(self) -> &'static str {
        match self {
            Route::Home => "Pick up where you left off.",
            Route::Designs => "Every schematic in this workspace.",
            Route::Parts => "Components your designs use.",
            Route::Builds => "Recent fabrication and test builds.",
            Route::Settings => "Workspace preferences.",
        }
    }

    fn items(self) -> [(&'static str, &'static str); 3] {
        match self {
            Route::Home => [
                ("Buck converter rev C", "Edited 2 hours ago"),
                ("USB-C PD breakout", "Edited yesterday"),
                ("Sensor hub", "Edited Monday"),
            ],
            Route::Designs => [
                ("Buck converter rev C", "12 sheets · shared with 3 people"),
                ("USB-C PD breakout", "4 sheets · private"),
                ("Sensor hub", "9 sheets · shared with 1 person"),
            ],
            Route::Parts => [
                ("TPS54331 buck regulator", "Used in 2 designs"),
                ("10 µH shielded inductor", "Used in 1 design"),
                ("22 µF ceramic capacitor", "Used in 3 designs"),
            ],
            Route::Builds => [
                ("Build #128 · Buck converter rev C", "Passed in 4m 12s"),
                ("Build #127 · Buck converter rev C", "Failed in 3m 58s"),
                ("Build #126 · USB-C PD breakout", "Passed in 4m 01s"),
            ],
            Route::Settings => [
                ("Workspace name", "Acme Hardware"),
                ("Default board house", "Fab Express"),
                ("Units", "Millimetres"),
            ],
        }
    }
}

/// What the shell tells its host.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Navigate(Route),
    Command(Command),
}

pub struct State {
    pub sidebar: SidebarState,
    pub route: Route,
    /// Opened by Ctrl+K from anywhere in the shell.
    pub palette: Palette,
}

impl Default for State {
    fn default() -> Self {
        Self {
            sidebar: SidebarState::new(false),
            route: Route::Home,
            palette: Palette::default(),
        }
    }
}

pub fn show(ui: &mut egui::Ui, t: &Tokens, s: &mut State) -> Option<Action> {
    s.palette.open_on_shortcut(ui.ctx());
    let State {
        sidebar,
        route,
        palette,
    } = s;
    let current = *route;
    let mut chosen = None;
    let _ = Sidebar::new(ui, "shell_sidebar")
        .collapsible(SidebarCollapsible::Icon)
        .accessible_label("Main navigation")
        .show(
            ui,
            t,
            sidebar,
            |sb| {
                let collapsed = sb.is_icon_collapsed();
                sb.header(|ui| {
                    let size = egui::vec2(ui.available_width(), t.sizes.control_md);
                    let layout = theme::horizontal(ui.ctx(), egui::Align::Center);
                    ui.allocate_ui_with_layout(size, layout, |ui| {
                        let _ = icon_avatar(ui, t, ph::CIRCUITRY, t.sizes.control_md);
                        if !collapsed {
                            ui.strong("Workbench");
                        }
                    });
                });
                sb.content(|content| {
                    content.group(Some("Workspace"), |g| {
                        g.menu(|m| {
                            for target in Route::WORKSPACE {
                                let mut item = SidebarMenuItem::new(target.title())
                                    .icon(target.glyph())
                                    .active(current == target)
                                    .tooltip(target.title());
                                if target == Route::Designs {
                                    item = item.badge("12");
                                }
                                if m.item(item).response.clicked() {
                                    chosen = Some(target);
                                }
                            }
                        });
                    });
                    content.separator();
                    content.group(None, |g| {
                        g.menu(|m| {
                            let item = SidebarMenuItem::new(Route::Settings.title())
                                .icon(Route::Settings.glyph())
                                .active(current == Route::Settings)
                                .tooltip(Route::Settings.title());
                            if m.item(item).response.clicked() {
                                chosen = Some(Route::Settings);
                            }
                        });
                    });
                });
            },
            |ui, sidebar| {
                egui::Frame::new()
                    .fill(t.colors.background)
                    .inner_margin(t.spacing.s4)
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        let _ = app_header(
                            ui,
                            t,
                            "shell_header",
                            "Workbench header",
                            |ui| {
                                let _ = sidebar_trigger(ui, t, sidebar);
                                let crumbs = [
                                    BreadcrumbItem::new("Workbench"),
                                    BreadcrumbItem::new(current.title()),
                                ];
                                let _ = Breadcrumb::new(ui, "shell_crumbs").show(ui, t, &crumbs);
                            },
                            |_| {},
                            |ui| {
                                // The sidebar trigger at the start edge has an invisible hit
                                // box around its glyph; give the end the same inset.
                                let side = egui::vec2(t.sizes.control_sm, t.sizes.control_sm);
                                ui.add_space((focus::target(t, side).x - t.sizes.icon_md) / 2.0);
                                let _ = avatar(ui, t, "Jane Lee", t.sizes.control_md);
                                let _ = kbd_row(ui, t, &["Ctrl", "K"]);
                            },
                        );
                        ui.add_space(t.spacing.s4);
                        page_header(ui, t, current.title(), current.subtitle());
                        ui.add_space(t.spacing.s3);
                        item_group(
                            ui,
                            t,
                            ("route_items", current.title()),
                            Some("Route items"),
                            |ui| {
                                for (i, (title, description)) in
                                    current.items().into_iter().enumerate()
                                {
                                    let _ = Item::new(title)
                                        .id(ui, (current.title(), i))
                                        .description(description)
                                        .show(ui, t);
                                }
                            },
                        );
                    });
            },
        );
    let ran = palette.show(ui.ctx(), t);
    if let Some(target) = chosen {
        *route = target;
        return Some(Action::Navigate(target));
    }
    ran.map(Action::Command)
}
