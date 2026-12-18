//! The top of the page: what TokitoUI is, how to start, and the library running.
use egui::{pos2, Frame, Margin, RichText, Ui};
use tokito_ui::components::ScrollAreaExt as _;
use tokito_ui::{components as c, icons::ph};

use super::{band, cap, centered_row, copy_button, narrow, Tone};
use crate::app::Page;
use crate::catalog;
use crate::content::id;
use crate::demos::quick_start;
use crate::layout::Cx;
use crate::widgets::{code_panel, follow, heading, hero_backdrop, rich, window_frame, Style};

/// The designed size of the Dashboard block.
fn dashboard_size() -> [f32; 2] {
    catalog::BlockId::Dashboard.size()
}

/// Draws the hero.
pub fn show(ui: &mut Ui, cx: &Cx, page: &mut Page) {
    let glow_y = if cx.l.desktop() { 260.0 } else { 160.0 };
    let under =
        move |rect: egui::Rect| hero_backdrop(cx, rect, pos2(rect.center().x, rect.top() + glow_y));
    band(ui, cx, id::TOP, Tone::Page, Some(&under), |ui| {
        if cx.l.desktop() {
            wide(ui, cx, page);
        } else {
            stacked(ui, cx, page);
        }
    });
}

fn badges(ui: &mut Ui, cx: &Cx, page: &Page) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(cx.t.spacing.s2, cx.t.spacing.s2);
        for badge in &page.content.hero.badges {
            c::badge(ui, cx.t, badge);
        }
    });
}

fn ctas(ui: &mut Ui, cx: &Cx, page: &Page, stretch: bool) {
    let hero = &page.content.hero;
    let width = if stretch { ui.available_width() } else { 0.0 };
    if c::Button::new(hero.primary.label)
        .size(c::ActionSize::Lg)
        .trailing_icon(ph::ARROW_RIGHT)
        .min_width(width)
        .show(ui, cx.t)
        .clicked()
    {
        follow(ui.ctx(), &hero.primary.href);
    }
    if c::Button::new(hero.secondary.label)
        .size(c::ActionSize::Lg)
        .variant(c::ActionVariant::Outline)
        .leading_icon(ph::GITHUB_LOGO)
        .min_width(width)
        .show(ui, cx.t)
        .clicked()
    {
        follow(ui.ctx(), &hero.secondary.href);
    }
}

/// The room the Copy button needs next to the dependency line, in `spacing.s6` steps (40 points by default).
const COPY_WIDTH_STEPS: f32 = 1.25;

/// The dependency line in a chip with a Copy button.
fn install_chip(ui: &mut Ui, cx: &Cx, line: &str) {
    let t = cx.t;
    Frame::new()
        .fill(t.colors.card)
        .stroke((t.sizes.stroke, t.colors.border))
        .corner_radius(t.radius.rounding_md())
        .inner_margin(Margin {
            left: t.spacing.s4 as i8,
            right: t.spacing.s1 as i8,
            top: t.spacing.s1 as i8,
            bottom: t.spacing.s1 as i8,
        })
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = t.spacing.s2;
                let size = if cx.l.phone() {
                    t.typography.mono - 1.0
                } else {
                    t.typography.mono + 1.0
                };
                let room = ui.available_width() - COPY_WIDTH_STEPS * t.spacing.s6 - t.spacing.s2;
                ui.scope(|ui| {
                    ui.set_max_width(room.max(0.0));
                    ui.add(
                        egui::Label::new(
                            RichText::new(line)
                                .monospace()
                                .size(size)
                                .color(t.colors.foreground),
                        )
                        .wrap(),
                    );
                });
                copy_button(ui, cx, "install", line);
            });
        });
}

fn note(ui: &mut Ui, cx: &Cx, page: &Page) {
    let style = Style {
        size: cx.ty.small,
        weight: cx.t.typography.weight_regular,
        color: cx.t.colors.muted_foreground,
    };
    rich(ui, cx, &page.content.hero.note, style);
}

