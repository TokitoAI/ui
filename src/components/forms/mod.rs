use crate::components::*;
use crate::tokens::Tokens;
use crate::{icons, lerp_color};
use egui::{
    pos2, vec2, Align, Color32, Layout, Rect, Response, Sense, Stroke, TextStyle, Ui, UiBuilder,
    Vec2,
};
use std::hash::Hash;

/// A bordered single-line text input.
///
/// `id_source` must be **stable and unique** across frames — the inner
/// `TextEdit`'s identity (focus, cursor, undo history) is keyed off it. Pass
/// something like `"project_name"`, never a value derived from layout
/// position. `width` fixes the field width. Returns the `TextEdit` response.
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
/// `rows` controls visible height, not how much text the user can enter.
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

#[cfg(all(test, feature = "testing"))]
mod multiline_input_tests {
    use super::*;

    #[test]
    fn multiline_notes_keep_all_content_without_expanding_the_form_49() {
        crate::testing::both(|| {
            let ctx = egui::Context::default();
            let mut value = (0..200)
                .map(|n| format!("Note {n}"))
                .collect::<Vec<_>>()
                .join("\n");
            let original = value.clone();
            let mut height = 0.0;
            let _ = crate::testing::measure(&ctx, Default::default(), |ui| {
                let before = ui.cursor().min.y;
                text_input_with_rows(
                    ui,
                    &crate::testing::test_tokens(),
                    "notes",
                    &mut value,
                    "Notes",
                    300.0,
                    4,
                );
                height = ui.cursor().min.y - before;
            });
            assert_eq!(value, original);
            assert!(
                height > 34.0 && height < 160.0,
                "bounded four-row field: {height}"
            );
            crate::testing::picture(
                "forms/multiline_notes_keep_all_content_without_expanding_the_form_49",
                [360.0, 160.0],
                |ui, t| {
                    text_input_with_rows(ui, t, "notes", &mut value, "Notes", 300.0, 4);
                },
            );
        });
    }
}

/// A bordered single-line input that **masks** its content (API keys, secrets).
///
/// Identical to [`text_input`] but the characters render as dots. Same
/// stable-`id_source` rule.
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

/// A bordered search field: a magnifier glyph + a single-line text edit.
///
/// Same identity rules as [`text_input`].
pub fn search_field(
    ui: &mut Ui,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    query: &mut String,
    hint: &str,
    width: f32,
) -> Response {
    bordered_input(
        ui,
        t,
        egui::Id::unique(id_source),
        query,
        hint,
        width,
        Some(icons::ph::MAGNIFYING_GLASS),
        false,
        1,
    )
}

/// Shared implementation behind [`text_input`], [`search_field`] and
/// [`secret_input`].
fn bordered_input(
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
        t.control_md
    } else {
        ui.text_style_height(&TextStyle::Body) * rows as f32 + t.space_3 * 2.0
    };
    let (rect, _) =
        ui.allocate_exact_size(crate::focus::target(t, vec2(width, height)), Sense::hover());
    let focused = ui.memory(|m| m.has_focus(id));
    let border = if focused { t.ring } else { t.input };
    ui.painter().rect_filled(rect, t.rounding_sm(), t.bg_chrome);
    ui.painter().rect_stroke(
        rect.shrink(t.stroke * 0.5),
        t.rounding_sm(),
        Stroke::new(t.stroke, border),
        egui::StrokeKind::Outside,
    );
    let text_left = if let Some(glyph) = leading_glyph {
        ui.painter().text(
            pos2(rect.left() + t.space_3, rect.center().y),
            egui::Align2::LEFT_CENTER,
            glyph,
            icons::font(t.icon_base),
            t.text_3,
        );
        rect.left() + t.space_6
    } else {
        rect.left() + t.typography.caption
    };
    let edit_rect = Rect::from_min_max(
        pos2(
            text_left,
            rect.top() + if rows > 1 { t.space_3 } else { 0.0 },
        ),
        pos2(
            rect.right() - (t.space_2 + t.stroke),
            rect.bottom() - if rows > 1 { t.space_3 } else { 0.0 },
        ),
    );
    let mut edit_ui = ui.new_child(UiBuilder::new().max_rect(edit_rect).layout(if rows == 1 {
        Layout::left_to_right(Align::Center)
    } else {
        Layout::top_down(Align::Min)
    }));
    edit_ui.set_clip_rect(edit_rect.intersect(ui.clip_rect()));
    let edit = if rows == 1 {
        crate::keyboard::guard_enter(ui.ctx(), egui::TextEdit::singleline(value))
    } else {
        crate::keyboard::guard_enter(ui.ctx(), egui::TextEdit::multiline(value))
    };
    let edit = edit
        .id(id)
        // Explicitly dim — egui's default hint color tracks the theme's
        // weak text, which in our dark tokens is nearly full-ink and
        // reads as real content.
        .hint_text(egui::RichText::new(hint).color(t.text_3))
        .frame(egui::Frame::NONE)
        .password(mask)
        .clip_text(rows == 1)
        .desired_width(edit_rect.width());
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
    crate::focus::ring_at(ui, t, &response, rect);
    response
}

/// A switch / toggle with a trailing `label`.
///
/// Flips `*value` on click and animates the knob + track. Returns the row's
/// [`Response`].
pub fn toggle(ui: &mut Ui, t: &Tokens, value: &mut bool, label: &str) -> Response {
    let track = vec2(t.control_lg - t.space_half, t.space_5 - t.space_half);
    let galley = ui.painter().layout_no_wrap(
        label.to_owned(),
        TextStyle::Body.resolve(ui.style()),
        Color32::PLACEHOLDER,
    );
    let total = vec2(track.x + (t.space_2 + t.stroke) + galley.size().x, track.y);
    let (rect, mut response) =
        ui.allocate_exact_size(crate::focus::target(t, total), Sense::click());
    crate::focus::ring(ui, t, &response);
    if response.clicked() {
        *value = !*value;
        response.mark_changed();
    }
    crate::a11y::describe(&response, egui::Role::Switch, label);
    crate::a11y::checked(&response, *value);
    let on = crate::motion::animate(ui.ctx(), response.id, *value, t.motion.fast);

    let track_rect = Rect::from_min_size(rect.min, track);
    ui.painter().rect_filled(
        track_rect,
        egui::CornerRadius::same((track.y / 2.0) as u8),
        lerp_color(t.border_strong, t.accent, on),
    );
    let knob_x = egui::lerp(
        (track_rect.left() + track.y / 2.0)..=(track_rect.right() - track.y / 2.0),
        on,
    );
    ui.painter().circle_filled(
        pos2(knob_x, track_rect.center().y),
        t.space_2,
        t.switch_thumb,
    );
    ui.painter().galley(
        pos2(
            track_rect.right() + (t.space_2 + t.stroke),
            rect.center().y - galley.size().y / 2.0,
        ),
        galley,
        t.text,
    );
    response
}

