//! The chat composer: a growing text box with attach, Send and Stop.
//!
//! Reach for [`chat_composer`] at the foot of a conversation. The host owns a
//! [`ChatComposerState`] and handles the [`ComposerAction`] it returns.

use super::attachment::attachment_group_over;
use super::{attachment, AttachmentGroupMode, AttachmentOptions, AttachmentState};
use crate::components::ScrollAreaExt as _;
use crate::studio::labels::{fill, StudioLabels};
use crate::tokens::Tokens;
use crate::{icons, lerp_color};
use egui::{vec2, Align, Response, Sense, Stroke, TextStyle, Ui, UiBuilder, Vec2};

/// State for [`chat_composer`].
#[derive(Clone, Debug, Default)]
#[non_exhaustive]
#[must_use]
pub struct ChatComposerState {
    /// The current draft text.
    pub text: String,
    /// `true` while the assistant is streaming, flips the send glyph to a
    /// Stop affordance and disables submit on Enter.
    pub streaming: bool,
    /// Sending is held (out of credits): the draft stays editable, but Enter
    /// and the Send button do nothing and Send is drawn disabled. A gate
    /// above the composer says why.
    pub held: bool,
    /// Files attached to the draft. They show above the editor with a remove
    /// button each.
    pub attachments: Vec<ComposerAttachment>,
    /// Show the attach button before the editor. Its press is reported as
    /// [`ComposerAction::AttachClicked`].
    pub attach_enabled: bool,
}

/// A file attached to a draft, as the host describes it.
#[derive(Clone, Debug)]
#[non_exhaustive]
#[must_use]
pub struct ComposerAttachment {
    /// The host's id for it, reported back in the actions.
    pub id: u64,
    /// The file name shown on the card.
    pub title: String,
    /// File type and size, or the reason an upload failed.
    pub description: String,
    /// Where the upload stands. See [`AttachmentState`].
    pub state: AttachmentState,
    /// Upload progress, `0.0..=1.0`, drawn while the state is
    /// [`AttachmentState::Uploading`]. `None` draws no bar.
    pub progress: Option<f32>,
}

impl ComposerAttachment {
    /// Describe an attachment by its `id` and file name: a finished upload
    /// with no description and no progress.
    pub fn new(id: u64, title: impl Into<String>) -> Self {
        Self {
            id,
            title: title.into(),
            description: String::new(),
            state: AttachmentState::Done,
            progress: None,
        }
    }
    /// Set the file type and size, or the reason an upload failed.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = description.into();
        self
    }
    /// Set the upload state.
    pub fn state(mut self, state: AttachmentState) -> Self {
        self.state = state;
        self
    }
    /// Set the upload progress, `0.0..=1.0`. `None` draws no bar.
    pub fn progress(mut self, progress: Option<f32>) -> Self {
        self.progress = progress;
        self
    }
}

/// Composer actions emitted in a single frame.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub enum ComposerAction {
    /// User submitted the draft. The state's `text` has already been cleared.
    Submit(String),
    /// User pressed the Stop affordance while streaming.
    Stop,
    /// The remove button of the attachment with this id.
    RemoveAttachment(u64),
    /// The attach button.
    AttachClicked,
}

// egui frame margins use whole points. Reserve the same rounded inset we paint.
fn composer_inset(t: &Tokens) -> i8 {
    (t.studio.chat_composer_chrome_height * 0.5 - t.sizes.stroke)
        .max(0.0)
        .round() as i8
}

/// Return the outer card height for a given editor height: the editor plus
/// the card's stroke and vertical margins. Add the height of any attachment
/// row yourself.
pub fn chat_composer_card_height(t: &Tokens, editor_h: f32) -> f32 {
    2.0 * (composer_inset(t) as f32 + t.sizes.stroke) + editor_h
}

