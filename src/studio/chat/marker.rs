//! Markers: the quiet one-row notes between messages, such as a status line,
//! a dated separator or a checkpoint with a Restore button.
//!
//! Reach for [`marker`] when something happened in the conversation that is
//! not a message. For a tool step with an icon in the message gutter, see
//! [`chat_event`](super::chat_event).

use super::shimmer::{one_line, paint_text};
use crate::studio::labels::{fill, StudioLabels};
use crate::tokens::Tokens;
use crate::{icons, lerp_color};
use egui::{pos2, vec2, Align2, Rect, Response, Role, Sense, Stroke, Ui};
use std::hash::Hash;

/// The layout of a [`marker`], after shadcn's Marker.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum MarkerVariant {
    /// An inline marker for status, notes and actions.
    #[default]
    Default,
    /// The default marker with a hairline under the row.
    Border,
    /// A centred label with a rule on each side, for dates and section
    /// breaks. A checkpoint is a separator with an action.
    Separator,
}

/// The decorative icon slot of a [`marker`]. It is never exposed to
/// assistive technology: the text carries the meaning.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum MarkerIcon<'a> {
    /// No icon. This is the default.
    #[default]
    None,
    /// A Phosphor glyph, such as `ph::CHECK`. It mirrors under
    /// right-to-left when it is a directional icon.
    Glyph(&'a str),
    /// A spinner. Under reduced motion it holds still.
    Spinner,
}

/// Whether the icon sits before the text or above it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum MarkerLayout {
    /// The icon sits before the text. This is the default.
    #[default]
    Inline,
    /// The icon sits above the text, centred. It has no effect without an
    /// icon.
    Stacked,
}

#[derive(Clone, Debug)]
enum Activation<'a> {
    None,
    Button,
    Link(&'a str),
}

/// Options for [`marker`].
#[must_use]
#[non_exhaustive]
pub struct MarkerOptions<'a> {
    text: &'a str,
    variant: MarkerVariant,
    icon: MarkerIcon<'a>,
    layout: MarkerLayout,
    status: bool,
    shimmer: bool,
    activation: Activation<'a>,
    action: Option<(&'a str, &'a str)>,
    aligned: bool,
    trailing: Option<&'a str>,
}

impl<'a> MarkerOptions<'a> {
    /// Start a [`MarkerVariant::Default`] marker with its `text`: no icon,
    /// not a status, not shimmering, not clickable and with no action.
    pub fn new(text: &'a str) -> Self {
        Self {
            text,
            variant: MarkerVariant::Default,
            icon: MarkerIcon::None,
            layout: MarkerLayout::Inline,
            status: false,
            shimmer: false,
            activation: Activation::None,
            action: None,
            aligned: false,
            trailing: None,
        }
    }
    /// Set the layout of the row.
    pub fn variant(mut self, variant: MarkerVariant) -> Self {
        self.variant = variant;
        self
    }
    /// Set the decorative icon.
    pub fn icon(mut self, icon: MarkerIcon<'a>) -> Self {
        self.icon = icon;
        self
    }
    /// Set whether the icon sits before the text or above it.
    pub fn layout(mut self, layout: MarkerLayout) -> Self {
        self.layout = layout;
        self
    }
    /// Announce changes politely: the marker becomes a `Role::Status` live
    /// region. Use it for streaming and in-progress text.
    pub fn status(mut self, status: bool) -> Self {
        self.status = status;
        self
    }
    /// Sweep a highlight across the text while content streams.
    pub fn shimmer(mut self, shimmer: bool) -> Self {
        self.shimmer = shimmer;
        self
    }
    /// Make the whole marker a button.
    pub fn button(mut self) -> Self {
        self.activation = Activation::Button;
        self
    }
    /// Make the whole marker a link that opens `url` in a new tab.
    pub fn link(mut self, url: &'a str) -> Self {
        self.activation = Activation::Link(url);
        self
    }
    /// A small button after the text, for example `("Restore", "Restore to
    /// this checkpoint")`. The second string is its accessible name.
    pub fn action(mut self, label: &'a str, name: &'a str) -> Self {
        self.action = Some((label, name));
        self
    }
    /// Start the marker at the text column of the messages above it.
    pub fn aligned_with_messages(mut self, aligned: bool) -> Self {
        self.aligned = aligned;
        self
    }
    /// Quiet text after the main text, such as an elapsed time.
    pub fn trailing(mut self, text: &'a str) -> Self {
        self.trailing = Some(text);
        self
    }
}

