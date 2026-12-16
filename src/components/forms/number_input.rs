use crate::lerp_color;
use crate::tokens::Tokens;
use egui::{vec2, Align, Color32, Layout, Response, Sense, Stroke, Ui, UiBuilder};
use std::hash::Hash;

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
    /// 34 px tall, the height of [`search_field`](crate::components::search_field) / [`text_input`](crate::components::text_input) and a
    /// toolbar's 34 px buttons, so it lines up in a [`toolbar`](crate::components::toolbar) row.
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
/// (the configurable Studio debounce window) of no new keystrokes it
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
        NumberInputStyle::Inline => t.sizes.control_compact,
        NumberInputStyle::Field => t.sizes.control_md,
    };
    let (rect, frame_resp) =
        ui.allocate_exact_size(crate::focus::target(t, vec2(width, height)), Sense::hover());
    let focused = ui.memory(|m| m.has_focus(id));
    let hv = crate::motion::hover(ui, id.with("hover"), frame_resp.hovered() || focused);

    let mut buf: String = if focused {
        ui.data(|d| d.get_temp::<String>(buf_id))
            .unwrap_or_else(|| value.to_string())
    } else {
        value.to_string()
    };

    let (fill, border) = match style {
        NumberInputStyle::Inline => (
            lerp_color(Color32::TRANSPARENT, t.colors.popover, hv),
            lerp_color(Color32::TRANSPARENT, t.colors.border_strong, hv),
        ),
        NumberInputStyle::Field => (
            t.colors.card,
            lerp_color(t.colors.border, t.colors.border_strong, hv),
        ),
    };
    if fill.a() > 0 {
        ui.painter().rect_filled(rect, t.radius.rounding_sm(), fill);
    }
    let border = if focused { t.colors.primary } else { border };
    ui.painter().rect_stroke(
        rect.shrink(t.sizes.stroke * 0.5),
        t.radius.rounding_sm(),
        Stroke::new(t.sizes.stroke, border),
        egui::StrokeKind::Outside,
    );
    let edit_rect = rect.shrink2(vec2(t.spacing.s2, 0.0));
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
    crate::focus::ring_at(ui, &response, rect);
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
        #[cfg(feature = "studio")]
        let debounce = t.studio.number_input_debounce.as_secs_f64();
        #[cfg(not(feature = "studio"))]
        let debounce = crate::tokens::DEFAULT_NUMBER_DEBOUNCE.as_secs_f64();
        if elapsed >= debounce && buf != already_committed {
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
                    (debounce - elapsed).max(0.0),
                ));
        }
    }
    NumberInputResponse {
        response,
        committed,
    }
}
