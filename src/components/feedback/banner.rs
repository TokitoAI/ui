//! Full-width callouts for a page-level state.
//!
//! [`banner`] draws a tinted panel with an icon, a title and a wrapped body.
//! [`action_banner`] adds one button, and [`action_banner_with`] adds a
//! secondary button and a dismiss button, reporting clicks in a
//! [`BannerResponse`]. [`BannerKind`] picks the accent colour. Reach for a
//! banner for one state of the whole page ("Offline", "Sign in to see live
//! prices"). For a message inside a block of content use an
//! [`alert`](crate::components::alert).

use crate::components::*;
use crate::icons;
use crate::tokens::Tokens;
use egui::{pos2, vec2, Align, Color32, Layout, Response, RichText, Sense, Stroke, TextStyle, Ui};

/// The tone of a [`banner`], which picks its accent colour.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum BannerKind {
    /// A positive or ready state, in the `success` colour.
    Success,
    /// An error or blocking state, in the `destructive` colour.
    Danger,
    /// A caution, in the `warning` colour.
    Warning,
    /// Information, in the `info` colour on a banner and the `subtle_foreground`
    /// grey on a chip, pill, status dot or status badge.
    Info,
    /// Brand emphasis, in the `primary` colour (a healthy or best-choice state
    /// in a data table, such as plenty of stock).
    Accent,
}

/// A full-width status callout: a leading icon, a bold `title`, and a wrapped
/// muted `body` line, on a tinted panel.
///
/// `kind` sets the accent colour; `glyph` is the leading [`icons::ph`] icon.
/// The banner fills the available width and sizes its height to the wrapped
/// title and body. It has no buttons: use [`action_banner`] for those.
///
/// The banner is reported as a group named "title. body".
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// # use tokito_ui::{components::*, icons::ph};
/// let t = tokito_ui::theme::tokens(ui.ctx());
/// banner(ui,&t,BannerKind::Info,ph::INFO,"Offline","Changes are saved locally.");
/// # });
/// ```
pub fn banner(
    ui: &mut Ui,
    t: &Tokens,
    kind: BannerKind,
    glyph: &str,
    title: &str,
    body: &str,
) -> Response {
    let accent = banner_accent(t, kind);
    let pad = t.spacing.s3;
    let icon_box = t.spacing.s5 - t.spacing.half;
    let width = ui.available_width();
    let text_left = pad + icon_box + t.spacing.s2_5;

    let rtl = crate::theme::is_rtl(ui.ctx());
    let title_galley = ui.painter().layout(
        title.to_owned(),
        TextStyle::Body.resolve(ui.style()),
        t.colors.foreground,
        (width - text_left - pad).max(t.spacing.s7),
    );
    let body_galley = ui.painter().layout(
        body.to_owned(),
        TextStyle::Small.resolve(ui.style()),
        t.colors.subtle_foreground,
        (width - text_left - pad).max(t.spacing.s7),
    );
    let title_h = title_galley.size().y;
    let content_h = title_h + (t.spacing.s1 - t.sizes.stroke) + body_galley.size().y;
    let height = (content_h + pad * 2.0).max(icon_box + pad * 2.0);

    let (rect, response) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    ui.painter().rect_filled(
        rect,
        t.radius.rounding_md(),
        accent.gamma_multiply(t.opacity.banner),
    );
    ui.painter().rect_stroke(
        rect.shrink(t.sizes.stroke * 0.5),
        t.radius.rounding_md(),
        Stroke::new(
            t.sizes.stroke,
            accent.gamma_multiply(t.opacity.banner_border),
        ),
        egui::StrokeKind::Outside,
    );
    ui.painter().text(
        pos2(
            if rtl {
                rect.right() - pad - icon_box / 2.
            } else {
                rect.left() + pad + icon_box / 2.0
            },
            rect.top() + pad + icon_box / 2.0,
        ),
        egui::Align2::CENTER_CENTER,
        glyph,
        icons::font(t.sizes.icon_button),
        accent,
    );
    crate::a11y::describe(&response, egui::Role::Group, &format!("{title}. {body}"));
    let tx = |w| {
        if rtl {
            rect.right() - text_left - w
        } else {
            rect.left() + text_left
        }
    };
    let ty = rect.top() + (height - content_h) / 2.0;
    ui.painter().galley(
        pos2(tx(title_galley.size().x), ty),
        title_galley,
        t.colors.foreground,
    );
    ui.painter().galley(
        pos2(
            tx(body_galley.size().x),
            ty + title_h + (t.spacing.s1 - t.sizes.stroke),
        ),
        body_galley,
        t.colors.subtle_foreground,
    );
    response
}

