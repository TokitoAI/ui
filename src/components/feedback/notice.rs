//! A one-line notice for something that did not happen.
//!
//! [`inline_notice`] is the quiet counterpart of an alert: a glyph and a short
//! sentence on a `card` fill, with an optional close button. Reach for it for a
//! refused action ("Can't move a folder inside itself.") that needs no
//! decision from the user.

use crate::icons;
use crate::tokens::Tokens;
use egui::{Stroke, TextStyle, Ui};

/// One calm line about something that didn't happen, such as "Can't move a
/// folder inside itself.": a glyph and `subtle_foreground` copy on a quiet
/// `card` fill, never red. With `dismissible`, a close button is drawn. The
/// function returns `true` on the frame it is clicked, and the caller then stops
/// drawing the notice.
///
/// The notice is reported as `Role::Status` named by `text`, and the close
/// button is a button named "Dismiss notice".
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// # use tokito_ui::{components::*, icons::ph};
/// let t = tokito_ui::theme::tokens(ui.ctx());
/// inline_notice(ui,&t,ph::INFO,"Already in this folder",true);
/// # });
/// ```
pub fn inline_notice(ui: &mut Ui, t: &Tokens, glyph: &str, text: &str, dismissible: bool) -> bool {
    let mut dismissed = false;
    let frame = egui::Frame::new()
        .fill(t.colors.card)
        .stroke(Stroke::new(t.sizes.stroke, t.colors.border))
        .corner_radius(t.radius.rounding_sm())
        .inner_margin(egui::Margin::symmetric(
            t.spacing.s3 as i8,
            t.spacing.s2 as i8,
        ))
        .show(ui, |ui| {
            ui.allocate_ui_with_layout(
                egui::vec2(
                    ui.available_size_before_wrap().x,
                    ui.spacing().interact_size.y,
                ),
                crate::theme::horizontal(ui.ctx(), egui::Align::Center),
                |ui| {
                    ui.spacing_mut().item_spacing.x = t.spacing.s2;
                    ui.label(icons::icon(
                        glyph,
                        t.typography.body,
                        t.colors.muted_foreground,
                    ));
                    ui.with_layout(
                        if crate::theme::is_rtl(ui.ctx()) {
                            egui::Layout::left_to_right(egui::Align::Center)
                        } else {
                            egui::Layout::right_to_left(egui::Align::Center)
                        },
                        |ui| {
                            if dismissible {
                                let close = crate::components::icon_button(
                                    ui,
                                    t,
                                    icons::ph::X,
                                    t.spacing.s5 - t.spacing.half,
                                    t.colors.muted_foreground,
                                );
                                crate::a11y::button(&close, "Dismiss notice");
                                dismissed = close.on_hover_text("Dismiss").clicked();
                            }
                            ui.with_layout(
                                crate::theme::horizontal(ui.ctx(), egui::Align::Center),
                                |ui| {
                                    ui.add(
                                        egui::Label::new(
                                            egui::RichText::new(text)
                                                .text_style(TextStyle::Small)
                                                .color(t.colors.subtle_foreground),
                                        )
                                        .wrap(),
                                    );
                                },
                            );
                        },
                    );
                },
            );
        });
    crate::a11y::describe(&frame.response, egui::Role::Status, text);
    dismissed
}
