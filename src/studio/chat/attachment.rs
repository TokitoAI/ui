use super::shimmer::{one_line, paint_text};
use crate::components::AvatarPicture;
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
    Idle,
    /// Bytes are on their way. The title shimmers.
    Uploading,
    /// Bytes arrived and are being processed. The title shimmers.
    Processing,
    /// Failed. Put the reason in the description: colour is not the only cue.
    Error,
    #[default]
    Done,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum AttachmentSize {
    #[default]
    Default,
    Sm,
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
    pub fn media(mut self, media: AttachmentMedia<'a>) -> Self {
        self.media = media;
        self
    }
    pub fn state(mut self, state: AttachmentState) -> Self {
        self.state = state;
        self
    }
    pub fn size(mut self, size: AttachmentSize) -> Self {
        self.size = size;
        self
    }
    pub fn orientation(mut self, orientation: AttachmentOrientation) -> Self {
        self.orientation = orientation;
        self
    }
    /// `0.0..=1.0`, drawn while uploading.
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
    pub response: Response,
    pub trigger: Option<Response>,
    /// One response per action, in the order they were added.
    pub actions: Vec<Response>,
}

fn state_text(state: AttachmentState) -> Option<&'static str> {
    match state {
        AttachmentState::Uploading => Some("Uploading"),
        AttachmentState::Processing => Some("Processing"),
        AttachmentState::Error => Some("Failed"),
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
                Stroke::new(t.sizes.stroke, t.colors.border),
                StrokeKind::Inside,
            );
        }
    }
}

/// A file or image: media, name, metadata, optional actions and upload state.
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
    let desc_text = opts.description.or_else(|| state_text(opts.state));
    let desc = desc_text.map(|d| one_line(ui, d, desc_font, text_w));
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
        let y = rect.bottom() - h - t.sizes.stroke;
        let track = Rect::from_min_size(pos2(rect.left() + inset, y), vec2(span, h));
        ui.painter()
            .rect_filled(track, t.radius.full, t.colors.muted);
        let fill_w = span * p.clamp(0.0, 1.0);
        let bar = if rtl {
            Rect::from_min_size(pos2(track.right() - fill_w, y), vec2(fill_w, h))
        } else {
            Rect::from_min_size(track.min, vec2(fill_w, h))
        };
        ui.painter()
            .rect_filled(bar, t.radius.full, t.colors.primary);
    }

    let mut actions = Vec::with_capacity(opts.actions.len());
    for (n, (glyph, name)) in opts.actions.iter().enumerate() {
        let x = if vertical {
            if rtl {
                rect.left() + pad + action_side * n as f32
            } else {
                rect.right() - pad - action_side * (n as f32 + 1.0)
            }
        } else if rtl {
            rect.left() + pad + action_side * n as f32
        } else {
            rect.right() - pad - action_side * (n as f32 + 1.0)
        };
        let y = if vertical {
            rect.top() + pad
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
                t.colors.card.gamma_multiply(1.0)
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
    if let Some(d) = desc_text {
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

fn fade(ui: &Ui, rect: Rect, color: Color32, towards_right: bool) {
    let clear = color.gamma_multiply(0.0);
    let (a, b) = if towards_right {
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

/// A horizontally scrolling row of attachments that snaps to items and fades
/// at the edges that can still scroll.
///
/// With `passive` attachments (no trigger, no actions) the row itself is the
/// Tab stop, a named group that scrolls with Left, Right, Home and End
/// (swapped under right-to-left). With interactive ones, Tab reaches each item
/// and brings it into view.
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
    let area = ui.max_rect();
    let _ = area;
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
    let mut dx = 0.0;
    if let Some(r) = &focus {
        if r.has_focus() {
            let left = if rtl {
                egui::Key::ArrowRight
            } else {
                egui::Key::ArrowLeft
            };
            let right = if rtl {
                egui::Key::ArrowLeft
            } else {
                egui::Key::ArrowRight
            };
            ui.input_mut(|i| {
                if i.consume_key(egui::Modifiers::NONE, left) {
                    dx = step;
                }
                if i.consume_key(egui::Modifiers::NONE, right) {
                    dx = -step;
                }
                if i.consume_key(egui::Modifiers::NONE, egui::Key::Home) {
                    dx = f32::INFINITY;
                }
                if i.consume_key(egui::Modifiers::NONE, egui::Key::End) {
                    dx = f32::NEG_INFINITY;
                }
            });
        }
    }
    let mut out = None;
    let scroll = egui::ScrollArea::horizontal()
        .id_salt(id.with("scroll"))
        .auto_shrink([false, true])
        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
        .show(ui, |ui| {
            if dx != 0.0 {
                ui.scroll_with_delta(vec2(dx, 0.0));
            }
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = t.spacing.s2;
                out = Some(add(ui));
            });
        });
    let rect = Rect::from_min_size(
        scroll.inner_rect.min,
        vec2(
            scroll.inner_rect.width(),
            scroll.content_size.y.min(scroll.inner_rect.height()),
        ),
    );
    let offset = scroll.state.clamped_offset().x;
    let max = (scroll.content_size.x - rect.width()).max(0.0);
    let fade_w = t.studio.kit.fade_width;
    if offset > 0.5 {
        let side = Rect::from_min_size(rect.min, vec2(fade_w, rect.height()));
        let side = if rtl {
            Rect::from_min_size(
                pos2(rect.right() - fade_w, rect.top()),
                vec2(fade_w, rect.height()),
            )
        } else {
            side
        };
        fade(ui, side, fade_color, rtl);
    }
    if offset < max - 0.5 {
        let side = Rect::from_min_size(
            pos2(rect.right() - fade_w, rect.top()),
            vec2(fade_w, rect.height()),
        );
        let side = if rtl {
            Rect::from_min_size(rect.min, vec2(fade_w, rect.height()))
        } else {
            side
        };
        fade(ui, side, fade_color, !rtl);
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

/// See [`attachment_group`] above: the row of attachments, wrapped in a named
/// group when the items are interactive.
pub fn attachment_group<R>(
    ui: &mut Ui,
    t: &Tokens,
    id_salt: impl Hash + std::fmt::Debug,
    label: &str,
    passive: bool,
    add: impl FnOnce(&mut Ui) -> R,
) -> InnerResponse<R> {
    attachment_group_over(ui, t, id_salt, label, passive, t.colors.background, add)
}

/// [`attachment_group`] whose edge fade matches the surface it sits on.
pub(crate) fn attachment_group_over<R>(
    ui: &mut Ui,
    t: &Tokens,
    id_salt: impl Hash + std::fmt::Debug,
    label: &str,
    passive: bool,
    fade_color: Color32,
    add: impl FnOnce(&mut Ui) -> R,
) -> InnerResponse<R> {
    if passive {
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