/// The width [`banner_actions`] takes, from the buttons' own sizing.
fn banner_actions_width(ui: &Ui, t: &Tokens, actions: BannerActions<'_>) -> f32 {
    let spacing = ui.spacing().item_spacing.x;
    let mut widths = Vec::new();
    if actions.dismissible {
        widths.push(t.spacing.s5);
    }
    if let Some((_, label)) = actions.primary {
        let galley = button_galley(ui, t, ButtonKind::Primary, None, label);
        widths.push(icon_text_button_width(
            t,
            None,
            &galley,
            t.feedback.banner_button_height,
        ));
    }
    if let Some(label) = actions.secondary {
        let galley = button_galley(ui, t, ButtonKind::Secondary, None, label);
        widths.push(label_text_button_width(t, None, &galley));
    }
    widths.iter().sum::<f32>() + spacing * widths.len().saturating_sub(1) as f32
}

/// An [`action_banner_with`]'s controls, laid out from the right edge: the
/// dismiss ✕, the primary action, then the secondary one.
fn banner_actions(ui: &mut Ui, t: &Tokens, actions: BannerActions<'_>) -> BannerResponse {
    let mut out = BannerResponse::default();
    let rtl = ui.layout().prefer_right_to_left();
    let mut controls: Vec<u8> = Vec::new();
    if actions.dismissible {
        controls.push(0);
    }
    if actions.primary.is_some() {
        controls.push(1);
    }
    if actions.secondary.is_some() {
        controls.push(2);
    }
    if !rtl {
        controls.reverse();
    }
    for control in controls {
        match control {
            0 => {
                let dismiss = icon_button(
                    ui,
                    t,
                    icons::ph::X,
                    t.spacing.s5,
                    t.colors.subtle_foreground,
                );
                dismiss.widget_info(|| crate::a11y::labelled(egui::Role::Button, true, "Dismiss"));
                out.dismissed = dismiss.on_hover_text("Dismiss").clicked();
            }
            1 => {
                if let Some((icon, label)) = actions.primary {
                    out.primary = icon_text_button(
                        ui,
                        t,
                        ButtonKind::Primary,
                        icon,
                        label,
                        t.feedback.banner_button_height,
                    )
                    .clicked();
                }
            }
            _ => {
                if let Some(label) = actions.secondary {
                    out.secondary = text_button(
                        ui,
                        t,
                        ButtonKind::Secondary,
                        label,
                        t.feedback.banner_button_height,
                    )
                    .clicked();
                }
            }
        }
    }
    out
}

// ---------------------------------------------------------------------------
// data display: status badge, skeleton, spinner, number input, result row,
// action banner, empty panel
// ---------------------------------------------------------------------------

/// The accent colour a [`BannerKind`] maps to, shared by the tone-aware
/// data-display primitives below.
pub(crate) fn kind_accent(t: &Tokens, kind: BannerKind) -> Color32 {
    match kind {
        BannerKind::Success => t.colors.success,
        BannerKind::Danger => t.colors.destructive,
        BannerKind::Warning => t.colors.warning,
        BannerKind::Info => t.colors.subtle_foreground,
        BannerKind::Accent => t.colors.primary,
    }
}

/// The accent colour of a banner of `kind`: [`kind_accent`], except that an
/// info banner takes the `info` colour instead of the neutral grey.
pub(crate) fn banner_accent(t: &Tokens, kind: BannerKind) -> Color32 {
    match kind {
        BannerKind::Info => t.colors.info,
        _ => kind_accent(t, kind),
    }
}

/// A full-width, tone-tinted callout with an optional trailing action
/// button: leading icon, bold `title`, a muted `body`, and, when
/// `action` is `Some((icon, label))`, a primary [`icon_text_button`] on the
/// right. For one concise page-level state ("Sign in to see live prices")
/// that has a single fix; per-item states belong next to their item.
///
/// Returns `true` on the frame the action is clicked. [`action_banner_with`]
/// adds a secondary action and a dismiss button.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// # use tokito_ui::{components::*, icons::ph};
/// let t = tokito_ui::theme::tokens(ui.ctx());
/// action_banner(ui,&t,BannerKind::Info,ph::INFO,"Offline","Changes are saved locally.",Some((ph::CHECK,"Retry")));
/// # });
/// ```
pub fn action_banner(
    ui: &mut Ui,
    t: &Tokens,
    kind: BannerKind,
    glyph: &str,
    title: &str,
    body: &str,
    action: Option<(&str, &str)>,
) -> bool {
    action_banner_with(
        ui,
        t,
        kind,
        glyph,
        title,
        body,
        BannerActions {
            primary: action,
            ..BannerActions::default()
        },
    )
    .primary
}

/// The trailing controls of an [`action_banner_with`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
#[must_use]
pub struct BannerActions<'a> {
    /// A primary [`icon_text_button`]: `(glyph, label)`.
    pub primary: Option<(&'a str, &'a str)>,
    /// A quieter [`text_button`] left of the primary one.
    pub secondary: Option<&'a str>,
    /// A trailing close button (named "Dismiss"). The caller remembers the
    /// dismissal and stops drawing the banner.
    pub dismissible: bool,
}

