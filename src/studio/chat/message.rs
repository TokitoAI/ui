//! One row of a conversation: a message with its avatar, header, body and
//! footer, and the group that tightens consecutive rows.
//!
//! Reach for [`message`] when the transcript needs avatars and sender names.
//! Use [`chat_user_message`] for the simple right-anchored user prompt.

use super::*;
use crate::components::AvatarPicture;
use crate::studio::labels::StudioLabels;
use crate::tokens::Tokens;
use egui::{pos2, Align, InnerResponse, Layout, Rect, Role, Sense, TextStyle, Ui, UiBuilder, Vec2};
use std::hash::Hash;

/// Which edge of the conversation a [`message`] sits on. `Start` is the
/// leading edge (left in a left-to-right layout), `End` the trailing edge.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum MessageAlign {
    /// The leading edge. This is the default.
    #[default]
    Start,
    /// The trailing edge.
    End,
}

/// What a [`message`] shows in its avatar slot.
#[derive(Clone, Copy, Debug, Default)]
#[non_exhaustive]
pub enum MessageAvatar<'a> {
    /// No avatar and no gutter.
    #[default]
    None,
    /// An empty gutter, so earlier messages of a group line up with the last
    /// one's avatar.
    Spacer,
    /// The assistant sparkle or the person glyph.
    Role(BubbleKind),
    /// Any Phosphor glyph in the chat avatar disc.
    Glyph(&'a str),
    /// A profile picture the host already loaded.
    Picture(AvatarPicture),
}

type Slot<'a> = Box<dyn FnOnce(&mut Ui) + 'a>;

/// Options for [`message`].
#[must_use]
#[non_exhaustive]
pub struct MessageOptions<'a> {
    align: MessageAlign,
    avatar: MessageAvatar<'a>,
    sender: Option<&'a str>,
    header: Option<Slot<'a>>,
    footer: Option<Slot<'a>>,
}

impl Default for MessageOptions<'_> {
    fn default() -> Self {
        Self::new()
    }
}

impl<'a> MessageOptions<'a> {
    /// Start a message on the leading edge, with no avatar, no sender, no
    /// header and no footer.
    pub fn new() -> Self {
        Self {
            align: MessageAlign::Start,
            avatar: MessageAvatar::None,
            sender: None,
            header: None,
            footer: None,
        }
    }
    /// Set which edge of the conversation the message sits on.
    pub fn align(mut self, align: MessageAlign) -> Self {
        self.align = align;
        self
    }
    /// Set what the avatar slot shows.
    pub fn avatar(mut self, avatar: MessageAvatar<'a>) -> Self {
        self.avatar = avatar;
        self
    }
    /// The sender's name as assistive technology reads it ("Tokito", "You").
    /// Without it the message is named by its avatar role, or "Message".
    pub fn sender(mut self, sender: &'a str) -> Self {
        self.sender = Some(sender);
        self
    }
    /// Content above the bubble, such as a sender name. It always sits at the
    /// start edge, whatever the message's alignment.
    pub fn header(mut self, header: impl FnOnce(&mut Ui) + 'a) -> Self {
        self.header = Some(Box::new(header));
        self
    }
    /// Content below the bubble, such as status or actions. It follows the
    /// message's side.
    pub fn footer(mut self, footer: impl FnOnce(&mut Ui) + 'a) -> Self {
        self.footer = Some(Box::new(footer));
        self
    }
}

/// What [`message`] returns.
#[must_use]
pub struct MessageResponse<R> {
    /// What the `body` closure returned.
    pub inner: R,
    /// The response of the whole row, avatar and footer included.
    pub response: egui::Response,
}

fn gutter(t: &Tokens) -> f32 {
    t.studio.kit.avatar_sm + t.spacing.s3
}

fn inherited_key() -> egui::Id {
    egui::Id::NULL.with("tokito_ui.message_align")
}

fn set_inherited_align(ui: &Ui, align: MessageAlign) {
    ui.data_mut(|d| d.insert_temp(inherited_key(), align));
}

fn clear_inherited_align(ui: &Ui) {
    ui.data_mut(|d| d.remove::<MessageAlign>(inherited_key()));
}

/// The edge of the [`message`] being drawn, for a bubble inside it.
pub(crate) fn inherited_align(ui: &Ui) -> MessageAlign {
    ui.data(|d| d.get_temp::<MessageAlign>(inherited_key()))
        .unwrap_or_default()
}

