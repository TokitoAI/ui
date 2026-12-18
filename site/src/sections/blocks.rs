//! The twelve blocks, each running at its designed size.
use egui::{vec2, Ui};
use tokito_ui::components as c;
use tokito_ui::components::ScrollAreaExt as _;

use super::{band, Tone};
use crate::app::Page;
use crate::catalog::{self, BlockId};
use crate::content::{self, id, narrow_note};
use crate::layout::Cx;
use crate::widgets::{caption, follow, section_heading, window_frame};

/// Draws the Blocks section.
pub fn show(ui: &mut Ui, cx: &Cx, page: &mut Page) {
    let t = cx.t;
    band(ui, cx, id::BLOCKS, Tone::Raised, None, |ui| {
        section_heading(ui, cx, &page.content.blocks.heading);
        ui.add_space(t.spacing.s6);
        picker(ui, cx, page);
        ui.add_space(t.spacing.s4);
        viewer(ui, cx, page);
    });
}

fn picker(ui: &mut Ui, cx: &Cx, page: &mut Page) {
    let t = cx.t;
    if cx.l.desktop() {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(t.spacing.s2, t.spacing.s2);
            for id in BlockId::ALL {
                let pressed = page.block == id;
                if c::ToggleButton::new(id.title())
                    .pressed(pressed)
                    .size(c::ActionSize::Sm)
                    .show(ui, t)
                    .clicked()
                {
                    page.block = id;
                }
            }
        });
    } else {
        let mut chosen = Some(page.block.slug());
        let _ = c::Select::new("block-select", &mut chosen)
            .label("Block")
            .show(ui, t, |o| {
                for id in BlockId::ALL {
                    o.option(id.slug(), id.title());
                }
            });
        if let Some(slug) = chosen {
            page.block = BlockId::from_slug(slug).unwrap_or(page.block);
        }
    }
}

fn viewer(ui: &mut Ui, cx: &Cx, page: &mut Page) {
    let t = cx.t;
    let block = page.block;
    let [design_width, design_height] = block.size();
    let width = ui.available_width();
    let Page { blocks, toasts, .. } = page;
    window_frame(ui, cx, block.title(), |ui| {
        egui::ScrollArea::both()
            .auto_shrink([false, false])
            .max_height(design_height)
            .id_salt(("block-viewer", block.slug()))
            .show_themed(ui, t, |ui| {
                ui.set_min_size(vec2(
                    design_width.min(width.max(design_width)),
                    design_height,
                ));
                if let Some(action) = catalog::show(block, ui, t, blocks) {
                    toasts.push_info(action.describe());
                }
            });
    });
    ui.add_space(t.spacing.s3);
    let info = content::block_info(block);
    caption(ui, cx, info.description);
    if width < design_width {
        caption(ui, cx, &narrow_note(design_width));
    }
    ui.add_space(t.spacing.s1);
    let source = tokito_ui::components::Link::new("View the source").show(ui, t);
    if source.clicked() {
        follow(
            ui.ctx(),
            &content::blob(&format!("examples/blocks/{}", content::block_file(block))),
        );
    }
}