/// What was clicked on an [`action_banner_with`] this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[must_use]
pub struct BannerResponse {
    /// `true` on the frame the primary button was clicked.
    pub primary: bool,
    /// `true` on the frame the secondary button was clicked.
    pub secondary: bool,
    /// `true` on the frame the close button was clicked.
    pub dismissed: bool,
}

/// [`action_banner`] with up to two actions and an optional dismiss ✕: a
/// page-level callout for a state that has a fix ("Sign in") and that the
/// person may put away once read.
///
/// The text wraps in what the actions leave (from the buttons' own sizing),
/// so a narrow window wraps the body instead of pushing the buttons
/// out of the banner, and the actions centre on the row the text made. The
/// banner is as tall as its text, whatever room it is given.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// # use tokito_ui::{components::*, icons::ph};
/// let t = tokito_ui::theme::tokens(ui.ctx());
/// let mut actions = BannerActions::default();
/// actions.primary = Some((ph::ARROW_CLOCKWISE, "Retry"));
/// actions.dismissible = true;
/// let out = action_banner_with(
///     ui,
///     &t,
///     BannerKind::Warning,
///     ph::WARNING,
///     "Offline",
///     "Changes are saved locally.",
///     actions,
/// );
/// if out.dismissed {
///     // stop drawing the banner
/// }
/// # });
/// ```
///
/// # Accessibility
///
/// The whole banner is a group named "Notification actions". The dismiss button
/// is a button named "Dismiss"; the other buttons are named by their labels.
#[allow(clippy::too_many_arguments)]
pub fn action_banner_with(
    ui: &mut Ui,
    t: &Tokens,
    kind: BannerKind,
    glyph: &str,
    title: &str,
    body: &str,
    actions: BannerActions<'_>,
) -> BannerResponse {
    let accent = banner_accent(t, kind);
    let mut out = BannerResponse::default();
    let frame = egui::Frame::new()
        .fill(accent.gamma_multiply(t.opacity.notice))
        .stroke(Stroke::new(
            t.sizes.stroke,
            accent.gamma_multiply(t.opacity.notice_border),
        ))
        .corner_radius(t.radius.rounding_md())
        .inner_margin(egui::Margin::symmetric(
            t.spacing.s3_5 as i8,
            t.spacing.s2_5 as i8,
        ))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            // How wide the actions are, so the text wraps before them.
            let actions_w = banner_actions_width(ui, t, actions);
            let has_actions = actions.primary.is_some() || actions.secondary.is_some();
            let gap = if has_actions || actions.dismissible {
                t.spacing.s3
            } else {
                0.0
            };
            let spacing = ui.spacing().item_spacing.x;
            let text_w = (ui.available_width()
                - t.sizes.icon_button
                - t.spacing.s1
                - spacing * 2.0
                - actions_w
                - gap)
                .max(t.feedback.banner_text_min_width);
            // The row is as tall as the wrapped text or the buttons, and
            // everything centres in it.
            let title_job = RichText::new(title).strong().color(t.colors.foreground);
            let body_job = RichText::new(body)
                .size(t.typography.small)
                .color(t.colors.subtle_foreground);
            let wrapped = |text: RichText| {
                let galley = egui::WidgetText::from(text).into_galley(
                    ui,
                    Some(egui::TextWrapMode::Wrap),
                    text_w,
                    TextStyle::Body,
                );
                galley.size().y
            };
            let text_h = wrapped(title_job.clone())
                + if body.is_empty() {
                    0.0
                } else {
                    t.spacing.half + wrapped(body_job.clone())
                };
            let row_h = text_h.max(t.feedback.banner_button_height);
            ui.allocate_ui_with_layout(
                vec2(ui.available_width(), row_h),
                crate::theme::horizontal(ui.ctx(), Align::Center),
                |ui| {
                    ui.label(icons::icon(glyph, t.sizes.icon_button, accent));
                    ui.add_space(t.spacing.s1);
                    ui.allocate_ui_with_layout(
                        vec2(text_w, text_h),
                        crate::theme::vertical(ui.ctx()),
                        |ui| {
                            ui.set_max_width(text_w);
                            ui.spacing_mut().item_spacing.y = t.spacing.half;
                            ui.add(egui::Label::new(title_job).wrap_mode(egui::TextWrapMode::Wrap));
                            if !body.is_empty() {
                                ui.add(
                                    egui::Label::new(body_job).wrap_mode(egui::TextWrapMode::Wrap),
                                );
                            }
                        },
                    );
                    ui.with_layout(
                        if crate::theme::is_rtl(ui.ctx()) {
                            Layout::left_to_right(Align::Center)
                        } else {
                            Layout::right_to_left(Align::Center)
                        },
                        |ui| {
                            out = banner_actions(ui, t, actions);
                        },
                    );
                },
            );
        });
    crate::a11y::describe(&frame.response, egui::Role::Group, "Notification actions");
    out
}