/// Draw one row of a conversation: an optional avatar anchored to the bottom
/// of the message surface, an optional header above, `body` (usually a
/// [`bubble`]), and an optional footer below. It returns what `body` returned
/// and the response of the whole row.
///
/// The avatar and the layout mirror under right-to-left direction:
/// [`MessageAlign::Start`] and [`MessageAlign::End`] are logical edges. While
/// `body` runs, a [`bubble`] inside it reads the row's alignment from it.
///
/// # Accessibility
///
/// The row is a `Role::Article` named by [`MessageOptions::sender`], else by
/// the avatar role ("You" or "Assistant"), else "Message", so a transcript
/// reads as a feed (WAI-ARIA Feed pattern). A [`MessageAvatar::Role`] avatar
/// adds no node of its own, because the row's name already says who spoke.
///
/// ```
/// # use tokito_ui::studio::*;
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// message(
///     ui,
///     &t,
///     "reply",
///     MessageOptions::new()
///         .avatar(MessageAvatar::Role(BubbleKind::Assistant))
///         .sender("Tokito"),
///     |ui| {
///         bubble(ui, &t, "reply-bubble", BubbleOptions::new().variant(BubbleVariant::Ghost), |ui| {
///             ui.label("How can I help?");
///         });
///     },
/// );
/// # });
/// ```
pub fn message<'a, R>(
    ui: &mut Ui,
    t: &Tokens,
    id_salt: impl Hash + std::fmt::Debug,
    opts: MessageOptions<'a>,
    body: impl FnOnce(&mut Ui) -> R,
) -> MessageResponse<R> {
    let id = ui.make_persistent_id(id_salt);
    let rtl = crate::theme::is_rtl(ui.ctx());
    let opts_align = opts.align;
    let end = opts.align == MessageAlign::End;
    // The row runs towards the trailing edge when `End`. In RTL the physical
    // direction flips with it.
    let towards_right = end != rtl;
    let row_layout = if towards_right {
        Layout::right_to_left(Align::Min)
    } else {
        Layout::left_to_right(Align::Min)
    };
    let column_align = if towards_right {
        Align::Max
    } else {
        Align::Min
    };
    let labels = StudioLabels::get(ui.ctx());
    let name = match (opts.sender, opts.avatar) {
        (Some(s), _) => s.to_owned(),
        (None, MessageAvatar::Role(BubbleKind::User)) => labels.you.clone(),
        (None, MessageAvatar::Role(_)) => labels.assistant.clone(),
        _ => labels.message.clone(),
    };
    let MessageOptions {
        avatar,
        header,
        footer,
        ..
    } = opts;
    let avatar_seed = name.clone();
    let gutter_w = gutter(t);
    let side = t.studio.kit.avatar_sm;
    let has_gutter = !matches!(avatar, MessageAvatar::None);
    let mut result = None;
    let scoped = crate::a11y::group(ui, id, Role::Article, &name, |ui| {
        ui.with_layout(Layout::top_down(column_align), |ui| {
            if let Some(header) = header {
                // The header sits on the bubble's edge, like the footer.
                ui.with_layout(row_layout, |ui| {
                    if has_gutter {
                        ui.add_space(gutter_w);
                    }
                    header(ui);
                });
            }
            // The avatar sits at the bottom of the surface, not of the footer:
            // reserve its gutter, lay the body out, then place the avatar
            // against the body's bottom edge.
            let edges = ui.available_rect_before_wrap();
            let mut body_rect = None;
            ui.with_layout(row_layout, |ui| {
                if has_gutter {
                    ui.add_space(gutter_w);
                }
                let scope = ui.with_layout(crate::theme::vertical(ui.ctx()), |ui| {
                    set_inherited_align(ui, opts_align);
                    result = Some(body(ui));
                    clear_inherited_align(ui);
                });
                body_rect = Some(scope.response.rect);
            });
            if let (true, Some(body_rect)) = (has_gutter, body_rect) {
                if !matches!(avatar, MessageAvatar::Spacer) {
                    let x = if towards_right {
                        edges.right() - side
                    } else {
                        edges.left()
                    };
                    let rect = Rect::from_min_size(
                        pos2(x, (body_rect.bottom() - side).max(body_rect.top())),
                        Vec2::splat(side),
                    );
                    ui.scope_builder(UiBuilder::new().max_rect(rect), |ui| match avatar {
                        MessageAvatar::Role(kind) => {
                            paint_avatar(ui, t, kind);
                        }
                        MessageAvatar::Glyph(glyph) => {
                            let (r, _) = ui.allocate_exact_size(Vec2::splat(side), Sense::hover());
                            ui.painter().circle_filled(
                                r.center(),
                                side * 0.5,
                                t.studio.chat.avatar_bg,
                            );
                            ui.painter().text(
                                r.center(),
                                egui::Align2::CENTER_CENTER,
                                glyph,
                                crate::icons::font(t.typography.body),
                                t.colors.primary,
                            );
                        }
                        MessageAvatar::Picture(picture) => {
                            crate::components::avatar_with_picture(
                                ui,
                                t,
                                &avatar_seed,
                                "",
                                Some(picture),
                                side,
                            );
                        }
                        _ => {}
                    });
                }
            }
            if let Some(footer) = footer {
                ui.add_space(t.spacing.s1);
                ui.with_layout(row_layout, |ui| {
                    if has_gutter {
                        ui.add_space(gutter_w);
                    }
                    footer(ui);
                });
            }
        });
    });
    let InnerResponse { response, .. } = scoped;
    MessageResponse {
        inner: result.expect("the message body always runs"),
        response,
    }
}

