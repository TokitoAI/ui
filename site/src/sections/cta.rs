//! The last call to action.
use egui::Ui;
use tokito_ui::{components as c, icons::ph};

use super::{band, centered_row, narrow, Tone};
use crate::app::Page;
use crate::content::id;
use crate::layout::Cx;
use crate::widgets::{follow, heading, lead};

/// Draws the closing band.
pub fn show(ui: &mut Ui, cx: &Cx, page: &Page) {
    let t = cx.t;
    let closing = &page.content.closing;
    let hero = &page.content.hero;
    band(ui, cx, id::CTA, Tone::Page, None, |ui| {
        narrow(ui, cx.m.lead, |ui| {
            heading(ui, cx, 2, closing.title);
            ui.add_space(t.spacing.s3);
            lead(ui, cx, closing.text);
            ui.add_space(t.spacing.s5);
            let buttons = |ui: &mut Ui| {
                if c::Button::new(hero.primary.label)
                    .size(c::ActionSize::Lg)
                    .trailing_icon(ph::ARROW_RIGHT)
                    .show(ui, t)
                    .clicked()
                {
                    follow(ui.ctx(), &hero.primary.href);
                }
                if c::Button::new(hero.secondary.label)
                    .size(c::ActionSize::Lg)
                    .variant(c::ActionVariant::Outline)
                    .leading_icon(ph::GITHUB_LOGO)
                    .show(ui, t)
                    .clicked()
                {
                    follow(ui.ctx(), &hero.secondary.href);
                }
            };
            if cx.l.phone() {
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = t.spacing.s3;
                    buttons(ui);
                });
            } else {
                centered_row(ui, "cta", |ui| {
                    ui.spacing_mut().item_spacing.x = t.spacing.s3;
                    buttons(ui);
                });
            }
        });
    });
}
