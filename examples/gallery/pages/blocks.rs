//! The twelve blocks, one at a time, each at the size its tests use.
use super::super::*;
use catalog::{BlockId, States};

pub(crate) struct BlocksPage {
    selected: Option<BlockId>,
    states: States,
    /// What the last block action was.
    last_action: Option<String>,
}

impl BlocksPage {
    /// Open on `start`, or on the dashboard when none is named.
    pub(crate) fn starting_at(start: Option<BlockId>) -> Self {
        Self {
            selected: start.or(Some(BlockId::Dashboard)),
            states: States::default(),
            last_action: None,
        }
    }
}

impl Gallery {
    pub(crate) fn blocks_page(&mut self, ui: &mut egui::Ui, t: &Tokens) {
        c::section_header(ui, t, "Blocks", None);
        ui.add_space(t.spacing.s2_5);
        let page = &mut self.blocks;
        let choices: Vec<_> = BlockId::ALL
            .iter()
            .map(|id| c::Choice::new(*id, id.title()))
            .collect();
        let control =
            c::Control::new(ui.scope_id().with("block"), "Block").width(t.sizes.sidebar_width);
        let _ = c::native_select(
            ui,
            t,
            c::NativeSelectOptions::new(control),
            &choices,
            &mut page.selected,
        );
        ui.add_space(t.spacing.s2_5);
        ui.label(
            egui::RichText::new(match &page.last_action {
                Some(action) => format!("Last action: {action}"),
                None => "No block action yet".to_owned(),
            })
            .font(egui::FontId::proportional(t.typography.caption))
            .color(t.colors.muted_foreground),
        );
        ui.add_space(t.spacing.s2);
        let Some(id) = page.selected else {
            return;
        };
        let [width, height] = id.size();
        egui::ScrollArea::horizontal()
            .id_salt("gallery_block_scroll")
            .show_themed(ui, t, |ui| {
                egui::Frame::new()
                    .stroke(egui::Stroke::new(t.sizes.stroke, t.colors.border))
                    .show(ui, |ui| {
                        ui.allocate_ui(egui::vec2(width, height), |ui| {
                            ui.set_min_size(egui::vec2(width, height));
                            ui.push_id(id.slug(), |ui| {
                                if let Some(action) = catalog::show(id, ui, t, &mut page.states) {
                                    page.last_action = Some(action.describe());
                                }
                            });
                        });
                    });
            });
    }
}
