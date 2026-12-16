use crate::components::*;
use crate::tokens::Tokens;
use crate::{icons, lerp_color};
use egui::{
    pos2, vec2, Align, Color32, Layout, Response, RichText, Sense, Stroke, TextStyle, Ui,
    UiBuilder, Vec2,
};
use std::hash::Hash;

// ---------------------------------------------------------------------------
// chat surface — avatar, bubble, composer
// ---------------------------------------------------------------------------

/// The party a [`chat_bubble`] or [`chat_avatar`] belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum BubbleKind {
    Assistant,
    /// Structured assistant content that needs a contained surface, such as
    /// an engineering plan or an approval gate.
    AssistantPanel,
    User,
}

/// Avatar disc shown next to a [`chat_bubble`]. The assistant variant paints
/// a sparkle glyph; the user variant paints a person glyph.
pub fn chat_avatar(ui: &mut Ui, t: &Tokens, kind: BubbleKind, _initials: &str) -> Response {
    let side = t.control_compact;
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(side), Sense::hover());
    crate::a11y::describe(
        &response,
        egui::Role::Image,
        if kind == BubbleKind::User {
            "You"
        } else {
            "Assistant"
        },
    );
    let (fill, ink, glyph_size) = match kind {
        BubbleKind::Assistant | BubbleKind::AssistantPanel => {
            (t.chat_avatar_bg, t.accent, t.space_3_5)
        }
        BubbleKind::User => (t.chat_avatar_bg_user, t.text, t.space_3),
    };
    ui.painter().circle_filled(rect.center(), side * 0.5, fill);
    match kind {
        BubbleKind::Assistant | BubbleKind::AssistantPanel => {
            ui.painter().text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                icons::ph::SPARKLE,
                icons::font(glyph_size),
                ink,
            );
        }
        BubbleKind::User => {
            ui.painter().text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                icons::ph::USER,
                icons::font(glyph_size),
                ink,
            );
        }
    }
    response
}

/// A single chat message bubble.
///
/// The bubble is left-aligned with the assistant avatar for `Assistant`, and
/// right-aligned (avatar on the right) for `User`. `body` runs inside the
/// bubble's content rect — it can render plain text, markdown later, or
/// stacked widgets (tool-call cards, mutation cards). The bubble grows to
/// fit; the caller controls the column width via the surrounding `Ui`.
///
/// `initials` is retained for API compatibility; user bubbles render the
/// shared person glyph so identity remains recognizable at small sizes.
pub fn chat_bubble(
    ui: &mut Ui,
    t: &Tokens,
    kind: BubbleKind,
    initials: &str,
    body: impl FnOnce(&mut Ui),
) {
    let layout = match kind {
        BubbleKind::Assistant | BubbleKind::AssistantPanel => Layout::left_to_right(Align::Min),
        BubbleKind::User => Layout::right_to_left(Align::Min),
    };
    ui.with_layout(layout, |ui| {
        chat_avatar(ui, t, kind, initials);
        ui.add_space(t.space_3);
        let fill = match kind {
            BubbleKind::Assistant => Color32::TRANSPARENT,
            BubbleKind::AssistantPanel => t.chat_bubble_bg,
            BubbleKind::User => t.chat_bubble_bg_user,
        };
        let stroke = if kind == BubbleKind::AssistantPanel {
            Stroke::new(t.stroke, t.border)
        } else {
            Stroke::NONE
        };
        let margin = match kind {
            BubbleKind::Assistant => egui::Margin::ZERO,
            BubbleKind::AssistantPanel => {
                egui::Margin::symmetric((t.space_4) as i8, (t.space_4) as i8)
            }
            BubbleKind::User => egui::Margin::symmetric((t.space_4) as i8, (t.space_3) as i8),
        };
        let max_bubble_width = if kind == BubbleKind::User {
            (ui.available_width() * 0.72).min(t.content_width)
        } else {
            ui.available_width()
        };
        ui.scope(|ui| {
            ui.set_max_width(max_bubble_width);
            egui::Frame::new()
                .fill(fill)
                .stroke(stroke)
                .corner_radius(if kind == BubbleKind::User {
                    egui::CornerRadius::same((t.radius_lg) as u8)
                } else {
                    t.rounding_md()
                })
                .inner_margin(margin)
                .show(ui, |ui| {
                    // The outer user row is right-to-left only to anchor the
                    // bubble. Message content itself retains normal
                    // left-to-right reading order and left alignment.
                    ui.with_layout(Layout::top_down(Align::Min), body);
                });
        });
    });
}

