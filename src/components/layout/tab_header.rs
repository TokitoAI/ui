use crate::tokens::Tokens;
use egui::{Align, Layout, RichText, Ui};

/// A studio-tab heading: a 22 px title over one muted meta line
/// ("7 lines · 15 parts per board · India ₹ · INR"), with `add_actions`
/// laid out right-to-left on the same band, bottom-aligned with the meta
/// line — the first action added is the right-most (the primary one).
pub fn tab_header(
    ui: &mut Ui,
    t: &Tokens,
    title: &str,
    meta: &str,
    add_actions: impl FnOnce(&mut Ui),
) {
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = t.spacing.s1;
            ui.label(
                RichText::new(title)
                    .size(t.spacing.s5 - t.spacing.half)
                    .strong()
                    .color(t.colors.foreground),
            );
            if !meta.is_empty() {
                ui.label(
                    RichText::new(meta)
                        .size(t.typography.compact)
                        .color(t.colors.subtle_foreground),
                );
            }
        });
        ui.with_layout(Layout::right_to_left(Align::Max), |ui| {
            ui.spacing_mut().item_spacing.x = t.spacing.s2;
            add_actions(ui);
        });
    });
}