/// Measure how tall the editor should be for `text` at `wrap_width`, clamped
/// to the grow-then-scroll band between `t.studio.chat_composer_editor_min_height`
/// and `t.studio.chat_composer_editor_max_height`. Hosts that reserve a bottom
/// panel call this before painting the composer.
///
/// ```
/// # use tokito_ui::{studio::chat_composer_editor_height, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// let empty = chat_composer_editor_height(ui, &t, "", 400.0);
/// let long = chat_composer_editor_height(ui, &t, &"line\n".repeat(40), 400.0);
/// assert!(long >= empty);
/// # });
/// ```
pub fn chat_composer_editor_height(ui: &Ui, t: &Tokens, text: &str, wrap_width: f32) -> f32 {
    let font = TextStyle::Body.resolve(ui.style());
    let line = ui.fonts_mut(|f| f.row_height(&font)).max(1.0);
    if text.is_empty() {
        return t.studio.chat_composer_editor_min_height;
    }
    let galley = ui.fonts_mut(|fonts| {
        fonts.layout(
            text.to_owned(),
            font,
            crate::tokens::TEXTURE_TINT,
            wrap_width.max(1.0),
        )
    });
    let min = t.studio.chat_composer_editor_min_height;
    // A scrolled draft keeps its last line at the bottom, so a viewport of
    // whole lines also cuts the first visible line cleanly, never through half.
    let max = ((t.studio.chat_composer_editor_max_height / line).floor() * line).max(min);
    (galley.size().y + line * 0.25).clamp(min, max)
}

