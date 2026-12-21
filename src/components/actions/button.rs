//! The fixed-kind text button functions.
//!
//! [`text_button`], [`icon_text_button`] and their sized and stateful forms
//! pick a look from four [`ButtonKind`]s. They are thin wrappers over
//! [`Button`]: reach for the builder when you need a variant, size or option
//! they do not offer.
use super::*;
#[cfg(feature = "studio")]
use crate::lerp_color;
use crate::tokens::Tokens;
use egui::{Color32, Response, TextStyle, Ui};
#[cfg(feature = "studio")]
use egui::{Rect, Stroke};

/// Visual weight of a [`text_button`].
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[non_exhaustive]
pub enum ButtonKind {
    /// Accent fill: the one primary action on a surface.
    Primary,
    /// Card fill + border: a normal action.
    Secondary,
    /// `danger` fill: the confirming step of an action that moves or removes
    /// data ("Uninstall now", "Repair").
    Danger,
    /// No fill or border, muted ink and a light wash on hover: a quiet inline action ("+ Address line 2").
    Ghost,
}

/// Fill / ink / border for a [`ButtonKind`] at hover factor `hv`. Shared by
/// [`text_button`] and [`icon_text_button`] so the two stay visually
/// identical: only the content laid out inside the rect differs.
#[cfg(feature = "studio")]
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
        ButtonKind::Ghost => (
            t.colors.row_hover.gamma_multiply(hv),
            t.colors.muted_foreground,
            None,
        ),
    }
}

/// Paint a button's rounded fill + optional border. Shared tail of
/// [`text_button`] / [`icon_text_button`] after each lays out its own
/// content (label-only vs. icon-plus-label).
#[cfg(feature = "studio")]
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
            rect,
            t.radius.rounding_sm(),
            Stroke::new(t.sizes.stroke, b),
            egui::StrokeKind::Inside,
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