/// A bare 32 x 18 switch for a settings row: `accent` track when on, a 14 pt
/// knob, no label (the row carries it). Flips `*value` on click. Use
/// [`toggle`] when the switch has its own trailing label.
pub fn switch(ui: &mut Ui, t: &Tokens, value: &mut bool) -> Response {
    let size = vec2(t.space_6, t.icon_md + t.space_half);
    let (hit, mut response) = ui.allocate_exact_size(crate::focus::target(t, size), Sense::click());
    crate::focus::ring(ui, t, &response);
    let rect = Rect::from_center_size(hit.center(), size);
    if response.clicked() {
        *value = !*value;
        response.mark_changed();
    }

    crate::a11y::describe(&response, egui::Role::Switch, "Switch");
    crate::a11y::checked(&response, *value);
    let on = crate::motion::animate(ui.ctx(), response.id, *value, t.motion.fast);
    ui.painter().rect_filled(
        rect,
        egui::CornerRadius::same((t.space_2 + t.stroke) as u8),
        lerp_color(t.border_strong, t.accent, on),
    );
    let knob_x = egui::lerp(
        (rect.left() + (t.space_2 + t.stroke))..=(rect.right() - (t.space_2 + t.stroke)),
        on,
    );
    ui.painter().circle_filled(
        pos2(knob_x, rect.center().y),
        t.space_2 - t.stroke,
        t.switch_thumb,
    );
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response
}

// ---------------------------------------------------------------------------
// form controls
// ---------------------------------------------------------------------------

/// A square checkbox with a `label` and an optional `description` line beneath.
///
/// Clicking anywhere on the row flips `*value`; the box eases an animated tick
/// in. `description` is muted helper text under the label. Returns the row's
/// [`Response`] — test `.changed()` to react to a flip. Use this (not
/// [`toggle`]) when the control is one of several settings in a form; reach
/// for [`toggle`] for a single prominent on/off switch.
pub fn checkbox(
    ui: &mut Ui,
    t: &Tokens,
    value: &mut bool,
    label: &str,
    description: Option<&str>,
) -> Response {
    let box_side = t.icon_button;
    let gap = t.space_2_5;
    let label_galley = ui.painter().layout_no_wrap(
        label.to_owned(),
        TextStyle::Body.resolve(ui.style()),
        t.text,
    );
    let desc_galley = description.map(|d| {
        ui.painter()
            .layout_no_wrap(d.to_owned(), TextStyle::Small.resolve(ui.style()), t.text_3)
    });
    let label_h = label_galley.size().y;
    let text_w = label_galley
        .size()
        .x
        .max(desc_galley.as_ref().map_or(0.0, |g| g.size().x));
    let text_h = label_h
        + desc_galley
            .as_ref()
            .map_or(0.0, |g| (t.space_1 - t.stroke) + g.size().y);
    let row_h = box_side.max(text_h);

    let (rect, mut response) = ui.allocate_exact_size(
        crate::focus::target(t, vec2(box_side + gap + text_w, row_h)),
        Sense::click(),
    );
    crate::focus::ring(ui, t, &response);
    if response.clicked() {
        *value = !*value;
        response.mark_changed();
    }
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    crate::a11y::describe(&response, egui::Role::CheckBox, label);
    crate::a11y::checked(&response, *value);
    let on = crate::motion::animate(ui.ctx(), response.id, *value, t.motion.fast);
    let hv = hover_t(ui, response.id.with("hover"), response.hovered());

    let box_rect = Rect::from_min_size(
        pos2(rect.left(), rect.center().y - box_side / 2.0),
        Vec2::splat(box_side),
    );
    // A checkbox box reads as a square — `radius_sm` on an 18 px box looks
    // like a circle, so use the tighter `radius_xs`.
    ui.painter()
        .rect_filled(box_rect, t.rounding_xs(), lerp_color(t.card, t.accent, on));
    let border = lerp_color(lerp_color(t.border, t.border_strong, hv), t.accent, on);
    ui.painter().rect_stroke(
        box_rect.shrink(t.stroke * 0.5),
        t.rounding_xs(),
        Stroke::new(t.stroke, border),
        egui::StrokeKind::Outside,
    );
    if on > 0.01 {
        let c = box_rect.center();
        let stroke = Stroke::new(2.0, t.accent_ink.gamma_multiply(on));
        ui.painter().line_segment(
            [
                pos2(c.x - box_side * 0.24, c.y + box_side * 0.02),
                pos2(c.x - box_side * 0.04, c.y + box_side * 0.20),
            ],
            stroke,
        );
        ui.painter().line_segment(
            [
                pos2(c.x - box_side * 0.04, c.y + box_side * 0.20),
                pos2(c.x + box_side * 0.26, c.y - box_side * 0.18),
            ],
            stroke,
        );
    }

    let text_x = rect.left() + box_side + gap;
    let text_top = rect.top() + (row_h - text_h) / 2.0;
    ui.painter()
        .galley(pos2(text_x, text_top), label_galley, t.text);
    if let Some(g) = desc_galley {
        ui.painter().galley(
            pos2(text_x, text_top + label_h + (t.space_1 - t.stroke)),
            g,
            t.text_3,
        );
    }
    response
}

/// A horizontal segmented control — a row of mutually-exclusive options.
///
/// `*selected` is the index of the active segment; clicking a segment sets it.
/// Segments split `width` evenly. Returns the row [`Response`]; `.changed()`
/// fires on a new selection.
pub fn segmented(
    ui: &mut Ui,
    t: &Tokens,
    options: &[&str],
    selected: &mut usize,
    width: f32,
) -> Response {
    let enabled = ui.is_enabled();
    let n = options.len().max(1);
    let min = crate::focus::target(t, Vec2::ZERO);
    let (rect, mut response) = ui.allocate_exact_size(
        vec2(width.max(n as f32 * min.x), t.control_md.max(min.y)),
        Sense::hover(),
    );
    crate::a11y::describe(&response, egui::Role::RadioGroup, "Options");
    let opacity = if enabled { 1.0 } else { t.disabled_opacity };
    ui.painter().rect(
        rect,
        t.rounding_sm(),
        t.card.gamma_multiply(opacity),
        Stroke::new(t.stroke, t.border.gamma_multiply(opacity)),
        egui::StrokeKind::Inside,
    );
    let segment = rect.width() / n as f32;
    let rtl = crate::theme::is_rtl(ui.ctx());
    let group = response.id;
    let focused = ui.memory(|m| m.focused());
    let current = options
        .iter()
        .enumerate()
        .position(|(i, _)| Some(group.with(i)) == focused);
    if let Some(i) = current.filter(|_| enabled) {
        if let Some(next) = crate::keyboard::roving(
            ui.ctx(),
            group,
            options,
            i,
            crate::keyboard::Axis::Horizontal,
            true,
        ) {
            ui.memory_mut(|m| m.request_focus(group.with(next)));
            if next != *selected {
                *selected = next;
                response.mark_changed();
            }
        }
    }
    let child = ui.new_child(crate::a11y::parent(UiBuilder::new().max_rect(rect), group));
    for (i, label) in options.iter().enumerate() {
        let pos = if rtl { n - 1 - i } else { i };
        let seg = Rect::from_min_size(
            pos2(rect.left() + segment * pos as f32, rect.top()),
            vec2(segment, rect.height()),
        );
        let id = group.with(i);
        let r = child.interact(
            seg,
            id,
            if enabled {
                Sense::click()
            } else {
                Sense::hover()
            },
        );
        if enabled && r.clicked() && i != *selected {
            *selected = i;
            response.mark_changed();
        }
        let active = i == *selected;
        if i != (*selected).min(n - 1) {
            child.memory_mut(|m| m.ignore_focus(id));
        }
        crate::a11y::radio(&r, label, active);
        let fill = if active {
            t.primary.gamma_multiply(opacity)
        } else {
            t.card_hover
                .gamma_multiply(hover_t(ui, id, enabled && r.hovered()))
        };
        ui.painter()
            .rect_filled(seg.shrink(t.stroke + t.space_half), t.rounding_sm(), fill);
        let ink = if !enabled {
            t.text_disabled
        } else if active {
            t.primary_foreground
        } else {
            t.text_2
        };
        ui.painter_at(seg).text(
            seg.center(),
            egui::Align2::CENTER_CENTER,
            *label,
            TextStyle::Button.resolve(ui.style()),
            ink,
        );
        crate::focus::ring_at(ui, t, &r, seg.shrink(t.ring_offset + t.ring_width));
    }
    response
}

