use crate::tokens::Tokens;
use crate::{icons, lerp_color};
use egui::{vec2, Align, Layout, Response, Sense, Stroke, TextStyle, Ui, UiBuilder, Vec2};

/// State for [`chat_composer`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
#[must_use]
pub struct ChatComposerState {
    /// The current draft text.
    pub text: String,
    /// `true` while the assistant is streaming — flips the send glyph to a
    /// Stop affordance and disables submit on Enter.
    pub streaming: bool,
    /// Sending is held (out of credits): the draft stays editable, but Enter
    /// and the Send button do nothing and Send is drawn disabled. A gate
    /// above the composer says why.
    pub held: bool,
}

/// Composer actions emitted in a single frame.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub enum ComposerAction {
    /// User submitted the draft. The state's `text` has already been cleared.
    Submit(String),
    /// User pressed the Stop affordance while streaming.
    Stop,
}

/// Resting editor height (~2 body lines). Grows with content up to
/// [`CHAT_COMPOSER_EDITOR_MAX_H`], then scrolls inside.
pub const CHAT_COMPOSER_EDITOR_MIN_H: f32 =
    crate::studio::tokens::metrics::CHAT_COMPOSER_EDITOR_MIN_H;

/// Cap before internal scroll (~8 body lines).
pub const CHAT_COMPOSER_EDITOR_MAX_H: f32 =
    crate::studio::tokens::metrics::CHAT_COMPOSER_EDITOR_MAX_H;

/// Card chrome around the editor: 1px stroke ×2 + `space_3` vertical margin ×2.
pub const CHAT_COMPOSER_CHROME_H: f32 = crate::studio::tokens::metrics::CHAT_COMPOSER_CHROME_H;

/// Outer card height for a given editor height (stroke + vertical margins).
pub fn chat_composer_card_height(editor_h: f32) -> f32 {
    CHAT_COMPOSER_CHROME_H + editor_h
}

/// Measure how tall the editor should be for `text` at `wrap_width`, clamped
/// to the grow-then-scroll band. Hosts that reserve a bottom panel call this
/// before painting the composer.
pub fn chat_composer_editor_height(ui: &Ui, text: &str, wrap_width: f32) -> f32 {
    let font = TextStyle::Body.resolve(ui.style());
    let line = ui.fonts_mut(|f| f.row_height(&font)).max(1.0);
    if text.is_empty() {
        return CHAT_COMPOSER_EDITOR_MIN_H;
    }
    let galley = ui.fonts_mut(|fonts| {
        fonts.layout(
            text.to_owned(),
            font,
            crate::tokens::TEXTURE_TINT,
            wrap_width.max(1.0),
        )
    });
    (galley.size().y + line * 0.25).clamp(CHAT_COMPOSER_EDITOR_MIN_H, CHAT_COMPOSER_EDITOR_MAX_H)
}

