//! A full-area empty state with an icon, a heading and actions.
//!
//! [`empty_panel`] fills the space it is given with a centred icon, a heading, a
//! line of body text and a row of action buttons. Reach for it as the content of
//! a page with nothing in it yet. For a quiet one-line note inside a list use
//! [`empty_state`](crate::components::empty_state), and for a configurable
//! version use [`Empty`](crate::components::Empty).

use crate::components::*;
use crate::tokens::Tokens;
use egui::{Align, Layout, RichText, TextStyle, Ui};
use std::hash::Hash;

/// A designed empty state that fills `ui`'s available rect: a round icon
/// badge, a display-weight `heading`, one muted `body` line, and a centred
/// row of caller-supplied actions (`add_actions` — typically one primary
/// and one secondary [`text_button`] / [`icon_text_button`]).
///
/// Unlike [`gate_overlay`] this has no scrim — it is the content of an empty
/// page, not a lock over live content. `id_source` keys the one-frame
/// width measurement used to centre the action row.
///
/// # Accessibility
///
/// The panel is a `Role::Region` named by `heading`, and the heading is a level 1
/// heading. The actions keep their own roles and keys.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// tokito_ui::components::empty_panel(
///     ui,
///     &t,
///     "empty_bom",
///     tokito_ui::icons::ph::SHOPPING_CART,
///     "No parts in BOM",
///     "Place components on the schematic to populate the bill of materials.",
///     |ui| { let _ = ui.button("Open schematic"); },
/// );
/// # });
/// ```
pub fn empty_panel(
    ui: &mut Ui,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    glyph: &str,
    heading: &str,
    body: &str,
    add_actions: impl FnOnce(&mut Ui),
) {
    let id = ui.make_persistent_id(id_source);
    let avail = ui.available_size();
    let width_id = id.with("empty_panel_actions_w");
    crate::a11y::group(ui, id, egui::Role::Region, heading, |ui| {
        ui.allocate_ui_with_layout(avail, Layout::top_down(Align::Center), |ui| {
            let top_space = ((avail.y - t.sizes.menu_scroll_height) * 0.5)
                .clamp(t.spacing.s5, t.sizes.empty_icon + t.spacing.s8);
            ui.add_space(top_space);
            icon_avatar(ui, t, glyph, t.sizes.empty_icon);
            ui.add_space(t.spacing.s4);
            let h_resp = ui.label(crate::theme::weight(
                RichText::new(heading)
                    .text_style(TextStyle::Heading)
                    .color(t.colors.foreground),
                t.typography.weight_semibold,
            ));
            crate::a11y::heading(&h_resp, heading, 1);
            ui.add_space(t.spacing.s2);
            ui.add(
                egui::Label::new(
                    RichText::new(body)
                        .size(t.typography.body)
                        .color(t.colors.subtle_foreground),
                )
                .wrap_mode(egui::TextWrapMode::Wrap),
            );
            ui.add_space(t.spacing.s5);
            // Centre an unknown-width row: measure it one frame, offset the
            // next. Settles on the second frame; repaint once if it moved.
            let prev_w: f32 = ui.data(|d| d.get_temp(width_id)).unwrap_or(0.0);
            let row = ui.horizontal(|ui| {
                ui.add_space(((ui.available_width() - prev_w) * 0.5).max(0.0));
                let start = ui.cursor().left();
                ui.spacing_mut().item_spacing.x = t.spacing.s2;
                add_actions(ui);
                ui.min_rect().right() - start
            });
            let w = row.inner;
            if (w - prev_w).abs() > 0.5 {
                ui.data_mut(|d| d.insert_temp(width_id, w));
                ui.ctx().request_repaint();
            }
        });
    });
}