/// Result of a [`number_input`] frame.
#[must_use]
pub struct NumberInputResponse {
    /// The inner text edit's response (focus, hover — attach tooltips here).
    pub response: Response,
    /// `Some(new)` on the frame the user commits a changed value (Enter or
    /// focus loss). `None` while editing, on Escape (which reverts), and
    /// when the committed value equals the current one.
    pub committed: Option<u64>,
}

/// Look of a [`number_input`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum NumberInputStyle {
    /// Reads as plain text until hovered / focused — an editable table cell
    /// (a BOM line quantity). 28 px tall.
    Inline,
    /// An always-bordered form field — a toolbar setting ("Boards").
    /// 34 px tall, the height of [`search_field`] / [`text_input`] and a
    /// toolbar's 34 px buttons, so it lines up in a [`toolbar`] row.
    Field,
}

/// A compact, right-aligned integer field — inline table editing (a BOM
/// quantity) or a small toolbar setting, per [`NumberInputStyle`].
///
/// It edits a private text buffer while focused and only reports a value
/// when the user **commits** — Enter, clicking away, or (new) a short pause
/// with no further keystrokes — so a caller can persist on commit without
/// per-keystroke writes or a separate Save button. Escape reverts.
/// Non-digits are ignored; the committed value is clamped to `min..=max`.
///
/// The debounced auto-commit exists because blur alone isn't a reliable
/// signal: a host that stops rendering this widget (e.g. switching away
/// from the tab/page it lives on) never produces a `lost_focus` event, so a
/// typed-but-uncommitted value used to simply vanish. After a short pause
/// (`Tokens::number_input_debounce`) of no new keystrokes it
/// commits anyway, while the widget is still being drawn — it cannot fire
/// once the host stops calling this function, so a switch within the
/// debounce window can still lose a very recent keystroke, but every other
/// case now survives.
///
/// `id_source` must be stable and unique per row (e.g. `("bom_qty",
/// line_id)`) — the edit buffer is keyed off it.
pub fn number_input(
    ui: &mut Ui,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    value: u64,
    min: u64,
    max: u64,
    width: f32,
    style: NumberInputStyle,
) -> NumberInputResponse {
    let id = egui::Id::unique(id_source);
    let buf_id = id.with("number_input_buf");
    let last_edit_id = id.with("number_input_last_edit");
    let last_committed_id = id.with("number_input_committed_buf");
    let height = match style {
        NumberInputStyle::Inline => t.control_compact,
        NumberInputStyle::Field => t.control_md,
    };
    let (rect, frame_resp) =
        ui.allocate_exact_size(crate::focus::target(t, vec2(width, height)), Sense::hover());
    let focused = ui.memory(|m| m.has_focus(id));
    let hv = hover_t(ui, id.with("hover"), frame_resp.hovered() || focused);

    let mut buf: String = if focused {
        ui.data(|d| d.get_temp::<String>(buf_id))
            .unwrap_or_else(|| value.to_string())
    } else {
        value.to_string()
    };

    let (fill, border) = match style {
        NumberInputStyle::Inline => (
            lerp_color(Color32::TRANSPARENT, t.bg_chrome, hv),
            lerp_color(Color32::TRANSPARENT, t.border_strong, hv),
        ),
        NumberInputStyle::Field => (t.card, lerp_color(t.border, t.border_strong, hv)),
    };
    if fill.a() > 0 {
        ui.painter().rect_filled(rect, t.rounding_sm(), fill);
    }
    let border = if focused { t.accent } else { border };
    ui.painter().rect_stroke(
        rect.shrink(t.stroke * 0.5),
        t.rounding_sm(),
        Stroke::new(t.stroke, border),
        egui::StrokeKind::Outside,
    );
    let edit_rect = rect.shrink2(vec2(t.space_2, 0.0));
    let mut edit_ui = ui.new_child(
        UiBuilder::new()
            .max_rect(edit_rect)
            .layout(Layout::right_to_left(Align::Center)),
    );
    edit_ui.set_clip_rect(edit_rect.intersect(ui.clip_rect()));
    let response = edit_ui.add(
        crate::keyboard::guard_enter(ui.ctx(), egui::TextEdit::singleline(&mut buf))
            .clip_text(true)
            .id(id)
            .frame(egui::Frame::NONE)
            .align(egui::Align2::RIGHT_CENTER)
            .char_limit(9)
            .desired_width(edit_rect.width()),
    );
    crate::a11y::node(&response, |node| {
        node.set_role(egui::Role::NumberInput);
        node.set_label("Quantity");
        node.set_min_numeric_value(min as f64);
        node.set_max_numeric_value(max as f64);
        if let Ok(number) = buf.parse::<u64>() {
            node.set_numeric_value(number as f64);
        }
    });
    crate::focus::ring_at(ui, t, &response, rect);
    buf.retain(|c| c.is_ascii_digit());

    let mut committed = None;
    if response.lost_focus() {
        let escaped = ui.input(|i| i.key_pressed(egui::Key::Escape));
        if !escaped {
            if let Ok(parsed) = buf.parse::<u64>() {
                let parsed = parsed.clamp(min, max);
                if parsed != value {
                    committed = Some(parsed);
                }
            }
        }
        ui.data_mut(|d| {
            d.remove::<String>(buf_id);
            d.remove::<f64>(last_edit_id);
            d.remove::<String>(last_committed_id);
        });
    } else if response.has_focus() {
        let now = ui.input(|i| i.time);
        if response.changed() {
            ui.data_mut(|d| d.insert_temp(last_edit_id, now));
        }
        ui.data_mut(|d| d.insert_temp(buf_id, buf.clone()));

        let last_edit: f64 = ui.data(|d| d.get_temp(last_edit_id)).unwrap_or(now);
        let already_committed: String = ui
            .data(|d| d.get_temp::<String>(last_committed_id))
            .unwrap_or_default();
        let elapsed = (now - last_edit).max(0.0);
        if elapsed >= t.number_input_debounce.as_secs_f64() && buf != already_committed {
            if let Ok(parsed) = buf.parse::<u64>() {
                let parsed = parsed.clamp(min, max);
                if parsed != value {
                    committed = Some(parsed);
                }
            }
            ui.data_mut(|d| d.insert_temp(last_committed_id, buf));
        } else {
            // A focused `TextEdit` already repaints for cursor blink, but
            // don't depend on that happening to land this check — ask
            // explicitly for a repaint right when the debounce window ends.
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_secs_f64(
                    (t.number_input_debounce.as_secs_f64() - elapsed).max(0.0),
                ));
        }
    }
    NumberInputResponse {
        response,
        committed,
    }
}

// ---------------------------------------------------------------------------
// tier_slider
// ---------------------------------------------------------------------------

