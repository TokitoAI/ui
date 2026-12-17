//! The floating overlays: popover, tooltip, hover card and navigation menu.
use super::super::super::c;
use eframe::egui;
use tokito_ui::components::overlays::engine::Align;
use tokito_ui::components::overlays::{
    set_tooltip_provider, tooltip_provider, NavigationMenu, NavigationOrientation, PopoverWidth,
    Side,
};
use tokito_ui::components::{HoverCard, Popover, Tooltip};
use tokito_ui::Tokens;

#[derive(Clone, Copy)]
struct Options {
    arrow: bool,
    width: usize,
    modal: bool,
    delay: f32,
    viewport: bool,
    format: usize,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            arrow: true,
            width: 0,
            modal: false,
            delay: 0.7,
            viewport: true,
            format: 0,
        }
    }
}

const SIDES: [(&str, Side); 4] = [
    ("Top", Side::Top),
    ("Right", Side::Right),
    ("Bottom", Side::Bottom),
    ("Left", Side::Left),
];
const ALIGNS: [(&str, Align); 3] = [
    ("Start", Align::Start),
    ("Center", Align::Center),
    ("End", Align::End),
];
const WIDTHS: [&str; 4] = ["Default", "240 px", "Match trigger", "Fit"];

pub(super) fn show(ui: &mut egui::Ui, t: &Tokens) {
    let key = egui::Id::unique("gallery_floating_options");
    let mut o: Options = ui.data(|d| d.get_temp(key)).unwrap_or_default();
    popover(ui, t, &mut o);
    tooltip(ui, t, &mut o);
    hover_card(ui, t);
    navigation(ui, t, &mut o);
    classic(ui, t);
    ui.data_mut(|d| d.insert_temp(key, o));
}

fn popover(ui: &mut egui::Ui, t: &Tokens, o: &mut Options) {
    c::section_header(ui, t, "Popover", None);
    ui.horizontal(|ui| {
        c::switch(ui, t, &mut o.arrow, "Arrow");
        c::switch(ui, t, &mut o.modal, "Modal");
        for (i, label) in WIDTHS.iter().enumerate() {
            if ui.selectable_label(o.width == i, *label).clicked() {
                o.width = i;
            }
        }
    });
    let width = [
        PopoverWidth::Default,
        PopoverWidth::Px(t.spacing.s8 * 5.0),
        PopoverWidth::MatchAnchor,
        PopoverWidth::Fit,
    ][o.width];
    egui::Grid::new("gallery_popover_grid").show(ui, |ui| {
        for (side_name, side) in SIDES {
            for (align_name, align) in ALIGNS {
                let trigger = ui.button(format!("{side_name} {align_name}"));
                let _ = Popover::new(("gallery_popover", side_name, align_name))
                    .side(side)
                    .align(align)
                    .arrow(o.arrow)
                    .modal(o.modal)
                    .width(width)
                    .show(&trigger, t, |ui| {
                        ui.label("Set the dimensions for the layer.");
                        c::select(
                            ui,
                            t,
                            ("gallery_popover_select", side_name, align_name),
                            ["PDF", "SVG", "PNG"][o.format],
                            t.spacing.s8 * 3.0,
                            |ui| {
                                for (i, format) in ["PDF", "SVG", "PNG"].iter().enumerate() {
                                    if c::select_option(ui, t, format, i == o.format) {
                                        o.format = i;
                                    }
                                }
                            },
                        );
                    });
            }
            ui.end_row();
        }
    });
    ui.add_space(t.spacing.s4);
}

fn tooltip(ui: &mut egui::Ui, t: &Tokens, o: &mut Options) {
    c::section_header(ui, t, "Tooltip", None);
    let mut provider = tooltip_provider(ui.ctx());
    if ui
        .add(egui::Slider::new(&mut o.delay, 0.0..=2.0).text("Delay (s)"))
        .changed()
    {
        provider.delay = o.delay;
        set_tooltip_provider(ui.ctx(), provider);
    }
    ui.horizontal(|ui| {
        for (name, side) in SIDES {
            let trigger = ui.button(name);
            Tooltip::new(format!("Opens on the {}", name.to_lowercase()))
                .side(side)
                .show(&trigger, t);
        }
        let save = ui.button("Save");
        Tooltip::new("Save the document")
            .shortcut("Ctrl S")
            .show(&save, t);
        let flat = ui.button("No arrow");
        Tooltip::new("A plain tooltip").arrow(false).show(&flat, t);
        let disabled = ui.add_enabled(false, egui::Button::new("Disabled"));
        Tooltip::new("Disabled controls still explain themselves").show(&disabled, t);
    });
    ui.add_space(t.spacing.s4);
}

fn hover_card(ui: &mut egui::Ui, t: &Tokens) {
    c::section_header(ui, t, "Hover card", None);
    let link = ui.link("@tokito");
    let _ = HoverCard::new("gallery_hover_card").show(&link, t, |ui| {
        ui.strong("@tokito");
        ui.label("Tools for people who build software.");
        let _ = ui.button("Follow");
    });
    ui.add_space(t.spacing.s4);
}

fn navigation(ui: &mut egui::Ui, t: &Tokens, o: &mut Options) {
    c::section_header(ui, t, "Navigation menu", None);
    c::switch(ui, t, &mut o.viewport, "Shared viewport");
    for (id, orientation) in [
        ("gallery_nav_horizontal", NavigationOrientation::Horizontal),
        ("gallery_nav_vertical", NavigationOrientation::Vertical),
    ] {
        let _ = NavigationMenu::new(id)
            .orientation(orientation)
            .viewport(o.viewport)
            .show(ui, t, |nav| {
                nav.trigger("Getting started", |panel| {
                    panel.link(
                        "Introduction",
                        Some("Re-usable components built with egui."),
                        false,
                    );
                    panel.link(
                        "Installation",
                        Some("How to install and structure an app."),
                        false,
                    );
                    panel.link("Typography", Some("Styles for headings and text."), false);
                });
                nav.trigger("Components", |panel| {
                    panel.link(
                        "Alert dialog",
                        Some("A modal that interrupts the user."),
                        false,
                    );
                    panel.link("Hover card", Some("A preview for sighted users."), false);
                    panel.link("Tooltip", None, false);
                });
                nav.link("Docs", true);
            });
        ui.add_space(t.spacing.s8);
    }
}

/// The first-generation popover card.
fn classic(ui: &mut egui::Ui, t: &Tokens) {
    c::section_header(ui, t, "Popover card", None);
    let trigger = c::Button::new("Credits")
        .variant(c::ActionVariant::Outline)
        .show(ui, t);
    c::popover_card(&trigger, t, "gallery_credits", t.sizes.panel_width, |ui| {
        ui.label("412 credits left");
    });
}
