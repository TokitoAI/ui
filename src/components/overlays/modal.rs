use super::engine::frame_inset;
use super::engine::modal::{ModalPlacement, ModalSurface};
use super::engine::{DismissReason, Open};
use crate::components::*;
use crate::icons;
use crate::tokens::Tokens;
use egui::{
    pos2, vec2, Align, Layout, Rect, RichText, Sense, Stroke, TextStyle, Ui, UiBuilder, Vec2,
};

/// A centred modal dialog over a dimmed backdrop.
///
/// Renders only while `*open` is `true`. Sets `*open = false` when the user
/// presses Escape, clicks the backdrop, or clicks the close button. Escape is
/// consumed so later workspace handlers cannot act on the same dismissal
/// (except while an `inline_text_field` has focus: it owns Escape, to revert
/// its text). `add_contents` runs inside the dialog body (16 px inset,
/// `width` wide).
///
/// Call this at the top level of a frame (like a context-menu / overlay), not
/// nested inside a panel.
pub fn modal(
    ctx: &egui::Context,
    t: &Tokens,
    open: &mut bool,
    title: &str,
    width: f32,
    add_contents: impl FnOnce(&mut Ui),
) {
    modal_closable(ctx, t, open, title, width, true, add_contents);
}

/// [`modal`] that can be told not to close: with `closable` false, Escape
/// (still consumed), a click on the backdrop and the close button do nothing
/// (the button is not drawn), and `*open` is never cleared. For a dialog that
/// is in the middle of something that must not be abandoned.
pub fn modal_closable(
    ctx: &egui::Context,
    t: &Tokens,
    open: &mut bool,
    title: &str,
    width: f32,
    closable: bool,
    add_contents: impl FnOnce(&mut Ui),
) {
    modal_with(
        ctx,
        t,
        open,
        title,
        width,
        closable,
        ModalChrome::Padded,
        add_contents,
    );
}

/// How a [`modal_with`] dialog frames its content.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[non_exhaustive]
pub enum ModalChrome {
    /// The classic dialog: the title and a close button on the first line,
    /// then the content inside a 16 pt inset.
    Padded,
    /// A 48 pt title bar (title 14 / 600 inset 20, a 28 pt ghost close button
    /// inset 12) over a `border_soft` hairline, then a body with **no**
    /// padding, so a sidebar can run the full height. The content places
    /// its own margins.
    Bar,
}

/// [`modal_closable`] with a choice of [`ModalChrome`].
#[allow(clippy::too_many_arguments)]
pub fn modal_with(
    ctx: &egui::Context,
    t: &Tokens,
    open: &mut bool,
    title: &str,
    width: f32,
    closable: bool,
    chrome: ModalChrome,
    add_contents: impl FnOnce(&mut Ui),
) {
    let id = egui::Id::unique(("tokito_ui_modal", title));
    let margin = if chrome == ModalChrome::Padded {
        egui::Margin::same(t.spacing.s4 as i8)
    } else {
        egui::Margin::ZERO
    };
    let frame = egui::Frame::new()
        .fill(t.colors.popover)
        .stroke(Stroke::new(t.sizes.stroke, t.colors.border_strong))
        .corner_radius(t.radius.rounding_md())
        .inner_margin(margin)
        .shadow(t.elevation.lg);
    let placement = ModalPlacement::Center {
        width: width + frame_inset(&frame).x,
    };
    let _ = ModalSurface::new(id, title, frame, placement)
        .closable(closable)
        .close_reason(DismissReason::CloseButton)
        .show(ctx, t, &mut Open::Controlled(open), |ui| match chrome {
            ModalChrome::Padded => {
                let x_size = t.spacing.s5 + t.spacing.half;
                let x_slot = ui
                    .horizontal(|ui| {
                        ui.label(crate::theme::weight(
                            RichText::new(title)
                                .text_style(TextStyle::Name("h2".into()))
                                .color(t.colors.foreground),
                            t.typography.weight_semibold,
                        ));
                        closable.then(|| {
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.allocate_exact_size(Vec2::splat(x_size), Sense::hover())
                                    .0
                            })
                            .inner
                        })
                    })
                    .inner;
                ui.add_space(t.spacing.s3);
                add_contents(ui);
                if let Some(x_slot) = x_slot {
                    close_button(ui, x_slot, |ui| {
                        icon_button(ui, t, icons::ph::X, x_size, t.colors.subtle_foreground)
                    });
                }
            }
            ModalChrome::Bar => {
                let gap = std::mem::replace(&mut ui.spacing_mut().item_spacing.y, 0.0);
                let x_slot = modal_title_bar(ui, t, title);
                ui.spacing_mut().item_spacing.y = gap;
                add_contents(ui);
                if closable {
                    close_button(ui, x_slot, |ui| {
                        ghost_icon_button(
                            ui,
                            t,
                            icons::ph::X,
                            t.sizes.control_compact,
                            t.colors.subtle_foreground,
                        )
                    });
                }
            }
        });
}

/// The [`ModalChrome::Bar`] title bar. Returns the slot for its close
/// button, which is drawn after the content so it comes last in Tab order.
fn modal_title_bar(ui: &mut Ui, t: &Tokens, title: &str) -> Rect {
    let (rect, _) =
        ui.allocate_exact_size(vec2(ui.available_width(), t.spacing.s8), Sense::hover());
    let g = crate::theme::weighted_galley(
        ui,
        title,
        t.typography.body,
        t.typography.weight_semibold,
        t.colors.foreground,
    );
    ui.painter().galley(
        pos2(
            rect.left() + t.spacing.s4_5,
            rect.center().y - g.size().y / 2.0,
        ),
        g,
        t.colors.foreground,
    );
    let y = rect.bottom() - 0.5;
    ui.painter().hline(
        rect.left()..=rect.right(),
        y,
        Stroke::new(t.sizes.stroke, t.colors.border),
    );
    Rect::from_center_size(
        pos2(
            rect.right() - t.spacing.s3 - t.spacing.s3_5,
            rect.center().y,
        ),
        Vec2::splat(t.sizes.control_compact),
    )
}

/// The dialog's close button in `slot`. It is drawn after the content, so
/// opening the dialog focuses the first content control and the button
/// comes last in Tab order. A click closes the dialog through `ui.close()`.
fn close_button(ui: &mut Ui, slot: Rect, draw: impl FnOnce(&mut Ui) -> egui::Response) {
    let mut x_ui = ui.new_child(UiBuilder::new().max_rect(slot));
    let x = draw(&mut x_ui);
    x.widget_info(|| crate::a11y::labelled(egui::Role::Button, true, "Close"));
    if x.clicked() {
        ui.close();
    }
}
