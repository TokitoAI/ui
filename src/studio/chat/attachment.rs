//! Attachment cards for files and images, and the scrolling row that holds
//! them.
//!
//! Reach for [`attachment`] to show a file in a message or a draft, with an
//! upload state and optional actions, and [`attachment_group`] to lay several
//! in one row.

use super::shimmer::{one_line, paint_text};
use crate::components::AvatarPicture;
use crate::studio::labels::StudioLabels;
use crate::tokens::Tokens;
use crate::{icons, lerp_color};
use egui::{
    pos2, vec2, Align2, Color32, Id, InnerResponse, Mesh, Rect, Response, Role, Sense, Shape,
    Stroke, StrokeKind, Ui,
};
use std::hash::Hash;

/// The upload lifecycle of an [`attachment`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum AttachmentState {
    /// Bytes are on their way. The title shimmers.
    Uploading,
    /// Bytes arrived and are being processed. The title shimmers.
    Processing,
    /// Failed. Put the reason in the description: colour is not the only cue.
    Error,
    /// The file is ready and nothing is in progress. This is the default, and
    /// the state of a file that was never uploading, such as one in a received
    /// message. It adds no state word and no glyph.
    #[default]
    Done,
}

/// The size step of an [`attachment`] card. The dimensions of each step are
/// the `attachment_*` fields of `t.studio.kit`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum AttachmentSize {
    /// The largest card. This is the default.
    #[default]
    Default,
    /// A smaller card, used for the attachments in the chat composer.
    Sm,
    /// The smallest card.
    Xs,
}

impl AttachmentSize {
    fn index(self) -> usize {
        match self {
            Self::Default => 0,
            Self::Sm => 1,
            Self::Xs => 2,
        }
    }
}

/// How the media and the text of an [`attachment`] card are arranged.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum AttachmentOrientation {
    /// Media beside the text.
    #[default]
    Horizontal,
    /// Media above the text.
    Vertical,
}

/// What an attachment shows as its media.
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
pub enum AttachmentMedia<'a> {
    /// A Phosphor glyph, such as `ph::FILE_TEXT`.
    Icon(&'a str),
    /// A preview the host already uploaded as a texture. It is centre-cropped.
    Image(AvatarPicture),
}

/// Options for [`attachment`].
#[must_use]
#[non_exhaustive]
pub struct AttachmentOptions<'a> {
    title: &'a str,
    description: Option<&'a str>,
    media: AttachmentMedia<'a>,
    state: AttachmentState,
    size: AttachmentSize,
    orientation: AttachmentOrientation,
    progress: Option<f32>,
    actions: Vec<(&'a str, &'a str)>,
    trigger: Option<&'a str>,
}

impl<'a> AttachmentOptions<'a> {
    /// Start a card with its `title`: a generic file icon, [`Done`], default
    /// size, horizontal, no description, no progress, no actions and no
    /// trigger.
    ///
    /// [`Done`]: AttachmentState::Done
    pub fn new(title: &'a str) -> Self {
        Self {
            title,
            description: None,
            media: AttachmentMedia::Icon(icons::ph::FILE),
            state: AttachmentState::Done,
            size: AttachmentSize::Default,
            orientation: AttachmentOrientation::Horizontal,
            progress: None,
            actions: Vec::new(),
            trigger: None,
        }
    }
    /// File type, size, or the reason an upload failed.
    pub fn description(mut self, description: &'a str) -> Self {
        self.description = Some(description);
        self
    }
    /// Set the thumbnail: an icon glyph or an uploaded image.
    pub fn media(mut self, media: AttachmentMedia<'a>) -> Self {
        self.media = media;
        self
    }
    /// Set the upload state. Uploading and processing shimmer the title and
    /// add a "Uploading" or "Processing" word before the description; an
    /// error outlines the card in the destructive colour.
    pub fn state(mut self, state: AttachmentState) -> Self {
        self.state = state;
        self
    }
    /// Set the size step of the card.
    pub fn size(mut self, size: AttachmentSize) -> Self {
        self.size = size;
        self
    }
    /// Set whether the media sits beside or above the text.
    pub fn orientation(mut self, orientation: AttachmentOrientation) -> Self {
        self.orientation = orientation;
        self
    }
    /// Set the upload progress, `0.0..=1.0`, drawn as a bar along the foot of
    /// the card while the state is [`AttachmentState::Uploading`]. The value
    /// is clamped, and `None` draws no bar.
    pub fn progress(mut self, progress: Option<f32>) -> Self {
        self.progress = progress;
        self
    }
    /// An icon action. `name` says what it does and to what, for example
    /// "Remove report.pdf".
    pub fn action(mut self, glyph: &'a str, name: &'a str) -> Self {
        self.actions.push((glyph, name));
        self
    }
    /// Make the whole card activatable (open, preview). `name` says what it
    /// does. The actions stay separately clickable.
    pub fn trigger(mut self, name: &'a str) -> Self {
        self.trigger = Some(name);
        self
    }
}

