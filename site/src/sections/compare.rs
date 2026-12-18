//! How TokitoUI fits among the ways to build a desktop interface in Rust.
use egui::{Frame, Margin, RichText, Ui};
use tokito_ui::theme;

use super::{band, cap, columns, Tone};
use crate::app::Page;
use crate::content::{id, Approach};
use crate::layout::Cx;
use crate::widgets::{body, heading, muted, rich, section_heading, Style};

/// Draws the Compare section.
pub fn show(ui: &mut Ui, cx: &Cx, page: &Page) {
    let t = cx.t;
    let c = &page.content.compare;
    band(ui, cx, id::COMPARE, Tone::Page, None, |ui| {
        section_heading(ui, cx, &c.heading);
        ui.add_space(t.spacing.s6);
        if cx.l.phone() {
            for row in &c.rows {
                card(ui, cx, row, &c.columns);
                ui.add_space(t.spacing.s3);
            }
        } else {
            table(ui, cx, &c.rows, &c.columns, c.caption);
        }
        ui.add_space(t.spacing.s7);
        columns_with_adds(ui, cx, page);
    });
}

fn weights(cx: &Cx) -> [f32; 4] {
    let w = cx.l.width - 2.0 * (cx.t.spacing.s4 + cx.t.sizes.stroke);
    let first = w * 0.17;
    let rest = w - first - 3.0 * cx.l.gap;
    [first, rest * 0.2, rest * 0.42, rest * 0.38]
}

fn table(ui: &mut Ui, cx: &Cx, rows: &[Approach], heads: &[&str; 4], caption: &str) {
    let t = cx.t;
    let widths = weights(cx);
    ui.label(
        RichText::new(caption)
            .size(cx.ty.small)
            .color(t.colors.muted_foreground),
    );
    ui.add_space(t.spacing.s2);
    Frame::new()
        .stroke((t.sizes.stroke, t.colors.border))
        .corner_radius(t.radius.rounding_lg())
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            Frame::new()
                .fill(t.colors.card)
                .inner_margin(Margin::symmetric(t.spacing.s4 as i8, t.spacing.s3 as i8))
                .corner_radius(egui::CornerRadius {
                    nw: t.radius.lg as u8,
                    ne: t.radius.lg as u8,
                    sw: 0,
                    se: 0,
                })
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    columns(ui, cx.l.gap, &widths, |i, ui| {
                        ui.label(theme::weight(
                            RichText::new(heads[i])
                                .size(cx.ty.small)
                                .color(t.colors.muted_foreground),
                            t.typography.weight_medium,
                        ));
                    });
                });
            for row in rows {
                let ours = row.name == "TokitoUI";
                ui.add(egui::Separator::default().spacing(0.0));
                Frame::new()
                    .fill(if ours {
                        t.colors.primary_soft
                    } else {
                        egui::Color32::TRANSPARENT
                    })
                    .inner_margin(Margin::symmetric(t.spacing.s4 as i8, t.spacing.s4 as i8))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        columns(ui, cx.l.gap, &widths, |i, ui| {
                            let (text, strong) = match i {
                                0 => (row.name, true),
                                1 => (row.examples, false),
                                2 => (row.drawn_by, false),
                                _ => (row.written_in, false),
                            };
                            let color = if strong {
                                t.colors.foreground
                            } else {
                                t.colors.muted_foreground
                            };
                            let weight = if strong {
                                t.typography.weight_semibold
                            } else {
                                t.typography.weight_regular
                            };
                            ui.add(
                                egui::Label::new(theme::weight(
                                    RichText::new(text).size(cx.ty.small + 1.0).color(color),
                                    weight,
                                ))
                                .wrap(),
                            );
                        });
                    });
            }
        });
}

fn card(ui: &mut Ui, cx: &Cx, row: &Approach, heads: &[&str; 4]) {
    let t = cx.t;
    let ours = row.name == "TokitoUI";
    Frame::new()
        .fill(if ours {
            t.colors.primary_soft
        } else {
            t.colors.card
        })
        .stroke((t.sizes.stroke, t.colors.border))
        .corner_radius(t.radius.rounding_lg())
        .inner_margin(t.spacing.s4)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            heading(ui, cx, 3, row.name);
            ui.add_space(t.spacing.s2);
            for (head, text) in [
                (heads[1], row.examples),
                (heads[2], row.drawn_by),
                (heads[3], row.written_in),
            ] {
                ui.label(
                    RichText::new(head)
                        .size(cx.ty.caption + 1.0)
                        .color(t.colors.subtle_foreground),
                );
                muted(ui, cx, text);
                ui.add_space(t.spacing.s2);
            }
        });
}

fn columns_with_adds(ui: &mut Ui, cx: &Cx, page: &Page) {
    let t = cx.t;
    let c = &page.content.compare;
    ui.scope(|ui| {
        cap(ui, cx.m.prose);
        heading(ui, cx, 3, c.adds_title);
        ui.add_space(t.spacing.s3);
        for add in &c.adds {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = t.spacing.s2;
                ui.label(RichText::new("•").size(cx.ty.body).color(t.colors.primary));
                ui.vertical(|ui| {
                    rich(
                        ui,
                        cx,
                        add,
                        Style {
                            size: cx.ty.body,
                            weight: t.typography.weight_regular,
                            color: t.colors.muted_foreground,
                        },
                    )
                });
            });
            ui.add_space(t.spacing.s2);
        }
        ui.add_space(t.spacing.s4);
        body(ui, cx, c.closing);
    });
}