/// One stop on a [`tier_slider`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TierStop {
    /// The value this stop sets (a board count, a quantity). A slider's stops
    /// are ascending and distinct, and every value is at least 1 (the track
    /// is log-scaled).
    pub value: u64,
    /// Short tick label under the stop — compact digits ("10", "1k"). Labels
    /// that would overlap a neighbour are skipped at narrow widths; the stop
    /// keeps its tick and still previews on hover.
    pub label: String,
    /// The one line shown under the track while this stop is under a drag
    /// or a hovering pointer ("₹15.10 / unit · ₹377.42 line").
    pub detail: String,
}

/// Result of a [`tier_slider`] frame.
#[must_use]
pub struct TierSliderResponse {
    /// The track's response: focusable and named `caption` for
    /// accessibility (and kittest queries). Attach tooltips here.
    pub response: Response,
    /// `Some(i)` on the frame the user commits stop `i` — pointer release
    /// after a drag, a click on the track, or an arrow / Home / End key
    /// while focused. Never on an intermediate drag frame, never after
    /// Escape cancelled the drag, and never for a stop whose value equals
    /// `current` (nothing would change).
    pub committed: Option<usize>,
    /// The stop whose numbers are on show instead of `current`'s: the one
    /// under a press or drag, else the one nearest a hovering pointer.
    /// `None` at rest.
    pub preview: Option<usize>,
}

/// Where `value` sits on a log-scaled track spanning `lo..=hi`, as a
/// `0.0..=1.0` fraction. Values outside the span clamp to its ends; a
/// single-value span (one stop) puts everything mid-track.
fn tier_fraction(lo: u64, hi: u64, value: u64) -> f32 {
    let (lo, hi) = (lo.max(1) as f64, hi.max(1) as f64);
    if hi <= lo {
        return 0.5;
    }
    let v = (value.max(1) as f64).clamp(lo, hi);
    ((v.ln() - lo.ln()) / (hi.ln() - lo.ln())) as f32
}

/// The stop whose x is nearest `x` (the lower one on an exact tie).
fn nearest_tier(xs: &[f32], x: f32) -> Option<usize> {
    xs.iter()
        .enumerate()
        .min_by(|a, b| (a.1 - x).abs().total_cmp(&(b.1 - x).abs()))
        .map(|(i, _)| i)
}

/// The stop `steps` stops away from `current` (positive = up). From a
/// value between two stops, one step up lands on the stop above it and one
/// step down on the stop below. `None` when the first step already runs
/// off an end.
fn tier_step(values: &[u64], current: u64, steps: i32) -> Option<usize> {
    let mut at = current;
    let mut landed = None;
    for _ in 0..steps.unsigned_abs() {
        let next = if steps > 0 {
            values.iter().position(|&v| v > at)
        } else {
            values.iter().rposition(|&v| v < at)
        };
        match next {
            Some(i) => {
                at = values[i];
                landed = Some(i);
            }
            None => break,
        }
    }
    landed
}

/// Centre x for each tick label, or `None` where it would collide. Labels
/// are placed in `priority` order first, then left to right; each is
/// clamped inside `left..=right` and kept `gap` clear of every label
/// already placed. A zero width means "no label".
fn place_tier_labels(
    xs: &[f32],
    widths: &[f32],
    priority: &[usize],
    left: f32,
    right: f32,
    gap: f32,
) -> Vec<Option<f32>> {
    let mut out = vec![None; xs.len()];
    let mut placed: Vec<(f32, f32)> = Vec::new();
    for i in priority.iter().copied().chain(0..xs.len()) {
        if i >= xs.len() || out[i].is_some() || widths[i] <= 0.0 {
            continue;
        }
        let half = widths[i] / 2.0;
        let cx = xs[i].clamp(left + half, (right - half).max(left + half));
        let (a, b) = (cx - half, cx + half);
        if placed
            .iter()
            .all(|&(pa, pb)| b + gap <= pa || a >= pb + gap)
        {
            placed.push((a, b));
            out[i] = Some(cx);
        }
    }
    out
}