/// What [`attachment`] returns.
#[must_use]
pub struct AttachmentResponse {
    /// The card as a whole. It only hovers: use `trigger` and `actions` for
    /// clicks.
    pub response: Response,
    /// The card-wide button, present when [`AttachmentOptions::trigger`] was
    /// set.
    pub trigger: Option<Response>,
    /// One response per action, in the order they were added.
    pub actions: Vec<Response>,
}

fn state_text(state: AttachmentState, labels: &StudioLabels) -> Option<&str> {
    match state {
        AttachmentState::Uploading => Some(&labels.uploading),
        AttachmentState::Processing => Some(&labels.processing),
        AttachmentState::Error => Some(&labels.failed),
        _ => None,
    }
}

fn paint_media(ui: &Ui, t: &Tokens, media: AttachmentMedia<'_>, rect: Rect, ink: Color32) {
    let radius = t.radius.rounding_sm();
    match media {
        AttachmentMedia::Icon(glyph) => {
            ui.painter().rect_filled(rect, radius, t.colors.muted);
            ui.painter().text(
                rect.center(),
                Align2::CENTER_CENTER,
                glyph,
                icons::font(rect.height() * 0.5),
                ink,
            );
        }
        AttachmentMedia::Image(picture) => {
            let (w, h) = (picture.size.x.max(1.0), picture.size.y.max(1.0));
            let side = w.min(h);
            let uv = Rect::from_center_size(pos2(0.5, 0.5), vec2(side / w, side / h));
            egui::Image::new(egui::load::SizedTexture::new(picture.id, picture.size))
                .fit_to_exact_size(rect.size())
                .maintain_aspect_ratio(false)
                .uv(uv)
                .corner_radius(radius)
                .paint_at(ui, rect);
            ui.painter().rect_stroke(
                rect,
                radius,
                Stroke::new(t.sizes.stroke, t.colors.surface_edge()),
                StrokeKind::Inside,
            );
        }
    }
}

