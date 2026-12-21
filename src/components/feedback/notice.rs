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
    // The close button is a full target; its glyph sits `inset` inside it, so
    // the frame gives that much back and the glyph keeps the icon's padding.
    let side = crate::focus::target(t, egui::Vec2::ZERO).y;
    let inset = if dismissible {
        (side - (side * 0.5).max(t.sizes.icon_sm)) / 2.0
    } else {
        0.0
    };
    let end = (t.spacing.s3 - inset).max(0.0);
    let margin = egui::Margin {
        left: t.spacing.s3 as i8,
        right: end as i8,
        top: t.spacing.s2 as i8,
        bottom: t.spacing.s2 as i8,
    };
    let margin = if crate::theme::is_rtl(ui.ctx()) {
        egui::Margin {
            left: margin.right,
            right: margin.left,
            ..margin
        }
    } else {
        margin
    };
    let font = TextStyle::Small.resolve(ui.style());
    let probe = ui
        .painter()
        .layout_no_wrap(text.to_owned(), font, t.colors.subtle_foreground);
    let row_h = probe.size().y.max(side);
    let cap_y = crate::theme::cap_center_y(&probe, egui::pos2(0.0, (row_h - probe.size().y) / 2.0));
    let frame = egui::Frame::new()
        .fill(t.colors.card)
        .stroke(Stroke::new(t.sizes.stroke, t.colors.surface_edge()))
        .corner_radius(t.radius.rounding_sm())
        .inner_margin(margin)
        .show(ui, |ui| {
            ui.allocate_ui_with_layout(
                egui::vec2(ui.available_size_before_wrap().x, row_h),
                crate::theme::horizontal(ui.ctx(), egui::Align::Min),
                |ui| {
                    ui.spacing_mut().item_spacing.x = t.spacing.s2;
                    let icon = t.typography.body;
                    let (slot, _) =
                        ui.allocate_exact_size(egui::vec2(icon, row_h), egui::Sense::hover());
                    ui.painter().text(
                        egui::pos2(slot.center().x, slot.top() + cap_y),
                        egui::Align2::CENTER_CENTER,
                        glyph,
                        icons::font(icon),
                        t.colors.muted_foreground,
                    );
                    ui.with_layout(
                        if crate::theme::is_rtl(ui.ctx()) {
                            egui::Layout::left_to_right(egui::Align::Min)
                        } else {
                            egui::Layout::right_to_left(egui::Align::Min)
                        },
                        |ui| {
                            if dismissible {
                                let close = crate::components::icon_button(
                                    ui,
                                    t,
                                    icons::ph::X,
                                    side,
                                    t.colors.muted_foreground,
                                );
                                crate::a11y::button(&close, "Dismiss notice");
                                dismissed = close.on_hover_text("Dismiss").clicked();
                            }
                            ui.allocate_ui_with_layout(
                                egui::vec2(ui.available_width(), row_h),
                                crate::theme::vertical(ui.ctx()),
                                |ui| {
                                    ui.add_space((row_h - probe.size().y) / 2.0);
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
