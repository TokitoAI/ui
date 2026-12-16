use super::*;
use crate::tokens::Tokens;
use crate::{icons, lerp_color};
use egui::{pos2, vec2, Color32, Rect, Response, Sense, Stroke, TextStyle, Ui, Vec2};

/// Visual weight of a [`text_button`].
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[non_exhaustive]
pub enum ButtonKind {
    /// Accent fill — the one primary action on a surface.
    Primary,
    /// Card fill + border — a normal action.
    Secondary,
    /// `danger` fill — the confirming step of an action that moves or removes
    /// data ("Uninstall now", "Repair").
    Danger,
}

/// Fill / ink / border for a [`ButtonKind`] at hover factor `hv`. Shared by
/// [`text_button`] and [`icon_text_button`] so the two stay visually
/// identical — only the content laid out inside the rect differs.
pub(crate) fn button_visuals(
    t: &Tokens,
    kind: ButtonKind,
    hv: f32,
) -> (Color32, Color32, Option<Color32>) {
    match kind {
        ButtonKind::Primary => (
            lerp_color(t.colors.primary, t.colors.primary_hover, hv),
            t.colors.primary_foreground,
            None,
        ),
        ButtonKind::Secondary => (
            lerp_color(t.colors.card, t.colors.card_hover, hv),
            lerp_color(t.colors.subtle_foreground, t.colors.foreground, hv),
            Some(lerp_color(t.colors.border, t.colors.border_strong, hv)),
        ),
        ButtonKind::Danger => (
            lerp_color(t.colors.destructive, t.colors.destructive_hover, hv),
            t.colors.destructive_foreground,
            None,
        ),
    }
}

/// Paint a button's rounded fill + optional border. Shared tail of
/// [`text_button`] / [`icon_text_button`] after each lays out its own
/// content (label-only vs. icon-plus-label).
pub(crate) fn paint_button_chrome(
    ui: &Ui,
    rect: Rect,
    t: &Tokens,
    fill: Color32,
    border: Option<Color32>,
) {
    ui.painter().rect_filled(rect, t.radius.rounding_sm(), fill);
    if let Some(b) = border {
        ui.painter().rect_stroke(
            rect.shrink(t.sizes.stroke * 0.5),
            t.radius.rounding_sm(),
            Stroke::new(t.sizes.stroke, b),
            egui::StrokeKind::Outside,
        );
    }
}

/// How big a [`text_button_sized`] is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[non_exhaustive]
pub enum ButtonSize {
    /// 30 pt tall, 12 pt side padding, 13 pt text at weight 500 (600 for a
    /// primary button): a button that sits inside a settings row or a header.
    Sm,
    /// 34 pt tall, 16 pt side padding, the button text style: the default
    /// size of a dialog's actions.
    Md,
}

impl ButtonSize {
    fn height(self, t: &Tokens) -> f32 {
        match self {
            ButtonSize::Sm => t.sizes.control_sm,
            ButtonSize::Md => t.sizes.control_md,
        }
    }
}

/// The text of a button at `size`: a galley with no baked colour.
pub(crate) fn button_galley(
    ui: &Ui,
    kind: ButtonKind,
    size: Option<ButtonSize>,
    label: &str,
) -> std::sync::Arc<egui::Galley> {
    match size {
        Some(ButtonSize::Sm) => {
            let w = if kind != ButtonKind::Secondary {
                crate::theme::W_SEMIBOLD
            } else {
                crate::theme::W_MEDIUM
            };
            crate::theme::weighted_galley(
                ui,
                label,
                crate::theme::tokens(ui.ctx()).typography.label,
                w,
                Color32::PLACEHOLDER,
            )
        }
        _ => ui.painter().layout_no_wrap(
            label.to_owned(),
            TextStyle::Button.resolve(ui.style()),
            Color32::PLACEHOLDER,
        ),
    }
}

/// The state of a [`text_button_state`].
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
#[must_use]
pub struct ButtonState {
    /// A disabled button has no hover and no click, and is drawn in
    /// `card_hover` with `text_disabled`.
    pub enabled: bool,
    /// A 12 pt spinner before the label while the action runs ("Checking…").
    /// A busy button doesn't click.
    pub busy: bool,
    /// The narrowest the button gets: two buttons offered as equals (a
    /// confirm and its "Keep") share one width.
    pub min_width: f32,
}

impl ButtonState {
    /// Prevent activation while keeping the resting label visible.
    pub fn disabled() -> Self {
        Self {
            enabled: false,
            ..Self::default()
        }
    }