/// A right-anchored user message that hugs short text and wraps long text.
///
/// Unlike the generic [`chat_bubble`] composition surface, this primitive
/// owns text measurement so a short prompt does not expand to the desktop
/// width. It grows with its content until the smaller of 72% of the host row
/// or 880 px, then wraps. The user avatar stays on the trailing edge.
pub fn chat_user_message(ui: &mut Ui, t: &Tokens, text: &str) {
    ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
        chat_avatar(ui, t, BubbleKind::User, "");
        ui.add_space(t.space_3);

        let horizontal_margin = t.space_4;
        let max_outer_width = (ui.available_width() * 0.72).min(t.content_width);
        let max_text_width = (max_outer_width - horizontal_margin * 2.0).max(1.0);
        let font_id = TextStyle::Body.resolve(ui.style());
        let galley =
            ui.fonts_mut(|fonts| fonts.layout(text.to_owned(), font_id, t.text, max_text_width));

        egui::Frame::new()
            .fill(t.chat_bubble_bg_user)
            .corner_radius(egui::CornerRadius::same((t.radius_lg) as u8))
            .inner_margin(egui::Margin::symmetric(
                horizontal_margin as i8,
                t.space_3 as i8,
            ))
            .show(ui, |ui| {
                ui.add(egui::Label::new(galley).selectable(true));
            });
    });
}

/// Quiet, readable transcript metadata for tool activity and system events.
/// Unlike a chat bubble this is deliberately low-chrome, but it keeps the
/// same avatar gutter so the transcript reads as one aligned conversation.
/// Named for accessibility / kittest so screen readers hear the real brief
/// (including collapsed “{brief} · N steps” and empty-end system notes).
pub fn chat_event(ui: &mut Ui, t: &Tokens, glyph: &str, text: &str) {
    ui.horizontal(|ui| {
        ui.add_space(t.space_7);
        let (r, _) = ui.allocate_exact_size(Vec2::splat(t.typography.label), Sense::hover());
        ui.painter().text(
            r.center(),
            egui::Align2::CENTER_CENTER,
            glyph,
            icons::font(t.typography.label),
            t.text_3,
        );
        ui.add_space(t.space_1);
        let response = ui.add(
            egui::Label::new(RichText::new(text).size(t.typography.label).color(t.text_2))
                .wrap()
                .selectable(false),
        );
        response.widget_info(|| crate::a11y::labeled(egui::Role::Label, true, text));
    });
}

/// In-flight tool progress — same gutter as [`chat_event`], but an accent
/// spinner replaces the static glyph so a long catalog search cannot look
/// identical to finished history. `elapsed` (`47s`, `1m 12s`) trails in the
/// quieter `text_3` ink: the label says what, the clock proves it is alive.
///
/// Requests a short repaint so the spinner and the clock keep moving even
/// when the host receives no new events.
pub fn chat_live_event(ui: &mut Ui, t: &Tokens, text: &str, elapsed: Option<&str>) {
    ui.horizontal(|ui| {
        ui.add_space(t.space_7);
        // Same 13 px box as chat_event's glyph so live and finished rows
        // share one text column.
        spinner(ui, t, t.typography.label);
        ui.add_space(t.space_1);
        let font = egui::FontId::proportional(t.typography.label);
        let mut job = egui::text::LayoutJob::default();
        job.append(
            text,
            0.0,
            egui::TextFormat {
                font_id: font.clone(),
                color: t.text_2,
                ..Default::default()
            },
        );
        if let Some(elapsed) = elapsed.filter(|e| !e.trim().is_empty()) {
            job.append(
                &format!(" · {elapsed}"),
                0.0,
                egui::TextFormat {
                    font_id: font,
                    color: t.text_3,
                    ..Default::default()
                },
            );
        }
        let label = job.text.clone();
        let r = ui.add(egui::Label::new(job).wrap().selectable(false));
        crate::a11y::describe(&r, egui::Role::Status, &label);
        crate::a11y::busy(&r);
    });
}

