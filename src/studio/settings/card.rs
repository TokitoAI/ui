//! The card that holds a settings page's rows, and the row counting that lets
//! rows of different kinds share one card.
use crate::Tokens;
use egui::{Stroke, Ui};

pub(super) fn card_count_id(card: egui::Id) -> egui::Id {
    card.with("settings_row_count")
}

/// The key under which a card stores how many rows it had last frame. A row
/// reads it to know whether it is the card's last one.
pub fn card_total_id(card: egui::Id) -> egui::Id {
    card.with("settings_row_total")
}

/// Claim the next row slot of the [`settings_card`] `ui` is in: the card's
/// id, the row's index, and whether it was the card's last row last frame.
/// Every row-like primitive in a card calls this once, so hairlines and the
/// hover corners stay right when rows of different kinds mix.
pub(crate) fn next_card_row(ui: &Ui) -> (egui::Id, usize, bool) {
    let card = ui.scope_id();
    let idx = ui.data_mut(|d| {
        let n = d.get_temp_mut_or_default::<usize>(card_count_id(card));
        let i = *n;
        *n += 1;
        i
    });
    let is_last = ui
        .data(|d| d.get_temp::<usize>(card_total_id(card)))
        .is_some_and(|total| idx + 1 == total);
    (card, idx, is_last)
}

/// A card for rows: `card` fill, 1 px `border`, `radius_md`, no padding (each
/// [`settings_row`](crate::studio::settings_row) pads itself and draws the hairline above it). Rows must
/// be direct children of `add_contents`' ui.
///
/// Two cards on one page keep separate row state. Returns what `add_contents`
/// returns.
///
/// ```
/// # use tokito_ui::{studio::{settings_card, settings_row, settings_value, SettingsRow}, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// settings_card(ui, &t, |ui| {
///     let mut row = SettingsRow::default();
///     row.label = "Language";
///     settings_row(ui, &t, row, |ui| {
///         settings_value(ui, &t, "English");
///     });
/// });
/// # });
/// ```
pub fn settings_card<R>(ui: &mut Ui, t: &Tokens, add_contents: impl FnOnce(&mut Ui) -> R) -> R {
    // Each card keys its row state by its own id: two cards on a page must
    // not share it (sibling frames' ui ids are not unique).
    let key = ui.next_auto_id();
    ui.push_id(key, |ui| {
        egui::Frame::new()
            .fill(t.colors.card)
            .stroke(Stroke::new(t.sizes.stroke, t.colors.border))
            .corner_radius(t.radius.rounding_md())
            .inner_margin(egui::Margin::ZERO)
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = 0.0;
                let card = ui.scope_id();
                ui.data_mut(|d| d.insert_temp(card_count_id(card), 0usize));
                let out = add_contents(ui);
                let n = ui
                    .data(|d| d.get_temp::<usize>(card_count_id(card)))
                    .unwrap_or(0);
                ui.data_mut(|d| d.insert_temp(card_total_id(card), n));
                out
            })
            .inner
    })
    .inner
}
