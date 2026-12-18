//! Quick bordered text inputs: [`text_input`], [`text_input_with_rows`] and
//! [`secret_input`].
//!
//! These take a plain id, a hint and a width. They are the shortest way to put
//! a text box on screen. When the box needs a visible label, a description,
//! validation or a size, use [`input`](fn@crate::components::input) with a
//! [`Control`](super::Control) instead.
use crate::components::ScrollAreaExt as _;
use crate::tokens::Tokens;
use egui::{pos2, vec2, Align, Rect, Response, Sense, Stroke, TextStyle, Ui, UiBuilder};
use std::hash::Hash;

/// A bordered single-line text input.
///
/// `id_source` must be **stable and unique** across frames, the inner
/// `TextEdit`'s identity (focus, cursor, undo history) is keyed off it. Pass
/// something like `"project_name"`, never a value derived from layout
/// position. `width` fixes the field width in points; the height is
/// `sizes.control_md`. `hint` is the placeholder shown while the box is empty.
/// Returns the `TextEdit` response.
///
/// # Keyboard
///
/// Editing keys are egui's own. Enter ends editing; while an IME composition
/// is active it is left to the input method.
///
/// # Accessibility
///
/// The role is `TextInput`, named by `hint` (or "Text" when `hint` is empty).
/// Give the field a better name with [`input`](fn@crate::components::input).
///
/// ```
/// # use tokito_ui::{components::*, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// let mut name = String::new();
/// text_input(ui, &t, "name", &mut name, "Project name", t.sizes.menu_min_width);
/// # });
/// ```
pub fn text_input(
    ui: &mut Ui,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    value: &mut String,
    hint: &str,
    width: f32,
) -> Response {
    bordered_input(
        ui,
        t,
        egui::Id::unique(id_source),
        value,
        hint,
        width,
        false,
        1,
    )
}

/// The same bordered [`text_input`] with a bounded, scrollable multiline body.
/// `rows` controls visible height, not how much text the user can enter; values
/// below 2 are raised to 2. Enter inserts a new line. Keyboard and
/// accessibility are as for [`text_input`].
///
/// ```
/// # use tokito_ui::{components::*, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// let mut notes = String::new();
/// text_input_with_rows(ui, &t, "notes", &mut notes, "Notes", t.sizes.menu_min_width, 3);
/// # });
/// ```
pub fn text_input_with_rows(
    ui: &mut Ui,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    value: &mut String,
    hint: &str,
    width: f32,
    rows: usize,
) -> Response {
    bordered_input(
        ui,
        t,
        egui::Id::unique(id_source),
        value,
        hint,
        width,
        false,
        rows.max(2),
    )
}

/// A bordered single-line input that **masks** its content (API keys, secrets).
///
/// Identical to [`text_input`] but the characters render as dots. Same
/// stable-`id_source` rule. The role is `PasswordInput` and the name comes from
/// `hint`, as for [`text_input`].
///
/// ```
/// # use tokito_ui::{components::*, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// let mut key = String::new();
/// secret_input(ui, &t, "key", &mut key, "Access key", t.sizes.menu_min_width);
/// # });
/// ```
pub fn secret_input(
    ui: &mut Ui,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    value: &mut String,
    hint: &str,
    width: f32,
) -> Response {
    bordered_input(
        ui,
        t,
        egui::Id::unique(id_source),
        value,
        hint,
        width,
        true,
        1,
    )
}

/// Shared implementation behind [`text_input`] and
/// [`secret_input`].
pub(super) fn bordered_input(
    ui: &mut Ui,
    t: &Tokens,
    id: egui::Id,
    value: &mut String,
    hint: &str,
    width: f32,
    mask: bool,
    rows: usize,
) -> Response {
    let height = if rows == 1 {
        t.sizes.control_md
    } else {
        ui.text_style_height(&TextStyle::Body) * rows as f32 + t.spacing.s3 * 2.0
    };
    let (rect, _) =
        ui.allocate_exact_size(crate::focus::target(t, vec2(width, height)), Sense::hover());
    let border = t.colors.border;
    ui.painter()
        .rect_filled(rect, t.radius.rounding_sm(), t.colors.popover);
    ui.painter().rect_stroke(
        rect,
        t.radius.rounding_sm(),
        Stroke::new(t.sizes.stroke, border),
        egui::StrokeKind::Inside,
    );
    let rtl = crate::theme::is_rtl(ui.ctx());
    let start_inset = t.typography.caption;
    let end_inset = t.spacing.s2 + t.sizes.stroke;
    let (left_inset, right_inset) = if rtl {
        (end_inset, start_inset)
    } else {
        (start_inset, end_inset)
    };
    // A multi-line box lets its text scroll under the border, so the scroll fade runs to the
    // border; the padding is part of the scrolled content instead of the clip.
    let (top, bottom) = if rows > 1 {
        (rect.top() + t.sizes.stroke, rect.bottom() - t.sizes.stroke)
    } else {
        (rect.top(), rect.bottom())
    };
    let edit_rect = Rect::from_min_max(
        pos2(rect.left() + left_inset, top),
        pos2(rect.right() - right_inset, bottom),
    );
    let mut edit_ui = ui.new_child(UiBuilder::new().max_rect(edit_rect).layout(if rows == 1 {
        crate::theme::horizontal(ui.ctx(), Align::Center)
    } else {
        crate::theme::vertical(ui.ctx())
    }));
    edit_ui.set_clip_rect(edit_rect.intersect(ui.clip_rect()));
    let edit = if rows == 1 {
        crate::keyboard::guard_enter(ui.ctx(), egui::TextEdit::singleline(value))
    } else {
        crate::keyboard::guard_enter(ui.ctx(), egui::TextEdit::multiline(value))
    };
    let edit = edit
        .id(id)
        // Explicitly dim, egui's default hint color tracks the theme's
        // weak text, which in our dark tokens is nearly full-ink and
        // reads as real content.
        .hint_text(egui::RichText::new(hint).color(t.colors.muted_foreground))
        .frame(egui::Frame::NONE)
        .password(mask)
        .clip_text(rows == 1)
        .desired_width(edit_rect.width());
    let edit = if rtl {
        edit.align(if rows == 1 {
            egui::Align2::RIGHT_CENTER
        } else {
            egui::Align2::RIGHT_TOP
        })
    } else {
        edit
    };
    let response = if rows == 1 {
        edit_ui.add(edit)
    } else {
        // The fade at the scroll edges blends into the nearest frame fill, so give the area
        // the field's own fill.
        egui::Frame::NONE
            .fill(t.colors.popover)
            .show(&mut edit_ui, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt(id.with("multiline_scroll"))
                    .max_height(edit_rect.height())
                    .min_scrolled_height(edit_rect.height())
                    .auto_shrink([false, false])
                    .show_themed(ui, t, |ui| {
                        egui::Frame::NONE
                            .inner_margin(egui::Margin::symmetric(0, t.spacing.s3 as i8))
                            .show(ui, |ui| ui.add(edit))
                            .inner
                    })
                    .inner
            })
            .inner
    };
    crate::a11y::node(&response, |node| {
        node.set_label(if hint.is_empty() {
            "Text".to_owned()
        } else {
            crate::a11y::name(hint)
        });
        if mask {
            node.set_role(egui::Role::PasswordInput);
        }
    });
    crate::focus::ring_at(ui, &response, rect);
    response
}