/// Assistant activity bubble for slow background work.
///
/// This is the "premium but quiet" loading state for chat: normal assistant
/// bubble chrome, a compact status row, three breathing dots, and product-
/// facing detail copy. It deliberately avoids backend/provider wording; the
/// host supplies the `label` and `detail` copy.
///
/// `id_source` scopes child ids so multiple activity bubbles can coexist
/// without reflow making their animation state fight.
pub fn chat_activity(
    ui: &mut Ui,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    label: &str,
    detail: &str,
) {
    ui.push_id(id_source, |ui| {
        chat_bubble(ui, t, BubbleKind::AssistantPanel, "", |ui| {
            let available = ui.available_width().max(0.0);
            let content_width = if available < 240.0 {
                available
            } else {
                available.min(t.panel_width)
            };
            let time = crate::motion::time(ui);
            ui.allocate_ui_with_layout(
                vec2(content_width, 0.0),
                Layout::top_down(Align::Min).with_cross_justify(true),
                |ui| {
                    ui.horizontal(|ui| {
                        badge(ui, t, label);
                        ui.add_space(t.space_1);
                        activity_dots(ui, t, time);
                    });

                    if !detail.trim().is_empty() {
                        ui.add_space(t.space_2);
                        ui.add(
                            egui::Label::new(RichText::new(detail).italics().color(t.text_2))
                                .wrap(),
                        );
                    }
                },
            );
        });
    });
}

