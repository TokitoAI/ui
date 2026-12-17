//! The six families, each with a live demo and the code that runs it.
use egui::Ui;
use tokito_ui::components as c;

use super::{band, cap, columns, contained, Tone};
use crate::app::Page;
use crate::content::{id, FAMILIES};
use crate::layout::Cx;
use crate::widgets::{code_panel, muted, rich, section_heading, Style};

/// Draws the Components section.
pub fn show(ui: &mut Ui, cx: &Cx, page: &mut Page) {
    let t = cx.t;
    band(ui, cx, id::COMPONENTS, Tone::Page, None, |ui| {
        section_heading(ui, cx, &page.content.components.heading);
        ui.add_space(t.spacing.s6);
        if cx.l.phone() {
            picker(ui, cx, page);
            ui.add_space(t.spacing.s4);
            panel(ui, cx, page);
        } else {
            tabs(ui, cx, page);
        }
        ui.add_space(t.spacing.s5);
        let style = Style {
            size: cx.ty.small,
            weight: t.typography.weight_regular,
            color: t.colors.muted_foreground,
        };
        ui.scope(|ui| {
            cap(ui, cx.m.prose);
            let hint = page.content.components.hint;
            crate::widgets::caption(ui, cx, hint);
            ui.add_space(t.spacing.s2);
            rich(ui, cx, &page.content.components.studio_note, style);
        });
    });
}

fn picker(ui: &mut Ui, cx: &Cx, page: &mut Page) {
    let mut chosen = Some(FAMILIES[page.family].name);
    let _ = c::Select::new("family-select", &mut chosen)
        .label("Family")
        .show(ui, cx.t, |o| {
            for family in FAMILIES {
                o.option(family.name, family.name);
            }
        });
    if let Some(name) = chosen {
        page.family = FAMILIES.iter().position(|f| f.name == name).unwrap_or(0);
    }
}

fn tabs(ui: &mut Ui, cx: &Cx, page: &mut Page) {
    let defs: Vec<_> = FAMILIES
        .iter()
        .map(|f| c::TabDef::new(f.folder, f.name))
        .collect();
    let mut active = FAMILIES[page.family].folder.to_owned();
    let _ = c::Tabs::new(ui, "family-tabs").show(ui, cx.t, &defs, &mut active, |ui, _| {
        ui.add_space(cx.t.spacing.s4);
        panel(ui, cx, page);
    });
    page.family = FAMILIES
        .iter()
        .position(|f| f.folder == active)
        .unwrap_or(0);
}

/// The blurb, the demo and its code for the family that is open.
fn panel(ui: &mut Ui, cx: &Cx, page: &mut Page) {
    let t = cx.t;
    let family = FAMILIES[page.family];
    ui.scope(|ui| {
        cap(ui, cx.m.lead);
        muted(ui, cx, family.blurb);
    });
    ui.add_space(t.spacing.s4);
    let index = page.family;
    let snippet = page.demos.snippets[index].clone();
    let Page { demos, toasts, .. } = page;
    let mut demo = |ui: &mut Ui| {
        contained(ui, |ui| {
            egui::Frame::new()
                .fill(t.colors.card)
                .stroke((t.sizes.stroke, t.colors.border))
                .corner_radius(t.radius.rounding_lg())
                .inner_margin(t.spacing.s5)
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.set_min_height(cx.m.tabs_min);
                    ui.spacing_mut().item_spacing = egui::vec2(t.spacing.s2, t.spacing.s3);
                    demos.show(index, ui, t, toasts);
                })
        });
    };
    let code = |ui: &mut Ui| {
        code_panel(
            ui,
            cx,
            "family-code",
            &format!(
                "{} demo code, {}",
                family.name,
                if cx.l.desktop() {
                    "beside the demo"
                } else {
                    "below the demo"
                }
            ),
            "demo.rs",
            "rust",
            &snippet,
        );
    };
    if cx.l.desktop() {
        columns(ui, cx.l.gap, &[cx.l.span(7), cx.l.span(5)], |i, ui| {
            if i == 0 {
                demo(ui)
            } else {
                code(ui)
            }
        });
    } else {
        demo(ui);
        ui.add_space(t.spacing.s4);
        code(ui);
    }
}
