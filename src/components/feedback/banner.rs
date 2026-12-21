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
    let (_, response) = banner_surface(ui, t, kind, glyph, title, body, BannerActions::default());
    crate::a11y::describe(&response, egui::Role::Group, &format!("{title}. {body}"));
    response
}

/// The one recipe behind [`banner`] and [`action_banner_with`]: a tinted
/// frame holding the icon, the wrapped title and body, and the actions.
///
/// The icon is centred on the title's first line. The actions sit at the
/// inline end, centred on the text, and drop to their own row below it when
/// the text column would otherwise be squeezed below
/// `feedback.banner_text_min_width`.
fn banner_surface(
    ui: &mut Ui,
    t: &Tokens,
    kind: BannerKind,
    glyph: &str,
    title: &str,
    body: &str,
    actions: BannerActions<'_>,
) -> (BannerResponse, Response) {
    let accent = banner_accent(t, kind);
    let mut out = BannerResponse::default();
    let frame = egui::Frame::new()
        .fill(accent.gamma_multiply(t.opacity.banner))
        .stroke(Stroke::new(
            t.sizes.stroke,
            accent.gamma_multiply(t.opacity.banner_border),
        ))
        .corner_radius(t.radius.rounding_md())
        .inner_margin(egui::Margin::symmetric(
            t.spacing.s3_5 as i8,
            t.spacing.s2_5 as i8,
        ))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            let has_actions =
                actions.primary.is_some() || actions.secondary.is_some() || actions.dismissible;
            // How wide the actions are, so the text wraps before them.
            let actions_w = banner_actions_width(ui, t, actions);
            let spacing = ui.spacing().item_spacing.x;
            let icon_w = t.sizes.icon_button;
            let beside = ui.available_width() - icon_w - t.spacing.s1 - spacing * 3.0;
            let inline_actions = has_actions
                && beside - actions_w - t.spacing.s3 >= t.feedback.banner_text_min_width;
            let text_w = if inline_actions {
                beside - actions_w - t.spacing.s3
            } else {
                beside
            }
            .max(t.feedback.banner_text_min_width);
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
            let row_h = if inline_actions {
                text_h.max(t.feedback.banner_button_height)
            } else {
                text_h
            };
            let line_h = ui.text_style_height(&TextStyle::Body);
            ui.allocate_ui_with_layout(
                vec2(ui.available_width(), row_h),
                crate::theme::horizontal(ui.ctx(), Align::Min),
                |ui| {
                    // The text starts at the row's top, or lower when the
                    // actions make the row taller than the text.
                    let drop = (row_h - text_h) / 2.0;
                    let (icon_rect, _) =
                        ui.allocate_exact_size(vec2(icon_w, drop + line_h), Sense::hover());
                    ui.painter().text(
                        pos2(icon_rect.center().x, icon_rect.bottom() - line_h / 2.0),
                        egui::Align2::CENTER_CENTER,
                        glyph,
                        icons::font(icon_w),
                        accent,
                    );
                    ui.add_space(t.spacing.s1);
                    ui.allocate_ui_with_layout(
                        vec2(text_w, row_h),
                        crate::theme::vertical(ui.ctx()),
                        |ui| {
                            ui.set_max_width(text_w);
                            ui.spacing_mut().item_spacing.y = t.spacing.half;
                            ui.add_space(drop);
                            ui.add(egui::Label::new(title_job).wrap_mode(egui::TextWrapMode::Wrap));
                            if !body.is_empty() {
                                ui.add(
                                    egui::Label::new(body_job).wrap_mode(egui::TextWrapMode::Wrap),
                                );
                            }
                        },
                    );
                    if inline_actions {
                        ui.with_layout(inline_end(ui.ctx()), |ui| {
                            out = banner_actions(ui, t, actions);
                        });
                    }
                },
            );
            if has_actions && !inline_actions {
                ui.add_space(t.spacing.s2);
                ui.allocate_ui_with_layout(
                    vec2(ui.available_width(), t.feedback.banner_button_height),
                    inline_end(ui.ctx()),
                    |ui| {
                        out = banner_actions(ui, t, actions);
                    },
                );
            }
        });
    (out, frame.response)
}

/// The layout of the actions: from the inline end edge, centred vertically.
fn inline_end(ctx: &egui::Context) -> Layout {
    if crate::theme::is_rtl(ctx) {
        Layout::left_to_right(Align::Center)
    } else {
        Layout::right_to_left(Align::Center)
    }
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
                    let r = text_button(
                        ui,
                        t,
                        ButtonKind::Secondary,
                        label,
                        t.feedback.banner_button_height,
                    );
                    let r = match actions.secondary_tooltip {
                        Some(tip) => r.on_hover_text(tip),
                        None => r,
                    };
                    out.secondary = r.clicked();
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
    /// Hover text for the secondary button, for a label too short to say
    /// everything (such as the full name of the thing it opens). The text is
    /// also the button's accessible description, so screen readers get it.
    pub secondary_tooltip: Option<&'a str>,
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
    let (out, response) = banner_surface(ui, t, kind, glyph, title, body, actions);
    crate::a11y::describe(&response, egui::Role::Group, "Notification actions");
    out
}