/// A horizontal, log-scaled slider whose only stops are `stops` — pick a
/// tier, not an arbitrary value (a BOM's price breaks over its board
/// count).
///
/// ```text
/// Boards  25
/// ●━━━━●━━━━◉─────────●─────●────●
/// 1    10   25        100   250  500
/// ₹15.10 / unit · ₹377.42 line
/// ```
///
/// A caption with the value on show, the full-width track with a tick and
/// compact label under each stop, then one detail line. At rest the thumb
/// sits at `current`'s log position — between two stops when `current` is
/// not a stop value — and the line reads `current_detail`. Dragging snaps
/// the thumb to the nearest stop and previews that stop's value and
/// [`TierStop::detail`]; hovering previews the nearest stop without moving
/// the thumb. `marked` rings one stop (the tier in use).
///
/// It commits only on release — never per drag frame — or on a click, or
/// on ←/→ (also ↓/↑, Home, End, and accessibility increment / decrement)
/// while focused, which step to the neighbouring stop and commit at once.
/// Escape during a drag cancels it. See [`TierSliderResponse`].
///
/// `stops` must be ascending and distinct; with none, only the caption and
/// `current_detail` are drawn and nothing can be committed. `id_source`
/// must be stable and unique — drag state is keyed off it. The widget is
/// named `caption` with a slider role and its value, so kittest can find it
/// by label.
pub fn tier_slider(
    ui: &mut Ui,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    caption: &str,
    stops: &[TierStop],
    current: u64,
    current_detail: &str,
    marked: Option<usize>,
) -> TierSliderResponse {
    let id = egui::Id::unique(id_source);
    let drag_id = id.with("tier_slider_drag");
    let cancel_id = id.with("tier_slider_cancelled");
    let cap_font = egui::FontId::proportional(t.typography.detail);
    let value_font = egui::FontId::proportional(t.typography.label);
    let tick_font = egui::FontId::proportional(t.typography.caption);
    let detail_font = egui::FontId::proportional(t.typography.small);
    let (tick_row, detail_row) =
        ui.fonts_mut(|f| (f.row_height(&tick_font), f.row_height(&detail_font)));

    let header_h = t.icon_button;
    let band_h = t.slider_thumb_radius * 2.0 + t.space_1;
    let tick_len = t.space_1;
    let has_track = !stops.is_empty();
    let (track_h, label_h) = if has_track {
        (band_h, t.stroke + tick_len + t.space_half + tick_row)
    } else {
        (0.0, 0.0)
    };
    let total_h = header_h + t.space_1 + track_h + label_h + t.space_2 + detail_row;
    let width = ui
        .available_width()
        .max(t.target_size)
        .max(2.0 * (t.slider_thumb_radius + t.space_half) + t.space_3);
    let (rect, _) = ui.allocate_exact_size(vec2(width, total_h), Sense::hover());

    let band_top = rect.top() + header_h + t.space_1;
    let band = Rect::from_min_max(
        pos2(rect.left(), band_top),
        pos2(rect.right(), band_top + track_h + label_h),
    );
    let track_y = band_top + band_h / 2.0;
    let track_l = rect.left() + t.slider_thumb_radius + t.space_half;
    let track_r = rect.right() - t.slider_thumb_radius - t.space_half;
    let (lo, hi) = (
        stops.first().map_or(1, |s| s.value),
        stops.last().map_or(1, |s| s.value),
    );
    let rtl = crate::theme::is_rtl(ui.ctx());
    let (start, end) = if rtl {
        (track_r, track_l)
    } else {
        (track_l, track_r)
    };
    let x_of = |v: u64| egui::lerp(start..=end, tier_fraction(lo, hi, v));
    let xs: Vec<f32> = stops.iter().map(|s| x_of(s.value)).collect();
    let values: Vec<u64> = stops.iter().map(|s| s.value).collect();

    let sense = if has_track {
        Sense::click_and_drag()
    } else {
        Sense::hover()
    };
    let mut response = ui.interact(band, id, sense);
    let mut committed = None;
    let mut preview = None;
    let mut dragging = false;

    if has_track {
        // Pointer: preview while pressed / dragged, commit on release.
        let pointer_x = response.interact_pointer_pos().map(|p| p.x);
        let was_cancelled = ui.data(|d| d.get_temp::<bool>(cancel_id)).unwrap_or(false);
        let held = response.is_pointer_button_down_on() || response.dragged();
        let released = response.clicked() || response.drag_stopped();
        // Escape aborts the drag (egui itself ends it this frame, reporting
        // `drag_stopped`), and the cancel holds until the button comes up.
        let escape = (held || released) && ui.input(|i| i.key_pressed(egui::Key::Escape));
        if escape {
            ui.data_mut(|d| {
                d.insert_temp(cancel_id, true);
                d.remove::<usize>(drag_id);
            });
        }
        let cancelled = was_cancelled || escape;
        if held && !cancelled {
            if let Some(i) = pointer_x.and_then(|x| nearest_tier(&xs, x)) {
                ui.data_mut(|d| d.insert_temp(drag_id, i));
                preview = Some(i);
                dragging = true;
            }
        }
        if released {
            // A fake click (Space / Enter / accesskit) carries no pointer
            // position and commits nothing — keys step instead.
            let real_pointer = pointer_x.is_some() || response.drag_stopped();
            if real_pointer {
                let at = pointer_x
                    .and_then(|x| nearest_tier(&xs, x))
                    .or_else(|| ui.data(|d| d.get_temp::<usize>(drag_id)));
                if !cancelled {
                    committed = at.filter(|&i| values[i] != current);
                }
                response.request_focus();
            }
            ui.data_mut(|d| d.remove::<usize>(drag_id));
            if !escape {
                ui.data_mut(|d| d.remove::<bool>(cancel_id));
            }
            preview = None;
            dragging = false;
        } else if !held && was_cancelled {
            ui.data_mut(|d| d.remove::<bool>(cancel_id));
        }

        // Focus from the press on, so a host that hands Escape / arrows to
        // whatever is focused (a side sheet that closes on Escape) leaves
        // them to the slider mid-drag. While held, Escape keeps focus here —
        // it cancels the drag instead of blurring.
        if held && !response.has_focus() {
            response.request_focus();
        }
        let focused = response.has_focus();
        if focused {
            ui.memory_mut(|m| {
                m.set_focus_lock_filter(
                    id,
                    egui::EventFilter {
                        horizontal_arrows: true,
                        vertical_arrows: true,
                        escape: held,
                        ..Default::default()
                    },
                );
            });
        }

        // Keyboard / accessibility stepping: commit at once.
        let (steps, home, end) = ui.input(|i| {
            use egui::accesskit::Action;
            let mut steps = i.num_accesskit_action_requests(id, Action::Increment) as i32
                - i.num_accesskit_action_requests(id, Action::Decrement) as i32;
            let (mut home, mut end) = (false, false);
            if focused {
                let (next, prev) = if rtl {
                    (egui::Key::ArrowLeft, egui::Key::ArrowRight)
                } else {
                    (egui::Key::ArrowRight, egui::Key::ArrowLeft)
                };
                steps += (i.num_presses(next) + i.num_presses(egui::Key::ArrowUp)) as i32;
                steps -= (i.num_presses(prev) + i.num_presses(egui::Key::ArrowDown)) as i32;
                home = i.key_pressed(egui::Key::Home);
                end = i.key_pressed(egui::Key::End);
            }
            (steps, home, end)
        });
        if committed.is_none() && !dragging {
            let target = if home {
                Some(0)
            } else if end {
                Some(stops.len() - 1)
            } else if steps != 0 {
                tier_step(&values, current, steps)
            } else {
                None
            };
            committed = target.filter(|&i| values[i] != current);
        }

        // Hover preview — no button held on this or any other widget.
        if !dragging && committed.is_none() && response.hovered() {
            if let Some(p) = ui.input(|i| i.pointer.hover_pos()) {
                preview = nearest_tier(&xs, p.x);
            }
        }
        if dragging {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
        } else if response.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
    }
    if committed.is_some() {
        response.mark_changed();
    }

    // The value on show: a previewed stop, else what was just committed,
    // else `current`.
    let shown = preview.or(committed);
    let shown_value = shown.map_or(current, |i| values[i]);
    response.widget_info(|| {
        egui::WidgetInfo::slider(
            has_track && ui.is_enabled(),
            shown_value as f64,
            crate::a11y::name(caption),
        )
    });
    if has_track {
        ui.ctx().accesskit_node_builder(id, |b| {
            use egui::accesskit::Action;
            b.set_min_numeric_value(lo as f64);
            b.set_max_numeric_value(hi as f64);
            if values.iter().any(|&v| v > current) {
                b.add_action(Action::Increment);
            }
            if values.iter().any(|&v| v < current) {
                b.add_action(Action::Decrement);
            }
        });
    }

    // ---- paint ----------------------------------------------------------
    let painter = ui.painter_at(rect.expand(t.space_half));
    let previewing = shown.is_some_and(|i| values[i] != current);
    let header_mid = rect.top() + header_h / 2.0;
    let cap = painter.layout_no_wrap(caption.to_owned(), cap_font, t.text_2);
    let cap_w = cap.size().x;
    painter.galley(
        pos2(rect.left(), header_mid - cap.size().y / 2.0),
        cap,
        t.text_2,
    );
    let value_ink = if previewing { t.accent } else { t.text };
    let val = painter.layout_no_wrap(shown_value.to_string(), value_font, value_ink);
    painter.galley(
        pos2(
            rect.left() + cap_w + t.space_2,
            header_mid - val.size().y / 2.0,
        ),
        val,
        value_ink,
    );

    if has_track {
        let hv = hover_t(ui, id, response.hovered() || dragging);
        let thumb_target = match (dragging, preview) {
            (true, Some(i)) => xs[i],
            _ => x_of(current),
        };
        let thumb_x = crate::motion::value(
            ui.ctx(),
            id.with("tier_slider_thumb"),
            thumb_target,
            t.motion.fast,
        );

        // Track, filled up to the thumb.
        let rail = Rect::from_min_max(
            pos2(track_l, track_y - t.space_half),
            pos2(track_r, track_y + t.space_half),
        );
        painter.rect_filled(
            rail,
            egui::CornerRadius::same((t.space_half) as u8),
            t.border,
        );
        let filled = Rect::from_two_pos(
            pos2(start, rail.min.y),
            pos2(thumb_x.clamp(track_l, track_r), rail.max.y),
        );
        painter.rect_filled(
            filled,
            egui::CornerRadius::same((t.space_half) as u8),
            t.accent,
        );

        // Stops: a dot on the track and a tick under it; the marked one
        // gets a ring and an accent tick.
        let tick_top = band_top + band_h + 1.0;
        for (i, &x) in xs.iter().enumerate() {
            let is_marked = Some(i) == marked;
            let on_fill = if rtl {
                x >= thumb_x - 0.5
            } else {
                x <= thumb_x + 0.5
            };
            let dot = if on_fill {
                lerp_color(t.accent, t.accent_ink, 0.35)
            } else {
                t.border_strong
            };
            painter.circle_filled(pos2(x, track_y), t.space_1 - t.stroke, dot);
            let tick_ink = if is_marked { t.accent } else { t.border_strong };
            painter.line_segment(
                [pos2(x, tick_top), pos2(x, tick_top + tick_len)],
                Stroke::new(t.stroke, tick_ink),
            );
            if is_marked {
                painter.circle_stroke(pos2(x, track_y), 5.5, Stroke::new(1.5, t.accent));
            }
        }
        // Hover preview: a soft ghost thumb on the stop.
        if let (false, Some(i)) = (dragging, preview) {
            painter.circle_filled(pos2(xs[i], track_y), t.slider_thumb_radius, t.accent_soft);
        }

        // Thumb, with a focus ring.
        let thumb = pos2(thumb_x, track_y);
        let r = t.slider_thumb_radius + hv;
        if crate::focus::is_focus_visible(ui, &response) {
            crate::focus::paint_ring(
                ui,
                t,
                Rect::from_center_size(thumb, Vec2::splat(2.0 * r)),
                egui::CornerRadius::same(t.radius_full as u8),
            );
        }
        painter.circle_filled(thumb, r, t.switch_thumb);
        painter.circle_stroke(thumb, r, Stroke::new(2.0, t.accent));

        // Tick labels: the marked stop, the stop on show and both ends win
        // a collision; the rest fill in wherever they fit.
        let on_stop = values.iter().position(|&v| v == current);
        let emphasised = shown.or(on_stop);
        let galleys: Vec<_> = stops
            .iter()
            .enumerate()
            .map(|(i, s)| {
                let ink = if Some(i) == marked {
                    t.accent
                } else if Some(i) == emphasised {
                    t.text
                } else {
                    t.text_3
                };
                let g = painter.layout_no_wrap(s.label.clone(), tick_font.clone(), ink);
                (g, ink)
            })
            .collect();
        let widths: Vec<f32> = galleys
            .iter()
            .zip(stops)
            .map(|((g, _), s)| if s.label.is_empty() { 0.0 } else { g.size().x })
            .collect();
        let mut priority: Vec<usize> = Vec::new();
        priority.extend(marked);
        priority.extend(emphasised);
        priority.extend([0, stops.len() - 1]);
        let centres = place_tier_labels(
            &xs,
            &widths,
            &priority,
            rect.left(),
            rect.right(),
            t.space_1_5,
        );
        let label_top = tick_top + tick_len + t.space_half;
        for ((galley, ink), cx) in galleys.into_iter().zip(centres) {
            if let Some(cx) = cx {
                let w = galley.size().x;
                painter.galley(pos2(cx - w / 2.0, label_top), galley, ink);
            }
        }
    }

    // Detail line: the stop on show, else the current value's own numbers.
    let detail = match shown {
        Some(i) if previewing => stops[i].detail.as_str(),
        _ => current_detail,
    };
    if !detail.is_empty() {
        let ink = if previewing { t.text } else { t.text_2 };
        let line = elided(ui, detail, detail_font, ink, rect.width());
        painter.galley(pos2(rect.left(), rect.bottom() - detail_row), line, ink);
    }

    TierSliderResponse {
        response,
        committed,
        preview,
    }
}