/// Draw a file or image card: media, name, metadata, optional actions and
/// upload state.
///
/// The card is a `Role::Group` named by the title, described by its
/// description, `busy` while uploading or processing and `invalid` on error.
/// A [trigger](AttachmentOptions::trigger) makes the card one button; each
/// action is its own button, registered above the trigger so neither traps the
/// other. Tab visits the trigger, then the actions; Enter and Space activate
/// (WAI-ARIA Button pattern).
///
/// ```
/// # use tokito_ui::{icons::ph, studio::*};
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// let out = attachment(
///     ui,
///     &t,
///     "report",
///     AttachmentOptions::new("report.pdf")
///         .description("PDF · 2.4 MB")
///         .action(ph::X, "Remove report.pdf"),
/// );
/// assert_eq!(out.actions.len(), 1);
/// # });
/// ```
pub fn attachment(
    ui: &mut Ui,
    t: &Tokens,
    id_salt: impl Hash + std::fmt::Debug,
    opts: AttachmentOptions<'_>,
) -> AttachmentResponse {
    let id = ui.make_persistent_id(id_salt);
    let rtl = crate::theme::is_rtl(ui.ctx());
    let k = &t.studio.kit;
    let i = opts.size.index();
    let vertical = opts.orientation == AttachmentOrientation::Vertical;
    let pad = t.spacing.s2;
    let action_side = t.sizes.target_size;
    let action_w = action_side * opts.actions.len() as f32;
    let width = if vertical {
        k.attachment_vertical_width[i]
    } else {
        k.attachment_width[i].min(ui.available_width().max(k.attachment_width[2]))
    };
    let media_side = if vertical {
        k.attachment_vertical_media[i]
    } else {
        k.attachment_media[i]
    };
    let title_font = egui::FontId::new(t.typography.label, egui::FontFamily::Proportional);
    let desc_font = egui::FontId::new(t.typography.small, egui::FontFamily::Proportional);
    let text_w = if vertical {
        width - pad * 2.0
    } else {
        width - pad * 3.0 - media_side - action_w
    };
    let title = one_line(ui, opts.title, title_font, text_w);
    let labels = StudioLabels::get(ui.ctx());
    // The state is written out, not only shimmered, so it shows under reduced
    // motion and to a screen reader. A failure keeps the reason alone, because the reason
    // is what the reader needs and the card is already marked invalid.
    // The state comes first, so a narrow card cuts the description, not it.
    let state_word = state_text(opts.state, &labels);
    let desc_text: Option<String> = match (opts.description, state_word) {
        (Some(d), Some(w)) if opts.state != AttachmentState::Error => Some(format!("{w} · {d}")),
        (Some(d), _) => Some(d.to_owned()),
        (None, Some(w)) => Some(w.to_owned()),
        (None, None) => None,
    };
    let desc = desc_text
        .as_deref()
        .map(|d| one_line(ui, d, desc_font, text_w));
    let text_h = title.size().y + desc.as_ref().map_or(0.0, |d| d.size().y);
    let height = if vertical {
        pad * 3.0 + media_side + text_h
    } else {
        k.attachment_height[i]
            .max(text_h + pad * 2.0)
            .max(media_side + pad * 2.0)
    };
    let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    let trigger = opts
        .trigger
        .map(|_| ui.interact(rect, id.with("trigger"), Sense::click()));
    let group = ui.interact(rect, id, Sense::hover());

    let error = opts.state == AttachmentState::Error;
    let hv = trigger
        .as_ref()
        .map_or(0.0, |r| crate::motion::hover(ui, r.id, r.hovered()));
    let fill = lerp_color(t.colors.card, t.colors.card_hover, hv);
    let border = if error {
        t.colors.destructive
    } else {
        lerp_color(t.colors.border, t.colors.border_strong, hv)
    };
    ui.painter().rect_filled(rect, t.radius.rounding_md(), fill);
    ui.painter().rect_stroke(
        rect,
        t.radius.rounding_md(),
        Stroke::new(t.sizes.stroke, border),
        StrokeKind::Inside,
    );

    let ink = if error {
        t.colors.destructive
    } else {
        t.colors.foreground
    };
    let shimmer = matches!(
        opts.state,
        AttachmentState::Uploading | AttachmentState::Processing
    );
    let inner = rect.shrink(pad);
    let (media_rect, text_pos) = if vertical {
        let m = Rect::from_min_size(inner.min, vec2(inner.width(), media_side));
        (m, pos2(inner.left(), m.bottom() + pad))
    } else {
        let mx = if rtl {
            inner.right() - media_side
        } else {
            inner.left()
        };
        let m = Rect::from_min_size(
            pos2(mx, inner.center().y - media_side * 0.5),
            vec2(media_side, media_side),
        );
        let tx = if rtl {
            m.left() - pad - text_w
        } else {
            m.right() + pad
        };
        (m, pos2(tx, inner.center().y - text_h * 0.5))
    };
    paint_media(
        ui,
        t,
        opts.media,
        media_rect,
        if error {
            ink
        } else {
            t.colors.muted_foreground
        },
    );
    let title_x = if rtl {
        text_pos.x + text_w - title.size().x
    } else {
        text_pos.x
    };
    paint_text(ui, t, pos2(title_x, text_pos.y), &title, ink, shimmer);
    if let Some(d) = &desc {
        let dx = if rtl {
            text_pos.x + text_w - d.size().x
        } else {
            text_pos.x
        };
        ui.painter().galley(
            pos2(dx, text_pos.y + title.size().y),
            d.clone(),
            if error {
                t.colors.destructive
            } else {
                t.colors.muted_foreground
            },
        );
    }
    if let (AttachmentState::Uploading, Some(p)) = (opts.state, opts.progress) {
        let h = k.attachment_progress_height;
        let inset = t.radius.md + t.sizes.stroke;
        let span = (width - inset * 2.0).max(0.0);
        let y = rect.bottom() - h - t.sizes.stroke - t.spacing.half;
        let track = Rect::from_min_size(pos2(rect.left() + inset, y), vec2(span, h));
        ui.painter()
            .rect_filled(track, t.radius.full, t.colors.border);
        let fill_w = span * p.clamp(0.0, 1.0);
        let bar = if rtl {
            Rect::from_min_size(pos2(track.right() - fill_w, y), vec2(fill_w, h))
        } else {
            Rect::from_min_size(track.min, vec2(fill_w, h))
        };
        ui.painter()
            .rect_filled(bar, t.radius.full, t.colors.primary);
        // The bar is a named progress indicator with a number, so assistive
        // technology reads the percentage and not a picture of a bar.
        let pr = ui.interact(track, id.with("progress"), Sense::hover());
        crate::a11y::progress(&pr, &labels.upload_progress_name, Some(p));
        let text = crate::studio::labels::fill(
            &labels.progress_percent,
            &[("percent", &(p.clamp(0.0, 1.0) * 100.0).round().to_string())],
        );
        crate::a11y::node(&pr, move |n| n.set_value(text));
    }

    let mut actions = Vec::with_capacity(opts.actions.len());
    for (n, (glyph, name)) in opts.actions.iter().enumerate() {
        // On a tile the plate sits in the card's top corner, clear of the
        // thumbnail's glyph, which is centred in the media.
        let edge = if vertical { t.spacing.s1 } else { pad };
        let x = if rtl {
            rect.left() + edge + action_side * n as f32
        } else {
            rect.right() - edge - action_side * (n as f32 + 1.0)
        };
        let y = if vertical {
            rect.top() + edge
        } else {
            rect.center().y - action_side * 0.5
        };
        let r = Rect::from_min_size(pos2(x, y), vec2(action_side, action_side));
        let resp = ui.interact(r, id.with(("action", n)), Sense::click());
        let ahv = crate::motion::hover(ui, resp.id, resp.hovered());
        ui.painter().rect_filled(
            r,
            t.radius.rounding_sm(),
            if vertical {
                t.colors.card
            } else {
                Color32::TRANSPARENT
            },
        );
        ui.painter().rect_filled(
            r,
            t.radius.rounding_sm(),
            t.colors.row_hover.gamma_multiply(ahv),
        );
        ui.painter().text(
            r.center(),
            Align2::CENTER_CENTER,
            glyph,
            icons::font(t.typography.body),
            t.colors.subtle_foreground,
        );
        crate::a11y::button(&resp, name);
        crate::focus::ring(ui, &resp);
        actions.push(resp);
    }

    if let (Some(name), Some(r)) = (opts.trigger, trigger.as_ref()) {
        crate::a11y::button(r, name);
        if crate::focus::is_focus_visible(ui, r) {
            crate::focus::paint_ring(ui, rect, t.radius.rounding_md());
        }
        if r.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
    }
    let mut name = opts.title.to_owned();
    if let Some(d) = &desc_text {
        name.push_str(", ");
        name.push_str(d);
    }
    crate::a11y::describe(&group, Role::Group, &name);
    match opts.state {
        AttachmentState::Uploading | AttachmentState::Processing => crate::a11y::busy(&group),
        AttachmentState::Error => crate::a11y::invalid(&group),
        _ => {}
    }
    AttachmentResponse {
        response: group,
        trigger,
        actions,
    }
}