/// What [`marker`] returns.
#[must_use]
pub struct MarkerResponse {
    /// The marker. A button or link marker reports its clicks here.
    pub response: Response,
    /// The action button, when the marker has one.
    pub action: Option<Response>,
}

/// Draw an inline status, system note, bordered row or labelled separator in
/// a conversation. It returns the marker's response and, when
/// [`MarkerOptions::action`] was set, the action button's.
///
/// # Keyboard
///
/// A button or link marker is one Tab stop with a focus ring; Enter and Space
/// activate it (WAI-ARIA Button and Link patterns). A link opens its URL in a
/// new tab. The action button is its own Tab stop. A plain marker takes no
/// focus.
///
/// # Accessibility
///
/// A plain marker is a `Role::Label` named by its text and its trailing text
/// ("Explored 4 files · 3s").
/// [`status`](MarkerOptions::status) makes it a polite live `Role::Status`,
/// busy when the icon is a spinner. A button marker is a `Role::Button`; a
/// link marker is a `Role::Link` named "name (opens in a new tab)". A labelled
/// separator is read as its text, not as a separator, so the label is
/// announced. The icon is decorative. The action is a `Role::Button` named by
/// its second string.
///
/// ```
/// # use tokito_ui::{icons::ph, studio::*};
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// let m = marker(ui, &t, "checked", MarkerOptions::new("Explored 4 files").icon(MarkerIcon::Glyph(ph::CHECK)));
/// assert!(!m.response.clicked());
/// # });
/// ```
pub fn marker(
    ui: &mut Ui,
    t: &Tokens,
    id_salt: impl Hash + std::fmt::Debug,
    opts: MarkerOptions<'_>,
) -> MarkerResponse {
    let id = ui.make_persistent_id(id_salt);
    let font = egui::TextStyle::Body.resolve(ui.style());
    let font = egui::FontId::new(t.typography.label, font.family);
    let icon_size = t.typography.label;
    let gap = t.spacing.s2;
    let rtl = crate::theme::is_rtl(ui.ctx());
    let inset = if opts.aligned {
        t.studio.kit.avatar_sm + t.spacing.s3
    } else {
        0.0
    };
    let full_w = ui.available_width();
    let has_icon = !matches!(opts.icon, MarkerIcon::None);
    let stacked = opts.layout == MarkerLayout::Stacked && has_icon;
    let separator = opts.variant == MarkerVariant::Separator;

    let action_font = egui::FontId::new(t.typography.small, egui::FontFamily::Proportional);
    let action_galley = opts
        .action
        .map(|(label, _)| one_line(ui, label, action_font.clone(), full_w));
    let action_w = action_galley.as_ref().map_or(0.0, |g| {
        crate::focus::target(t, vec2(g.size().x + t.spacing.s3 * 2.0, 0.0)).x
    });
    let trailing_galley = opts
        .trailing
        .map(|text| one_line(ui, &format!(" · {text}"), font.clone(), full_w));
    let trailing_w = trailing_galley.as_ref().map_or(0.0, |g| g.size().x);
    let icon_w = if has_icon && !stacked {
        icon_size + gap
    } else {
        0.0
    };
    let room =
        (full_w - inset - icon_w - trailing_w - action_w - if action_w > 0.0 { gap } else { 0.0 })
            .max(0.0);
    let text_galley = if separator {
        one_line(ui, opts.text, font.clone(), room)
    } else {
        super::shimmer::wrapped(ui, opts.text, font.clone(), room)
    };
    let text_size = text_galley.size();

    let content_h = if stacked {
        icon_size + gap + text_size.y
    } else {
        text_size.y.max(icon_size)
    };
    let row_h = content_h
        .max(t.studio.kit.marker_height)
        .max(if action_galley.is_some() {
            t.sizes.target_size
        } else {
            0.0
        });
    let border_h = if opts.variant == MarkerVariant::Border {
        t.sizes.stroke
    } else {
        0.0
    };
    let sense = if matches!(opts.activation, Activation::None) {
        Sense::hover()
    } else {
        Sense::click()
    };
    let (rect, _) = ui.allocate_exact_size(vec2(full_w, row_h + border_h), Sense::hover());
    let row = Rect::from_min_size(rect.min, vec2(full_w, row_h));
    let response = ui.interact(row, id, sense);

    let ink = if matches!(opts.activation, Activation::None) {
        t.colors.muted_foreground
    } else {
        t.colors.subtle_foreground
    };
    let hv = if sense == Sense::hover() {
        0.0
    } else {
        crate::motion::hover(ui, response.id, response.hovered())
    };
    let ink = lerp_color(ink, t.colors.foreground, hv);

    // Lay the pieces out left to right (mirrored under RTL) from a start x.
    let (start, dir) = if rtl {
        (row.right() - inset, -1.0)
    } else {
        (row.left() + inset, 1.0)
    };
    let at = |x: f32, w: f32| if rtl { x - w } else { x };
    let cy = row.center().y;
    let paint_icon = |center: egui::Pos2| match opts.icon {
        MarkerIcon::None => {}
        MarkerIcon::Glyph(glyph) => {
            ui.painter().text(
                center,
                Align2::CENTER_CENTER,
                crate::theme::directional_icon(ui.ctx(), glyph),
                icons::font(icon_size),
                ink,
            );
        }
        MarkerIcon::Spinner => {
            crate::components::paint_spinner(ui, t, center, icon_size, t.colors.primary);
        }
    };

    let action = if separator {
        let group_w =
            icon_w + text_size.x + trailing_w + if action_w > 0.0 { gap + action_w } else { 0.0 };
        let rule_gap = t.studio.kit.marker_rule_inset;
        let side = ((full_w - group_w) * 0.5 - rule_gap).max(0.0);
        let stroke = Stroke::new(t.sizes.stroke, t.colors.surface_edge());
        let left = row.left();
        ui.painter().hline(left..=left + side, cy, stroke);
        ui.painter()
            .hline(row.right() - side..=row.right(), cy, stroke);
        let mut x = row.center().x - group_w * 0.5;
        if rtl {
            x = row.center().x + group_w * 0.5;
        }
        if has_icon {
            paint_icon(pos2(x + dir * icon_size * 0.5, cy));
            x += dir * icon_w;
        }
        paint_text(
            ui,
            t,
            pos2(at(x, text_size.x), cy - text_size.y * 0.5),
            &text_galley,
            ink,
            opts.shimmer,
        );
        x += dir * text_size.x;
        if let Some(g) = &trailing_galley {
            ui.painter().galley(
                pos2(at(x, g.size().x), cy - g.size().y * 0.5),
                g.clone(),
                t.colors.muted_foreground,
            );
            x += dir * trailing_w;
        }
        opts.action
            .zip(action_galley.clone())
            .map(|((_, name), g)| {
                x += dir * gap;
                action_button(
                    ui,
                    t,
                    id,
                    at(x, action_w),
                    action_w,
                    cy,
                    &g,
                    name,
                    row.height(),
                )
            })
    } else {
        let mut x = start;
        if stacked {
            let cx = row.center().x;
            paint_icon(pos2(cx, row.top() + icon_size * 0.5));
            paint_text(
                ui,
                t,
                pos2(cx - text_size.x * 0.5, row.top() + icon_size + gap),
                &text_galley,
                ink,
                opts.shimmer,
            );
        } else {
            if has_icon {
                paint_icon(pos2(x + dir * icon_size * 0.5, cy));
                x += dir * icon_w;
            }
            paint_text(
                ui,
                t,
                pos2(at(x, text_size.x), cy - text_size.y * 0.5),
                &text_galley,
                ink,
                opts.shimmer,
            );
            x += dir * text_size.x;
            if let Some(g) = &trailing_galley {
                ui.painter().galley(
                    pos2(at(x, g.size().x), cy - g.size().y * 0.5),
                    g.clone(),
                    t.colors.muted_foreground,
                );
            }
        }
        if border_h > 0.0 {
            ui.painter().hline(
                row.left()..=row.right(),
                row.bottom() + border_h * 0.5,
                Stroke::new(t.sizes.stroke, t.colors.surface_edge()),
            );
        }
        opts.action.zip(action_galley).map(|((_, name), g)| {
            let ax = if rtl {
                row.left()
            } else {
                row.right() - action_w
            };
            action_button(ui, t, id, ax, action_w, cy, &g, name, row.height())
        })
    };
    if matches!(opts.activation, Activation::Link(_) | Activation::Button)
        && crate::focus::is_focus_visible(ui, &response)
    {
        crate::focus::paint_ring(ui, row, t.radius.rounding_sm());
    }
    if let Activation::Link(url) = opts.activation {
        if response.clicked() {
            ui.ctx().open_url(egui::OpenUrl::new_tab(url));
        }
    }
    if response.hovered() && !matches!(opts.activation, Activation::None) {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    describe(&response, &opts);
    MarkerResponse { response, action }
}

fn describe(response: &Response, opts: &MarkerOptions<'_>) {
    let mut name = opts.text.to_owned();
    if let Some(trailing) = opts.trailing {
        name.push_str(" · ");
        name.push_str(trailing);
    }
    match opts.activation {
        Activation::None => {
            let role = if opts.status {
                Role::Status
            } else {
                Role::Label
            };
            crate::a11y::describe(response, role, &name);
        }
        Activation::Button => crate::a11y::button(response, &name),
        Activation::Link(_) => {
            let labels = StudioLabels::get(&response.ctx);
            crate::a11y::link(
                response,
                &fill(&labels.opens_in_new_tab, &[("name", &name)]),
            );
        }
    }
    if opts.status {
        crate::a11y::node(response, |n| n.set_live(egui::accesskit::Live::Polite));
        if matches!(opts.icon, MarkerIcon::Spinner) {
            crate::a11y::busy(response);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn action_button(
    ui: &mut Ui,
    t: &Tokens,
    id: egui::Id,
    x: f32,
    w: f32,
    cy: f32,
    galley: &std::sync::Arc<egui::Galley>,
    name: &str,
    row_h: f32,
) -> Response {
    let h = row_h.min(t.sizes.control_sm).max(t.sizes.target_size);
    let rect = Rect::from_min_size(pos2(x, cy - h * 0.5), vec2(w, h));
    let r = ui.interact(rect, id.with("action"), Sense::click());
    let hv = crate::motion::hover(ui, r.id, r.hovered());
    ui.painter().rect_filled(
        rect,
        t.radius.rounding_sm(),
        t.colors.card_hover.gamma_multiply(hv),
    );
    ui.painter().rect_stroke(
        rect,
        t.radius.rounding_sm(),
        Stroke::new(t.sizes.stroke, t.colors.border),
        egui::StrokeKind::Inside,
    );
    ui.painter().galley(
        pos2(
            rect.center().x - galley.size().x * 0.5,
            rect.center().y - galley.size().y * 0.5,
        ),
        galley.clone(),
        t.colors.foreground,
    );
    crate::a11y::button(&r, name);
    crate::focus::ring(ui, &r);
    r
}
