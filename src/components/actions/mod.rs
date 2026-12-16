use crate::components::*;
use crate::tokens::Tokens;
use crate::{icons, lerp_color};
use egui::{pos2, vec2, Color32, Rect, Response, RichText, Sense, Stroke, TextStyle, Ui, Vec2};

pub mod avatar;
pub use avatar::*;

// ---------------------------------------------------------------------------
// buttons
// ---------------------------------------------------------------------------

/// A square, frameless icon button. `glyph` is a [`icons::ph`] constant.
///
/// `side` is the button's width and height; `ink` is the glyph's rest colour
/// (pass `t.text_2` for a muted button, `t.text` or `t.accent` for a
/// prominent one). Hover eases a soft background in and brightens the glyph.
pub fn icon_button(ui: &mut Ui, t: &Tokens, glyph: &str, side: f32, ink: Color32) -> Response {
    let (rect, response) =
        ui.allocate_exact_size(crate::focus::target(t, Vec2::splat(side)), Sense::click());
    crate::focus::ring(ui, t, &response);
    crate::a11y::describe(
        &response,
        egui::Role::Button,
        crate::icons::accessible_name(glyph),
    );
    let hv = hover_t(ui, response.id, response.hovered());
    if hv > 0.001 {
        ui.painter()
            .rect_filled(rect, t.rounding_sm(), t.card.gamma_multiply(hv));
        ui.painter().rect_stroke(
            rect.shrink(t.stroke * 0.5),
            t.rounding_sm(),
            Stroke::new(t.stroke, t.border.gamma_multiply(hv)),
            egui::StrokeKind::Outside,
        );
    }
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        glyph,
        icons::font(side * 0.5),
        lerp_color(ink, t.text, 0.3 * hv),
    );
    response
}