/// The text of a button at `size`: a galley with no baked colour.
pub(crate) fn button_galley(
    ui: &Ui,
    t: &Tokens,
    kind: ButtonKind,
    size: Option<ButtonSize>,
    label: &str,
) -> std::sync::Arc<egui::Galley> {
    match size {
        Some(ButtonSize::Sm) => {
            let w = if matches!(kind, ButtonKind::Primary | ButtonKind::Danger) {
                t.typography.weight_semibold
            } else {
                t.typography.weight_medium
            };
            crate::theme::weighted_galley(ui, label, t.typography.label, w, Color32::PLACEHOLDER)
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
///
/// ```
/// # use tokito_ui::{components::{text_button_state, ButtonKind, ButtonSize, ButtonState}, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// let state = ButtonState::busy();
/// let response = text_button_state(ui, &t, ButtonKind::Primary, ButtonSize::Md, "Checking", state);
/// assert!(!response.clicked());
/// # });
/// ```
pub fn text_button_state(
    ui: &mut Ui,
    t: &Tokens,
    kind: ButtonKind,
    size: ButtonSize,
    label: &str,
    state: ButtonState,
) -> Response {
    sized_button(label, kind, size, t)
        .busy(state.busy)
        .disabled(!state.enabled)
        .min_width(state.min_width)
        .show(ui, t)
}

/// The width a [`text_button_sized`] with `label` takes: for giving two
/// buttons one width ([`ButtonState::min_width`]).
///
/// ```
/// # use tokito_ui::{components::{text_button_width, ButtonKind, ButtonSize}, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// let width = text_button_width(ui, &t, ButtonKind::Primary, ButtonSize::Md, "Cancel");
/// assert!(width > 0.0);
/// # });
/// ```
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
    button_galley(ui, t, kind, Some(size), label).size().x + pad * 2.0
}

/// A text button. `height` fixes the row height; width fits the label.
///
/// It is a [`Button`]: Enter and Space click it when focused, and it reports
/// a button named by `label`.
///
/// ```
/// # use tokito_ui::{components::{text_button, ButtonKind}, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// if text_button(ui, &t, ButtonKind::Primary, "Install", t.sizes.control_md).clicked() {
///     // start the install
/// }
/// # });
/// ```
pub fn text_button(
    ui: &mut Ui,
    t: &Tokens,
    kind: ButtonKind,
    label: &str,
    height: f32,
) -> Response {
    kind_button(Button::new(label), kind, t)
        .height(height)
        .show(ui, t)
}

/// A [`text_button`] at a named [`ButtonSize`].
///
/// ```
/// # use tokito_ui::{components::{text_button_sized, ButtonKind, ButtonSize}, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// let _ = text_button_sized(ui, &t, ButtonKind::Secondary, ButtonSize::Sm, "Details");
/// # });
/// ```
pub fn text_button_sized(
    ui: &mut Ui,
    t: &Tokens,
    kind: ButtonKind,
    size: ButtonSize,
    label: &str,
) -> Response {
    sized_button(label, kind, size, t).show(ui, t)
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

/// A [`text_button`] with a leading Phosphor glyph (`icon`, an
/// [`crate::icons::ph`] constant). Same visual weights and hover animation as
/// [`text_button`]. Use this when the action reads better with an icon
/// ("Sign in to Tokito Cloud", "Retry"), and plain `text_button` otherwise.
///
/// With an empty `label` it is a square `height × height` button carrying
/// just the glyph, such as a toolbar's "⋯" next to same-height text buttons (the
/// frameless [`icon_button`] reads as floating text there).
///
/// Keyboard and accessibility behave as for [`text_button`]. An icon-only
/// button is named by [`crate::icons::accessible_name`] for the glyph.
///
/// ```
/// # use tokito_ui::{components::{icon_text_button, ButtonKind}, icons::ph, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// let retry = icon_text_button(ui, &t, ButtonKind::Secondary, ph::ARROW_CLOCKWISE, "Retry", t.sizes.control_md);
/// let _clicked = retry.clicked();
/// # });
/// ```
pub fn icon_text_button(
    ui: &mut Ui,
    t: &Tokens,
    kind: ButtonKind,
    icon: &str,
    label: &str,
    height: f32,
) -> Response {
    let mut button = kind_button(Button::new(label), kind, t).height(height);
    if !icon.is_empty() {
        button = button.leading_icon(icon).glyph_size(height * 0.46);
    }
    button.show(ui, t)
}

/// An [`icon_text_button`] at a named [`ButtonSize`]. At [`ButtonSize::Sm`]
/// the glyph is 16 pt, in `text_2` on a secondary button.
///
/// ```
/// # use tokito_ui::{components::{icon_text_button_sized, ButtonKind, ButtonSize}, icons::ph, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// let _ = icon_text_button_sized(ui, &t, ButtonKind::Primary, ButtonSize::Sm, ph::PLUS, "Add part");
/// # });
/// ```
pub fn icon_text_button_sized(
    ui: &mut Ui,
    t: &Tokens,
    kind: ButtonKind,
    size: ButtonSize,
    icon: &str,
    label: &str,
) -> Response {
    let mut button = sized_button(label, kind, size, t);
    if !icon.is_empty() {
        let height = match size {
            ButtonSize::Sm => t.sizes.control_sm,
            ButtonSize::Md => t.sizes.control_md,
        };
        let px = if size == ButtonSize::Sm {
            t.sizes.icon_md
        } else {
            height * 0.46
        };
        button = button.leading_icon(icon).glyph_size(px);
        if size == ButtonSize::Sm {
            button = button.content_gap(t.spacing.s1_5);
        }
    }
    button.show(ui, t)
}

fn sized_button<'a>(label: &'a str, kind: ButtonKind, size: ButtonSize, t: &Tokens) -> Button<'a> {
    let mut button = kind_button(Button::new(label), kind, t).size(named_size(size));
    if size == ButtonSize::Sm {
        let weight = if matches!(kind, ButtonKind::Primary | ButtonKind::Danger) {
            t.typography.weight_semibold
        } else {
            t.typography.weight_medium
        };
        button = button.label_font(t.typography.label, weight);
    }
    button
}

fn kind_variant(kind: ButtonKind) -> ActionVariant {
    match kind {
        ButtonKind::Primary => ActionVariant::Default,
        ButtonKind::Secondary => ActionVariant::Secondary,
        ButtonKind::Danger => ActionVariant::Destructive,
        ButtonKind::Ghost => ActionVariant::Ghost,
    }
}

/// `b` with the variant of `kind`; a Ghost button also gets muted ink.
fn kind_button<'a>(b: Button<'a>, kind: ButtonKind, t: &Tokens) -> Button<'a> {
    let b = b.variant(kind_variant(kind));
    if kind == ButtonKind::Ghost {
        b.ink(t.colors.muted_foreground)
    } else {
        b
    }
}

fn named_size(size: ButtonSize) -> ActionSize {
    match size {
        ButtonSize::Sm => ActionSize::Sm,
        ButtonSize::Md => ActionSize::Default,
    }
}

#[cfg(all(test, feature = "studio"))]
mod tests {
    use super::*;

    /// Ghost has no fill or border at rest, muted ink, and a `row_hover` wash on hover.
    #[test]
    fn ghost_visuals() {
        for t in [Tokens::dark(), Tokens::light()] {
            let (fill, ink, border) = button_visuals(&t, ButtonKind::Ghost, 0.0);
            assert_eq!(fill.a(), 0);
            assert_eq!(ink, t.colors.muted_foreground);
            assert_eq!(border, None);
            let (fill, _, border) = button_visuals(&t, ButtonKind::Ghost, 1.0);
            assert_eq!(fill, t.colors.row_hover);
            assert_eq!(border, None);
        }
    }
}