fn activity_dots(ui: &mut Ui, t: &Tokens, time: f32) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(t.control_md, t.space_3_5), Sense::hover());
    let painter = ui.painter();
    for i in 0..3 {
        let x = rect.left() + (t.space_2 - t.stroke) + i as f32 * t.space_2_5;
        let wave = ((time * 2.8 + i as f32 * 0.72).sin() * 0.5 + 0.5).clamp(0.0, 1.0);
        let radius = t.space_half + wave * 1.2;
        let ink = lerp_color(t.text_3, t.accent, 0.35 + wave * 0.55);
        painter.circle_filled(pos2(x, rect.center().y), radius, ink.gamma_multiply(0.75));
    }
    response
}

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
pub const CHAT_COMPOSER_EDITOR_MIN_H: f32 = 44.0;
/// Cap before internal scroll (~8 body lines).
pub const CHAT_COMPOSER_EDITOR_MAX_H: f32 = 160.0;
/// Card chrome around the editor: 1px stroke ×2 + `space_3` vertical margin ×2.
pub const CHAT_COMPOSER_CHROME_H: f32 = 26.0;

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
        fonts.layout(text.to_owned(), font, Color32::WHITE, wrap_width.max(1.0))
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
        .fill(t.card)
        .stroke(Stroke::new(t.stroke, t.border))
        .corner_radius(t.rounding_lg())
        .inner_margin(egui::Margin::symmetric(
            (t.space_4) as i8,
            (t.space_3) as i8,
        ))
        .show(ui, |ui| {
            let send_side = t.row_height;
            let composer_w = (ui.available_width() - send_side - t.space_3).max(0.0);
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
                    .hint_text(egui::RichText::new(hint).color(t.text_3));
                    let resp = egui::ScrollArea::vertical()
                        .id_salt(edit_id.with("scroll"))
                        .max_height(editor_height)
                        .min_scrolled_height(editor_height)
                        .auto_shrink([false, false])
                        .stick_to_bottom(true)
                        .show(&mut edit_ui, |ui| ui.add(edit))
                        .inner;

                    crate::focus::ring_at(ui, t, &resp, edit_rect);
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

                    ui.add_space(t.space_3);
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

#[cfg(all(test, feature = "testing"))]
mod chat_composer_tests {
    use super::*;

    #[test]
    fn empty_composer_rests_at_min_editor_height() {
        crate::testing::both(|| {
            let ctx = egui::Context::default();
            let mut h = 0.0;
            let _ = crate::testing::measure(&ctx, Default::default(), |ui| {
                h = chat_composer_editor_height(ui, "", 480.0);
            });
            assert_eq!(h, CHAT_COMPOSER_EDITOR_MIN_H);
            crate::testing::picture(
                "studio/empty_composer_rests_at_min_editor_height",
                [540.0, 290.0],
                |ui, t| {
                    let mut state = ChatComposerState {
                        text: String::new(),
                        ..Default::default()
                    };
                    chat_composer(ui, t, &mut state, "Ask a question");
                },
            );
        });
    }

    #[test]
    fn long_paste_grows_then_caps_instead_of_unbounded() {
        crate::testing::both(|| {
            let ctx = egui::Context::default();
            let paste = (0..40)
                .map(|n| {
                    format!("Requirement line {n}: 3.3 V LDO SOT-23-5 AP2112-class with 0603 LED")
                })
                .collect::<Vec<_>>()
                .join("\n");
            let mut editor_h = 0.0;
            let mut card_h = 0.0;
            let _ = crate::testing::measure(&ctx, Default::default(), |ui| {
                editor_h = chat_composer_editor_height(ui, &paste, 480.0);
                card_h = chat_composer_card_height(editor_h);
            });
            assert!(editor_h <= CHAT_COMPOSER_EDITOR_MAX_H + 0.5);
            assert!(editor_h >= CHAT_COMPOSER_EDITOR_MIN_H);
            assert!(card_h <= chat_composer_card_height(CHAT_COMPOSER_EDITOR_MAX_H) + 0.5);
            crate::testing::picture(
                "studio/long_paste_grows_then_caps_instead_of_unbounded",
                [540.0, 290.0],
                |ui, t| {
                    let mut state = ChatComposerState {
                        text: paste.clone(),
                        ..Default::default()
                    };
                    chat_composer(ui, t, &mut state, "Ask a question");
                },
            );
        });
    }

    #[test]
    fn host_panel_reserve_for_long_paste_stays_within_grow_band() {
        crate::testing::both(|| {
            let ctx = egui::Context::default();
            let paste = (0..50)
                .map(|n| format!("USB demo board line {n} with Schottky SOD-123 and 0603 LED"))
                .collect::<Vec<_>>()
                .join("\n");
            let mut reserved = 0.0;
            let _ = crate::testing::measure(&ctx, Default::default(), |ui| {
                let editor = chat_composer_editor_height(ui, &paste, 640.0);
                reserved = chat_composer_card_height(editor);
                let (rect, _) = ui.allocate_exact_size(vec2(640.0, reserved), Sense::hover());
                assert!(
                    rect.height() <= chat_composer_card_height(CHAT_COMPOSER_EDITOR_MAX_H) + 0.5
                );
            });
            assert!(reserved <= chat_composer_card_height(CHAT_COMPOSER_EDITOR_MAX_H) + 0.5);
            crate::testing::picture(
                "studio/host_panel_reserve_for_long_paste_stays_within_grow_band",
                [540.0, 290.0],
                |ui, t| {
                    let mut state = ChatComposerState {
                        text: paste.clone(),
                        ..Default::default()
                    };
                    chat_composer(ui, t, &mut state, "Ask a question");
                },
            );
        });
    }
}

fn send_button(ui: &mut Ui, t: &Tokens, glyph: &str, side: f32, enabled: bool) -> Response {
    let (rect, response) =
        ui.allocate_exact_size(crate::focus::target(t, Vec2::splat(side)), Sense::click());
    crate::focus::ring(ui, t, &response);
    let name = if glyph == icons::ph::STOP {
        "Stop"
    } else {
        "Send"
    };
    response.widget_info(|| crate::a11y::labeled(egui::Role::Button, enabled, name));
    let hv = if enabled {
        hover_t(ui, response.id, response.hovered())
    } else {
        0.0
    };
    let fill = if enabled {
        lerp_color(t.accent, t.accent.gamma_multiply(1.15), hv)
    } else {
        t.card_hover
    };
    let ink = if enabled {
        t.accent_ink
    } else {
        t.text_disabled
    };
    ui.painter().circle_filled(rect.center(), side * 0.5, fill);
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        glyph,
        icons::font(t.icon_md),
        ink,
    );
    response
}

// ---------------------------------------------------------------------------
// floating_help_button
// ---------------------------------------------------------------------------

/// The bottom-right circular `?` affordance that opens a help overlay.
///
/// Render this in an [`egui::Area`] anchored to the bottom-right of the
/// surface — the primitive itself just paints the button.
pub fn floating_help_button(ui: &mut Ui, t: &Tokens) -> Response {
    let side = t.space_6;
    let (rect, response) =
        ui.allocate_exact_size(crate::focus::target(t, Vec2::splat(side)), Sense::click());
    crate::focus::ring(ui, t, &response);
    crate::a11y::describe(&response, egui::Role::Button, "Help");
    let hv = hover_t(ui, response.id, response.hovered());
    let fill = lerp_color(t.card, t.card_hover, hv);
    let border = lerp_color(t.border, t.border_strong, hv);
    ui.painter().circle_filled(rect.center(), side * 0.5, fill);
    ui.painter().circle_stroke(
        rect.center(),
        side * 0.5 - 0.5,
        Stroke::new(t.stroke, border),
    );
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        "?",
        TextStyle::Body.resolve(ui.style()),
        t.text_2,
    );
    response
}