#[cfg(all(test, feature = "testing"))]
mod tier_slider_tests {
    use super::*;
    use egui_kittest::{
        kittest::{NodeT, Queryable},
        Harness,
    };

    fn stops(values: &[u64]) -> Vec<TierStop> {
        values
            .iter()
            .map(|&v| TierStop {
                value: v,
                label: v.to_string(),
                detail: format!("at {v}"),
            })
            .collect()
    }

    #[test]
    fn log_position_maps_stops_to_the_ends_and_spaces_decades_evenly() {
        crate::testing::both(|| {
            assert_eq!(tier_fraction(1, 1000, 1), 0.0);
            assert_eq!(tier_fraction(1, 1000, 1000), 1.0);
            assert!((tier_fraction(1, 1000, 10) - 1.0 / 3.0).abs() < 1e-6);
            assert!((tier_fraction(1, 1000, 100) - 2.0 / 3.0).abs() < 1e-6);
            // A value between two stops sits strictly between them.
            let (a, b, c) = (
                tier_fraction(1, 1000, 25),
                tier_fraction(1, 1000, 37),
                tier_fraction(1, 1000, 100),
            );
            assert!(a < b && b < c, "{a} {b} {c}");
            // Outside the span clamps; one stop sits mid-track; 0 reads as 1.
            assert_eq!(tier_fraction(10, 1000, 2), 0.0);
            assert_eq!(tier_fraction(10, 1000, 5000), 1.0);
            assert_eq!(tier_fraction(25, 25, 400), 0.5);
            assert_eq!(tier_fraction(0, 100, 0), 0.0);
            let mut h = harness(&[1, 10, 25, 100, 250, 500, 1000], 25);
            h.run_steps(3);
            crate::testing::capture(
                &mut h,
                "forms/log_position_maps_stops_to_the_ends_and_spaces_decades_evenly",
            );
        });
    }

    #[test]
    fn a_position_snaps_to_the_nearest_stop() {
        crate::testing::both(|| {
            let xs = [0.0, 100.0, 140.0, 300.0];
            assert_eq!(nearest_tier(&xs, -20.0), Some(0));
            assert_eq!(nearest_tier(&xs, 49.0), Some(0));
            assert_eq!(nearest_tier(&xs, 51.0), Some(1));
            assert_eq!(nearest_tier(&xs, 121.0), Some(2));
            assert_eq!(nearest_tier(&xs, 1000.0), Some(3));
            // Exact tie: the lower stop.
            assert_eq!(nearest_tier(&xs, 50.0), Some(0));
            assert_eq!(nearest_tier(&[], 50.0), None);
            let mut h = harness(&[1, 10, 25, 100, 250, 500, 1000], 25);
            h.run_steps(3);
            crate::testing::capture(&mut h, "forms/a_position_snaps_to_the_nearest_stop");
        });
    }

    #[test]
    fn keyboard_steps_move_between_stops_from_on_and_off_stop_values() {
        crate::testing::both(|| {
            let v = [1, 10, 25, 100, 1000];
            assert_eq!(tier_step(&v, 25, 1), Some(3));
            assert_eq!(tier_step(&v, 25, -1), Some(1));
            assert_eq!(tier_step(&v, 25, 2), Some(4));
            // Off a stop (Boards typed as 37): up is 100, down is 25.
            assert_eq!(tier_step(&v, 37, 1), Some(3));
            assert_eq!(tier_step(&v, 37, -1), Some(2));
            // Past the ends: stays put, or stops at the end.
            assert_eq!(tier_step(&v, 1000, 1), None);
            assert_eq!(tier_step(&v, 1, -1), None);
            assert_eq!(tier_step(&v, 100, 5), Some(4));
            // Below / above every stop.
            assert_eq!(tier_step(&[10, 100], 3, 1), Some(0));
            assert_eq!(tier_step(&[10, 100], 3000, -1), Some(1));
            let mut h = harness(&[1, 10, 25, 100, 250, 500, 1000], 25);
            h.run_steps(3);
            crate::testing::capture(
                &mut h,
                "forms/keyboard_steps_move_between_stops_from_on_and_off_stop_values",
            );
        });
    }

