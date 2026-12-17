//! One theme value: the preset, the corner radius and the code.
use egui::{Frame, Ui};
use tokito_ui::{components as c, theme, Tokens};

use super::{band, columns, Tone};
use crate::app::{Page, ThemeState};
use crate::content::{id, THEME_CHOICES};
use crate::layout::Cx;
use crate::widgets::{code_panel, rich, section_heading, Style};

/// The preset the page is showing, as an index into the four presets.
fn shown_preset(state: &ThemeState, tokens: &Tokens) -> usize {
    match state.choice {
        1..=4 => state.choice - 1,
        _ => match (tokens.colors.dark, state.high_contrast) {
            (true, false) => 0,
            (false, false) => 1,
            (true, true) => 2,
            (false, true) => 3,
        },
    }
}

/// Draws the Theming section.
pub fn show(ui: &mut Ui, cx: &Cx, page: &mut Page) {
    let t = cx.t;
    band(ui, cx, id::THEMING, Tone::Page, None, |ui| {
        let left = |ui: &mut Ui, page: &mut Page| {
            section_heading(ui, cx, &page.content.theming.heading);
            ui.add_space(t.spacing.s4);
            let paragraph = page.content.theming.paragraph.clone();
            rich(
                ui,
                cx,
                &paragraph,
                Style {
                    size: cx.ty.body,
                    weight: t.typography.weight_regular,
                    color: t.colors.muted_foreground,
                },
            );
            ui.add_space(t.spacing.s5);
            let bullets = page.content.theming.bullets.clone();
            for bullet in &bullets {
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = t.spacing.s2;
                    ui.label(
                        egui::RichText::new("•")
                            .size(cx.ty.body)
                            .color(t.colors.primary),
                    );
                    ui.vertical(|ui| {
                        rich(
                            ui,
                            cx,
                            bullet,
                            Style {
                                size: cx.ty.small + 1.0,
                                weight: t.typography.weight_regular,
                                color: t.colors.muted_foreground,
                            },
                        )
                    });
                });
                ui.add_space(t.spacing.s2);
            }
        };
        let right = |ui: &mut Ui, page: &mut Page| {
            controls(ui, cx, page);
            ui.add_space(t.spacing.s4);
            code_panel(
                ui,
                cx,
                "theming-code",
                "Theming example",
                "",
                "rust",
                crate::content::THEMING,
            );
        };
        if cx.l.desktop() {
            columns(ui, cx.l.gap, &[cx.l.span(5), cx.l.span(7)], |i, ui| {
                if i == 0 {
                    left(ui, page)
                } else {
                    right(ui, page)
                }
            });
        } else {
            left(ui, page);
            ui.add_space(t.spacing.s5);
            right(ui, page);
        }
    });
}

/// The room four preset buttons need side by side.
const PRESET_ROW: f32 = 560.0;

fn controls(ui: &mut Ui, cx: &Cx, page: &mut Page) {
    let t = cx.t;
    Frame::new()
        .fill(t.colors.card)
        .stroke((t.sizes.stroke, t.colors.border))
        .corner_radius(t.radius.rounding_lg())
        .inner_margin(t.spacing.s5)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = t.spacing.s3;
            preset(ui, cx, page);
            radius(ui, cx, page);
            if c::Button::new("Reset")
                .variant(c::ActionVariant::Outline)
                .show(ui, t)
                .clicked()
            {
                page.theme.choice = 0;
                page.theme.radius = None;
            }
        });
}

fn preset(ui: &mut Ui, cx: &Cx, page: &mut Page) {
    let t = cx.t;
    let tokens = theme::tokens(ui.ctx());
    let mut selected = shown_preset(&page.theme, &tokens);
    if ui.available_width() >= PRESET_ROW {
        let items = [1, 2, 3, 4].map(|i| c::ToggleGroupItem::new(THEME_CHOICES[i]));
        let width = ui.available_width();
        let changed = c::ToggleGroup::new("theming-preset", "Preset", &items)
            .variant(c::ToggleVariant::Outline)
            .size(c::ActionSize::Sm)
            .width(width)
            .show_single(ui, t, &mut selected)
            .changed();
        if changed {
            page.theme.choice = selected + 1;
        }
    } else {
        let mut chosen = Some(THEME_CHOICES[selected + 1]);
        let _ = c::Select::new("theming-preset", &mut chosen)
            .label("Preset")
            .show(ui, t, |o| {
                for name in &THEME_CHOICES[1..] {
                    o.option(name, name);
                }
            });
        if let Some(name) = chosen {
            if let Some(i) = THEME_CHOICES[1..].iter().position(|n| *n == name) {
                page.theme.choice = i + 1;
            }
        }
    }
}

fn radius(ui: &mut Ui, cx: &Cx, page: &mut Page) {
    let t = cx.t;
    let tokens = theme::tokens(ui.ctx());
    let control = c::Control::new(ui.scope_id().with("radius"), "Corner radius (points)");
    let mut radius = f64::from(tokens.radius.md);
    let moved = c::field(ui, t, c::FieldOptions::new(control), |ui, control| {
        c::slider_field(
            ui,
            t,
            c::SliderOptions::new(control, 0.0..=16.0).step(1.0),
            &mut radius,
        )
    })
    .inner
    .changed();
    if moved {
        page.theme.radius = Some(radius as f32);
    }
}