/// Stack consecutive messages from one sender with a tighter gap. Give the
/// earlier messages [`MessageAvatar::Spacer`] so their bubbles line up with
/// the avatar on the last one. The group is a named `Role::Group`
/// ([`StudioLabels::messages`]).
///
/// ```
/// # use tokito_ui::studio::*;
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// message_group(ui, &t, "turn", |ui| {
///     let _ = message(ui, &t, "m1", MessageOptions::new().avatar(MessageAvatar::Spacer), |ui| {
///         ui.label("First")
///     });
///     let _ = message(ui, &t, "m2", MessageOptions::new(), |ui| ui.label("Second"));
/// });
/// # });
/// ```
pub fn message_group<R>(
    ui: &mut Ui,
    t: &Tokens,
    id_salt: impl Hash + std::fmt::Debug,
    add: impl FnOnce(&mut Ui) -> R,
) -> InnerResponse<R> {
    let id = ui.make_persistent_id(id_salt);
    let label = StudioLabels::get(ui.ctx()).messages.clone();
    crate::a11y::group(ui, id, Role::Group, &label, |ui| {
        ui.spacing_mut().item_spacing.y = t.spacing.s1;
        add(ui)
    })
}

/// Draw a right-anchored user message that hugs short text and wraps long
/// text.
///
/// Unlike the generic [`chat_bubble`] composition surface, this primitive
/// owns text measurement so a short prompt does not expand to the desktop
/// width. It grows with its content until the smaller of
/// `studio.kit.user_bubble_max_fraction` of the host row or the content
/// width, then wraps. The user avatar stays on the trailing edge, and the
/// text can be selected.
///
/// ```
/// # use tokito_ui::{studio::chat_user_message, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// chat_user_message(ui, &t, "Add a 12 V rail to the board.");
/// # });
/// ```
pub fn chat_user_message(ui: &mut Ui, t: &Tokens, text: &str) {
    // The row runs towards the end edge: right to left, or left to right in a
    // right-to-left layout.
    let row = if crate::theme::is_rtl(ui.ctx()) {
        Layout::left_to_right(Align::Min)
    } else {
        Layout::right_to_left(Align::Min)
    };
    ui.with_layout(row, |ui| {
        chat_avatar(ui, t, BubbleKind::User);
        ui.add_space(t.spacing.s3);

        let horizontal_margin = t.spacing.s4;
        let max_outer_width = (ui.available_width() * t.studio.kit.user_bubble_max_fraction)
            .min(t.sizes.content_width);
        let max_text_width = (max_outer_width - horizontal_margin * 2.0).max(1.0);
        let font_id = TextStyle::Body.resolve(ui.style());
        let galley = ui.fonts_mut(|fonts| {
            fonts.layout(
                text.to_owned(),
                font_id,
                t.colors.foreground,
                max_text_width,
            )
        });

        egui::Frame::new()
            .fill(t.studio.chat.bubble_bg_user)
            .corner_radius(t.radius.rounding_lg())
            .inner_margin(egui::Margin::symmetric(
                horizontal_margin as i8,
                t.spacing.s3 as i8,
            ))
            .show(ui, |ui| {
                ui.add(egui::Label::new(galley).selectable(true));
            });
    });
}