/// Draw a multi-line chat composer with a Send / Stop button. `hint` is the
/// placeholder shown while the draft is empty. It returns the
/// [`ComposerAction`] that happened this frame, if any.
///
/// Submitting clears the text buffer and returns the trimmed draft in
/// [`ComposerAction::Submit`]; a blank draft is never submitted. While
/// `state.streaming` is `true`, the trailing button paints as a Stop glyph
/// and Enter no longer submits; clicking it returns [`ComposerAction::Stop`].
/// While `state.held` is `true` the draft stays editable but nothing is sent.
///
/// Height grows with the draft from the editor's minimum to its maximum
/// (`chat_composer_editor_min_height` and `chat_composer_editor_max_height`
/// in `t.studio`), then scrolls inside the field. The widget allocates
/// exactly that height so a parent bottom panel can reserve matching room.
///
/// # Keyboard
///
/// Enter sends the draft; Shift+Enter inserts a newline. Enter does nothing
/// while the IME is composing text. The attach, remove and Send buttons take
/// Tab focus, and Enter or Space presses them.
///
/// # Accessibility
///
/// The text field's accessible name is `hint`, or "Message" when `hint` is
/// empty. The Send button is a `Role::Button` named "Send" (disabled while
/// the draft is blank or held) and becomes "Stop" while streaming. The attach
/// button is named "Attach file".
///
/// ```
/// # use tokito_ui::{studio::{chat_composer, ChatComposerState, ComposerAction}, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// let mut state = ChatComposerState::default();
/// match chat_composer(ui, &t, &mut state, "Ask about the board") {
///     Some(ComposerAction::Submit(text)) => println!("send {text}"),
///     Some(ComposerAction::Stop) => println!("stop the reply"),
///     _ => {}
/// }
/// # });
/// ```
pub fn chat_composer(
    ui: &mut Ui,
    t: &Tokens,
    state: &mut ChatComposerState,
    hint: &str,
) -> Option<ComposerAction> {
    let mut action = None;
    let labels = StudioLabels::get(ui.ctx());

    let mut edit_response = None;
    let card = egui::Frame::new()
        .fill(t.colors.card)
        .stroke(Stroke::new(t.sizes.stroke, t.colors.border))
        .corner_radius(t.radius.rounding_lg())
        .inner_margin(egui::Margin::symmetric(
            (t.spacing.s4) as i8,
            composer_inset(t),
        ))
        .show(ui, |ui| {
            if !state.attachments.is_empty() {
                let id = ui.scope_id().with("composer_attachments");
                attachment_group_over(
                    ui,
                    t,
                    id,
                    &labels.attachments,
                    AttachmentGroupMode::Interactive,
                    t.colors.card,
                    |ui| {
                        for a in &state.attachments {
                            let mut o = AttachmentOptions::new(&a.title)
                                .state(a.state)
                                .progress(a.progress)
                                .size(super::AttachmentSize::Sm);
                            if !a.description.is_empty() {
                                o = o.description(&a.description);
                            }
                            let name = fill(&labels.remove_attachment, &[("name", &a.title)]);
                            let out = attachment(
                                ui,
                                t,
                                ("attachment", a.id),
                                o.action(icons::ph::X, &name),
                            );
                            if out.actions.first().is_some_and(|r| r.clicked()) {
                                action = Some(ComposerAction::RemoveAttachment(a.id));
                            }
                        }
                    },
                );
                ui.add_space(t.spacing.s2);
            }
            let send_side = t.sizes.row_height;
            let attach_w = if state.attach_enabled {
                send_side + t.spacing.s2
            } else {
                0.0
            };
            let composer_w = (ui.available_width() - send_side - t.spacing.s3 - attach_w).max(0.0);
            let editor_height = chat_composer_editor_height(ui, t, &state.text, composer_w);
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
                    if state.attach_enabled {
                        // Same side as Send and the same bottom edge, so the two
                        // buttons share one centre line.
                        let r = crate::components::Button::icon(icons::ph::PAPERCLIP)
                            .frame(crate::components::ButtonFrame::OnHover)
                            .height(send_side)
                            .ink(t.colors.subtle_foreground)
                            .glyph_size(t.sizes.icon_md)
                            .show(ui, t)
                            .on_hover_text(&labels.attach_file);
                        crate::a11y::button(&r, &labels.attach_file);
                        if r.clicked() {
                            action = Some(ComposerAction::AttachClicked);
                        }
                        ui.add_space(t.spacing.s2);
                    }
                    let (edit_rect, _) =
                        ui.allocate_exact_size(vec2(composer_w, editor_height), Sense::hover());
                    let mut edit_ui = ui.new_child(
                        UiBuilder::new()
                            .max_rect(edit_rect)
                            .layout(crate::theme::vertical(ui.ctx())),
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
                    let edit = if crate::theme::is_rtl(ui.ctx()) {
                        edit.align(egui::Align2::RIGHT_TOP)
                    } else {
                        edit
                    };
                    let resp = egui::ScrollArea::vertical()
                        .id_salt(edit_id.with("scroll"))
                        .max_height(editor_height)
                        .min_scrolled_height(editor_height)
                        .auto_shrink([false, false])
                        .stick_to_bottom(true)
                        .show_themed(&mut edit_ui, t, |ui| ui.add(edit))
                        .inner;

                    edit_response = Some(resp.clone());
                    crate::a11y::node(&resp, |n| {
                        n.set_label(if hint.is_empty() {
                            labels.message.as_str()
                        } else {
                            hint
                        })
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
                    if send_button(ui, t, &labels, glyph, send_side, enabled).clicked() {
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
    // The ring hugs the card, not the bare editor inside it.
    if edit_response
        .as_ref()
        .is_some_and(|resp| crate::focus::is_focus_visible(ui, resp))
    {
        crate::focus::paint_ring_inset(ui, card.response.rect, t.radius.rounding_lg());
    }

    action
}

fn send_button(
    ui: &mut Ui,
    t: &Tokens,
    labels: &StudioLabels,
    glyph: &str,
    side: f32,
    enabled: bool,
) -> Response {
    let (rect, response) =
        ui.allocate_exact_size(crate::focus::target(t, Vec2::splat(side)), Sense::click());
    crate::focus::ring(ui, &response);
    let name = if glyph == icons::ph::STOP {
        &labels.stop
    } else {
        &labels.send
    };
    response.widget_info(|| crate::a11y::labelled(egui::Role::Button, enabled, name));
    let hv = if enabled {
        crate::motion::hover(ui, response.id, response.hovered())
    } else {
        0.0
    };
    let fill = if enabled {
        lerp_color(
            t.colors.primary,
            t.colors
                .primary
                .gamma_multiply(1.0 + t.studio.opacity.send_hover_gain),
            hv,
        )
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