    /// Show progress and suppress activation until the action completes.
    pub fn busy() -> Self {
        Self {
            busy: true,
            ..Self::default()
        }
    }
}

impl Default for ButtonState {
    fn default() -> Self {
        Self {
            enabled: true,
            busy: false,
            min_width: 0.0,
        }
    }
}

/// A [`text_button_sized`] with a disabled look, a busy spinner and a minimum
/// width. Returns a response that reports a click only when enabled and not
/// busy.
pub fn text_button_state(
    ui: &mut Ui,
    t: &Tokens,
    kind: ButtonKind,
    size: ButtonSize,
    label: &str,
    state: ButtonState,
) -> Response {
    let live = ui.is_enabled() && state.enabled && !state.busy;
    let galley = button_galley(ui, kind, Some(size), label);
    let pad = if size == ButtonSize::Sm {
        t.spacing.s3
    } else {
        t.spacing.s4
    };
    let spin_w = if state.busy {
        t.spacing.s3 + (t.spacing.s2 - t.sizes.stroke)
    } else {
        0.0
    };
    let width = (galley.size().x + spin_w + pad * 2.0).max(state.min_width);
    let sense = if live { Sense::click() } else { Sense::hover() };
    let (rect, response) =
        ui.allocate_exact_size(crate::focus::target(t, vec2(width, size.height(t))), sense);
    crate::focus::ring(ui, &response);
    response.widget_info(|| crate::a11y::labelled(egui::Role::Button, live, label));
    if state.busy {
        crate::a11y::busy(&response);
    }
    let hv = crate::motion::hover(ui, response.id, live && response.hovered());
    let (fill, ink, border) = if state.enabled {
        button_visuals(t, kind, hv)
    } else {
        (t.colors.card_hover, t.colors.disabled_foreground, None)
    };
    paint_button_chrome(ui, rect, t, fill, border);
    let x = rect.center().x - (galley.size().x + spin_w) / 2.0;
    if state.busy {
        paint_spinner(
            ui,
            pos2(x + t.spacing.s1_5, rect.center().y),
            t.spacing.s3,
            ink,
        );
    }
    ui.painter().galley(
        pos2(x + spin_w, rect.center().y - galley.size().y / 2.0),
        galley,
        ink,
    );
    if live && response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response
}

/// The width a [`text_button_sized`] with `label` takes: for giving two
/// buttons one width ([`ButtonState::min_width`]).
pub fn text_button_width(
    ui: &Ui,
    t: &Tokens,
    kind: ButtonKind,
    size: ButtonSize,
    label: &str,
) -> f32 {
    let pad = if size == ButtonSize::Sm {
        t.spacing.s3
    } else {
        t.spacing.s4
    };
    button_galley(ui, kind, Some(size), label).size().x + pad * 2.0
}

/// A text button. `height` fixes the row height; width fits the label.
pub fn text_button(
    ui: &mut Ui,
    t: &Tokens,
    kind: ButtonKind,
    label: &str,
    height: f32,
) -> Response {
    text_button_impl(ui, t, kind, None, height, label)
}

/// A [`text_button`] at a named [`ButtonSize`].
pub fn text_button_sized(
    ui: &mut Ui,
    t: &Tokens,
    kind: ButtonKind,
    size: ButtonSize,
    label: &str,
) -> Response {
    text_button_impl(ui, t, kind, Some(size), size.height(t), label)
}

/// A [`text_button`]'s width for its laid-out label.
pub(crate) fn label_text_button_width(
    t: &Tokens,
    size: Option<ButtonSize>,
    galley: &egui::Galley,
) -> f32 {
    let pad = if size == Some(ButtonSize::Sm) {
        t.spacing.s3
    } else {
        t.spacing.s4
    };
    galley.size().x + pad * 2.0
}

/// An [`icon_text_button`]'s width for its laid-out label at `height`.
pub(crate) fn icon_text_button_width(
    t: &Tokens,
    size: Option<ButtonSize>,
    galley: &egui::Galley,
    height: f32,
) -> f32 {
    let compact = size == Some(ButtonSize::Sm);
    let icon_size = if compact {
        t.sizes.icon_md
    } else {
        height * 0.46
    };
    let gap = if compact {
        t.spacing.s1_5
    } else {
        t.spacing.s2
    };
    let pad = if compact { t.spacing.s3 } else { t.spacing.s4 };
    icon_size + gap + galley.size().x + pad * 2.0
}

