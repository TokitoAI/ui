//! How to add the library, and what the Cargo features do.
use egui::{vec2, Align2, FontId, RichText, Sense, Ui};
use tokito_ui::theme;

use super::{band, columns, Tone};
use crate::app::Page;
use crate::content::{id, Rich};
use crate::layout::Cx;
use crate::widgets::{code_panel, heading, rich, section_heading, Style};

/// Draws the Get started section.
pub fn show(ui: &mut Ui, cx: &Cx, page: &Page) {
    let t = cx.t;
    let i = &page.content.install;
    band(ui, cx, id::INSTALL, Tone::Raised, None, |ui| {
        section_heading(ui, cx, &i.heading);
        ui.add_space(t.spacing.s6);
        let steps = |ui: &mut Ui| {
            for (n, step) in i.steps.iter().enumerate() {
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = t.spacing.s3;
                    let (rect, _) = ui.allocate_exact_size(
                        vec2(t.spacing.s5 + t.spacing.s1, t.spacing.s5 + t.spacing.s1),
                        Sense::hover(),
                    );
                    ui.painter().circle_filled(
                        rect.center(),
                        rect.width() / 2.0,
                        t.colors.primary_soft,
                    );
                    ui.painter().text(
                        rect.center(),
                        Align2::CENTER_CENTER,
                        (n + 1).to_string(),
                        FontId::proportional(cx.ty.small),
                        t.colors.primary,
                    );
                    ui.vertical(|ui| {
                        ui.set_width(ui.available_width());
                        rich(
                            ui,
                            cx,
                            &step.text,
                            Style {
                                size: cx.ty.body,
                                weight: t.typography.weight_regular,
                                color: t.colors.foreground,
                            },
                        );
                        if let Some((lang, code)) = &step.code {
                            ui.add_space(t.spacing.s2);
                            code_panel(
                                ui,
                                cx,
                                &format!("install-step-{n}"),
                                "Install step",
                                step_label(lang),
                                lang,
                                code,
                            );
                        }
                    });
                });
                ui.add_space(t.spacing.s5);
            }
        };
        let features = |ui: &mut Ui| {
            heading(ui, cx, 3, "Cargo features");
            ui.add_space(t.spacing.s3);
            ui.label(
                RichText::new(format!(
                    "{}  ·  {}",
                    i.feature_columns[0], i.feature_columns[1]
                ))
                .size(cx.ty.caption + 1.0)
                .color(t.colors.subtle_foreground),
            );
            ui.add_space(t.spacing.s2);
            for (name, what) in &i.features {
                ui.add(egui::Separator::default().spacing(t.spacing.s2));
                columns(
                    ui,
                    t.spacing.s3,
                    &[
                        cx.m.step_label.min(ui.available_width() * 0.4),
                        (ui.available_width() - cx.m.step_label - t.spacing.s3).max(60.0),
                    ],
                    |n, ui| {
                        if n == 0 {
                            ui.label(
                                RichText::new(*name)
                                    .monospace()
                                    .size(t.typography.mono)
                                    .color(t.colors.foreground),
                            );
                        } else {
                            rich(
                                ui,
                                cx,
                                &Rich::parse(what),
                                Style {
                                    size: cx.ty.small + 1.0,
                                    weight: t.typography.weight_regular,
                                    color: t.colors.muted_foreground,
                                },
                            );
                        }
                    },
                );
            }
            ui.add_space(t.spacing.s5);
            for line in &i.lines {
                rich(
                    ui,
                    cx,
                    line,
                    Style {
                        size: cx.ty.small + 1.0,
                        weight: t.typography.weight_regular,
                        color: t.colors.muted_foreground,
                    },
                );
                ui.add_space(t.spacing.s2);
            }
            let _ = theme::tokens;
        };
        if cx.l.desktop() {
            columns(ui, cx.l.gap, &[cx.l.span(7), cx.l.span(5)], |n, ui| {
                if n == 0 {
                    steps(ui)
                } else {
                    features(ui)
                }
            });
        } else {
            steps(ui);
            features(ui);
        }
    });
}

/// What the header of an install step's code block calls it, by language.
fn step_label(language: &str) -> &'static str {
    match language {
        "toml" => "Cargo.toml",
        "sh" => "Terminal",
        _ => "Quick start",
    }
}