// ---------------------------------------------------------------------------
// ai_helper_rail
// ---------------------------------------------------------------------------

/// Visibility / size state of the [`ai_helper_rail`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum AiHelperRailState {
    /// Not rendered at all.
    Hidden,
    /// Thin (~44 px) icon-only rail with a single sparkle button to expand.
    CollapsedGlyph,
    /// Full ~280 px rail with suggestions and a quick composer.
    Expanded,
}

/// Action emitted by the [`ai_helper_rail`] in a single frame.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub enum AiHelperRailAction {
    /// The user clicked a suggestion chip; index into the slice passed in.
    SuggestionClicked(usize),
    /// The rail's quick composer submitted.
    Submit(String),
    /// The rail's quick composer Stop button pressed.
    Stop,
    /// The user hit the `×` to fully hide the rail.
    Close,
    /// The user hit the collapse button → caller should set state to
    /// `CollapsedGlyph`.
    Collapse,
    /// The user clicked the collapsed glyph → caller should set state to
    /// `Expanded`.
    Expand,
}

/// AI Helper rail — a slim right-side surface present on every studio tab.
///
/// Three visual states:
///
/// - [`AiHelperRailState::Hidden`] — the primitive returns immediately
///   without drawing.
/// - [`AiHelperRailState::CollapsedGlyph`] — paints a single ~44 px column
///   with a sparkle icon button; clicking emits `Expand`.
/// - [`AiHelperRailState::Expanded`] — paints the full rail: header with
///   close + collapse, a stack of suggestion chips, and a quick composer.
///
/// The caller is expected to host this in an [`egui::Panel::right`] (or
/// equivalent) and adjust the panel's `exact_size` to match the current
/// state.
pub fn ai_helper_rail(
    ui: &mut Ui,
    t: &Tokens,
    state: AiHelperRailState,
    suggestions: &[&str],
    composer: &mut ChatComposerState,
) -> Option<AiHelperRailAction> {
    match state {
        AiHelperRailState::Hidden => None,
        AiHelperRailState::CollapsedGlyph => collapsed_glyph_rail(ui, t),
        AiHelperRailState::Expanded => expanded_rail(ui, t, suggestions, composer),
    }
}

fn collapsed_glyph_rail(ui: &mut Ui, t: &Tokens) -> Option<AiHelperRailAction> {
    let mut out = None;
    egui::Frame::new()
        .fill(t.bg_chrome)
        .inner_margin(egui::Margin::symmetric(
            (t.space_1_5) as i8,
            (t.space_3) as i8,
        ))
        .show(ui, |ui| {
            ui.vertical_centered(|ui| {
                if icon_button(ui, t, icons::ph::SPARKLE, t.space_6, t.accent).clicked() {
                    out = Some(AiHelperRailAction::Expand);
                }
            });
        });
    out
}