/// A fade over the edge of the row: `color` at the row's outer edge, clearing
/// toward its inside. `at_left` says which physical edge it covers.
fn fade(ui: &Ui, rect: Rect, color: Color32, at_left: bool) {
    let clear = color.gamma_multiply(0.0);
    let (a, b) = if at_left {
        (color, clear)
    } else {
        (clear, color)
    };
    let mut mesh = Mesh::default();
    mesh.colored_vertex(rect.left_top(), a);
    mesh.colored_vertex(rect.right_top(), b);
    mesh.colored_vertex(rect.right_bottom(), b);
    mesh.colored_vertex(rect.left_bottom(), a);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    ui.painter().add(Shape::mesh(mesh));
}

/// What a measured right-to-left row gets beyond its content, so it never wraps. It is not
/// content, so it never counts as hidden.
const RTL_SLACK: f32 = 1.0;

/// Width an unmeasured right-to-left row is laid out in, once.
const RTL_UNMEASURED_ROOM: f32 = 100_000.0;

fn group_inner<R>(
    ui: &mut Ui,
    t: &Tokens,
    id_salt: impl Hash + std::fmt::Debug,
    label: &str,
    passive: bool,
    fade_color: Color32,
    add: impl FnOnce(&mut Ui) -> R,
) -> InnerResponse<R> {
    let id = ui.make_persistent_id(id_salt);
    let rtl = crate::theme::is_rtl(ui.ctx());
    let step = t.studio.kit.attachment_width[0] + t.spacing.s2;
    let focus = passive.then(|| {
        let r = ui.interact(
            Rect::from_min_size(
                ui.cursor().min,
                vec2(ui.available_width(), t.studio.kit.attachment_height[0]),
            ),
            id.with("group"),
            Sense::focusable_noninteractive(),
        );
        crate::a11y::describe(&r, Role::Group, label);
        r
    });
    // Left and Right move the content the way the arrow points, so the keys
    // never swap. What changes under right-to-left is where the row starts: at
    // the right edge, with Home going there and End going to the left edge.
    let mut dx = 0.0;
    if let Some(r) = &focus {
        if r.has_focus() {
            let (to_start, to_end) = if rtl {
                (f32::NEG_INFINITY, f32::INFINITY)
            } else {
                (f32::INFINITY, f32::NEG_INFINITY)
            };
            ui.input_mut(|i| {
                if i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowLeft) {
                    dx = step;
                }
                if i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowRight) {
                    dx = -step;
                }
                if i.consume_key(egui::Modifiers::NONE, egui::Key::Home) {
                    dx = to_start;
                }
                if i.consume_key(egui::Modifiers::NONE, egui::Key::End) {
                    dx = to_end;
                }
            });
        }
    }
    let mut out = None;
    // Under right-to-left the row is laid out from the right edge. egui has no
    // right-to-left horizontal scroll, so the row gets the width it needed last
    // frame and a one-time offset to its right end.
    let width_key = id.with("content_width");
    let started_key = id.with("started");
    let view_w = ui.available_width();
    let known_w: f32 = ui.data(|d| d.get_temp(width_key)).unwrap_or(0.0);
    let area = egui::ScrollArea::horizontal()
        .id_salt(id.with("scroll"))
        .auto_shrink([false, true])
        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden);
    let started = ui
        .data(|d| d.get_temp::<bool>(started_key))
        .unwrap_or(false);
    let mut content_w = 0.0;
    let scroll = area.show(ui, |ui| {
        if dx != 0.0 {
            ui.scroll_with_delta(vec2(dx, 0.0));
        }
        if rtl {
            // The first frame has no measure yet: give it room to spare, so
            // nothing runs off the left edge of a bounded layout.
            let room = if known_w > 0.0 {
                known_w.max(view_w) + RTL_SLACK
            } else {
                RTL_UNMEASURED_ROOM
            };
            let size = vec2(room, ui.spacing().interact_size.y);
            let row = ui.allocate_ui_with_layout(
                size,
                egui::Layout::right_to_left(egui::Align::Center),
                |ui| {
                    ui.spacing_mut().item_spacing.x = t.spacing.s2;
                    out = Some(add(ui));
                },
            );
            content_w = row.response.rect.width();
            if !started && known_w > view_w {
                // Start at the right end, where a right-to-left row begins.
                let end = egui::Rect::from_min_size(
                    pos2(row.response.rect.right() - 1.0, row.response.rect.top()),
                    vec2(1.0, row.response.rect.height()),
                );
                ui.scroll_to_rect_animation(
                    end,
                    Some(egui::Align::RIGHT),
                    egui::style::ScrollAnimation::none(),
                );
                ui.data_mut(|d| d.insert_temp(started_key, true));
            }
        } else {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = t.spacing.s2;
                out = Some(add(ui));
            });
        }
    });
    if rtl && (content_w - known_w).abs() > 0.5 {
        ui.data_mut(|d| d.insert_temp(width_key, content_w));
        ui.ctx().request_repaint();
    }
    let rect = Rect::from_min_size(
        scroll.inner_rect.min,
        vec2(
            scroll.inner_rect.width(),
            scroll.content_size.y.min(scroll.inner_rect.height()),
        ),
    );
    let offset = scroll.state.clamped_offset().x;
    let slack = if rtl && known_w > 0.0 { RTL_SLACK } else { 0.0 };
    let max = (scroll.content_size.x - slack - rect.width()).max(0.0);
    let fade_w = t.studio.kit.fade_width;
    // The fades follow what is hidden at each physical edge.
    if offset > 0.5 {
        let side = Rect::from_min_size(rect.min, vec2(fade_w, rect.height()));
        fade(ui, side, fade_color, true);
    }
    if offset < max - 0.5 {
        let side = Rect::from_min_size(
            pos2(rect.right() - fade_w, rect.top()),
            vec2(fade_w, rect.height()),
        );
        fade(ui, side, fade_color, false);
    }
    if let Some(r) = &focus {
        if crate::focus::is_focus_visible(ui, r) {
            crate::focus::paint_ring(ui, rect, t.radius.rounding_md());
        }
    }
    InnerResponse::new(
        out.expect("the group body always runs"),
        scroll_response(ui, id, rect),
    )
}