    #[test]
    fn tick_labels_never_overlap_and_priority_labels_always_show() {
        crate::testing::both(|| {
            // Seven stops crammed into 120 px: 1, 10, 25, 100, 250, 500, 1k.
            let xs = [0.0, 40.0, 56.0, 80.0, 96.0, 108.0, 120.0];
            let widths = [6.0, 12.0, 12.0, 18.0, 18.0, 18.0, 14.0];
            let marked = 2;
            let out = place_tier_labels(&xs, &widths, &[marked, 0, 6], 0.0, 120.0, 6.0);
            assert!(out[marked].is_some() && out[0].is_some() && out[6].is_some());
            assert!(
                out.iter().any(Option::is_none),
                "nothing was skipped: {out:?}"
            );
            let spans: Vec<(f32, f32)> = out
                .iter()
                .zip(widths)
                .filter_map(|(c, w)| c.map(|c| (c - w / 2.0, c + w / 2.0)))
                .collect();
            for (i, a) in spans.iter().enumerate() {
                assert!(a.0 >= 0.0 && a.1 <= 120.0, "{a:?} leaves the track");
                for b in &spans[i + 1..] {
                    assert!(a.1 + 6.0 <= b.0 || b.1 + 6.0 <= a.0, "{a:?} overlaps {b:?}");
                }
            }
            // Wide enough: every label shows, centred on its stop.
            let xs = [0.0, 100.0, 200.0];
            let out = place_tier_labels(&xs, &[10.0; 3], &[], 0.0, 200.0, 6.0);
            assert_eq!(out, vec![Some(5.0), Some(100.0), Some(195.0)]);
            let mut h = harness(&[1, 10, 25, 100, 250, 500, 1000], 25);
            h.run_steps(3);
            crate::testing::capture(
                &mut h,
                "forms/tick_labels_never_overlap_and_priority_labels_always_show",
            );
        });
    }

    struct St {
        stops: Vec<TierStop>,
        current: u64,
        commits: Vec<usize>,
        previews: Vec<Option<usize>>,
        /// Escapes the host took — it closes on an unmodified Escape when
        /// nothing is focused, as the BOM's side sheet does.
        host_escapes: usize,
    }

