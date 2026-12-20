//! The account entry at the top of a settings sidebar.
use super::*;

use crate::{icons, Tokens};
use egui::{pos2, vec2, Align2, Rect, Response, Sense, Stroke, Ui};

/// The account entry at the top of a settings sidebar: a 46 pt row with a
/// 26 pt avatar, the name (the email's local part when there is none) over
/// the email. `selected` takes the quiet `row_selected` fill. `None` is the
/// signed-out form: a neutral user glyph, "Not signed in" and "Sign in to sync".
///
/// ```
/// # use tokito_ui::{studio::{nav_account_item, AccountInfo}, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// let info = AccountInfo::new("Ada Lovelace", "ada@example.com", &[]);
/// if nav_account_item(ui, &t, Some(&info), true).clicked() {
///     // Show the account page.
/// }
/// nav_account_item(ui, &t, None, false);
/// # });
/// ```
///
/// # Keyboard
///
/// The row senses clicks: it takes Tab focus, draws the focus ring, and a
/// focused row is activated like any egui click target (Enter or Space).
///
/// # Accessibility
///
/// Reported as an [`egui::Role::Button`] with a selected state that follows
/// `selected`. Its name is [`AccountInfo::label`], or the "Not signed in"
/// label when `info` is `None`.
pub fn nav_account_item(
    ui: &mut Ui,
    t: &Tokens,
    info: Option<&AccountInfo<'_>>,
    selected: bool,
) -> Response {
    let (rect, response) = ui.allocate_exact_size(
        crate::focus::target(t, vec2(ui.available_width(), t.studio.account_row_height)),
        Sense::click(),
    );
    crate::focus::ring(ui, &response);
    let labels = crate::studio::labels::StudioLabels::get(ui.ctx());
    let label = info.map_or_else(|| labels.not_signed_in.clone(), AccountInfo::label);
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::Role::Button, ui.is_enabled(), selected, &label)
    });
    let hv = crate::motion::hover(ui, response.id, response.hovered());
    let bg = if selected {
        t.colors.row_selected
    } else {
        t.colors.row_hover.gamma_multiply(hv)
    };
    if bg.a() > 0 {
        ui.painter().rect_filled(rect, t.radius.rounding_sm(), bg);
    }
    match info {
        Some(info) => paint_identity(
            ui,
            t,
            rect,
            t.spacing.s2,
            t.spacing.s5 + t.spacing.half,
            t.spacing.s2 + t.sizes.stroke,
            info.seed(),
            info.initials_source(),
            info.picture,
            &[
                (
                    &label,
                    t.typography.label,
                    t.typography.weight_medium,
                    t.colors.foreground,
                ),
                (
                    info.email,
                    t.typography.detail,
                    t.typography.weight_regular,
                    t.colors.subtle_foreground,
                ),
            ],
            1.0,
        ),
        None => {
            let rtl = crate::theme::is_rtl(ui.ctx());
            let mut run = crate::theme::Run::new(rtl, rect, t.spacing.s2);
            run.advance(t.typography.label);
            let disc = Rect::from_center_size(
                pos2(run.x(), rect.center().y),
                vec2(t.spacing.s5 + t.spacing.half, t.spacing.s5 + t.spacing.half),
            );
            // `muted` with a hairline holds the disc against both pages: the
            // hover fill is the page colour itself in one theme or the other.
            let radius = t.typography.label;
            ui.painter()
                .circle_filled(disc.center(), radius, t.colors.muted);
            ui.painter().circle_stroke(
                disc.center(),
                radius - t.sizes.stroke * 0.5,
                Stroke::new(t.sizes.stroke, t.colors.surface_edge()),
            );
            ui.painter().text(
                disc.center(),
                Align2::CENTER_CENTER,
                icons::ph::USER,
                icons::font(t.typography.lead),
                t.colors.subtle_foreground,
            );
            paint_identity_text(
                ui,
                rect,
                if rtl {
                    disc.left() - (t.spacing.s2 + t.sizes.stroke)
                } else {
                    disc.right() + (t.spacing.s2 + t.sizes.stroke)
                },
                t.spacing.s2,
                &[
                    (
                        &labels.not_signed_in,
                        t.typography.label,
                        t.typography.weight_medium,
                        t.colors.foreground,
                    ),
                    (
                        &labels.sign_in_to_sync,
                        t.typography.detail,
                        t.typography.weight_regular,
                        t.colors.subtle_foreground,
                    ),
                ],
                1.0,
            );
        }
    }
    if response.hovered() && !selected {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response
}
