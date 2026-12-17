//! Quick bordered text inputs: [`text_input`], [`text_input_with_rows`] and
//! [`secret_input`].
//!
//! These take a plain id, a hint and a width. They are the shortest way to put
//! a text box on screen. When the box needs a visible label, a description,
//! validation or a size, use [`input`](fn@crate::components::input) with a
//! [`Control`](super::Control) instead.
use crate::icons;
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
        None,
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
        None,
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
        None,
        true,
        1,
    )
}

/// Shared implementation behind [`text_input`], [`search_field`] and
/// [`secret_input`].
pub(super) fn bordered_input(
    ui: &mut Ui,
    t: &Tokens,
    id: egui::Id,
    value: &mut String,
    hint: &str,
    width: f32,
    leading_glyph: Option<&str>,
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
    let focused = ui.memory(|m| m.has_focus(id));
    let border = if focused {
        t.colors.ring
    } else {
        t.colors.border
    };
    ui.painter()
        .rect_filled(rect, t.radius.rounding_sm(), t.colors.popover);
    ui.painter().rect_stroke(
        rect.shrink(t.sizes.stroke * 0.5),
        t.radius.rounding_sm(),
        Stroke::new(t.sizes.stroke, border),
        egui::StrokeKind::Outside,
    );
    let rtl = crate::theme::is_rtl(ui.ctx());
    let start_inset = if leading_glyph.is_some() {
        t.spacing.s6
    } else {
        t.typography.caption
    };
    if let Some(glyph) = leading_glyph {
        let (pos, anchor) = if rtl {
            (
                pos2(rect.right() - t.spacing.s3, rect.center().y),
                egui::Align2::RIGHT_CENTER,
            )
        } else {
            (
                pos2(rect.left() + t.spacing.s3, rect.center().y),
                egui::Align2::LEFT_CENTER,
            )
        };
        ui.painter().text(
            pos,
            anchor,
            glyph,
            icons::font(t.sizes.icon_base),
            t.colors.muted_foreground,
        );
    }
    let end_inset = t.spacing.s2 + t.sizes.stroke;
    let (left_inset, right_inset) = if rtl {
        (end_inset, start_inset)
    } else {
        (start_inset, end_inset)
    };
    let edit_rect = Rect::from_min_max(
        pos2(
            rect.left() + left_inset,
            rect.top() + if rows > 1 { t.spacing.s3 } else { 0.0 },
        ),
        pos2(
            rect.right() - right_inset,
            rect.bottom() - if rows > 1 { t.spacing.s3 } else { 0.0 },
        ),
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
        egui::ScrollArea::vertical()
            .id_salt(id.with("multiline_scroll"))
            .max_height(edit_rect.height())
            .min_scrolled_height(edit_rect.height())
            .auto_shrink([false, false])
            .show(&mut edit_ui, |ui| ui.add(edit))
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
        } else if leading_glyph.is_some() {
            node.set_role(egui::Role::SearchInput);
        }
    });
    crate::focus::ring_at(ui, &response, rect);
    response
}