    fn harness(values: &[u64], current: u64) -> Harness<'static, St> {
        let mut first = true;
        crate::testing::case_builder()
            .with_size(vec2(520.0, 160.0))
            .build_ui_state(
                move |ui: &mut Ui, st: &mut St| {
                    let t = crate::testing::test_tokens();
                    if first {
                        crate::theme::apply(ui.ctx(), &t);
                        first = false;
                    }
                    if ui.memory(|m| m.focused().is_none())
                        && ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape))
                    {
                        st.host_escapes += 1;
                    }
                    let detail = format!("now {}", st.current);
                    let r = tier_slider(
                        ui,
                        &t,
                        "test_tiers",
                        "Boards",
                        &st.stops,
                        st.current,
                        &detail,
                        st.stops.iter().rposition(|s| s.value <= st.current),
                    );
                    st.previews.push(r.preview);
                    if let Some(i) = r.committed {
                        st.commits.push(i);
                        // As a caller would: the commit becomes `current`.
                        st.current = st.stops[i].value;
                    }
                },
                St {
                    stops: stops(values),
                    current,
                    commits: Vec::new(),
                    previews: Vec::new(),
                    host_escapes: 0,
                },
            )
    }

    /// Screen x of stop `i`, mirroring the slider's own layout: the track
    /// is the widget's width inset by the thumb radius + 2 px each side.
    fn stop_x(h: &Harness<'_, St>, i: usize) -> f32 {
        let rect = h.get_by_label("Boards").rect();
        let st = h.state();
        let (lo, hi) = (st.stops[0].value, st.stops.last().unwrap().value);
        let inset = crate::testing::test_tokens().slider_thumb_radius + 2.0;
        egui::lerp(
            (rect.left() + inset)..=(rect.right() - inset),
            tier_fraction(lo, hi, st.stops[i].value),
        )
    }

    /// The slider's accessible numeric value — the value on show.
    fn slider_value(h: &Harness<'_, St>) -> Option<f64> {
        h.get_by_label("Boards").accesskit_node().numeric_value()
    }

    fn track_y(h: &Harness<'_, St>) -> f32 {
        let rect = h.get_by_label("Boards").rect();
        rect.top() + crate::testing::test_tokens().slider_thumb_radius + 2.0
    }

    #[test]
    fn a_drag_previews_each_stop_but_commits_once_on_release() {
        crate::testing::both(|| {
            let mut h = harness(&[1, 10, 25, 100, 250, 500, 1000], 10);
            h.run_steps(2);
            crate::testing::capture(
                &mut h,
                "forms/a_drag_previews_each_stop_but_commits_once_on_release-1-rest",
            );
            let y = track_y(&h);
            let start = pos2(stop_x(&h, 1), y);
            h.hover_at(start);
            h.run_steps(1);
            crate::testing::capture(
                &mut h,
                "forms/a_drag_previews_each_stop_but_commits_once_on_release-2-hover",
            );
            h.drag_at(start);
            h.run_steps(2);
            crate::testing::capture(
                &mut h,
                "forms/a_drag_previews_each_stop_but_commits_once_on_release-3-drag",
            );
            // Sweep right across several stops, a few frames each.
            for i in 2..=5 {
                let p = pos2(stop_x(&h, i) + 3.0, y);
                h.hover_at(p);
                h.run_steps(3);
                assert_eq!(h.state().commits, Vec::<usize>::new(), "committed mid-drag");
                assert_eq!(
                    *h.state().previews.last().unwrap(),
                    Some(i),
                    "preview at {i}"
                );
            }
            h.drop_at(pos2(stop_x(&h, 5) + 3.0, y));
            h.run_steps(3);
            assert_eq!(h.state().commits, vec![5], "exactly one commit, on release");
            assert_eq!(h.state().current, 500);
            assert_eq!(*h.state().previews.last().unwrap(), None);
            crate::testing::capture(
                &mut h,
                "forms/a_drag_previews_each_stop_but_commits_once_on_release",
            );
        });
    }

    #[test]
    fn a_click_on_a_stop_commits_it_and_the_current_stop_commits_nothing() {
        crate::testing::both(|| {
            let mut h = harness(&[1, 10, 25, 100], 10);
            h.run_steps(2);
            crate::testing::capture(
                &mut h,
                "forms/a_click_on_a_stop_commits_it_and_the_current_stop_commits_nothing-1-rest",
            );
            let y = track_y(&h);
            let click = |h: &mut Harness<'_, St>, x: f32| {
                h.hover_at(pos2(x, y));
                h.event(egui::Event::PointerButton {
                    pos: pos2(x, y),
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: egui::Modifiers::NONE,
                });
                h.event(egui::Event::PointerButton {
                    pos: pos2(x, y),
                    button: egui::PointerButton::Primary,
                    pressed: false,
                    modifiers: egui::Modifiers::NONE,
                });
                h.run_steps(3);
            };
            let x = stop_x(&h, 3) - 4.0;
            click(&mut h, x);
            assert_eq!(h.state().commits, vec![3]);
            let x = stop_x(&h, 3);
            click(&mut h, x);
            assert_eq!(
                h.state().commits,
                vec![3],
                "re-clicking the current stop committed"
            );
            crate::testing::capture(
                &mut h,
                "forms/a_click_on_a_stop_commits_it_and_the_current_stop_commits_nothing",
            );
        });
    }

    /// Escape mid-drag cancels it: no commit on release. The slider holds
    /// focus from the press, so a host that closes on Escape when nothing
    /// is focused (the BOM inspector) leaves that Escape alone — egui ends
    /// the drag itself on Escape, and a slider that never saw the key used
    /// to commit on the resulting `drag_stopped`.
    #[test]
    fn escape_during_a_drag_cancels_it_and_stays_with_the_slider() {
        crate::testing::both(|| {
            let mut h = harness(&[1, 10, 25, 100], 1);
            h.run_steps(2);
            crate::testing::capture(
                &mut h,
                "forms/escape_during_a_drag_cancels_it_and_stays_with_the_slider-1-rest",
            );
            let y = track_y(&h);
            let start = pos2(stop_x(&h, 0), y);
            h.hover_at(start);
            h.drag_at(start);
            h.run_steps(2);
            crate::testing::capture(
                &mut h,
                "forms/escape_during_a_drag_cancels_it_and_stays_with_the_slider-2-drag",
            );
            h.hover_at(pos2(stop_x(&h, 3), y));
            h.run_steps(2);
            crate::testing::capture(
                &mut h,
                "forms/escape_during_a_drag_cancels_it_and_stays_with_the_slider-3-hover",
            );
            assert_eq!(*h.state().previews.last().unwrap(), Some(3));
            h.key_press(egui::Key::Escape);
            h.run_steps(2);
            crate::testing::capture(
                &mut h,
                "forms/escape_during_a_drag_cancels_it_and_stays_with_the_slider-4-escape",
            );
            assert_eq!(h.state().host_escapes, 0, "the host took the drag's Escape");
            h.drop_at(pos2(stop_x(&h, 3), y));
            h.run_steps(2);
            crate::testing::capture(
                &mut h,
                "forms/escape_during_a_drag_cancels_it_and_stays_with_the_slider-5-drop",
            );
            assert_eq!(h.state().commits, Vec::<usize>::new());
            assert_eq!(h.state().current, 1);
            // At rest, Escape is the host's again (one press blurs the slider
            // and reaches the host).
            h.key_press(egui::Key::Escape);
            h.run_steps(2);
            assert_eq!(h.state().host_escapes, 1);
            crate::testing::capture(
                &mut h,
                "forms/escape_during_a_drag_cancels_it_and_stays_with_the_slider",
            );
        });
    }

    #[test]
    fn arrow_keys_step_between_stops_and_commit_when_focused() {
        crate::testing::both(|| {
            // Boards typed as 37, between the 25 and 100 stops.
            let mut h = harness(&[1, 10, 25, 100, 1000], 37);
            h.run_steps(2);
            crate::testing::capture(
                &mut h,
                "forms/arrow_keys_step_between_stops_and_commit_when_focused-1-rest",
            );
            // Not focused: arrows do nothing.
            h.key_press(egui::Key::ArrowRight);
            h.run_steps(2);
            crate::testing::capture(
                &mut h,
                "forms/arrow_keys_step_between_stops_and_commit_when_focused-2-arrowright",
            );
            assert_eq!(h.state().commits, Vec::<usize>::new());

            h.get_by_label("Boards").focus();
            h.run_steps(2);
            crate::testing::capture(
                &mut h,
                "forms/arrow_keys_step_between_stops_and_commit_when_focused-3-focus",
            );
            assert!(
                h.get_by_label("Boards").is_focused(),
                "slider isn't focusable"
            );
            h.key_press(egui::Key::ArrowRight);
            h.run_steps(2);
            crate::testing::capture(
                &mut h,
                "forms/arrow_keys_step_between_stops_and_commit_when_focused-4-arrowright",
            );
            assert_eq!(h.state().commits, vec![3], "37 → up lands on 100");
            h.key_press(egui::Key::ArrowLeft);
            h.run_steps(2);
            crate::testing::capture(
                &mut h,
                "forms/arrow_keys_step_between_stops_and_commit_when_focused-5-arrowleft",
            );
            h.key_press(egui::Key::ArrowLeft);
            h.run_steps(2);
            crate::testing::capture(
                &mut h,
                "forms/arrow_keys_step_between_stops_and_commit_when_focused-6-arrowleft",
            );
            assert_eq!(h.state().commits, vec![3, 2, 1]);
            h.key_press(egui::Key::End);
            h.run_steps(2);
            crate::testing::capture(
                &mut h,
                "forms/arrow_keys_step_between_stops_and_commit_when_focused-7-end",
            );
            h.key_press(egui::Key::ArrowRight);
            h.run_steps(2);
            assert_eq!(
                h.state().commits,
                vec![3, 2, 1, 4],
                "stepping past the end moved"
            );
            assert!(
                h.get_by_label("Boards").is_focused(),
                "arrows moved focus away"
            );
            // The accessible value tracks the committed stop.
            assert_eq!(slider_value(&h), Some(1000.0));
            crate::testing::capture(
                &mut h,
                "forms/arrow_keys_step_between_stops_and_commit_when_focused",
            );
        });
    }

    #[test]
    fn hovering_previews_the_nearest_stop_without_committing() {
        crate::testing::both(|| {
            let mut h = harness(&[1, 10, 100], 1);
            h.run_steps(2);
            crate::testing::capture(
                &mut h,
                "forms/hovering_previews_the_nearest_stop_without_committing-1-rest",
            );
            let y = track_y(&h);
            h.hover_at(pos2(stop_x(&h, 2) - 2.0, y));
            h.run_steps(2);
            crate::testing::capture(
                &mut h,
                "forms/hovering_previews_the_nearest_stop_without_committing-2-hover",
            );
            assert_eq!(*h.state().previews.last().unwrap(), Some(2));
            assert_eq!(h.state().commits, Vec::<usize>::new());
            assert_eq!(slider_value(&h), Some(100.0));
            h.remove_cursor();
            h.run_steps(2);
            assert_eq!(*h.state().previews.last().unwrap(), None);
            assert_eq!(slider_value(&h), Some(1.0));
            crate::testing::capture(
                &mut h,
                "forms/hovering_previews_the_nearest_stop_without_committing",
            );
        });
    }

    #[test]
    fn a_single_stop_or_none_renders_without_panicking() {
        crate::testing::both(|| {
            let mut h = harness(&[25], 4);
            h.run_steps(2);
            let y = track_y(&h);
            let x = stop_x(&h, 0);
            h.hover_at(pos2(x, y));
            h.drag_at(pos2(x, y));
            h.drop_at(pos2(x, y));
            h.run_steps(2);
            assert_eq!(h.state().commits, vec![0]);

            crate::testing::capture(
                &mut h,
                "forms/a_single_stop_or_none_renders_without_panicking-1",
            );
            let mut h = harness(&[], 4);
            h.run_steps(2);
            h.key_press(egui::Key::ArrowRight);
            h.run_steps(2);
            assert_eq!(h.state().commits, Vec::<usize>::new());
            crate::testing::capture(
                &mut h,
                "forms/a_single_stop_or_none_renders_without_panicking-2",
            );
        });
    }
}