/// A square, frameless icon button with a *ghost* hover: a `row_hover` fill,
/// no border, and the glyph brightening from `ink` to `text`. For headers and
/// dialog title bars (the settings gear, a modal's close button), where
/// [`icon_button`]'s bordered card reads as too heavy. The glyph is 16 pt.
pub fn ghost_icon_button(
    ui: &mut Ui,
    t: &Tokens,
    glyph: &str,
    side: f32,
    ink: Color32,
) -> Response {
    let (rect, response) =
        ui.allocate_exact_size(crate::focus::target(t, Vec2::splat(side)), Sense::click());
    crate::focus::ring(ui, t, &response);
    crate::a11y::describe(
        &response,
        egui::Role::Button,
        crate::icons::accessible_name(glyph),
    );
    let hv = hover_t(ui, response.id, response.hovered());
    if hv > 0.001 {
        ui.painter()
            .rect_filled(rect, t.rounding_sm(), t.row_hover.gamma_multiply(hv));
    }
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        glyph,
        icons::font(t.icon_md),
        lerp_color(ink, t.text, hv),
    );
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response
}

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
            lerp_color(
                t.primary,
                if t.dark {
                    lighten(t.primary, 0.12)
                } else {
                    t.primary.gamma_multiply(0.9)
                },
                hv,
            ),
            t.primary_foreground,
            None,
        ),
        ButtonKind::Secondary => (
            lerp_color(t.card, t.card_hover, hv),
            lerp_color(t.text_2, t.text, hv),
            Some(lerp_color(t.border, t.border_strong, hv)),
        ),
        ButtonKind::Danger => (
            lerp_color(
                t.destructive(),
                if t.dark {
                    lighten(t.destructive(), 0.12)
                } else {
                    t.destructive().gamma_multiply(0.9)
                },
                hv,
            ),
            t.destructive_foreground,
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
    ui.painter().rect_filled(rect, t.rounding_sm(), fill);
    if let Some(b) = border {
        ui.painter().rect_stroke(
            rect.shrink(t.stroke * 0.5),
            t.rounding_sm(),
            Stroke::new(t.stroke, b),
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
            ButtonSize::Sm => t.control_sm,
            ButtonSize::Md => t.control_md,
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
        t.space_3
    } else {
        t.space_4
    };
    let spin_w = if state.busy {
        t.space_3 + (t.space_2 - t.stroke)
    } else {
        0.0
    };
    let width = (galley.size().x + spin_w + pad * 2.0).max(state.min_width);
    let sense = if live { Sense::click() } else { Sense::hover() };
    let (rect, response) =
        ui.allocate_exact_size(crate::focus::target(t, vec2(width, size.height(t))), sense);
    crate::focus::ring(ui, t, &response);
    response.widget_info(|| crate::a11y::labeled(egui::Role::Button, live, label));
    if state.busy {
        crate::a11y::busy(&response);
    }
    let hv = hover_t(ui, response.id, live && response.hovered());
    let (fill, ink, border) = if state.enabled {
        button_visuals(t, kind, hv)
    } else {
        (t.card_hover, t.text_disabled, None)
    };
    paint_button_chrome(ui, rect, t, fill, border);
    let x = rect.center().x - (galley.size().x + spin_w) / 2.0;
    if state.busy {
        paint_spinner(ui, pos2(x + t.space_1_5, rect.center().y), t.space_3, ink);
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
        t.space_3
    } else {
        t.space_4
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
        t.space_3
    } else {
        t.space_4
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
    let icon_size = if compact { t.icon_md } else { height * 0.46 };
    let gap = if compact { t.space_1_5 } else { t.space_2 };
    let pad = if compact { t.space_3 } else { t.space_4 };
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
    crate::focus::ring(ui, t, &response);
    // Painted by hand, so name it for accessibility (and kittest queries).
    crate::a11y::button(&response, label);
    let hv = hover_t(ui, response.id, response.hovered());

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
    let icon_size = if compact { t.icon_md } else { height * 0.46 };
    if label.is_empty() {
        let (rect, response) =
            ui.allocate_exact_size(crate::focus::target(t, Vec2::splat(height)), Sense::click());
        crate::focus::ring(ui, t, &response);
        crate::a11y::describe(
            &response,
            egui::Role::Button,
            crate::icons::accessible_name(icon),
        );
        let hv = hover_t(ui, response.id, response.hovered());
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
    let gap = if compact { t.space_1_5 } else { t.space_2 };
    let galley = button_galley(ui, kind, size, label);
    let width = icon_text_button_width(t, size, &galley, height);
    let (rect, response) =
        ui.allocate_exact_size(crate::focus::target(t, vec2(width, height)), Sense::click());
    crate::focus::ring(ui, t, &response);
    crate::a11y::button(&response, label);
    let hv = hover_t(ui, response.id, response.hovered());

    let (fill, ink, border) = button_visuals(t, kind, hv);
    paint_button_chrome(ui, rect, t, fill, border);
    let icon_ink = if compact && kind == ButtonKind::Secondary {
        lerp_color(t.text_2, t.text, hv)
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

/// An inline text link in the accent colour.
pub fn link(ui: &mut Ui, t: &Tokens, label: &str) -> Response {
    let resp = ui.add(
        egui::Label::new(
            RichText::new(label)
                .color(t.accent)
                .size(t.typography.label),
        )
        .sense(Sense::click()),
    );
    crate::a11y::link(&resp, label);
    crate::focus::ring(ui, t, &resp);
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

/// A small bordered pill — a count or status chip, e.g. next to a heading.
pub fn badge(ui: &mut Ui, t: &Tokens, text: &str) -> Response {
    let galley = ui.painter().layout_no_wrap(
        text.to_owned(),
        TextStyle::Small.resolve(ui.style()),
        t.text_3,
    );
    let pad = vec2(t.space_2 + t.stroke, t.space_1);
    let (rect, response) = ui.allocate_exact_size(galley.size() + pad * 2.0, Sense::hover());
    crate::a11y::describe(&response, egui::Role::Label, text);
    ui.painter().rect_filled(rect, t.rounding_sm(), t.card);
    ui.painter().rect_stroke(
        rect.shrink(t.stroke * 0.5),
        t.rounding_sm(),
        Stroke::new(t.stroke, t.border),
        egui::StrokeKind::Outside,
    );
    ui.painter()
        .galley(rect.center() - galley.size() / 2.0, galley, t.text_3);
    response
}

/// Lighten a colour toward white by `amount` (`0.0..=1.0`).
pub(crate) fn lighten(c: Color32, amount: f32) -> Color32 {
    lerp_color(c, Color32::WHITE, amount)
}

/// Helper closure for a toolbar button that paints a centred Phosphor
/// glyph at a sensible size for the button.
///
/// ```
/// # fn toolbar(ui: &mut egui::Ui, t: &tokito_ui::Tokens) {
/// use tokito_ui::{components::paint_phosphor_glyph, icons::ph};
/// let rect = ui.allocate_space(egui::Vec2::splat(t.control_md)).1;
/// paint_phosphor_glyph(ph::PEN_NIB)(ui.painter(), rect, t.text);
/// # }
/// ```
pub fn paint_phosphor_glyph(glyph: &'static str) -> impl FnOnce(&egui::Painter, Rect, Color32) {
    move |painter, rect, ink| {
        let side = rect.width().min(rect.height());
        let t = crate::theme::tokens(painter.ctx());
        let glyph_size = (side * 0.5).clamp(t.icon_base, t.icon_xl);
        painter.text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            glyph,
            icons::font(glyph_size),
            ink,
        );
    }
}

/// How a small inline pill is painted — a [`CellText::badge`], a
/// [`ResultRow::badge`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum PillStyle {
    /// Solid accent fill with accent ink — the one recommended item
    /// ("Best"), as [`accent_badge`].
    Solid,
    /// A soft wash of the tone, inked in it ("Exact", "Obsolete"), as
    /// [`status_badge`]; [`BannerKind::Info`] is a neutral bordered pill
    /// (a package, "0603").
    Tone(BannerKind),
}

/// A pill's resolved colours (resolved against [`Tokens`] up front so a pill
/// can be painted where no `&Tokens` is in reach).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct PillColors {
    fill: Color32,
    ink: Color32,
    stroke: Option<Color32>,
}

impl PillColors {
    pub(crate) fn of(t: &Tokens, style: PillStyle) -> Self {
        match style {
            PillStyle::Solid => Self {
                fill: t.accent,
                ink: t.accent_ink,
                stroke: None,
            },
            PillStyle::Tone(BannerKind::Info) => Self {
                fill: t.card,
                ink: t.text_2,
                stroke: Some(t.border),
            },
            PillStyle::Tone(kind) => {
                let accent = kind_accent(t, kind);
                Self {
                    fill: accent.gamma_multiply(if t.dark { 0.18 } else { 0.12 }),
                    ink: accent,
                    stroke: None,
                }
            }
        }
    }
}

/// Space between a line's text and its trailing pill.
pub(crate) const PILL_GAP: f32 = 6.0;
/// A pill's padding around its caption.
pub(crate) const PILL_PAD: Vec2 = vec2(8.0, 3.0);

pub(crate) fn pill_galley(ui: &Ui, text: &str) -> std::sync::Arc<egui::Galley> {
    ui.painter().layout_no_wrap(
        text.to_owned(),
        TextStyle::Small.resolve(ui.style()),
        Color32::PLACEHOLDER,
    )
}

pub(crate) fn pill_size(galley: &egui::Galley) -> Vec2 {
    vec2(
        galley.size().x + PILL_PAD.x * 2.0,
        galley.size().y.max(11.0) + PILL_PAD.y * 2.0,
    )
}

pub(crate) fn paint_pill(
    ui: &Ui,
    rect: Rect,
    galley: std::sync::Arc<egui::Galley>,
    colors: PillColors,
) {
    let radius = rect.height() * 0.5;
    ui.painter().rect_filled(rect, radius, colors.fill);
    if let Some(stroke) = colors.stroke {
        ui.painter().rect_stroke(
            rect.shrink(0.5),
            radius,
            Stroke::new(1.0, stroke),
            egui::StrokeKind::Inside,
        );
    }
    let size = galley.size();
    ui.painter()
        .galley(rect.center() - size / 2.0, galley, colors.ink);
}

/// A small filled status dot (`diameter` px) in a [`BannerKind`] tone — the
/// at-a-glance "fine / needs attention" marker leading a table row.
pub fn status_dot(ui: &mut Ui, t: &Tokens, kind: BannerKind, diameter: f32) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(diameter), Sense::hover());
    crate::a11y::describe(
        &response,
        egui::Role::Image,
        match kind {
            BannerKind::Info => "Information",
            BannerKind::Success => "Success",
            BannerKind::Warning => "Warning",
            BannerKind::Danger => "Error",
            BannerKind::Accent => "Highlight",
        },
    );
    ui.painter()
        .circle_filled(rect.center(), diameter * 0.5, kind_accent(t, kind));
    response
}

/// A solid accent pill with accent ink — marks the one recommended item in a
/// list ("Best"). Tone washes for states belong in [`status_badge`].
pub fn accent_badge(ui: &mut Ui, t: &Tokens, text: &str) -> Response {
    let galley = ui.painter().layout_no_wrap(
        text.to_owned(),
        TextStyle::Small.resolve(ui.style()),
        t.accent_ink,
    );
    let pad = vec2(t.space_2, t.space_1 - t.stroke);
    let (rect, response) = ui.allocate_exact_size(galley.size() + pad * 2.0, Sense::hover());
    crate::a11y::describe(&response, egui::Role::Label, text);
    ui.painter()
        .rect_filled(rect, rect.height() * 0.5, t.accent);
    ui.painter()
        .galley(rect.center() - galley.size() / 2.0, galley, t.accent_ink);
    response
}

/// A pill-shaped filter toggle with a trailing count: "All 7", "Priced 4",
/// "Needs attention 3". Selected: raised fill + border in primary ink; at
/// rest: borderless, inked in `tone`'s accent (e.g. [`BannerKind::Warning`]
/// for an attention filter) or muted text when `tone` is `None`.
///
/// `height` is the pill's height — 26 on its own row; the toolbar height
/// (34) when it shares a [`toolbar`] row with buttons and fields.
///
/// Returns the chip's [`Response`]; the caller switches its filter on
/// `.clicked()`.
pub fn filter_chip(
    ui: &mut Ui,
    t: &Tokens,
    label: &str,
    count: Option<usize>,
    selected: bool,
    tone: Option<BannerKind>,
    height: f32,
) -> Response {
    let text = match count {
        Some(n) => format!("{label} {n}"),
        None => label.to_owned(),
    };
    let galley = ui.painter().layout_no_wrap(
        text,
        egui::FontId::proportional(t.typography.small),
        Color32::PLACEHOLDER,
    );
    let size = vec2(
        galley.size().x + t.space_4_5 + (height - (t.space_5 + t.space_half)).max(0.0),
        height,
    );
    let (rect, response) = ui.allocate_exact_size(crate::focus::target(t, size), Sense::click());
    crate::focus::ring(ui, t, &response);
    crate::a11y::toggle(&response, label, selected);
    let hv = hover_t(ui, response.id, response.hovered());
    let radius = rect.height() * 0.5;
    if selected {
        ui.painter().rect_filled(rect, radius, t.card_hover);
        ui.painter().rect_stroke(
            rect.shrink(t.stroke * 0.5),
            radius,
            Stroke::new(t.stroke, t.border),
            egui::StrokeKind::Inside,
        );
    } else if hv > 0.001 {
        ui.painter()
            .rect_filled(rect, radius, t.card_hover.gamma_multiply(hv));
    }
    let ink = if selected {
        t.text
    } else {
        match tone {
            Some(kind) => kind_accent(t, kind),
            None => lerp_color(t.text_2, t.text, hv),
        }
    };
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    ui.painter()
        .galley(rect.center() - galley.size() / 2.0, galley, ink);
    response
}

// ---------------------------------------------------------------------------
// chip
// ---------------------------------------------------------------------------

/// A small toggleable pill — like [`badge`], but clickable and with a
/// selected state.
///
/// Used for filter chips, tag pills, and any narrow on/off control where a
/// full [`toggle`] is too heavy. Returns `true` on the frame the chip is
/// clicked; the caller flips its own `selected` state.
pub fn chip(ui: &mut Ui, t: &Tokens, label: &str, selected: bool) -> bool {
    let (fill, stroke_color, ink) = if selected {
        (t.accent_soft, t.accent, t.text)
    } else {
        (t.card, t.border, t.text_2)
    };
    let resp = ui.add(
        egui::Button::new(RichText::new(label).size(t.typography.caption).color(ink))
            .fill(fill)
            .stroke(Stroke::new(t.stroke, stroke_color))
            .corner_radius(t.rounding_sm())
            .min_size(vec2(0.0, t.control_compact)),
    );
    crate::a11y::toggle(&resp, label, selected);
    crate::focus::ring(ui, t, &resp);
    resp.clicked()
}

/// A tone-tinted status pill: an optional leading [`icons::ph`] glyph and a
/// short label, filled with a soft wash of the [`BannerKind`] accent and
/// inked in the accent itself. Use for per-row states in tables ("In stock",
/// "Low stock", "No price found"); neutral counts belong in [`badge`].
///
/// Senses hover, so callers can attach an explanation with
/// `.on_hover_text(..)`.
pub fn status_badge(
    ui: &mut Ui,
    t: &Tokens,
    kind: BannerKind,
    glyph: Option<&str>,
    text: &str,
) -> Response {
    let accent = kind_accent(t, kind);
    let galley = ui.painter().layout_no_wrap(
        text.to_owned(),
        TextStyle::Small.resolve(ui.style()),
        accent,
    );
    let icon_w = if glyph.is_some() {
        t.typography.caption + t.space_1
    } else {
        0.0
    };
    let pad = vec2(t.space_2, t.space_1 - t.stroke);
    let size = vec2(
        galley.size().x + icon_w + pad.x * 2.0,
        galley.size().y.max(t.typography.caption) + pad.y * 2.0,
    );
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
    crate::a11y::describe(&response, egui::Role::Label, text);
    let fill = if kind == BannerKind::Info {
        t.card
    } else {
        accent.gamma_multiply(if t.dark { 0.18 } else { 0.12 })
    };
    ui.painter().rect_filled(rect, rect.height() * 0.5, fill);
    if kind == BannerKind::Info {
        ui.painter().rect_stroke(
            rect.shrink(t.stroke * 0.5),
            rect.height() * 0.5,
            Stroke::new(t.stroke, t.border),
            egui::StrokeKind::Outside,
        );
    }
    let mut x = rect.left() + pad.x;
    if let Some(glyph) = glyph {
        ui.painter().text(
            pos2(x, rect.center().y),
            egui::Align2::LEFT_CENTER,
            glyph,
            icons::font(t.typography.caption),
            accent,
        );
        x += icon_w;
    }
    ui.painter().galley(
        pos2(x, rect.center().y - galley.size().y / 2.0),
        galley,
        accent,
    );
    response
}

/// A pulsing loading placeholder of `size` — stands in for a value that is
/// being fetched (a price cell while pricing refreshes). Animates by itself
/// (schedules its own repaints while visible).
pub fn skeleton(ui: &mut Ui, t: &Tokens, size: Vec2) -> Response {
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
    crate::a11y::progress(&response, "Loading", None);
    let time = crate::motion::time(ui);
    let pulse = 0.5 + 0.5 * (time * 3.2).sin();
    let base = if t.dark { t.card_hover } else { t.border_soft };
    let fill = lerp_color(base, t.border_strong, pulse * 0.45);
    ui.painter().rect_filled(rect, t.rounding_xs(), fill);

    response
}

/// An accent-tinted indeterminate spinner, `size` px square.
pub fn spinner(ui: &mut Ui, t: &Tokens, size: f32) -> Response {
    let (rect, r) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    paint_spinner(ui, rect.center(), size, t.accent);
    crate::a11y::progress(&r, "Loading", None);
    r
}

/// A small inline spinner painted at `center`: a faint ring with a turning
/// quarter in `ink`. For a spinner inside another primitive (a pill, a
/// button, a meter's status), where [`spinner`]'s own allocation doesn't fit.
/// Schedules its own repaints.
pub(crate) fn paint_spinner(ui: &Ui, center: egui::Pos2, size: f32, ink: Color32) {
    let stroke_w = if size <= 12.0 { 1.8 } else { 2.0 };
    let r = (size - stroke_w) / 2.0;
    ui.painter()
        .circle_stroke(center, r, Stroke::new(stroke_w, ink.gamma_multiply(0.25)));
    let start = crate::motion::spin(ui, 1.1);
    let n = 12;
    let pts: Vec<egui::Pos2> = (0..=n)
        .map(|i| {
            let a = start + (i as f32 / n as f32) * std::f32::consts::FRAC_PI_2;
            center + vec2(a.cos(), a.sin()) * r
        })
        .collect();
    ui.painter()
        .add(egui::Shape::line(pts, Stroke::new(stroke_w, ink)));
}

/// A standalone Phosphor glyph centered in a tinted disc — the hero/greeting
/// avatar used by empty states (e.g. the chat "What do you want to build
/// today?" surface). Unlike `chat_avatar` this is not tied to a
/// `BubbleKind`: the caller picks the `glyph` and `diameter`, and the disc
/// uses the chat-avatar fill with the brand `accent` ink. The glyph scales to
/// ~46 % of the disc so larger avatars stay visually balanced.
pub fn icon_avatar(ui: &mut Ui, t: &Tokens, glyph: &str, diameter: f32) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(diameter), Sense::hover());
    crate::a11y::describe(&response, egui::Role::Image, icons::accessible_name(glyph));
    ui.painter()
        .circle_filled(rect.center(), diameter * 0.5, t.chat_avatar_bg);
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        glyph,
        icons::font(diameter * 0.46),
        t.accent,
    );
    response
}