fn expanded_rail(
    ui: &mut Ui,
    t: &Tokens,
    suggestions: &[&str],
    composer: &mut ChatComposerState,
) -> Option<AiHelperRailAction> {
    let mut out = None;
    egui::Frame::new()
        .fill(t.bg_chrome)
        .stroke(Stroke::new(t.stroke, t.border_soft))
        .inner_margin(egui::Margin::same((t.space_3) as i8))
        .show(ui, |ui| {
            // Header — title + collapse + close.
            ui.horizontal(|ui| {
                ui.label(icons::icon_text(
                    icons::ph::SPARKLE,
                    t.typography.body,
                    "AI Helper",
                    t.typography.label,
                    t.text,
                ));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if icon_button(ui, t, icons::ph::X, t.space_5, t.text_2).clicked() {
                        out = Some(AiHelperRailAction::Close);
                    }
                    if icon_button(ui, t, icons::ph::CARET_DOUBLE_RIGHT, t.space_5, t.text_2)
                        .clicked()
                    {
                        out = Some(AiHelperRailAction::Collapse);
                    }
                });
            });
            ui.add_space(t.space_2);
            ui.label(
                RichText::new("Ask Tokito to modify your design instead of hunting through panels")
                    .size(t.typography.small)
                    .color(t.text_3),
            );
            ui.add_space(t.space_3);

            // Suggestion chips — stacked vertically.
            for (i, s) in suggestions.iter().enumerate() {
                if rail_suggestion(ui, t, s).clicked() {
                    out = Some(AiHelperRailAction::SuggestionClicked(i));
                }
                ui.add_space(t.space_1);
            }

            // Composer at bottom — push to bottom of available space.
            ui.with_layout(
                Layout::bottom_up(Align::Min).with_cross_justify(true),
                |ui| {
                    if let Some(action) =
                        chat_composer(ui, t, composer, "Ask Tokito to change something…")
                    {
                        out = Some(match action {
                            ComposerAction::Submit(s) => AiHelperRailAction::Submit(s),
                            ComposerAction::Stop => AiHelperRailAction::Stop,
                        });
                    }
                },
            );
        });
    out
}

