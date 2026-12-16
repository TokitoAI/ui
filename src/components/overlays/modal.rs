use crate::components::*;
use crate::icons;
use crate::tokens::Tokens;
use egui::{
    pos2, vec2, Align, Layout, Rect, RichText, Sense, Stroke, TextStyle, Ui, UiBuilder, Vec2,
};

fn modal_seen_id() -> egui::Id {
    egui::Id::unique("tokito_ui_modal_seen_pass")
}

/// Whether any [`modal`] was on screen in the previous frame. A global
/// shortcut asks this before acting, so it never fires underneath a dialog
/// it does not know about. Call it before this frame's modals are drawn.
pub fn any_modal_open(ctx: &egui::Context) -> bool {
    let now = ctx.cumulative_pass_nr();
    ctx.data(|d| d.get_temp::<u64>(modal_seen_id()))
        .is_some_and(|seen| now.saturating_sub(seen) <= 2)
}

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
    if !*open {
        return;
    }
    let id = egui::Id::unique(("tokito_ui_modal", title));
    let pass = ctx.cumulative_pass_nr();
    ctx.data_mut(|d| d.insert_temp(modal_seen_id(), pass));
    let return_id = id.with("return_focus");
    let trigger = crate::focus::FocusReturn::capture(ctx);
    ctx.data_mut(|d| {
        d.get_temp_mut_or_insert_with(return_id, || trigger);
    });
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
    let modal = egui::Modal::new(id)
        .area(egui::Modal::default_area(id).order(crate::tokens::Layers::MODAL))
        .frame(frame)
        .backdrop_color(t.colors.backdrop)
        .show(ctx, |ui| {
            crate::a11y::group(ui, id, egui::Role::Dialog, title, |ui| {
                crate::a11y::set_modal(ui.ctx(), ui.unique_id(), true);
                ui.set_width(width);
                match chrome {
                    ModalChrome::Padded => {
                        ui.horizontal(|ui| {
                            ui.label(crate::theme::weight(
                                RichText::new(title)
                                    .text_style(TextStyle::Name("h2".into()))
                                    .color(t.colors.foreground),
                                t.typography.weight_semibold,
                            ));
                            if closable {
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    let x = icon_button(
                                        ui,
                                        t,
                                        icons::ph::X,
                                        t.spacing.s5 + t.spacing.half,
                                        t.colors.subtle_foreground,
                                    );
                                    x.widget_info(|| {
                                        crate::a11y::labelled(egui::Role::Button, true, "Close")
                                    });
                                    if x.clicked() {
                                        *open = false;
                                    }
                                });
                            }
                        });
                        ui.add_space(t.spacing.s3);
                        add_contents(ui);
                    }
                    ModalChrome::Bar => {
                        let gap = std::mem::replace(&mut ui.spacing_mut().item_spacing.y, 0.0);
                        modal_title_bar(ui, t, title, closable, open);
                        ui.spacing_mut().item_spacing.y = gap;
                        add_contents(ui);
                    }
                }
            });
        });
    let dismiss = if crate::keyboard::escape_owner(ctx).is_some() {
        modal.backdrop_response.clicked() || modal.response.should_close()
    } else {
        modal.should_close()
    };
    if closable && dismiss {
        *open = false;
    }
    if !*open {
        let previous = ctx.data_mut(|d| d.remove_temp::<crate::focus::FocusReturn>(return_id));
        if let Some(previous) = previous {
            previous.restore(ctx);
        }
    }
}

/// The [`ModalChrome::Bar`] title bar.
fn modal_title_bar(ui: &mut Ui, t: &Tokens, title: &str, closable: bool, open: &mut bool) {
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
    if closable {
        let x_rect = Rect::from_center_size(
            pos2(
                rect.right() - t.spacing.s3 - t.spacing.s3_5,
                rect.center().y,
            ),
            Vec2::splat(t.sizes.control_compact),
        );
        let mut x_ui = ui.new_child(UiBuilder::new().max_rect(x_rect));
        let x = ghost_icon_button(
            &mut x_ui,
            t,
            icons::ph::X,
            t.sizes.control_compact,
            t.colors.subtle_foreground,
        );
        x.widget_info(|| crate::a11y::labelled(egui::Role::Button, true, "Close"));
        if x.clicked() {
            *open = false;
        }
    }
}