/// Multi-line chat composer with a Send / Stop affordance.
///
/// Enter submits; Shift+Enter inserts a newline. Submitting clears the text
/// buffer and returns the submitted string in `ComposerAction::Submit`. While
/// `state.streaming` is `true`, the trailing button paints as a Stop glyph
/// and Enter no longer submits — clicking emits `ComposerAction::Stop`.
///
/// Height **grows with the draft** from ~2 lines to ~8, then **scrolls
/// inside** the field. The widget allocates exactly that height so a parent
/// bottom panel can reserve matching room.
pub fn chat_composer(
    ui: &mut Ui,
    t: &Tokens,
    state: &mut ChatComposerState,
    hint: &str,
) -> Option<ComposerAction> {
    let mut action = None;

    egui::Frame::new()
        .fill(t.colors.card)
        .stroke(Stroke::new(t.sizes.stroke, t.colors.border))
        .corner_radius(t.radius.rounding_lg())
        .inner_margin(egui::Margin::symmetric(
            (t.spacing.s4) as i8,
            (t.spacing.s3) as i8,
        ))
        .show(ui, |ui| {
            let send_side = t.sizes.row_height;
            let composer_w = (ui.available_width() - send_side - t.spacing.s3).max(0.0);
            let editor_height = chat_composer_editor_height(ui, &state.text, composer_w);
            // Bound the horizontal layout itself. An unconstrained bottom-aligned
            // row would consume all remaining panel height before placing the editor.
            ui.allocate_ui_with_layout(
                vec2(ui.available_width(), editor_height),
                crate::theme::horizontal(ui.ctx(), Align::Max),
                |ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    let edit_id = ui.scope_id().with("chat_composer_edit");
                    // Held: a plain Enter does nothing at all, so it neither sends
                    // nor piles blank lines into the kept draft.
                    // Shift+Enter still adds a line: `consume_key` ignores Shift
                    // when matching, so check it first.
                    if state.held
                        && !crate::keyboard::composing(ui.ctx())
                        && ui.memory(|m| m.has_focus(edit_id))
                    {
                        ui.input_mut(|i| {
                            if !i.modifiers.shift {
                                i.consume_key(egui::Modifiers::NONE, egui::Key::Enter);
                            }
                        });
                    }
                    let (edit_rect, _) =
                        ui.allocate_exact_size(vec2(composer_w, editor_height), Sense::hover());
                    let mut edit_ui = ui.new_child(
                        UiBuilder::new()
                            .max_rect(edit_rect)
                            .layout(Layout::top_down(Align::Min)),
                    );
                    edit_ui.set_clip_rect(edit_rect.intersect(ui.clip_rect()));
                    let edit = crate::keyboard::guard_enter(
                        ui.ctx(),
                        egui::TextEdit::multiline(&mut state.text),
                    )
                    .id(edit_id)
                    .frame(egui::Frame::NONE)
                    // The scroll viewport already owns the draft height. Kicking
                    // off with TextEdit's four-row minimum scrolls a short
                    // draft and its IME candidate out of this viewport.
                    .desired_rows(1)
                    .min_size(edit_rect.size())
                    .desired_width(composer_w)
                    .hint_text(egui::RichText::new(hint).color(t.colors.muted_foreground));
                    let resp = egui::ScrollArea::vertical()
                        .id_salt(edit_id.with("scroll"))
                        .max_height(editor_height)
                        .min_scrolled_height(editor_height)
                        .auto_shrink([false, false])
                        .stick_to_bottom(true)
                        .show(&mut edit_ui, |ui| ui.add(edit))
                        .inner;

                    crate::focus::ring_at(ui, &resp, edit_rect);
                    crate::a11y::node(&resp, |n| {
                        n.set_label(if hint.is_empty() { "Message" } else { hint })
                    });
                    // Enter to submit (Shift+Enter falls through to TextEdit and
                    // inserts a newline). Only when not streaming.
                    let pressed_enter =
                        ui.input(|i| i.key_pressed(egui::Key::Enter) && !i.modifiers.shift);
                    if resp.has_focus()
                        && pressed_enter
                        && !crate::keyboard::composing(ui.ctx())
                        && !state.streaming
                        && !state.held
                        && !state.text.trim().is_empty()
                    {
                        let submitted = std::mem::take(&mut state.text);
                        action = Some(ComposerAction::Submit(submitted.trim().to_string()));
                    }

                    ui.add_space(t.spacing.s3);
                    // Send / Stop button.
                    let (glyph, enabled) = if state.streaming {
                        (icons::ph::STOP, true)
                    } else {
                        (
                            icons::ph::PAPER_PLANE_RIGHT,
                            !state.held && !state.text.trim().is_empty(),
                        )
                    };
                    if send_button(ui, t, glyph, send_side, enabled).clicked() {
                        if state.streaming {
                            action = Some(ComposerAction::Stop);
                        } else if enabled {
                            let submitted = std::mem::take(&mut state.text);
                            action = Some(ComposerAction::Submit(submitted.trim().to_string()));
                        }
                    }
                },
            );
        });

    action
}

fn send_button(ui: &mut Ui, t: &Tokens, glyph: &str, side: f32, enabled: bool) -> Response {
    let (rect, response) =
        ui.allocate_exact_size(crate::focus::target(t, Vec2::splat(side)), Sense::click());
    crate::focus::ring(ui, &response);
    let name = if glyph == icons::ph::STOP {
        "Stop"
    } else {
        "Send"
    };
    response.widget_info(|| crate::a11y::labelled(egui::Role::Button, enabled, name));
    let hv = if enabled {
        crate::motion::hover(ui, response.id, response.hovered())
    } else {
        0.0
    };
    let fill = if enabled {
        lerp_color(t.colors.primary, t.colors.primary.gamma_multiply(1.15), hv)
    } else {
        t.colors.card_hover
    };
    let ink = if enabled {
        t.colors.primary_foreground
    } else {
        t.colors.disabled_foreground
    };
    ui.painter().circle_filled(rect.center(), side * 0.5, fill);
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        glyph,
        icons::font(t.sizes.icon_md),
        ink,
    );
    response
}