fn rail_suggestion(ui: &mut Ui, t: &Tokens, label: &str) -> Response {
    let h = t.control_lg - t.space_half;
    let (rect, response) = ui.allocate_exact_size(
        crate::focus::target(t, vec2(ui.available_width(), h)),
        Sense::click(),
    );
    crate::focus::ring(ui, t, &response);
    crate::a11y::describe(&response, egui::Role::Button, label);
    let hv = hover_t(ui, response.id, response.hovered());
    let fill = lerp_color(t.card, t.card_hover, hv);
    let border = lerp_color(t.border, t.border_strong, hv);
    ui.painter().rect_filled(rect, t.rounding_sm(), fill);
    ui.painter().rect_stroke(
        rect.shrink(t.stroke * 0.5),
        t.rounding_sm(),
        Stroke::new(t.stroke, border),
        egui::StrokeKind::Outside,
    );
    ui.painter().text(
        pos2(rect.left() + t.space_3, rect.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        TextStyle::Body.resolve(ui.style()),
        t.text,
    );
    response
}

// ---------------------------------------------------------------------------
// thread_row + conversation_sidebar
// ---------------------------------------------------------------------------

/// One row in the [`conversation_sidebar`] list.
///
/// Two-line layout: title (bold when `selected`) + relative time on top,
/// muted preview snippet underneath. Set `workshop = true` to paint a globe
/// glyph beside the title for the cross-design Workshop thread.
pub fn thread_row(
    ui: &mut Ui,
    t: &Tokens,
    title: &str,
    preview: &str,
    time: &str,
    selected: bool,
    workshop: bool,
) -> Response {
    let h = t.row_height_lg;
    let (rect, response) = ui.allocate_exact_size(
        crate::focus::target(t, vec2(ui.available_width(), h)),
        Sense::click(),
    );
    crate::focus::ring(ui, t, &response);
    crate::a11y::describe(&response, egui::Role::Button, title);
    crate::a11y::selected(&response, selected);
    let hv = hover_t(ui, response.id, response.hovered());
    let fill = if selected {
        t.accent_soft
    } else {
        lerp_color(Color32::TRANSPARENT, t.card_hover, hv)
    };
    ui.painter().rect_filled(rect, t.rounding_sm(), fill);
    // Active row: 1px accent border turns the soft wash into a defined card
    // instead of a muddy slab (matches the active tab pill).
    if selected {
        ui.painter().rect_stroke(
            rect.shrink(t.stroke * 0.5),
            t.rounding_sm(),
            Stroke::new(t.stroke, t.accent),
            egui::StrokeKind::Outside,
        );
    }

    let pad = t.space_2;
    let inner = rect.shrink2(vec2(pad + t.space_1, pad));
    let painter = ui.painter().with_clip_rect(inner);
    let mut top = inner.left_top();
    let title_y = top.y + t.space_2;
    let preview_y = top.y + t.control_compact;

    if workshop {
        painter.text(
            pos2(top.x, title_y),
            egui::Align2::LEFT_CENTER,
            icons::ph::GLOBE,
            icons::font(t.typography.label),
            if selected { t.accent } else { t.text_2 },
        );
        top.x += t.icon_button;
    }
    // Selected vs unselected uses the row's wash (`accent_soft`) as the
    // signal; title text stays the same ink either way for legibility.
    let time_font = TextStyle::Small.resolve(ui.style());
    let time_width = if time.is_empty() {
        0.0
    } else {
        ui.painter()
            .layout_no_wrap(time.to_owned(), time_font.clone(), Color32::WHITE)
            .size()
            .x
            + t.space_2
    };
    let title_width = (inner.right() - time_width - top.x).max(0.0);
    painter.text(
        pos2(top.x, title_y),
        egui::Align2::LEFT_CENTER,
        truncate_for(ui, title, TextStyle::Body, title_width),
        TextStyle::Body.resolve(ui.style()),
        t.text,
    );

    // Time right-aligned on the top row.
    painter.text(
        pos2(inner.right(), title_y),
        egui::Align2::RIGHT_CENTER,
        time,
        time_font,
        t.text_3,
    );

    // Preview -- single-line, hard truncate.
    painter.text(
        pos2(inner.left(), preview_y),
        egui::Align2::LEFT_CENTER,
        truncate_for(ui, preview, TextStyle::Small, inner.width()),
        TextStyle::Small.resolve(ui.style()),
        if selected { t.text_2 } else { t.text_3 },
    );

    response
}

fn truncate_for(ui: &Ui, s: &str, text_style: TextStyle, max_w: f32) -> String {
    if max_w <= 0.0 {
        return String::new();
    }
    let one_line = s.split_whitespace().collect::<Vec<_>>().join(" ");
    let s = one_line.trim();
    if s.is_empty() {
        return String::new();
    }
    let style = text_style.resolve(ui.style());
    let galley = ui
        .painter()
        .layout_no_wrap(s.to_string(), style.clone(), Color32::WHITE);
    if galley.size().x <= max_w {
        return s.to_string();
    }
    let mut buf = String::new();
    for ch in s.chars() {
        buf.push(ch);
        let g = ui
            .painter()
            .layout_no_wrap(format!("{buf}…"), style.clone(), Color32::WHITE);
        if g.size().x > max_w {
            buf.pop();
            buf.push('…');
            return buf;
        }
    }
    buf
}

/// Actions emitted by the [`conversation_sidebar`] header / chrome (not the
/// individual rows — those return their own `Response`).
#[derive(Clone, Debug)]
#[non_exhaustive]
pub enum SidebarAction {
    /// User hit "+ New conversation".
    NewConversation,
    /// User collapsed the sidebar.
    Collapse,
}

/// The Chat-tab conversation sidebar.
///
/// Chrome only — the caller paints the rows inside `body` by calling
/// [`thread_row`]. The expected layout is: design-scoped threads, then
/// [`sidebar_divider`], then the pinned Workshop row.
pub fn conversation_sidebar(
    ui: &mut Ui,
    t: &Tokens,
    body: impl FnOnce(&mut Ui),
) -> Option<SidebarAction> {
    let mut out = None;
    egui::Frame::new()
        .fill(t.bg_chrome)
        .stroke(Stroke::new(t.stroke, t.border_soft))
        .inner_margin(egui::Margin::same((t.space_2) as i8))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Conversations")
                        .small()
                        .strong()
                        .color(t.text_2),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = t.space_1;
                    if icon_button(
                        ui,
                        t,
                        icons::ph::CARET_DOUBLE_LEFT,
                        t.space_5 + t.space_half,
                        t.text_2,
                    )
                    .on_hover_text("Collapse sidebar")
                    .clicked()
                    {
                        out = Some(SidebarAction::Collapse);
                    }
                    if icon_button(ui, t, icons::ph::PLUS, t.space_5 + t.space_half, t.text_2)
                        .on_hover_text("New conversation")
                        .clicked()
                    {
                        out = Some(SidebarAction::NewConversation);
                    }
                });
            });
            // Ground the title + buttons as a header band with a hairline,
            // so the controls stop reading as floating glyphs.
            ui.add_space(t.space_1);
            ui.separator();
            ui.add_space(t.space_2);

            egui::ScrollArea::vertical()
                .id_salt("sidebar_threads")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    body(ui);
                });
        });
    out
}
