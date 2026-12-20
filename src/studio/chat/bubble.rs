//! The chat bubble and its avatar disc.
//!
//! Reach for [`chat_bubble`] to put one message of a conversation on screen:
//! it adds the avatar, the bubble surface and the width limit, and leaves the
//! content to you. [`chat_avatar`] is the disc on its own.

use crate::icons;
use crate::tokens::Tokens;
use egui::{Align, Color32, Layout, Response, Sense, Stroke, Ui, Vec2};

/// The party a [`chat_bubble`] or [`chat_avatar`] belongs to. It picks the
/// side of the row, the surface and the avatar glyph.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum BubbleKind {
    /// The assistant speaking in running text: avatar on the start side, no
    /// fill and no border.
    Assistant,
    /// Structured assistant content that needs a contained surface, such as
    /// an engineering plan or an approval gate. It has a card fill and a
    /// border.
    AssistantPanel,
    /// The person typing: avatar on the end side, a filled rounded bubble
    /// that is at most `t.studio.kit.user_bubble_max_fraction` of the
    /// available width and never wider than `t.sizes.content_width`.
    User,
}

/// Draw the avatar disc shown next to a [`chat_bubble`]. The assistant
/// variants paint a sparkle glyph; the user variant paints a person glyph.
///
/// # Accessibility
///
/// The disc is an image (`Role::Image`) named "Assistant" or "You" from
/// [`StudioLabels`](crate::studio::StudioLabels).
///
/// ```
/// # use tokito_ui::{studio::{chat_avatar, BubbleKind}, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// chat_avatar(ui, &t, BubbleKind::Assistant);
/// # });
/// ```
pub fn chat_avatar(ui: &mut Ui, t: &Tokens, kind: BubbleKind) -> Response {
    let response = paint_avatar(ui, t, kind);
    let labels = crate::studio::labels::StudioLabels::get(ui.ctx());
    crate::a11y::describe(
        &response,
        egui::Role::Image,
        if kind == BubbleKind::User {
            &labels.you
        } else {
            &labels.assistant
        },
    );
    response
}

/// The avatar disc with no accessibility node: [`message`](super::message)
/// names the whole row instead.
pub(super) fn paint_avatar(ui: &mut Ui, t: &Tokens, kind: BubbleKind) -> Response {
    let side = t.studio.kit.avatar_sm;
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(side), Sense::hover());
    let (fill, ink, glyph_size, glyph) = match kind {
        BubbleKind::User => (
            t.studio.chat.avatar_bg_user,
            t.colors.foreground,
            t.spacing.s3,
            icons::ph::USER,
        ),
        _ => (
            t.studio.chat.avatar_bg,
            t.colors.primary,
            t.spacing.s3_5,
            icons::ph::SPARKLE,
        ),
    };
    ui.painter().circle_filled(rect.center(), side * 0.5, fill);
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        glyph,
        icons::font(glyph_size),
        ink,
    );
    response
}

/// Draw a single chat message bubble with its avatar.
///
/// The bubble starts at the start edge, with the avatar there, for the assistant
/// kinds, and ends at the end edge (avatar at the end) for `User`; a
/// right-to-left layout mirrors both. `body` runs
/// inside the bubble's content rect, top-down and aligned to the start edge. It can render
/// plain text or stacked widgets (tool-call cards, mutation cards). The
/// bubble grows to fit; the caller controls the column width via the
/// surrounding `Ui`.
///
/// ```
/// # use tokito_ui::{studio::{chat_bubble, BubbleKind}, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// chat_bubble(ui, &t, BubbleKind::User, |ui| {
///     ui.label("Add a 12 V rail to the board.");
/// });
/// # });
/// ```
pub fn chat_bubble(ui: &mut Ui, t: &Tokens, kind: BubbleKind, body: impl FnOnce(&mut Ui)) {
    // The user's row runs towards the end edge, the assistant's towards the
    // start edge: `horizontal` flows in the reading direction.
    let towards_end = kind == BubbleKind::User;
    let layout = if towards_end != crate::theme::is_rtl(ui.ctx()) {
        Layout::right_to_left(Align::Min)
    } else {
        Layout::left_to_right(Align::Min)
    };
    ui.with_layout(layout, |ui| {
        chat_avatar(ui, t, kind);
        ui.add_space(t.spacing.s3);
        let fill = match kind {
            BubbleKind::Assistant => Color32::TRANSPARENT,
            BubbleKind::AssistantPanel => t.studio.chat.bubble_bg,
            BubbleKind::User => t.studio.chat.bubble_bg_user,
        };
        let stroke = if kind == BubbleKind::AssistantPanel {
            Stroke::new(t.sizes.stroke, t.colors.surface_edge())
        } else {
            Stroke::NONE
        };
        let margin = match kind {
            BubbleKind::Assistant => egui::Margin::ZERO,
            BubbleKind::AssistantPanel => {
                egui::Margin::symmetric((t.spacing.s4) as i8, (t.spacing.s4) as i8)
            }
            BubbleKind::User => egui::Margin::symmetric((t.spacing.s4) as i8, (t.spacing.s3) as i8),
        };
        let max_bubble_width = if kind == BubbleKind::User {
            (ui.available_width() * t.studio.kit.user_bubble_max_fraction)
                .min(t.sizes.content_width)
        } else {
            ui.available_width()
        };
        ui.scope(|ui| {
            ui.set_max_width(max_bubble_width);
            egui::Frame::new()
                .fill(fill)
                .stroke(stroke)
                .corner_radius(if kind == BubbleKind::User {
                    egui::CornerRadius::same((t.radius.lg) as u8)
                } else {
                    t.radius.rounding_md()
                })
                .inner_margin(margin)
                .show(ui, |ui| {
                    // The user row runs towards the end edge only to anchor the
                    // bubble. Its content starts at the start edge, in the
                    // reading direction.
                    ui.with_layout(crate::theme::vertical(ui.ctx()), |ui| {
                        // Lines of one reply sit a line apart, not a paragraph
                        // apart; a panel keeps the gap between its blocks.
                        if kind != BubbleKind::AssistantPanel {
                            ui.spacing_mut().item_spacing.y = t.spacing.half;
                        }
                        body(ui)
                    });
                });
        });
    });
}
