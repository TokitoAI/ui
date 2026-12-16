use crate::icons;
use crate::tokens::Tokens;
use egui::{Stroke, TextStyle, Ui};

/// One calm line about something that didn't happen, such as "Can't move a
/// folder inside itself.": a glyph and `text_2` copy on a quiet `card` fill,
/// never red. With `dismissible`, a ✕ closes it: returns true when clicked.
pub fn inline_notice(ui: &mut Ui, t: &Tokens, glyph: &str, text: &str, dismissible: bool) -> bool {
    let mut dismissed = false;
    egui::Frame::new()
        .fill(t.colors.card)
        .stroke(Stroke::new(t.sizes.stroke, t.colors.border))
        .corner_radius(t.radius.rounding_sm())
        .inner_margin(egui::Margin::symmetric(
            t.spacing.s3 as i8,
            t.spacing.s2 as i8,
        ))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = t.spacing.s2;
                ui.label(icons::icon(
                    glyph,
                    t.typography.body,
                    t.colors.muted_foreground,
                ));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if dismissible {
                        dismissed = crate::components::icon_button(
                            ui,
                            t,
                            icons::ph::X,
                            t.spacing.s5 - t.spacing.half,
                            t.colors.muted_foreground,
                        )
                        .on_hover_text("Dismiss")
                        .clicked();
                    }
                    ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(text)
                                    .text_style(TextStyle::Small)
                                    .color(t.colors.subtle_foreground),
                            )
                            .wrap(),
                        );
                    });
                });
            });
        });
    dismissed
}