/// How the items of an [`attachment_group`] are used.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum AttachmentGroupMode {
    /// Display only: no trigger and no actions. The row itself is the Tab
    /// stop.
    Passive,
    /// The items have triggers or actions. Tab reaches each one.
    #[default]
    Interactive,
}

/// Lay attachments out in one horizontally scrolling row that fades at the
/// edges that can still scroll. `add` draws the cards, usually with
/// [`attachment`]; `label` names the row for assistive technology.
///
/// # Keyboard
///
/// With [`AttachmentGroupMode::Passive`] items (no trigger, no actions) the
/// row itself is the Tab stop, a named `Role::Group`. Left and Right scroll
/// it by one full-size card in the direction of the arrow, and Home and End
/// jump to the start and end of the row; under right-to-left the row starts
/// at the right edge, so Home goes right and End goes left. With
/// [`AttachmentGroupMode::Interactive`] items, Tab reaches each trigger and
/// action instead, and the row is a named `Role::Group`.
///
/// ```
/// # use tokito_ui::studio::*;
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// let _ = attachment_group(ui, &t, "files", "Attachments", AttachmentGroupMode::Passive, |ui| {
///     let _ = attachment(ui, &t, "a", AttachmentOptions::new("report.pdf"));
///     let _ = attachment(ui, &t, "b", AttachmentOptions::new("data.csv"));
/// });
/// # });
/// ```
pub fn attachment_group<R>(
    ui: &mut Ui,
    t: &Tokens,
    id_salt: impl Hash + std::fmt::Debug,
    label: &str,
    mode: AttachmentGroupMode,
    add: impl FnOnce(&mut Ui) -> R,
) -> InnerResponse<R> {
    attachment_group_over(ui, t, id_salt, label, mode, t.colors.background, add)
}

/// [`attachment_group`] whose edge fade matches the surface it sits on.
pub(crate) fn attachment_group_over<R>(
    ui: &mut Ui,
    t: &Tokens,
    id_salt: impl Hash + std::fmt::Debug,
    label: &str,
    mode: AttachmentGroupMode,
    fade_color: Color32,
    add: impl FnOnce(&mut Ui) -> R,
) -> InnerResponse<R> {
    if mode == AttachmentGroupMode::Passive {
        return group_inner(ui, t, id_salt, label, true, fade_color, add);
    }
    let id = ui.make_persistent_id(&id_salt);
    crate::a11y::group(ui, id.with("named"), Role::Group, label, |ui| {
        group_inner(ui, t, id_salt, label, false, fade_color, add)
    })
    .inner
}

fn scroll_response(ui: &Ui, id: Id, rect: Rect) -> Response {
    ui.interact(rect, id.with("area"), Sense::hover())
}