fn wide(ui: &mut Ui, cx: &Cx, page: &mut Page) {
    let t = cx.t;
    ui.add_space(-cx.l.pad / 2.0);
    narrow(ui, cx.m.showcase, |ui| {
        centered_row(ui, "badges", |ui| {
            ui.spacing_mut().item_spacing.x = t.spacing.s2;
            for badge in &page.content.hero.badges {
                c::badge(ui, t, badge);
            }
        });
        ui.add_space(t.spacing.s5);
        heading(ui, cx, 1, page.content.hero.h1);
        ui.add_space(t.spacing.s5);
        ui.scope(|ui| {
            cap(ui, cx.m.lead);
            let lead = page.content.hero.lead.plain();
            crate::widgets::lead(ui, cx, &lead);
        });
        ui.add_space(t.spacing.s3);
        let second = page.content.hero.second.plain();
        crate::widgets::lead(ui, cx, &second);
        ui.add_space(t.spacing.s6);
        centered_row(ui, "ctas", |ui| {
            ui.spacing_mut().item_spacing.x = t.spacing.s3;
            ctas(ui, cx, page, false);
        });
        ui.add_space(t.spacing.s5);
        centered_row(ui, "install", |ui| {
            install_chip(ui, cx, &page.content.hero.install)
        });
        ui.add_space(t.spacing.s4);
        centered_row(ui, "note", |ui| note(ui, cx, page));
    });
    ui.add_space(cx.l.pad * 0.75);
    let [design_width, design_height] = dashboard_size();
    // Keep the two frame strokes outside the dashboard's content width.
    narrow(ui, design_width + 2.0 * t.sizes.stroke, |ui| {
        let Page {
            hero_block, toasts, ..
        } = page;
        window_frame(ui, cx, "Dashboard", |ui| {
            egui::ScrollArea::both()
                .auto_shrink([false, false])
                .max_height(design_height)
                .id_salt("hero-block")
                .show_themed(ui, t, |ui| {
                    ui.set_min_size(
                        egui::vec2(design_width, design_height)
                            .min(egui::vec2(f32::INFINITY, design_height)),
                    );
                    if let Some(action) =
                        catalog::show(catalog::BlockId::Dashboard, ui, t, hero_block)
                    {
                        toasts.push_info(action.describe());
                    }
                });
        });
    });
    ui.add_space(t.spacing.s4);
    narrow(ui, cx.m.window, |ui| {
        ui.label(
            RichText::new(page.content.hero.caption_wide)
                .size(cx.ty.small)
                .color(t.colors.muted_foreground),
        );
    });
}

fn stacked(ui: &mut Ui, cx: &Cx, page: &mut Page) {
    let t = cx.t;
    ui.add_space(-cx.l.pad / 2.0);
    badges(ui, cx, page);
    ui.add_space(t.spacing.s4);
    heading(ui, cx, 1, page.content.hero.h1);
    ui.add_space(t.spacing.s4);
    ui.scope(|ui| {
        cap(ui, cx.m.short);
        let lead = page.content.hero.lead.clone();
        rich(
            ui,
            cx,
            &lead,
            Style {
                size: cx.ty.lead,
                weight: t.typography.weight_regular,
                color: t.colors.muted_foreground,
            },
        );
        ui.add_space(t.spacing.s3);
        let second = page.content.hero.second.clone();
        rich(
            ui,
            cx,
            &second,
            Style {
                size: cx.ty.lead,
                weight: t.typography.weight_regular,
                color: t.colors.muted_foreground,
            },
        );
    });
    ui.add_space(t.spacing.s5);
    if cx.l.phone() {
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = t.spacing.s3;
            ctas(ui, cx, page, true);
        });
    } else {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = t.spacing.s3;
            ctas(ui, cx, page, false);
        });
    }
    ui.add_space(t.spacing.s4);
    install_chip(ui, cx, &page.content.hero.install);
    ui.add_space(t.spacing.s3);
    note(ui, cx, page);
    ui.add_space(t.spacing.s7);
    let width = if cx.l.phone() {
        ui.available_width()
    } else {
        cx.m.row.min(ui.available_width())
    };
    ui.scope(|ui| {
        cap(ui, width);
        window_frame(ui, cx, "Quick start", |ui| {
            Frame::new().inner_margin(t.spacing.s4).show(ui, |ui| {
                ui.set_width(ui.available_width());
                quick_start::show(ui, t, &mut page.demos.quick_start);
            });
        });
        ui.add_space(t.spacing.s3);
        ui.label(
            RichText::new(page.content.hero.caption_compact)
                .size(cx.ty.small)
                .color(t.colors.muted_foreground),
        );
        ui.add_space(t.spacing.s2);
        let snippet = page.demos.quick_start_snippet.clone();
        let _ = c::Collapsible::new(ui, "quick-start-code").show_controlled(
            ui,
            t,
            &mut page.quick_start_code,
            "Show the code",
            |ui| {
                code_panel(
                    ui,
                    cx,
                    "quick-start-code-block",
                    "Quick start code",
                    "main.rs",
                    "rust",
                    &snippet,
                );
            },
        );
    });
}