fn text_button_impl(
    ui: &mut Ui,
    t: &Tokens,
    kind: ButtonKind,
    size: Option<ButtonSize>,
    height: f32,
    label: &str,
) -> Response {
    // PLACEHOLDER so the galley has no baked colour — `Painter::galley`'s
    // fallback colour then applies, letting us colour by hover state.
    let galley = button_galley(ui, kind, size, label);
    let width = label_text_button_width(t, size, &galley);
    let (rect, response) =
        ui.allocate_exact_size(crate::focus::target(t, vec2(width, height)), Sense::click());
    crate::focus::ring(ui, &response);
    // Painted by hand, so name it for accessibility (and kittest queries).
    crate::a11y::button(&response, label);
    let hv = crate::motion::hover(ui, response.id, response.hovered());

    let (fill, ink, border) = button_visuals(t, kind, hv);
    paint_button_chrome(ui, rect, t, fill, border);
    ui.painter()
        .galley(rect.center() - galley.size() / 2.0, galley, ink);
    response
}

/// A [`text_button`] with a leading Phosphor glyph (`icon`, an
/// [`icons::ph`] constant). Same visual weights and hover animation as
/// [`text_button`] — use this when the action reads better with an icon
/// ("Sign in to Tokito Cloud", "Retry"), and plain `text_button` otherwise.
///
/// With an empty `label` it is a square `height × height` button carrying
/// just the glyph — a toolbar's "⋯" next to same-height text buttons (the
/// frameless [`icon_button`] reads as floating text there).
pub fn icon_text_button(
    ui: &mut Ui,
    t: &Tokens,
    kind: ButtonKind,
    icon: &str,
    label: &str,
    height: f32,
) -> Response {
    icon_text_button_impl(ui, t, kind, None, icon, label, height)
}

/// An [`icon_text_button`] at a named [`ButtonSize`]. At [`ButtonSize::Sm`]
/// the glyph is 16 pt, in `text_2` on a secondary button.
pub fn icon_text_button_sized(
    ui: &mut Ui,
    t: &Tokens,
    kind: ButtonKind,
    size: ButtonSize,
    icon: &str,
    label: &str,
) -> Response {
    icon_text_button_impl(ui, t, kind, Some(size), icon, label, size.height(t))
}

pub(crate) fn icon_text_button_impl(
    ui: &mut Ui,
    t: &Tokens,
    kind: ButtonKind,
    size: Option<ButtonSize>,
    icon: &str,
    label: &str,
    height: f32,
) -> Response {
    let compact = size == Some(ButtonSize::Sm);
    let icon_size = if compact {
        t.sizes.icon_md
    } else {
        height * 0.46
    };
    if label.is_empty() {
        let (rect, response) =
            ui.allocate_exact_size(crate::focus::target(t, Vec2::splat(height)), Sense::click());
        crate::focus::ring(ui, &response);
        crate::a11y::describe(
            &response,
            egui::Role::Button,
            crate::icons::accessible_name(icon),
        );
        let hv = crate::motion::hover(ui, response.id, response.hovered());
        let (fill, ink, border) = button_visuals(t, kind, hv);
        paint_button_chrome(ui, rect, t, fill, border);
        ui.painter().text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            icon,
            icons::font(icon_size),
            ink,
        );
        return response;
    }
    let gap = if compact {
        t.spacing.s1_5
    } else {
        t.spacing.s2
    };
    let galley = button_galley(ui, kind, size, label);
    let width = icon_text_button_width(t, size, &galley, height);
    let (rect, response) =
        ui.allocate_exact_size(crate::focus::target(t, vec2(width, height)), Sense::click());
    crate::focus::ring(ui, &response);
    crate::a11y::button(&response, label);
    let hv = crate::motion::hover(ui, response.id, response.hovered());

    let (fill, ink, border) = button_visuals(t, kind, hv);
    paint_button_chrome(ui, rect, t, fill, border);
    let icon_ink = if compact && kind == ButtonKind::Secondary {
        lerp_color(t.colors.subtle_foreground, t.colors.foreground, hv)
    } else {
        ink
    };

    let content_w = icon_size + gap + galley.size().x;
    let start_x = rect.center().x - content_w / 2.0;
    let icon_pos = pos2(start_x, rect.center().y);
    ui.painter().text(
        icon_pos,
        egui::Align2::LEFT_CENTER,
        icon,
        icons::font(icon_size),
        icon_ink,
    );
    let label_pos = pos2(
        start_x + icon_size + gap,
        rect.center().y - galley.size().y / 2.0,
    );
    ui.painter().galley(label_pos, galley, ink);
    response
}
