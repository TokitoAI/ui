//! The component building blocks.
//!
//! Each component is a free function taking `&mut Ui` and `&Tokens`. They are
//! intentionally low-level primitives — a [`card`] container, a [`list_row`],
//! an [`icon_button`] — that a consumer composes into domain widgets (a
//! project card, a design card, …) rather than a closed set of finished
//! widgets.
//!
//! Hover states animate through [`egui::Context::animate_bool_with_time`]:
//! every interactive component eases a `0.0..=1.0` factor and lerps colour
//! against it, so highlights are smooth in an immediate-mode redraw (egui
//! self-schedules the repaints while an animation is in flight).
//!
//! All text-style use ([`page_header`], [`section_header`]) assumes
//! [`crate::theme::apply`] has registered the named type scale — call it once
//! at startup.

use crate::tokens::Tokens;
use crate::{icons, lerp_color};
use egui::{
    pos2, vec2, Align, Color32, Layout, Pos2, Rect, Response, RichText, Sense, Stroke, TextStyle,
    Ui, UiBuilder, Vec2,
};
use std::{hash::Hash, time::Duration};

pub use crate::account::*;
pub use crate::browser::*;
pub use crate::menu::*;
pub use crate::settings::*;

/// How long a hover transition takes, in seconds.
const HOVER_TIME: f32 = 0.11;

/// Eased hover factor for `id`, `0.0` (rest) … `1.0` (hovered).
pub(crate) fn hover_t(ui: &Ui, id: egui::Id, hovered: bool) -> f32 {
    ui.ctx().animate_bool_with_time(id, hovered, HOVER_TIME)
}

// ---------------------------------------------------------------------------
// card
// ---------------------------------------------------------------------------

/// An animated, clickable card of fixed `size`.
///
/// On hover it eases fill `card` → `card_hover` and border `border` →
/// `border_strong`. `add_contents` runs inside the card with a uniform 16 px
/// inner margin, clipped to the card bounds.
///
/// Returns the card's [`Response`]. If `add_contents` adds its own interactive
/// widgets (a kebab menu, say), egui resolves the click to the top-most
/// widget — but the card response may still report `clicked()`; check the
/// inner widget's response first when both can fire.
pub fn card(ui: &mut Ui, t: &Tokens, size: Vec2, add_contents: impl FnOnce(&mut Ui)) -> Response {
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let hv = hover_t(ui, response.id, response.hovered());

    let fill = lerp_color(t.card, t.card_hover, hv);
    let border = lerp_color(t.border, t.border_strong, hv);
    let painter = ui.painter();
    painter.rect_filled(rect, t.rounding_md(), fill);
    painter.rect_stroke(
        rect.shrink(0.5),
        t.rounding_md(),
        Stroke::new(1.0, border),
        egui::StrokeKind::Outside,
    );

    let mut content = ui.new_child(
        UiBuilder::new()
            .max_rect(rect.shrink(t.space_4))
            .layout(Layout::top_down(Align::Min)),
    );
    content.set_clip_rect(rect.intersect(ui.clip_rect()));
    // Card captions are navigation labels, not selectable document text.
    // Selectable egui labels otherwise take the click from this card.
    // Real child buttons/menus retain their own independent click targets.
    content.style_mut().interaction.selectable_labels = false;
    add_contents(&mut content);
    response
}

#[cfg(test)]
mod card_hit_target_tests {
    use super::*;
    use egui_kittest::Harness;

    struct State {
        opened: usize,
        child_clicks: usize,
        label: Rect,
        child: Rect,
        body: Pos2,
    }

    impl Default for State {
        fn default() -> Self {
            Self {
                opened: 0,
                child_clicks: 0,
                label: Rect::NOTHING,
                child: Rect::NOTHING,
                body: Pos2::ZERO,
            }
        }
    }

    #[test]
    fn captions_open_card_but_nested_buttons_do_not_47() {
        let mut h = Harness::builder()
            .with_size(vec2(400.0, 240.0))
            .build_ui_state(
                |ui, state: &mut State| {
                    let t = Tokens::dark();
                    let response = card(ui, &t, vec2(320.0, 180.0), |ui| {
                        state.label = ui.label("Project name").rect;
                        let button = text_button(ui, &t, ButtonKind::Secondary, "Menu", 30.0);
                        state.child = button.rect;
                        if button.clicked() {
                            state.child_clicks += 1;
                        }
                    });
                    state.body = response.rect.right_bottom() - vec2(12.0, 12.0);
                    if response.clicked() {
                        state.opened += 1;
                    }
                },
                State::default(),
            );
        h.run_steps(2);
        for (point, expected) in [(h.state().label.center(), 1), (h.state().body, 2)] {
            h.hover_at(point);
            h.run_steps(1);
            h.drag_at(point);
            h.run_steps(1);
            h.drop_at(point);
            h.run_steps(2);
            assert_eq!(h.state().opened, expected);
        }
        let point = h.state().child.center();
        h.hover_at(point);
        h.run_steps(1);
        h.drag_at(point);
        h.run_steps(1);
        h.drop_at(point);
        h.run_steps(2);
        assert_eq!(h.state().child_clicks, 1);
        assert_eq!(h.state().opened, 2, "child actions must not also navigate");
    }
}

/// A dashed "create new …" tile of fixed `size`.
///
/// Centred: a circular `+` mark over `label` (and optional `sublabel`). On
/// hover the dashed border eases toward the accent while the tile body stays
/// transparent.
pub fn new_tile(
    ui: &mut Ui,
    t: &Tokens,
    label: &str,
    sublabel: Option<&str>,
    size: Vec2,
) -> Response {
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let hv = hover_t(ui, response.id, response.hovered());

    let border = lerp_color(t.border_strong, t.accent, hv);
    paint_dashed_rect(ui.painter(), rect.shrink(1.0), border, 1.5, 6.0, 4.0);

    let center = rect.center();
    let circle_c = pos2(center.x, center.y - 14.0);
    ui.painter().circle_filled(circle_c, 20.0, t.accent_soft);
    ui.painter().text(
        circle_c,
        egui::Align2::CENTER_CENTER,
        icons::ph::PLUS,
        icons::font(20.0),
        t.accent,
    );
    ui.painter().text(
        pos2(center.x, center.y + 16.0),
        egui::Align2::CENTER_CENTER,
        label,
        TextStyle::Body.resolve(ui.style()),
        t.text,
    );
    if let Some(sub) = sublabel {
        ui.painter().text(
            pos2(center.x, center.y + 33.0),
            egui::Align2::CENTER_CENTER,
            sub,
            TextStyle::Small.resolve(ui.style()),
            t.text_3,
        );
    }
    response
}

// ---------------------------------------------------------------------------
// buttons
// ---------------------------------------------------------------------------

/// A square, frameless icon button. `glyph` is a [`icons::ph`] constant.
///
/// `side` is the button's width and height; `ink` is the glyph's rest colour
/// (pass `t.text_2` for a muted button, `t.text` or `t.accent` for a
/// prominent one). Hover eases a soft background in and brightens the glyph.
pub fn icon_button(ui: &mut Ui, t: &Tokens, glyph: &str, side: f32, ink: Color32) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(side), Sense::click());
    let hv = hover_t(ui, response.id, response.hovered());
    if hv > 0.001 {
        ui.painter()
            .rect_filled(rect, t.rounding_sm(), t.card.gamma_multiply(hv));
        ui.painter().rect_stroke(
            rect.shrink(0.5),
            t.rounding_sm(),
            Stroke::new(1.0, t.border.gamma_multiply(hv)),
            egui::StrokeKind::Outside,
        );
    }
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        glyph,
        icons::font(side * 0.5),
        lerp_color(ink, Color32::WHITE, 0.3 * hv),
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
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(side), Sense::click());
    let hv = hover_t(ui, response.id, response.hovered());
    if hv > 0.001 {
        ui.painter()
            .rect_filled(rect, t.rounding_sm(), t.row_hover.gamma_multiply(hv));
    }
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        glyph,
        icons::font(16.0),
        lerp_color(ink, t.text, hv),
    );
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response
}

/// Visual weight of a [`text_button`].
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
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
            lerp_color(t.accent, lighten(t.accent, 0.12), hv),
            t.accent_ink,
            None,
        ),
        ButtonKind::Secondary => (
            lerp_color(t.card, t.card_hover, hv),
            lerp_color(t.text_2, t.text, hv),
            Some(lerp_color(t.border, t.border_strong, hv)),
        ),
        ButtonKind::Danger => (
            lerp_color(t.danger, lighten(t.danger, 0.12), hv),
            Color32::WHITE,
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
            rect.shrink(0.5),
            t.rounding_sm(),
            Stroke::new(1.0, b),
            egui::StrokeKind::Outside,
        );
    }
}

/// How big a [`text_button_sized`] is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ButtonSize {
    /// 30 pt tall, 12 pt side padding, 13 pt text at weight 500 (600 for a
    /// primary button): a button that sits inside a settings row or a header.
    Sm,
    /// 34 pt tall, 16 pt side padding, the button text style: the default
    /// size of a dialog's actions.
    Md,
}

impl ButtonSize {
    fn height(self) -> f32 {
        match self {
            ButtonSize::Sm => 30.0,
            ButtonSize::Md => 34.0,
        }
    }
}

/// The text of a button at `size`: a galley with no baked colour.
fn button_galley(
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
            crate::theme::weighted_galley(ui, label, 13.0, w, Color32::PLACEHOLDER)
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
    let live = state.enabled && !state.busy;
    let galley = button_galley(ui, kind, Some(size), label);
    let pad = if size == ButtonSize::Sm {
        t.space_3
    } else {
        t.space_4
    };
    let spin_w = if state.busy { 12.0 + 7.0 } else { 0.0 };
    let width = (galley.size().x + spin_w + pad * 2.0).max(state.min_width);
    let sense = if live { Sense::click() } else { Sense::hover() };
    let (rect, response) = ui.allocate_exact_size(vec2(width, size.height()), sense);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, live, label));
    let hv = hover_t(ui, response.id, live && response.hovered());
    let (fill, ink, border) = if state.enabled {
        button_visuals(t, kind, hv)
    } else {
        (t.card_hover, t.text_disabled, None)
    };
    paint_button_chrome(ui, rect, t, fill, border);
    let x = rect.center().x - (galley.size().x + spin_w) / 2.0;
    if state.busy {
        paint_spinner(ui, pos2(x + 6.0, rect.center().y), 12.0, ink);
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
    text_button_impl(ui, t, kind, Some(size), size.height(), label)
}

/// A [`text_button`]'s width for its laid-out label.
fn label_text_button_width(t: &Tokens, size: Option<ButtonSize>, galley: &egui::Galley) -> f32 {
    let pad = if size == Some(ButtonSize::Sm) {
        t.space_3
    } else {
        t.space_4
    };
    galley.size().x + pad * 2.0
}

/// An [`icon_text_button`]'s width for its laid-out label at `height`.
fn icon_text_button_width(
    t: &Tokens,
    size: Option<ButtonSize>,
    galley: &egui::Galley,
    height: f32,
) -> f32 {
    let compact = size == Some(ButtonSize::Sm);
    let icon_size = if compact { 16.0 } else { height * 0.46 };
    let gap = if compact { 6.0 } else { t.space_2 };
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
    let (rect, response) = ui.allocate_exact_size(vec2(width, height), Sense::click());
    // Painted by hand, so name it for accessibility (and kittest queries).
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label));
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
    icon_text_button_impl(ui, t, kind, Some(size), icon, label, size.height())
}

fn icon_text_button_impl(
    ui: &mut Ui,
    t: &Tokens,
    kind: ButtonKind,
    size: Option<ButtonSize>,
    icon: &str,
    label: &str,
    height: f32,
) -> Response {
    let compact = size == Some(ButtonSize::Sm);
    let icon_size = if compact { 16.0 } else { height * 0.46 };
    if label.is_empty() {
        let (rect, response) = ui.allocate_exact_size(Vec2::splat(height), Sense::click());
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
    let gap = if compact { 6.0 } else { t.space_2 };
    let galley = button_galley(ui, kind, size, label);
    let width = icon_text_button_width(t, size, &galley, height);
    let (rect, response) = ui.allocate_exact_size(vec2(width, height), Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), label)
    });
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
        egui::Label::new(RichText::new(label).color(t.accent).size(13.0)).sense(Sense::click()),
    );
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
    let pad = vec2(9.0, 4.0);
    let (rect, response) = ui.allocate_exact_size(galley.size() + pad * 2.0, Sense::hover());
    ui.painter().rect_filled(rect, t.rounding_sm(), t.card);
    ui.painter().rect_stroke(
        rect.shrink(0.5),
        t.rounding_sm(),
        Stroke::new(1.0, t.border),
        egui::StrokeKind::Outside,
    );
    ui.painter()
        .galley(rect.center() - galley.size() / 2.0, galley, t.text_3);
    response
}

// ---------------------------------------------------------------------------
// menu (kebab / dropdown)
// ---------------------------------------------------------------------------

/// A kebab / dropdown menu: an [`icon_button`] trigger that opens a popup of
/// [`menu_item`]s below it.
///
/// `id_source` must be stable and unique (the popup's open state is keyed off
/// it — pass e.g. `("design_kebab", design_id)`). The popup closes when an
/// item is clicked or the user clicks away. Returns the trigger's [`Response`].
pub fn menu_button(
    ui: &mut Ui,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    glyph: &str,
    side: f32,
    add_items: impl FnOnce(&mut Ui),
) -> Response {
    let trigger = icon_button(ui, t, glyph, side, t.text_2);
    popup_menu(&trigger, t, id_source, add_items);
    trigger
}

/// The least outer width of a menu opened by [`popup_menu`].
pub const MENU_W: f32 = 256.0;

/// The widest outer width a menu grows to for a long label (a 420 pt row plus
/// the menu's padding and border); past it a label is cut with "…".
pub const MENU_MAX_W: f32 = 430.0;

/// The least width of a [`select`] menu.
const MENU_MIN_W: f32 = 120.0;

/// Padding between a menu's edge and its rows.
const MENU_PAD: f32 = 4.0;

/// Attach a [`menu_button`]-style popup of [`menu_item`]s to any `trigger`
/// (e.g. a bordered square [`icon_text_button`] with an empty label in a
/// toolbar): clicking the trigger toggles the popup below it, and it closes
/// when an item is clicked or the user clicks away. `id_source` keys the
/// open state — stable and unique, as for [`menu_button`].
///
/// The menu is at least [`MENU_W`] wide (wider only when a row's label needs it,
/// up to [`MENU_MAX_W`] (430 pt)), on a `card` fill with a hairline border, a
/// shadow and 4 pt of padding, and its rows sit flush (no item spacing). Build
/// it from [`menu_row`], [`menu_separator`] and [`menu_label`]. It opens
/// below the trigger, right-aligned when the trigger is in the right half of
/// the window. Use [`popup_menu_w`] for a different width.
pub fn popup_menu(
    trigger: &Response,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    add_items: impl FnOnce(&mut Ui),
) {
    popup_menu_w(trigger, t, MENU_W, id_source, add_items);
}

/// [`popup_menu`] with an explicit outer `width`.
///
/// egui sizes a popup's `Area` at `Spacing::default_area_size` (600 x 400)
/// unless told otherwise, so every row that fills `available_width()` would
/// stretch across the window; the width is therefore always set.
pub fn popup_menu_w(
    trigger: &Response,
    t: &Tokens,
    width: f32,
    id_source: impl Hash + std::fmt::Debug,
    add_items: impl FnOnce(&mut Ui),
) {
    let in_right_half = trigger.rect.center().x > trigger.ctx.content_rect().center().x;
    let look = MenuLook {
        width,
        frame: menu_frame(t),
        align: if in_right_half {
            egui::RectAlign::BOTTOM_END
        } else {
            egui::RectAlign::BOTTOM_START
        },
    };
    let inner_w = menu_inner_width(width, t);
    let popup_id = egui::Id::new(id_source);
    toggle_popup(
        trigger,
        popup_id,
        egui::PopupCloseBehavior::CloseOnClick,
        Some(look),
        |ui| {
            // `width` is the least width: a row wider than it makes the menu
            // that wide (up to a cap) instead of cutting its label.
            crate::menu::menu_begin(ui, popup_id, inner_w);
            ui.spacing_mut().item_spacing.y = 0.0;
            add_items(ui);
            crate::menu::menu_end(ui, popup_id, inner_w);
        },
    );
}

/// The frame of a popup menu: `card` fill, 1 px `border`, `radius_md`, 4 pt
/// padding and the popup shadow.
fn menu_frame(t: &Tokens) -> egui::Frame {
    egui::Frame::new()
        .fill(t.card)
        .stroke(Stroke::new(1.0, t.border))
        .corner_radius(t.rounding_md())
        .inner_margin(egui::Margin::same(MENU_PAD as i8))
        .shadow(t.popup_shadow())
}

/// Content width of a menu `width` wide overall: its padding and stroke come off.
fn menu_inner_width(width: f32, _t: &Tokens) -> f32 {
    width - MENU_PAD * 2.0 - 2.0
}

/// How a popup is sized and placed, for [`toggle_popup`].
struct MenuLook {
    width: f32,
    frame: egui::Frame,
    align: egui::RectAlign,
}

/// A click-to-toggle popup under `trigger`, closing per `close` (and on
/// Escape, or when an item asks to close). With a `look` it gets that width,
/// frame and alignment.
///
/// egui opens popups in `Order::Foreground`, which loses to a [`modal`]
/// (`Order::Tooltip`): the dialog would paint over the menu and swallow
/// clicks on its rows. When the trigger lives in a `Tooltip` layer, open the
/// popup in that order too and pin it as a sublayer of the trigger's layer, so
/// it always sits directly above the dialog that owns it.
fn toggle_popup(
    trigger: &Response,
    popup_id: egui::Id,
    close: egui::PopupCloseBehavior,
    look: Option<MenuLook>,
    add_contents: impl FnOnce(&mut Ui),
) {
    let parent = trigger.layer_id;
    let above_modal = parent.order == egui::Order::Tooltip;
    let mut popup = egui::Popup::from_toggle_button_response(trigger)
        .id(popup_id)
        .close_behavior(close);
    if let Some(look) = look {
        popup = popup
            .width(look.width)
            .frame(look.frame)
            .align(look.align)
            .gap(6.0);
    }
    if above_modal {
        popup = popup.kind(egui::PopupKind::Tooltip).info(
            egui::UiStackInfo::new(egui::UiKind::Popup).with_tag_value(
                egui::containers::menu::MenuConfig::MENU_CONFIG_TAG,
                egui::containers::menu::MenuConfig::new().close_behavior(close),
            ),
        );
    }
    let shown = popup.show(add_contents);
    if above_modal && shown.is_some() {
        trigger
            .ctx
            .set_sublayer(parent, egui::LayerId::new(egui::Order::Tooltip, popup_id));
    }
}

/// A click-to-toggle popover under `trigger` that **stays open** while its
/// contents are clicked — for a small panel of buttons and text (the save
/// status popover), unlike [`popup_menu`], which closes on any click.
///
/// It closes on a click outside it, on Escape, or when the trigger is
/// clicked again. A popup opened from inside it (a [`select`] or
/// [`menu_button`]) lives in another layer, so using it counts as a click
/// outside and closes the popover; keep nested menus out of it. `width` fixes the panel width; `id_source` keys the open
/// state — stable and unique, as for [`popup_menu`]. It shares
/// [`popup_menu`]'s modal-aware layering, so it works inside a [`modal`].
pub fn popover(
    trigger: &Response,
    id_source: impl Hash + std::fmt::Debug,
    width: f32,
    add_contents: impl FnOnce(&mut Ui),
) {
    toggle_popup(
        trigger,
        egui::Id::new(id_source),
        egui::PopupCloseBehavior::CloseOnClickOutside,
        None,
        |ui| {
            ui.set_width(width);
            add_contents(ui);
        },
    );
}

/// A [`popover`] dressed as a menu: `card` fill, 1 px `border`, radius 12,
/// 4 pt padding and the popup shadow, `width` wide in all (content gets
/// `width` less the padding and border), right edges aligned with the
/// trigger when it sits in the right half of the window. For a panel that
/// hangs from a header button (the credits ring's summary).
pub fn popover_card(
    trigger: &Response,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    width: f32,
    add_contents: impl FnOnce(&mut Ui),
) {
    let in_right_half = trigger.rect.center().x > trigger.ctx.content_rect().center().x;
    let look = MenuLook {
        width,
        frame: menu_frame(t),
        align: if in_right_half {
            egui::RectAlign::BOTTOM_END
        } else {
            egui::RectAlign::BOTTOM_START
        },
    };
    let inner_w = menu_inner_width(width, t);
    toggle_popup(
        trigger,
        egui::Id::new(id_source),
        egui::PopupCloseBehavior::CloseOnClickOutside,
        Some(look),
        |ui| {
            ui.set_width(inner_w);
            ui.spacing_mut().item_spacing.y = 0.0;
            add_contents(ui);
        },
    );
}

/// One row of a [`menu_button`] popup: a leading icon + a label, as a
/// [`menu_row`].
///
/// Returns `true` on the frame it is clicked (which also closes the menu).
pub fn menu_item(ui: &mut Ui, t: &Tokens, glyph: &str, label: &str) -> bool {
    menu_row(
        ui,
        t,
        MenuRow {
            icon: Some(glyph),
            label,
            ..Default::default()
        },
    )
    .clicked()
}

// ---------------------------------------------------------------------------
// rows & inputs
// ---------------------------------------------------------------------------

/// A full-width, **left-aligned**, hover-highlighted clickable list row.
///
/// `egui`'s `SelectableLabel` / `Button` centre their text and `add_sized`
/// centres the widget — both produce floating, centred labels that read as
/// broken in a menu or list. This paints the row manually: a background fill
/// on hover / selection and the `job` galley pinned to the left edge. Build
/// `job` with [`icons::icon_text`].
pub fn list_row(ui: &mut Ui, t: &Tokens, job: egui::text::LayoutJob, selected: bool) -> Response {
    let height = 32.0;
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::selected(
            egui::WidgetType::Button,
            ui.is_enabled(),
            selected,
            job.text.trim(),
        )
    });
    let hv = hover_t(ui, response.id, response.hovered());
    let bg = if selected {
        t.accent_soft
    } else {
        t.card_hover.gamma_multiply(hv)
    };
    if bg.a() > 0 {
        ui.painter().rect_filled(rect, t.rounding_sm(), bg);
    }
    let galley = ui.fonts_mut(|f| f.layout_job(job));
    let pos = pos2(rect.left() + 10.0, rect.center().y - galley.size().y / 2.0);
    ui.painter().galley(pos, galley, t.text);
    response
}

/// A bordered single-line text input.
///
/// `id_source` must be **stable and unique** across frames — the inner
/// `TextEdit`'s identity (focus, cursor, undo history) is keyed off it. Pass
/// something like `"project_name"`, never a value derived from layout
/// position. `width` fixes the field width. Returns the `TextEdit` response.
pub fn text_input(
    ui: &mut Ui,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    value: &mut String,
    hint: &str,
    width: f32,
) -> Response {
    bordered_input(
        ui,
        t,
        egui::Id::new(id_source),
        value,
        hint,
        width,
        None,
        false,
        1,
    )
}

/// The same bordered [`text_input`] with a bounded, scrollable multiline body.
/// `rows` controls visible height, not how much text the user can enter.
pub fn text_input_with_rows(
    ui: &mut Ui,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    value: &mut String,
    hint: &str,
    width: f32,
    rows: usize,
) -> Response {
    bordered_input(
        ui,
        t,
        egui::Id::new(id_source),
        value,
        hint,
        width,
        None,
        false,
        rows.max(2),
    )
}

#[cfg(test)]
mod multiline_input_tests {
    use super::*;

    #[test]
    fn multiline_notes_keep_all_content_without_expanding_the_form_49() {
        let ctx = egui::Context::default();
        let mut value = (0..200)
            .map(|n| format!("Note {n}"))
            .collect::<Vec<_>>()
            .join("\n");
        let original = value.clone();
        let mut height = 0.0;
        let _ = ctx.run_ui(Default::default(), |ui| {
            let before = ui.cursor().min.y;
            text_input_with_rows(ui, &Tokens::dark(), "notes", &mut value, "Notes", 300.0, 4);
            height = ui.cursor().min.y - before;
        });
        assert_eq!(value, original);
        assert!(
            height > 34.0 && height < 160.0,
            "bounded four-row field: {height}"
        );
    }
}

/// A bordered single-line input that **masks** its content (API keys, secrets).
///
/// Identical to [`text_input`] but the characters render as dots. Same
/// stable-`id_source` rule.
pub fn secret_input(
    ui: &mut Ui,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    value: &mut String,
    hint: &str,
    width: f32,
) -> Response {
    bordered_input(
        ui,
        t,
        egui::Id::new(id_source),
        value,
        hint,
        width,
        None,
        true,
        1,
    )
}

/// A bordered search field: a magnifier glyph + a single-line text edit.
///
/// Same identity rules as [`text_input`].
pub fn search_field(
    ui: &mut Ui,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    query: &mut String,
    hint: &str,
    width: f32,
) -> Response {
    bordered_input(
        ui,
        t,
        egui::Id::new(id_source),
        query,
        hint,
        width,
        Some(icons::ph::MAGNIFYING_GLASS),
        false,
        1,
    )
}

/// Shared implementation behind [`text_input`], [`search_field`] and
/// [`secret_input`].
fn bordered_input(
    ui: &mut Ui,
    t: &Tokens,
    id: egui::Id,
    value: &mut String,
    hint: &str,
    width: f32,
    leading_glyph: Option<&str>,
    mask: bool,
    rows: usize,
) -> Response {
    let height = if rows == 1 {
        34.0
    } else {
        ui.text_style_height(&TextStyle::Body) * rows as f32 + t.space_3 * 2.0
    };
    let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    let focused = ui.memory(|m| m.has_focus(id));
    let border = if focused { t.accent } else { t.border };
    ui.painter().rect_filled(rect, t.rounding_sm(), t.bg_chrome);
    ui.painter().rect_stroke(
        rect.shrink(0.5),
        t.rounding_sm(),
        Stroke::new(1.0, border),
        egui::StrokeKind::Outside,
    );
    let text_left = if let Some(glyph) = leading_glyph {
        ui.painter().text(
            pos2(rect.left() + 12.0, rect.center().y),
            egui::Align2::LEFT_CENTER,
            glyph,
            icons::font(14.0),
            t.text_3,
        );
        rect.left() + 32.0
    } else {
        rect.left() + 11.0
    };
    let edit_rect = Rect::from_min_max(
        pos2(
            text_left,
            rect.top() + if rows > 1 { t.space_3 } else { 0.0 },
        ),
        pos2(
            rect.right() - 9.0,
            rect.bottom() - if rows > 1 { t.space_3 } else { 0.0 },
        ),
    );
    let mut edit_ui = ui.new_child(UiBuilder::new().max_rect(edit_rect).layout(if rows == 1 {
        Layout::left_to_right(Align::Center)
    } else {
        Layout::top_down(Align::Min)
    }));
    edit_ui.set_clip_rect(edit_rect.intersect(ui.clip_rect()));
    let edit = if rows == 1 {
        egui::TextEdit::singleline(value)
    } else {
        egui::TextEdit::multiline(value)
    };
    let edit = edit
        .id(id)
        // Explicitly dim — egui's default hint color tracks the theme's
        // weak text, which in our dark tokens is nearly full-ink and
        // reads as real content.
        .hint_text(egui::RichText::new(hint).color(t.text_3))
        .frame(egui::Frame::NONE)
        .password(mask)
        .desired_width(edit_rect.width());
    if rows == 1 {
        edit_ui.add(edit)
    } else {
        egui::ScrollArea::vertical()
            .id_salt(id.with("multiline_scroll"))
            .max_height(edit_rect.height())
            .min_scrolled_height(edit_rect.height())
            .auto_shrink([false, false])
            .show(&mut edit_ui, |ui| ui.add(edit))
            .inner
    }
}

/// A switch / toggle with a trailing `label`.
///
/// Flips `*value` on click and animates the knob + track. Returns the row's
/// [`Response`].
pub fn toggle(ui: &mut Ui, t: &Tokens, value: &mut bool, label: &str) -> Response {
    let track = vec2(38.0, 22.0);
    let galley = ui.painter().layout_no_wrap(
        label.to_owned(),
        TextStyle::Body.resolve(ui.style()),
        Color32::PLACEHOLDER,
    );
    let total = vec2(track.x + 9.0 + galley.size().x, track.y);
    let (rect, mut response) = ui.allocate_exact_size(total, Sense::click());
    if response.clicked() {
        *value = !*value;
        response.mark_changed();
    }
    let on = ui
        .ctx()
        .animate_bool_with_time(response.id, *value, HOVER_TIME);

    let track_rect = Rect::from_min_size(rect.min, track);
    ui.painter().rect_filled(
        track_rect,
        egui::CornerRadius::same((track.y / 2.0) as u8),
        lerp_color(t.border_strong, t.accent, on),
    );
    let knob_x = egui::lerp((track_rect.left() + 11.0)..=(track_rect.right() - 11.0), on);
    ui.painter().circle_filled(
        pos2(knob_x, track_rect.center().y),
        8.0,
        Color32::from_rgb(0xfa, 0xfb, 0xfc),
    );
    ui.painter().galley(
        pos2(
            track_rect.right() + 9.0,
            rect.center().y - galley.size().y / 2.0,
        ),
        galley,
        t.text,
    );
    response
}

/// A bare 32 x 18 switch for a settings row: `accent` track when on, a 14 pt
/// knob, no label (the row carries it). Flips `*value` on click. Use
/// [`toggle`] when the switch has its own trailing label.
pub fn switch(ui: &mut Ui, t: &Tokens, value: &mut bool) -> Response {
    let (rect, mut response) = ui.allocate_exact_size(vec2(32.0, 18.0), Sense::click());
    if response.clicked() {
        *value = !*value;
        response.mark_changed();
    }
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::Checkbox, ui.is_enabled(), *value, "")
    });
    let on = ui
        .ctx()
        .animate_bool_with_time(response.id, *value, HOVER_TIME);
    ui.painter().rect_filled(
        rect,
        egui::CornerRadius::same(9),
        lerp_color(t.border_strong, t.accent, on),
    );
    let knob_x = egui::lerp((rect.left() + 9.0)..=(rect.right() - 9.0), on);
    ui.painter().circle_filled(
        pos2(knob_x, rect.center().y),
        7.0,
        Color32::from_rgb(0xfa, 0xfb, 0xfc),
    );
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response
}

// ---------------------------------------------------------------------------
// modal
// ---------------------------------------------------------------------------

fn modal_seen_id() -> egui::Id {
    egui::Id::new("tokito_ui_modal_seen_pass")
}

/// Whether any [`modal`] was on screen in the previous frame. A global
/// shortcut asks this before acting, so it never fires underneath a dialog
/// it does not know about. Call it before this frame's modals are drawn.
pub fn any_modal_open(ctx: &egui::Context) -> bool {
    let now = ctx.cumulative_pass_nr();
    ctx.data(|d| d.get_temp::<u64>(modal_seen_id()))
        .is_some_and(|seen| now.saturating_sub(seen) <= 2)
}

/// A centred modal dialog over a dimmed backdrop.
///
/// Renders only while `*open` is `true`. Sets `*open = false` when the user
/// presses Escape, clicks the backdrop, or clicks the close button. Escape is
/// consumed so later workspace handlers cannot act on the same dismissal
/// (except while an [`inline_text_field`] has focus: it owns Escape, to revert
/// its text). `add_contents` runs inside the dialog body (16 px inset,
/// `width` wide).
///
/// Call this at the top level of a frame (like a context-menu / overlay), not
/// nested inside a panel.
pub fn modal(
    ctx: &egui::Context,
    t: &Tokens,
    open: &mut bool,
    title: &str,
    width: f32,
    add_contents: impl FnOnce(&mut Ui),
) {
    modal_closable(ctx, t, open, title, width, true, add_contents);
}

/// [`modal`] that can be told not to close: with `closable` false, Escape
/// (still consumed), a click on the backdrop and the close button do nothing
/// (the button is not drawn), and `*open` is never cleared. For a dialog that
/// is in the middle of something that must not be abandoned.
pub fn modal_closable(
    ctx: &egui::Context,
    t: &Tokens,
    open: &mut bool,
    title: &str,
    width: f32,
    closable: bool,
    add_contents: impl FnOnce(&mut Ui),
) {
    modal_with(
        ctx,
        t,
        open,
        title,
        width,
        closable,
        ModalChrome::Padded,
        add_contents,
    );
}

/// How a [`modal_with`] dialog frames its content.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ModalChrome {
    /// The classic dialog: the title and a close button on the first line,
    /// then the content inside a 16 pt inset.
    Padded,
    /// A 48 pt title bar (title 14 / 600 inset 20, a 28 pt ghost close button
    /// inset 12) over a `border_soft` hairline, then a body with **no**
    /// padding, so a sidebar can run the full height. The content places
    /// its own margins.
    Bar,
}

/// [`modal_closable`] with a choice of [`ModalChrome`].
#[allow(clippy::too_many_arguments)]
pub fn modal_with(
    ctx: &egui::Context,
    t: &Tokens,
    open: &mut bool,
    title: &str,
    width: f32,
    closable: bool,
    chrome: ModalChrome,
    add_contents: impl FnOnce(&mut Ui),
) {
    if !*open {
        return;
    }
    if !crate::settings::field_owns_escape(ctx)
        && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape))
        && closable
    {
        *open = false;
        return;
    }
    let pass = ctx.cumulative_pass_nr();
    ctx.data_mut(|d| d.insert_temp(modal_seen_id(), pass));

    let screen = ctx.content_rect();
    // Dimmed backdrop — a full-screen click target that closes the modal.
    let backdrop = egui::Area::new(egui::Id::new(("tokito_ui_modal_backdrop", title)))
        .order(egui::Order::Foreground)
        .fixed_pos(screen.min)
        .show(ctx, |ui| {
            let resp = ui.allocate_rect(screen, Sense::click());
            ui.painter()
                .rect_filled(screen, 0.0, Color32::from_black_alpha(150));
            resp
        });
    if backdrop.inner.clicked() && closable {
        *open = false;
    }

    // The dialog itself, centred, above the backdrop.
    // Keep the dialog in a strictly higher order than its full-screen
    // backdrop. Two Areas in the same order rely on retained interaction
    // ordering; after an Escape frame (which intentionally renders neither
    // Area), reopening could restore the backdrop above the visible dialog
    // and make every control click-dead. `Tooltip` is egui's top normal UI
    // order (below Debug), so popups owned by controls can still participate
    // while the modal itself always wins over the Foreground backdrop.
    egui::Area::new(egui::Id::new(("tokito_ui_modal", title)))
        .order(egui::Order::Tooltip)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, -20.0])
        .show(ctx, |ui| {
            let margin = if chrome == ModalChrome::Padded {
                egui::Margin::same((t.space_4) as i8)
            } else {
                egui::Margin::ZERO
            };
            egui::Frame::new()
                .fill(t.bg_chrome)
                .stroke(Stroke::new(1.0, t.border_strong))
                .corner_radius(t.rounding_md())
                .inner_margin(margin)
                .shadow(if chrome == ModalChrome::Bar {
                    t.popup_shadow()
                } else {
                    egui::epaint::Shadow::NONE
                })
                .show(ui, |ui| {
                    ui.set_width(width);
                    match chrome {
                        ModalChrome::Padded => {
                            ui.horizontal(|ui| {
                                ui.label(crate::theme::weight(
                                    RichText::new(title)
                                        .text_style(TextStyle::Name("h2".into()))
                                        .color(t.text),
                                    crate::theme::W_SEMIBOLD,
                                ));
                                if closable {
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        let x = icon_button(ui, t, icons::ph::X, 26.0, t.text_2);
                                        x.widget_info(|| {
                                            egui::WidgetInfo::labeled(
                                                egui::WidgetType::Button,
                                                true,
                                                "Close",
                                            )
                                        });
                                        if x.clicked() {
                                            *open = false;
                                        }
                                    });
                                }
                            });
                            ui.add_space(t.space_3);
                            add_contents(ui);
                        }
                        ModalChrome::Bar => {
                            let gap = std::mem::replace(&mut ui.spacing_mut().item_spacing.y, 0.0);
                            modal_title_bar(ui, t, title, closable, open);
                            ui.spacing_mut().item_spacing.y = gap;
                            add_contents(ui);
                        }
                    }
                });
        });
}

/// The [`ModalChrome::Bar`] title bar.
fn modal_title_bar(ui: &mut Ui, t: &Tokens, title: &str, closable: bool, open: &mut bool) {
    const BAR_H: f32 = 48.0;
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), BAR_H), Sense::hover());
    let g = crate::theme::weighted_galley(ui, title, 14.0, crate::theme::W_SEMIBOLD, t.text);
    ui.painter().galley(
        pos2(rect.left() + 20.0, rect.center().y - g.size().y / 2.0),
        g,
        t.text,
    );
    let y = rect.bottom() - 0.5;
    ui.painter().hline(
        rect.left()..=rect.right(),
        y,
        Stroke::new(1.0, t.border_soft),
    );
    if closable {
        let x_rect = Rect::from_center_size(
            pos2(rect.right() - 12.0 - 14.0, rect.center().y),
            Vec2::splat(28.0),
        );
        let mut x_ui = ui.new_child(UiBuilder::new().max_rect(x_rect));
        let x = ghost_icon_button(&mut x_ui, t, icons::ph::X, 28.0, t.text_2);
        x.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, "Close"));
        if x.clicked() {
            *open = false;
        }
    }
}

// ---------------------------------------------------------------------------
// headers
// ---------------------------------------------------------------------------

/// A page header: a large title over a muted subtitle.
pub fn page_header(ui: &mut Ui, t: &Tokens, title: &str, subtitle: &str) {
    ui.label(crate::theme::weight(
        RichText::new(title)
            .text_style(TextStyle::Heading)
            .color(t.text),
        crate::theme::W_SEMIBOLD,
    ));
    ui.add_space(6.0);
    ui.label(RichText::new(subtitle).size(14.0).color(t.text_2));
}

/// A section header: an `h2` title with an optional right-aligned action link.
///
/// Returns `Some(response)` for the action link when `action` is given, so the
/// caller can test `.clicked()` (and anything else a [`Response`] carries).
pub fn section_header(
    ui: &mut Ui,
    t: &Tokens,
    title: &str,
    action: Option<&str>,
) -> Option<Response> {
    let mut action_resp = None;
    ui.horizontal(|ui| {
        ui.label(crate::theme::weight(
            RichText::new(title)
                .text_style(TextStyle::Name("h2".into()))
                .color(t.text),
            crate::theme::W_SEMIBOLD,
        ));
        if let Some(action) = action {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                action_resp = Some(link(ui, t, action));
            });
        }
    });
    action_resp
}

// ---------------------------------------------------------------------------
// vertical navigation
// ---------------------------------------------------------------------------

/// A vertical-navigation row — a full-width clickable item, 30 pt tall.
///
/// For sidebars: a settings dialog's section list, a wizard's steps. Selection
/// is *quiet*: a `row_selected` fill and a `text` label at weight 500, not a
/// saturated accent pill. Hover is `row_hover`. Returns its [`Response`].
/// With a leading icon, use [`nav_item_icon`].
pub fn nav_item(ui: &mut Ui, t: &Tokens, label: &str, selected: bool) -> Response {
    nav_item_inner(ui, t, None, label, selected, None)
}

/// A [`nav_item`] with a leading 15 pt Phosphor glyph (`glyph`, an
/// [`icons::ph`] constant) in `text_3` (`text_2` when selected).
pub fn nav_item_icon(
    ui: &mut Ui,
    t: &Tokens,
    glyph: &str,
    label: &str,
    selected: bool,
) -> Response {
    nav_item_inner(ui, t, Some(glyph), label, selected, None)
}

/// A [`nav_item_icon`] with a 6 pt status dot at its right edge, in `dot`
/// (`danger` for a failed payment on "Plan & billing"). The dot is the whole
/// signal here; the page it opens says what is wrong.
pub fn nav_item_icon_dot(
    ui: &mut Ui,
    t: &Tokens,
    glyph: &str,
    label: &str,
    selected: bool,
    dot: Option<Color32>,
) -> Response {
    nav_item_inner(ui, t, Some(glyph), label, selected, dot)
}

fn nav_item_inner(
    ui: &mut Ui,
    t: &Tokens,
    glyph: Option<&str>,
    label: &str,
    selected: bool,
    dot: Option<Color32>,
) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::Button, ui.is_enabled(), selected, label)
    });
    let hv = hover_t(ui, response.id, response.hovered());
    let bg = if selected {
        t.row_selected
    } else {
        t.row_hover.gamma_multiply(hv)
    };
    if bg.a() > 0 {
        ui.painter().rect_filled(rect, t.rounding_sm(), bg);
    }
    let mut x = rect.left() + t.space_2;
    if let Some(glyph) = glyph {
        ui.painter().text(
            pos2(x + 7.5, rect.center().y),
            egui::Align2::CENTER_CENTER,
            glyph,
            icons::font(15.0),
            if selected { t.text_2 } else { t.text_3 },
        );
        x += 15.0 + 9.0;
    }
    let (w, ink) = if selected {
        (crate::theme::W_MEDIUM, t.text)
    } else {
        (crate::theme::W_REGULAR, lerp_color(t.text_2, t.text, hv))
    };
    let g = crate::theme::weighted_galley(ui, label, 13.0, w, ink);
    ui.painter()
        .galley(pos2(x, rect.center().y - g.size().y / 2.0), g, ink);
    if let Some(dot) = dot {
        ui.painter().circle_filled(
            pos2(rect.right() - t.space_2 - 3.0, rect.center().y),
            3.0,
            dot,
        );
    }
    if response.hovered() && !selected {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response
}

// ---------------------------------------------------------------------------
// form controls
// ---------------------------------------------------------------------------

/// A square checkbox with a `label` and an optional `description` line beneath.
///
/// Clicking anywhere on the row flips `*value`; the box eases an animated tick
/// in. `description` is muted helper text under the label. Returns the row's
/// [`Response`] — test `.changed()` to react to a flip. Use this (not
/// [`toggle`]) when the control is one of several settings in a form; reach
/// for [`toggle`] for a single prominent on/off switch.
pub fn checkbox(
    ui: &mut Ui,
    t: &Tokens,
    value: &mut bool,
    label: &str,
    description: Option<&str>,
) -> Response {
    let box_side = 18.0_f32;
    let gap = 10.0;
    let label_galley = ui.painter().layout_no_wrap(
        label.to_owned(),
        TextStyle::Body.resolve(ui.style()),
        t.text,
    );
    let desc_galley = description.map(|d| {
        ui.painter()
            .layout_no_wrap(d.to_owned(), TextStyle::Small.resolve(ui.style()), t.text_3)
    });
    let label_h = label_galley.size().y;
    let text_w = label_galley
        .size()
        .x
        .max(desc_galley.as_ref().map_or(0.0, |g| g.size().x));
    let text_h = label_h + desc_galley.as_ref().map_or(0.0, |g| 3.0 + g.size().y);
    let row_h = box_side.max(text_h);

    let (rect, mut response) =
        ui.allocate_exact_size(vec2(box_side + gap + text_w, row_h), Sense::click());
    if response.clicked() {
        *value = !*value;
        response.mark_changed();
    }
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let on = ui
        .ctx()
        .animate_bool_with_time(response.id, *value, HOVER_TIME);
    let hv = hover_t(ui, response.id.with("hover"), response.hovered());

    let box_rect = Rect::from_min_size(
        pos2(rect.left(), rect.center().y - box_side / 2.0),
        Vec2::splat(box_side),
    );
    // A checkbox box reads as a square — `radius_sm` on an 18 px box looks
    // like a circle, so use the tighter `radius_xs`.
    ui.painter()
        .rect_filled(box_rect, t.rounding_xs(), lerp_color(t.card, t.accent, on));
    let border = lerp_color(lerp_color(t.border, t.border_strong, hv), t.accent, on);
    ui.painter().rect_stroke(
        box_rect.shrink(0.5),
        t.rounding_xs(),
        Stroke::new(1.0, border),
        egui::StrokeKind::Outside,
    );
    if on > 0.01 {
        let c = box_rect.center();
        let stroke = Stroke::new(2.0, t.accent_ink.gamma_multiply(on));
        ui.painter().line_segment(
            [
                pos2(c.x - box_side * 0.24, c.y + box_side * 0.02),
                pos2(c.x - box_side * 0.04, c.y + box_side * 0.20),
            ],
            stroke,
        );
        ui.painter().line_segment(
            [
                pos2(c.x - box_side * 0.04, c.y + box_side * 0.20),
                pos2(c.x + box_side * 0.26, c.y - box_side * 0.18),
            ],
            stroke,
        );
    }

    let text_x = rect.left() + box_side + gap;
    let text_top = rect.top() + (row_h - text_h) / 2.0;
    ui.painter()
        .galley(pos2(text_x, text_top), label_galley, t.text);
    if let Some(g) = desc_galley {
        ui.painter()
            .galley(pos2(text_x, text_top + label_h + 3.0), g, t.text_3);
    }
    response
}

/// A horizontal segmented control — a row of mutually-exclusive options.
///
/// `*selected` is the index of the active segment; clicking a segment sets it.
/// Segments split `width` evenly. Returns the row [`Response`]; `.changed()`
/// fires on a new selection.
pub fn segmented(
    ui: &mut Ui,
    t: &Tokens,
    options: &[&str],
    selected: &mut usize,
    width: f32,
) -> Response {
    let (rect, mut response) = ui.allocate_exact_size(vec2(width, 34.0), Sense::hover());
    ui.painter().rect_filled(rect, t.rounding_sm(), t.card);
    ui.painter().rect_stroke(
        rect.shrink(0.5),
        t.rounding_sm(),
        Stroke::new(1.0, t.border),
        egui::StrokeKind::Outside,
    );

    let n = options.len().max(1);
    let seg_w = rect.width() / n as f32;
    let font = TextStyle::Button.resolve(ui.style());
    for (i, label) in options.iter().enumerate() {
        let seg = Rect::from_min_size(
            pos2(rect.left() + seg_w * i as f32, rect.top()),
            vec2(seg_w, rect.height()),
        );
        let id = response.id.with(i);
        let seg_resp = ui.interact(seg, id, Sense::click());
        let active = i == *selected;
        if seg_resp.clicked() && !active {
            *selected = i;
            response.mark_changed();
        }
        let hv = hover_t(ui, id, seg_resp.hovered());
        if active {
            ui.painter()
                .rect_filled(seg.shrink(3.0), t.rounding_sm(), t.accent);
        } else if hv > 0.001 {
            ui.painter().rect_filled(
                seg.shrink(3.0),
                t.rounding_sm(),
                t.card_hover.gamma_multiply(hv),
            );
        }
        let ink = if active {
            t.accent_ink
        } else {
            lerp_color(t.text_2, t.text, hv)
        };
        ui.painter().text(
            seg.center(),
            egui::Align2::CENTER_CENTER,
            *label,
            font.clone(),
            ink,
        );
    }
    response
}

/// A dropdown select. The trigger box shows `current` and a caret; clicking it
/// opens a popup below, which `add_options` fills with [`select_option`] rows.
///
/// `id_source` must be stable and unique — the popup's open state is keyed off
/// it. `width` fixes the trigger width. Returns the trigger [`Response`]; the
/// caller learns of a new choice from the [`select_option`] it builds.
pub fn select(
    ui: &mut Ui,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    current: &str,
    width: f32,
    add_options: impl FnOnce(&mut Ui),
) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(width, 34.0), Sense::click());
    let popup_id = egui::Id::new(id_source);
    let open = egui::Popup::is_id_open(ui.ctx(), popup_id);
    let hv = hover_t(ui, response.id, response.hovered() || open);
    if !open {
        // The next popup scrolls its checked option into view, once.
        ui.data_mut(|d| d.remove::<bool>(popup_id.with("scrolled")));
    }

    ui.painter().rect_filled(rect, t.rounding_sm(), t.bg_chrome);
    let border = if open {
        t.accent
    } else {
        lerp_color(t.border, t.border_strong, hv)
    };
    ui.painter().rect_stroke(
        rect.shrink(0.5),
        t.rounding_sm(),
        Stroke::new(1.0, border),
        egui::StrokeKind::Outside,
    );
    ui.painter().text(
        pos2(rect.left() + 13.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        current,
        TextStyle::Body.resolve(ui.style()),
        t.text,
    );
    ui.painter().text(
        pos2(rect.right() - 11.0, rect.center().y),
        egui::Align2::RIGHT_CENTER,
        icons::ph::CARET_DOWN,
        icons::font(13.0),
        t.text_3,
    );
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    // As wide as the trigger, and wider when an option needs it.
    let look = MenuLook {
        width: width.max(MENU_MIN_W),
        frame: menu_frame(t),
        align: egui::RectAlign::BOTTOM_START,
    };
    let inner_w = menu_inner_width(look.width, t);
    toggle_popup(
        &response,
        popup_id,
        egui::PopupCloseBehavior::CloseOnClick,
        Some(look),
        |ui| {
            crate::menu::menu_begin(ui, popup_id, inner_w);
            ui.spacing_mut().item_spacing.y = 0.0;
            // The options know which popup they are in (to scroll to the checked one).
            ui.data_mut(|d| d.insert_temp(open_select_id(), popup_id));
            // A long list scrolls instead of growing past the window.
            crate::menu::menu_scroll_when_needed(
                ui,
                t,
                popup_id.with("select_scroll"),
                add_options,
            );
            crate::menu::menu_end(ui, popup_id, inner_w);
        },
    );
    response
}

/// One option row inside a [`select`] popup. Shows a tick when `selected`,
/// and returns `true` on the frame it is clicked (which also closes the menu).
pub fn select_option(ui: &mut Ui, t: &Tokens, label: &str, selected: bool) -> bool {
    let response = menu_row(
        ui,
        t,
        MenuRow {
            label,
            checked: selected,
            ..Default::default()
        },
    );
    // Once per open, and only this popup's own flag: another select closed on
    // the page must not rearm it.
    let scrolled = ui
        .data(|d| d.get_temp::<egui::Id>(open_select_id()))
        .map(|popup| popup.with("scrolled"));
    if let Some(key) = scrolled {
        if selected && !ui.data(|d| d.get_temp::<bool>(key).unwrap_or(false)) {
            response.scroll_to_me(Some(egui::Align::Center));
            ui.data_mut(|d| d.insert_temp(key, true));
        }
    }
    response.clicked()
}

fn open_select_id() -> egui::Id {
    egui::Id::new("tokito_ui_select_being_filled")
}

// ---------------------------------------------------------------------------
// banner & collapsing
// ---------------------------------------------------------------------------

/// Visual tone of a [`banner`] — picks its accent colour.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BannerKind {
    /// Positive / ready state — the `success` colour.
    Success,
    /// Error / blocking state — the `danger` colour.
    Danger,
    /// Caution — the `warning` colour.
    Warning,
    /// Neutral information — a muted grey.
    Info,
    /// Brand emphasis — the mint `accent` (a healthy / best-choice state in
    /// a data table, e.g. plenty of stock).
    Accent,
}

/// Interaction result from [`status_card`] and [`status_overlay`].
pub struct StatusOverlayResponse<R> {
    /// Value returned by the caller's content closure.
    pub inner: R,
    /// The user activated the optional header action.
    pub action_clicked: bool,
    /// The user dismissed the overlay with its close button.
    pub dismissed: bool,
}

/// A compact, dismissible status card that participates in its parent's
/// layout.
///
/// Use this for persistent workspace state that has a natural home in a side
/// rail or panel. Unlike [`status_overlay`], it never creates a foreground
/// layer, so it cannot cover adjacent controls. Domain content is supplied by
/// `add_contents`; the component owns the surface, header, optional action,
/// and close affordance.
pub fn status_card<R>(
    ui: &mut Ui,
    t: &Tokens,
    kind: BannerKind,
    glyph: &str,
    title: &str,
    action_label: Option<&str>,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> StatusOverlayResponse<R> {
    status_card_frame(ui, t, kind, glyph, title, action_label, false, add_contents)
}

/// A compact, dismissible floating status panel.
///
/// This is the shared primitive for contextual summaries that must sit above
/// a workspace without becoming an undismissable obstruction. Domain content
/// is supplied by `add_contents`; the component owns the surface, header,
/// optional action and close affordance. Consumers should remember dismissal
/// state and provide another discoverable route back to the same information.
pub fn status_overlay<R>(
    ctx: &egui::Context,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    anchor_offset: Vec2,
    width: f32,
    kind: BannerKind,
    glyph: &str,
    title: &str,
    action_label: Option<&str>,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> StatusOverlayResponse<R> {
    let mut inner = None;

    egui::Area::new(egui::Id::new(id_source))
        .anchor(egui::Align2::RIGHT_TOP, anchor_offset)
        .order(egui::Order::Foreground)
        .interactable(true)
        .show(ctx, |ui| {
            ui.set_width(width);
            inner = Some(status_card_frame(
                ui,
                t,
                kind,
                glyph,
                title,
                action_label,
                true,
                add_contents,
            ));
        });

    inner.expect("status overlay content is always rendered")
}

fn status_card_frame<R>(
    ui: &mut Ui,
    t: &Tokens,
    kind: BannerKind,
    glyph: &str,
    title: &str,
    action_label: Option<&str>,
    floating: bool,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> StatusOverlayResponse<R> {
    let accent = match kind {
        BannerKind::Success => t.success,
        BannerKind::Danger => t.danger,
        BannerKind::Warning => t.warning,
        BannerKind::Info => t.text_2,
        BannerKind::Accent => t.accent,
    };
    let mut dismissed = false;
    let mut action_clicked = false;
    let shadow = if floating {
        egui::epaint::Shadow {
            offset: [0, 4],
            blur: 12,
            spread: 0,
            color: Color32::from_black_alpha(60),
        }
    } else {
        egui::epaint::Shadow::NONE
    };
    let response = egui::Frame::new()
        .fill(t.card)
        .stroke(Stroke::new(1.0, t.border))
        .inner_margin(egui::Margin::symmetric(12, 10))
        .corner_radius(t.rounding_md())
        .shadow(shadow)
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(icons::icon(glyph, 14.0, accent));
                ui.label(RichText::new(title).strong().color(t.text));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if icon_button(ui, t, icons::ph::X, 22.0, t.text_2)
                        .on_hover_text("Dismiss")
                        .clicked()
                    {
                        dismissed = true;
                    }
                    if let Some(label) = action_label {
                        action_clicked =
                            text_button(ui, t, ButtonKind::Secondary, label, 22.0).clicked();
                    }
                });
            });
            ui.add_space(6.0);
            add_contents(ui)
        });

    StatusOverlayResponse {
        inner: response.inner,
        action_clicked,
        dismissed,
    }
}

/// A full-width status callout: a leading icon, a bold `title`, and a wrapped
/// muted `body` line, on a tinted panel.
///
/// `kind` sets the accent colour; `glyph` is the leading [`icons::ph`] icon.
/// The banner sizes its height to the wrapped body text.
pub fn banner(
    ui: &mut Ui,
    t: &Tokens,
    kind: BannerKind,
    glyph: &str,
    title: &str,
    body: &str,
) -> Response {
    let accent = match kind {
        BannerKind::Success => t.success,
        BannerKind::Danger => t.danger,
        BannerKind::Warning => t.warning,
        BannerKind::Info => t.text_2,
        BannerKind::Accent => t.accent,
    };
    let pad = t.space_3;
    let icon_box = 22.0;
    let width = ui.available_width();
    let text_left = pad + icon_box + 10.0;

    let title_galley = ui.painter().layout_no_wrap(
        title.to_owned(),
        TextStyle::Body.resolve(ui.style()),
        t.text,
    );
    let body_galley = ui.painter().layout(
        body.to_owned(),
        TextStyle::Small.resolve(ui.style()),
        t.text_2,
        (width - text_left - pad).max(40.0),
    );
    let title_h = title_galley.size().y;
    let content_h = title_h + 3.0 + body_galley.size().y;
    let height = (content_h + pad * 2.0).max(icon_box + pad * 2.0);

    let (rect, response) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    ui.painter().rect_filled(
        rect,
        t.rounding_md(),
        accent.gamma_multiply(if t.dark { 0.16 } else { 0.10 }),
    );
    ui.painter().rect_stroke(
        rect.shrink(0.5),
        t.rounding_md(),
        Stroke::new(1.0, accent.gamma_multiply(0.55)),
        egui::StrokeKind::Outside,
    );
    ui.painter().text(
        pos2(
            rect.left() + pad + icon_box / 2.0,
            rect.top() + pad + icon_box / 2.0,
        ),
        egui::Align2::CENTER_CENTER,
        glyph,
        icons::font(18.0),
        accent,
    );
    let tx = rect.left() + text_left;
    let ty = rect.top() + (height - content_h) / 2.0;
    ui.painter().galley(pos2(tx, ty), title_galley, t.text);
    ui.painter()
        .galley(pos2(tx, ty + title_h + 3.0), body_galley, t.text_2);
    response
}

/// A collapsible section: a clickable header (caret + `label`) that shows or
/// hides `add_body`.
///
/// Open state persists in egui memory under `id_source`, which must be stable
/// and unique. Use it for "Advanced options" disclosure.
pub fn collapsing(
    ui: &mut Ui,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    label: &str,
    add_body: impl FnOnce(&mut Ui),
) {
    let id = egui::Id::new(id_source).with("tokito_ui_collapsing");
    let mut open = ui.data(|d| d.get_temp::<bool>(id).unwrap_or(false));

    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 28.0), Sense::click());
    if response.clicked() {
        open = !open;
        ui.data_mut(|d| d.insert_temp(id, open));
    }
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let hv = hover_t(ui, response.id, response.hovered());
    let ink = lerp_color(t.text_2, t.text, hv);
    let caret = if open {
        icons::ph::CARET_DOWN
    } else {
        icons::ph::CARET_RIGHT
    };
    ui.painter().text(
        pos2(rect.left() + 2.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        caret,
        icons::font(13.0),
        ink,
    );
    ui.painter().text(
        pos2(rect.left() + 20.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        TextStyle::Button.resolve(ui.style()),
        ink,
    );
    if open {
        ui.add_space(t.space_2);
        add_body(ui);
    }
}

// ---------------------------------------------------------------------------
// painting helpers
// ---------------------------------------------------------------------------

/// Paint a dashed rectangle outline (sharp corners).
fn paint_dashed_rect(
    painter: &egui::Painter,
    rect: Rect,
    color: Color32,
    thickness: f32,
    dash: f32,
    gap: f32,
) {
    let stroke = Stroke::new(thickness.max(0.1), color);
    let dash = dash.max(0.5);
    // Guard the loop step — a non-positive (dash + gap) would never advance.
    let step = (dash + gap).max(0.5);
    let edge = |a: Pos2, b: Pos2| {
        let total = (b - a).length();
        if total <= 0.0 {
            return;
        }
        let dir = (b - a) / total;
        let mut d = 0.0;
        while d < total {
            let s = a + dir * d;
            let e = a + dir * (d + dash).min(total);
            painter.line_segment([s, e], stroke);
            d += step;
        }
    };
    edge(rect.left_top(), rect.right_top());
    edge(rect.right_top(), rect.right_bottom());
    edge(rect.right_bottom(), rect.left_bottom());
    edge(rect.left_bottom(), rect.left_top());
}

/// Lighten a colour toward white by `amount` (`0.0..=1.0`).
fn lighten(c: Color32, amount: f32) -> Color32 {
    lerp_color(c, Color32::WHITE, amount)
}

// ---------------------------------------------------------------------------
// cad_tool_button
// ---------------------------------------------------------------------------

/// A square, toggleable CAD-tool-rail button.
///
/// Used for the left-side tool rail in a schematic / PCB editor (select,
/// wire, label, bus, etc.). `side` is the width and height; `selected` paints
/// the active state (accent border + soft accent fill); `tooltip` shows on
/// hover.
///
/// `paint_icon` is invoked with the button's `Painter`, the inner `Rect`, and
/// the current ink colour — the caller decides what symbol to draw (Phosphor
/// glyph, hand-drawn schematic strokes, an image, whatever). For the common
/// Phosphor case, use [`paint_phosphor_glyph`] as the closure.
///
/// Hover eases an underlay fill in; the ink is `accent` when selected,
/// `text` otherwise (interpolated with `text_2` on hover).
pub fn cad_tool_button<F>(
    ui: &mut Ui,
    t: &Tokens,
    side: f32,
    selected: bool,
    tooltip: &str,
    paint_icon: F,
) -> Response
where
    F: FnOnce(&egui::Painter, Rect, Color32),
{
    let (rect, mut response) = ui.allocate_exact_size(Vec2::splat(side), Sense::click());

    let factor = hover_t(ui, response.id, response.hovered());
    let painter = ui.painter();

    let (fill, stroke) = if selected {
        let stroke = Stroke::new(1.2, t.accent);
        let fill = lerp_color(t.accent_soft, lighten(t.accent_soft, 0.10), factor);
        (fill, stroke)
    } else {
        let fill = lerp_color(t.card, t.card_hover, factor);
        let stroke_color = lerp_color(t.border, t.border_strong, factor);
        let stroke = Stroke::new(1.0, stroke_color);
        (fill, stroke)
    };

    painter.rect_filled(rect, t.rounding_sm(), fill);
    painter.rect_stroke(rect, t.rounding_sm(), stroke, egui::StrokeKind::Outside);

    let ink = if selected {
        t.accent
    } else {
        lerp_color(t.text_2, t.text, factor)
    };
    paint_icon(painter, rect, ink);

    if !tooltip.is_empty() {
        response = response.on_hover_text(tooltip);
    }
    response
}

/// Helper closure for [`cad_tool_button`] that paints a centred Phosphor
/// glyph at a sensible size for the button.
///
/// Usage:
/// ```ignore
/// cad_tool_button(ui, &t, 38.0, selected, "Wire", paint_phosphor_glyph(icons::ph::PEN_NIB))
/// ```
pub fn paint_phosphor_glyph(glyph: &'static str) -> impl FnOnce(&egui::Painter, Rect, Color32) {
    move |painter, rect, ink| {
        let side = rect.width().min(rect.height());
        let glyph_size = (side * 0.5).clamp(14.0, 24.0);
        painter.text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            glyph,
            icons::font(glyph_size),
            ink,
        );
    }
}

// ---------------------------------------------------------------------------
// table
// ---------------------------------------------------------------------------

/// Sort direction for a [`SortState`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SortDir {
    /// Unsorted — the natural row order.
    #[default]
    None,
    /// Ascending — `A..Z`, `0..9`, oldest-first.
    Asc,
    /// Descending — `Z..A`, `9..0`, newest-first.
    Desc,
}

impl SortDir {
    fn arrow(self) -> &'static str {
        match self {
            SortDir::None => "",
            SortDir::Asc => " ▲",
            SortDir::Desc => " ▼",
        }
    }
}

/// Which column is currently the sort key and in what direction.
///
/// Stored by the consumer (e.g. one [`SortState`] per visible table). Drive
/// from [`sortable_header`] click responses, then read in your row-building
/// loop to decide order.
#[derive(Debug, Clone, Copy, Default)]
pub struct SortState {
    pub column: usize,
    pub dir: SortDir,
}

impl SortState {
    /// Click handler for header column `col`. Cycles
    /// `None → Asc → Desc → None`, or resets to `Asc` when switching columns.
    pub fn toggle(&mut self, col: usize) {
        if self.column == col {
            self.dir = match self.dir {
                SortDir::None => SortDir::Asc,
                SortDir::Asc => SortDir::Desc,
                SortDir::Desc => SortDir::None,
            };
        } else {
            self.column = col;
            self.dir = SortDir::Asc;
        }
    }
}

/// A clickable column-header label that updates a [`SortState`].
///
/// Shows an arrow suffix when this column is the active sort key. Returns
/// `true` on the frame the label is clicked (caller uses this only if it
/// wants side-effects beyond `state.toggle(col)`).
pub fn sortable_header(
    ui: &mut Ui,
    t: &Tokens,
    label: &str,
    col: usize,
    state: &mut SortState,
) -> bool {
    let active = state.column == col && state.dir != SortDir::None;
    let arrow = if active { state.dir.arrow() } else { "" };
    let text = RichText::new(format!("{label}{arrow}"))
        .strong()
        .color(if active { t.text } else { t.text_2 });

    let resp = ui.add(egui::Label::new(text).sense(Sense::click()));
    let clicked = resp.clicked();
    if clicked {
        state.toggle(col);
    }
    clicked
}

/// How a [`DataColumn`] claims horizontal space in a [`data_table`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ColumnWidth {
    /// Exactly this many points, whatever the table width.
    Fixed(f32),
    /// Shares whatever the fixed columns leave, never narrower than the
    /// given minimum (flex columns split the remainder in proportion to
    /// their minimums).
    Flex(f32),
}

/// One column of a [`data_table`]: header label, width policy, alignment,
/// and whether clicking the header sorts by it.
#[derive(Clone, Copy)]
pub struct DataColumn<'a> {
    /// Header text. Empty for an unlabeled column (a status dot, a row menu).
    pub label: &'a str,
    /// Width policy — see [`ColumnWidth`].
    pub width: ColumnWidth,
    /// Right-align the header *and* the cells (price, quantity, age). Cells
    /// in a numeric column are laid out right-to-left automatically.
    pub numeric: bool,
    /// Clicking the header drives the table's [`SortState`].
    pub sortable: bool,
    /// Cell values the column must fit without eliding (13 px text, the
    /// cell font) — see [`DataColumn::fit_values`].
    pub fit: &'a [String],
}

impl<'a> DataColumn<'a> {
    /// A sortable, left-aligned column.
    pub fn new(label: &'a str, width: ColumnWidth) -> Self {
        Self {
            label,
            width,
            numeric: false,
            sortable: true,
            fit: &[],
        }
    }

    /// A sortable, right-aligned (numeric) column.
    pub fn numeric(label: &'a str, width: ColumnWidth) -> Self {
        Self {
            numeric: true,
            ..Self::new(label, width)
        }
    }

    /// Mark this column as not sortable (header renders as a plain caption).
    pub fn unsorted(mut self) -> Self {
        self.sortable = false;
        self
    }

    /// Never narrower than the widest of `values` (laid out as 13 px cell
    /// text) plus the cell padding — for a column of amounts whose width
    /// varies by orders of magnitude ("₹9,50,681.25"), so a large value
    /// widens its column instead of eliding. Like the header caption, this
    /// raises a [`ColumnWidth::Fixed`] width or a [`ColumnWidth::Flex`]
    /// minimum; flex columns give way first.
    pub fn fit_values(mut self, values: &'a [String]) -> Self {
        self.fit = values;
        self
    }
}

/// Background tone of one [`data_table`] row.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum RowTone {
    /// The table's own surface.
    #[default]
    Normal,
    /// A faint warning wash — the row needs the user's attention (no price,
    /// no part chosen).
    Attention,
}

/// Options for one [`data_table`] frame. Build with [`DataTable::new`] and
/// the chained setters.
pub struct DataTable<'a> {
    /// Number of body rows.
    pub row_count: usize,
    /// Height of every body row (~48 for two-line cells).
    pub row_height: f32,
    /// Height of the header row.
    pub header_height: f32,
    /// The selected row, painted with an accent wash and a 2 px accent bar
    /// on its leading edge.
    pub selected: Option<usize>,
    /// Per-row tones, indexed like the rows. Shorter than `row_count` (or
    /// empty) means [`RowTone::Normal`] for the rest.
    pub tones: &'a [RowTone],
    /// Scroll the selected row into view this frame (after keyboard
    /// navigation moved the selection).
    pub reveal_selected: bool,
    /// Draw the table as a rounded, bordered card with a tinted header and
    /// footer strip. Unframed tables (a table nested inside a card) draw
    /// only the header caption row and the row separators.
    pub framed: bool,
    /// Fill the available height and scroll the body. When `false` the
    /// table is exactly as tall as its rows (for a short table in a panel).
    pub scroll: bool,
    /// Horizontal padding inside every cell.
    pub cell_padding: f32,
    footer: Option<(f32, FooterFn<'a>)>,
}

/// A [`DataTable`] footer's content closure.
type FooterFn<'a> = Box<dyn FnOnce(&mut Ui) + 'a>;

impl<'a> DataTable<'a> {
    /// A framed, scrolling table of `row_count` rows of `row_height`.
    pub fn new(row_count: usize, row_height: f32) -> Self {
        Self {
            row_count,
            row_height,
            header_height: 38.0,
            selected: None,
            tones: &[],
            reveal_selected: false,
            framed: true,
            scroll: true,
            cell_padding: 10.0,
            footer: None,
        }
    }

    /// See [`Self::header_height`](field@Self::header_height).
    pub fn header_height(mut self, h: f32) -> Self {
        self.header_height = h;
        self
    }

    /// See [`Self::selected`](field@Self::selected).
    pub fn selected(mut self, row: Option<usize>) -> Self {
        self.selected = row;
        self
    }

    /// See [`Self::tones`](field@Self::tones).
    pub fn tones(mut self, tones: &'a [RowTone]) -> Self {
        self.tones = tones;
        self
    }

    /// See [`Self::reveal_selected`](field@Self::reveal_selected).
    pub fn reveal_selected(mut self, reveal: bool) -> Self {
        self.reveal_selected = reveal;
        self
    }

    /// See [`Self::framed`](field@Self::framed).
    pub fn framed(mut self, framed: bool) -> Self {
        self.framed = framed;
        self
    }

    /// See [`Self::scroll`](field@Self::scroll).
    pub fn scroll(mut self, scroll: bool) -> Self {
        self.scroll = scroll;
        self
    }

    /// See [`Self::cell_padding`](field@Self::cell_padding).
    pub fn cell_padding(mut self, padding: f32) -> Self {
        self.cell_padding = padding;
        self
    }

    /// A footer strip of `height` pinned under the rows (inside the frame
    /// when framed): totals, counts. `add_contents` runs in a left-to-right,
    /// vertically centred layout with the cell padding doubled as margin.
    pub fn footer(mut self, height: f32, add_contents: impl FnOnce(&mut Ui) + 'a) -> Self {
        self.footer = Some((height, Box::new(add_contents)));
        self
    }
}

/// What happened in a [`data_table`] this frame.
#[derive(Debug, Clone, Copy, Default)]
pub struct DataTableResponse {
    /// The row whose background was clicked (not a link / input inside it —
    /// those win the click and report through their own responses).
    pub clicked: Option<usize>,
}

/// One body row of a [`data_table`], handed to the row builder. Call
/// [`DataRow::col`] once per column, left to right.
pub struct DataRow<'u> {
    ui: &'u mut Ui,
    cells: &'u [(Rect, bool)],
    next: usize,
}

impl DataRow<'_> {
    /// Paint the next cell. The cell is a clipped child ui, vertically
    /// centred, laid out left-to-right (right-to-left in a numeric column);
    /// text that overflows truncates with `…`.
    pub fn col(&mut self, add_contents: impl FnOnce(&mut Ui)) {
        let Some(&(rect, numeric)) = self.cells.get(self.next) else {
            debug_assert!(false, "data_table row: more cells than columns");
            return;
        };
        self.next += 1;
        cell_ui(self.ui, rect, numeric, add_contents);
    }
}

/// Run `add_contents` in a clipped child of `ui` covering `rect`.
fn cell_ui(ui: &mut Ui, rect: Rect, numeric: bool, add_contents: impl FnOnce(&mut Ui)) {
    let layout = if numeric {
        Layout::right_to_left(Align::Center)
    } else {
        Layout::left_to_right(Align::Center)
    };
    let clip = rect.intersect(ui.clip_rect());
    let mut child = ui.new_child(UiBuilder::new().max_rect(rect).layout(layout));
    child.set_clip_rect(clip);
    child.style_mut().wrap_mode = Some(egui::TextWrapMode::Truncate);
    child.spacing_mut().item_spacing.x = 6.0;
    add_contents(&mut child);
}

/// Resolve column widths for a table `width` wide. `header_min[i]` is the
/// width column `i`'s header caption needs (text + cell padding): a column
/// is never narrower than that, whatever its [`ColumnWidth`] says, so a
/// header never clips ("PRICED" drawn as "RICED").
fn column_widths(columns: &[DataColumn<'_>], header_min: &[f32], width: f32) -> Vec<f32> {
    let need = |i: usize| header_min.get(i).copied().unwrap_or(0.0).max(0.0);
    let policy: Vec<ColumnWidth> = columns
        .iter()
        .enumerate()
        .map(|(i, c)| match c.width {
            ColumnWidth::Fixed(w) => ColumnWidth::Fixed(w.max(need(i))),
            ColumnWidth::Flex(m) => ColumnWidth::Flex(m.max(need(i))),
        })
        .collect();
    let fixed: f32 = policy
        .iter()
        .map(|w| match w {
            ColumnWidth::Fixed(w) => *w,
            ColumnWidth::Flex(_) => 0.0,
        })
        .sum();
    let flex_min: f32 = policy
        .iter()
        .map(|w| match w {
            ColumnWidth::Flex(m) => m.max(0.0),
            ColumnWidth::Fixed(_) => 0.0,
        })
        .sum();
    let flex_count = policy
        .iter()
        .filter(|w| matches!(w, ColumnWidth::Flex(_)))
        .count()
        .max(1) as f32;
    let spare = (width - fixed).max(0.0);
    policy
        .iter()
        .map(|w| match *w {
            ColumnWidth::Fixed(w) => w,
            ColumnWidth::Flex(min) => {
                let share = if flex_min > 0.0 {
                    spare * min.max(0.0) / flex_min
                } else {
                    spare / flex_count
                };
                share.max(min)
            }
        })
        .collect()
}

/// The width each column needs — its upper-case header caption (the sort
/// arrow included for a sortable column, so toggling a sort never makes a
/// header clip either) or its widest [`DataColumn::fit_values`] value,
/// whichever is wider, plus `cell_padding` on both sides.
fn header_min_widths(
    ui: &Ui,
    t: &Tokens,
    columns: &[DataColumn<'_>],
    cell_padding: f32,
) -> Vec<f32> {
    columns
        .iter()
        .map(|c| {
            let values = c
                .fit
                .iter()
                .map(|v| {
                    ui.painter()
                        .layout_no_wrap(
                            v.clone(),
                            egui::FontId::proportional(13.0),
                            Color32::PLACEHOLDER,
                        )
                        .size()
                        .x
                })
                .fold(0.0_f32, f32::max);
            let caption = if c.label.is_empty() {
                0.0
            } else {
                let text = if c.sortable {
                    format!("{}{}", c.label, SortDir::Desc.arrow())
                } else {
                    c.label.to_owned()
                };
                ui.fonts_mut(|f| f.layout_job(caption_job(&text, t.text_2)))
                    .size()
                    .x
            };
            let need = caption.max(values);
            if need <= 0.0 {
                0.0
            } else {
                need.ceil() + cell_padding * 2.0
            }
        })
        .collect()
}

/// Upper-case caption text with a little tracking — table headers and card
/// section labels ("OFFERS · INDIA ₹").
fn caption_job(text: &str, color: Color32) -> egui::text::LayoutJob {
    let mut job = egui::text::LayoutJob::default();
    job.append(
        &text.to_uppercase(),
        0.0,
        egui::text::TextFormat {
            font_id: egui::FontId::proportional(11.0),
            color,
            extra_letter_spacing: 0.5,
            ..Default::default()
        },
    );
    job
}

/// An upper-case, tracked, muted caption — a card's section label
/// ("PRICE BREAKS · DIGIKEY", "ON THIS BOARD"). Matches [`data_table`]'s
/// header captions.
pub fn caption_label(ui: &mut Ui, t: &Tokens, text: &str) -> Response {
    ui.label(caption_job(text, t.text_2))
}

/// A quiet one-line note in `text_3`, 12 pt, wrapping: where something is
/// kept for now ("Projects are in your personal organization for now."), the
/// org whose credits a message uses. Says one thing and asks for nothing.
pub fn quiet_line(ui: &mut Ui, t: &Tokens, text: &str) -> Response {
    ui.add(egui::Label::new(RichText::new(text).size(12.0).color(t.text_3)).wrap())
}

/// A full-width table with upper-case caption headers (click-to-sort via a
/// [`SortState`]), fixed-height rows separated by hairlines, optional row
/// tones / selection, and an optional footer strip.
///
/// Rows are clickable: [`DataTableResponse::clicked`] reports a click on a
/// row's background; interactive widgets inside cells (links, inputs) are
/// registered after the row and so take their own clicks. Cells are
/// vertically centred and clipped, numeric columns right-aligned — see
/// [`DataRow::col`]. `id_source` keys the scroll state.
///
/// Callers pre-sort their data by `sort` *before* calling this, then index
/// into the sorted vector inside `build_row`.
pub fn data_table(
    ui: &mut Ui,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    columns: &[DataColumn<'_>],
    sort: &mut SortState,
    table: DataTable<'_>,
    mut build_row: impl FnMut(&mut DataRow<'_>, usize),
) -> DataTableResponse {
    let id = ui.make_persistent_id(id_source);
    let DataTable {
        row_count,
        row_height,
        header_height,
        selected,
        tones,
        reveal_selected,
        framed,
        scroll,
        cell_padding,
        footer,
    } = table;
    let footer_h = footer.as_ref().map_or(0.0, |(h, _)| *h);
    let width = ui.available_width();
    let height = if scroll {
        ui.available_height()
            .max(header_height + row_height + footer_h)
    } else {
        header_height + row_height * row_count as f32 + footer_h
    };
    let (outer, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    let radius = if framed { t.radius_md as u8 } else { 0 };
    let painter = ui.painter().clone();
    if framed {
        painter.rect_filled(outer, t.rounding_md(), t.bg_chrome);
    }

    let header_min = header_min_widths(ui, t, columns, cell_padding);
    let widths = column_widths(columns, &header_min, width);
    let col_rects = |row: Rect| -> Vec<(Rect, bool)> {
        let mut x = row.left();
        columns
            .iter()
            .zip(&widths)
            .map(|(c, w)| {
                let r = Rect::from_min_max(pos2(x, row.top()), pos2(x + w, row.bottom()));
                x += w;
                (r.shrink2(vec2(cell_padding, 0.0)), c.numeric)
            })
            .collect()
    };

    // ---- header -----------------------------------------------------------
    let header = Rect::from_min_size(outer.min, vec2(width, header_height));
    if framed {
        painter.rect_filled(
            header,
            egui::CornerRadius {
                nw: radius,
                ne: radius,
                sw: 0,
                se: 0,
            },
            t.card,
        );
    }
    if !framed {
        painter.hline(
            header.x_range(),
            header.top() + 0.5,
            Stroke::new(1.0, t.border_soft),
        );
    }
    painter.hline(
        header.x_range(),
        header.bottom() - 0.5,
        Stroke::new(1.0, t.border_soft),
    );
    for (col, ((rect, numeric), c)) in col_rects(header).into_iter().zip(columns).enumerate() {
        if c.label.is_empty() {
            continue;
        }
        let active = c.sortable && sort.column == col && sort.dir != SortDir::None;
        let label = format!("{}{}", c.label, if active { sort.dir.arrow() } else { "" });
        let ink = if active { t.text } else { t.text_2 };
        let galley = ui.fonts_mut(|f| f.layout_job(caption_job(&label, ink)));
        let x = if numeric {
            rect.right() - galley.size().x
        } else {
            rect.left()
        };
        let pos = pos2(x, rect.center().y - galley.size().y / 2.0);
        if c.sortable {
            let hit = Rect::from_min_size(pos, galley.size()).expand(4.0);
            let resp = ui.interact(hit, id.with(("header", col)), Sense::click());
            if resp.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            if resp.clicked() {
                sort.toggle(col);
            }
        }
        painter.with_clip_rect(rect).galley(pos, galley, ink);
    }

    // ---- body ---------------------------------------------------------------
    let body = Rect::from_min_max(
        pos2(outer.left(), header.bottom()),
        pos2(outer.right(), outer.bottom() - footer_h),
    );
    let mut clicked = None;
    let mut paint_rows = |ui: &mut Ui| {
        ui.spacing_mut().item_spacing = Vec2::ZERO;
        for i in 0..row_count {
            let (rect, resp) =
                ui.allocate_exact_size(vec2(ui.available_width(), row_height), Sense::click());
            if !ui.is_rect_visible(rect) {
                continue;
            }
            let is_selected = selected == Some(i);
            // `contains_pointer`, not `hovered`: a link or input inside the
            // row takes the hover, and the row must stay lit under it.
            let hv = hover_t(ui, resp.id, resp.contains_pointer());
            let tone = tones.get(i).copied().unwrap_or_default();
            let p = ui.painter();
            if tone == RowTone::Attention {
                p.rect_filled(rect, egui::CornerRadius::ZERO, t.warning_soft);
            }
            if is_selected {
                p.rect_filled(
                    rect,
                    egui::CornerRadius::ZERO,
                    t.accent_soft.gamma_multiply(0.75),
                );
                p.rect_filled(
                    Rect::from_min_size(rect.min, vec2(2.0, rect.height())),
                    egui::CornerRadius::ZERO,
                    t.accent,
                );
            } else if hv > 0.001 {
                p.rect_filled(
                    rect,
                    egui::CornerRadius::ZERO,
                    t.card_hover.gamma_multiply(hv * 0.7),
                );
            }
            if i + 1 < row_count || !framed || footer_h > 0.0 {
                p.hline(
                    rect.x_range(),
                    rect.bottom() - 0.5,
                    Stroke::new(1.0, t.border_soft),
                );
            }
            if is_selected && reveal_selected {
                ui.scroll_to_rect(rect, None);
            }
            if resp.clicked() {
                clicked = Some(i);
            }
            let cells = col_rects(rect);
            let mut row = DataRow {
                ui,
                cells: &cells,
                next: 0,
            };
            build_row(&mut row, i);
        }
    };
    let mut body_ui = ui.new_child(
        UiBuilder::new()
            .id_salt(id.with("body"))
            .max_rect(body)
            .layout(Layout::top_down(Align::Min)),
    );
    body_ui.set_clip_rect(body.intersect(ui.clip_rect()));
    if scroll {
        egui::ScrollArea::vertical()
            .id_salt(id.with("scroll"))
            .auto_shrink([false, false])
            .max_height(body.height())
            .show(&mut body_ui, |ui| paint_rows(ui));
    } else {
        paint_rows(&mut body_ui);
    }

    // ---- footer ---------------------------------------------------------------
    if let Some((h, add_footer)) = footer {
        let rect = Rect::from_min_max(pos2(outer.left(), outer.bottom() - h), outer.max);
        if framed {
            painter.rect_filled(
                rect,
                egui::CornerRadius {
                    nw: 0,
                    ne: 0,
                    sw: radius,
                    se: radius,
                },
                t.card,
            );
        }
        painter.hline(
            rect.x_range(),
            rect.top() + 0.5,
            Stroke::new(1.0, t.border_soft),
        );
        let inner = rect.shrink2(vec2(cell_padding * 2.0, 0.0));
        let mut child = ui.new_child(
            UiBuilder::new()
                .id_salt(id.with("footer"))
                .max_rect(inner)
                .layout(Layout::left_to_right(Align::Center)),
        );
        child.set_clip_rect(rect.intersect(ui.clip_rect()));
        child.spacing_mut().item_spacing.x = t.space_5;
        add_footer(&mut child);
    }

    if framed {
        ui.painter().rect_stroke(
            outer,
            t.rounding_md(),
            Stroke::new(1.0, t.border_soft),
            egui::StrokeKind::Inside,
        );
    }
    DataTableResponse { clicked }
}

/// One line of a [`cell_text`] stack.
#[derive(Clone, Copy)]
pub struct CellText<'a> {
    text: &'a str,
    size: f32,
    color: Color32,
    mono: bool,
    badge: Option<(&'a str, PillColors)>,
}

impl<'a> CellText<'a> {
    /// A 13 px proportional line in `color`.
    pub fn new(text: &'a str, color: Color32) -> Self {
        Self {
            text,
            size: 13.0,
            color,
            mono: false,
            badge: None,
        }
    }

    /// A pill after the text on this line ("Best", "USD only"). The pill is
    /// never elided — the text gives way first — and it sits on this line
    /// only, so it can't squeeze a neighbouring line (a SKU under a
    /// distributor name) into `…`.
    pub fn badge(mut self, t: &Tokens, text: &'a str, style: PillStyle) -> Self {
        self.badge = Some((text, PillColors::of(t, style)));
        self
    }

    /// Set the point size (the secondary line of a two-line cell is ~11.5).
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// Render in the monospace family (part numbers, designators).
    pub fn mono(mut self) -> Self {
        self.mono = true;
        self
    }
}

/// One or more stacked lines of text as a single block, vertically centred
/// in the cell / row it is placed in and elided with `…` at the available
/// width — a table cell's "MPN over manufacturer". Senses hover so callers
/// can attach a tooltip.
pub fn cell_text(ui: &mut Ui, lines: &[CellText<'_>]) -> Response {
    let max_w = ui.available_width();
    let laid: Vec<CellLine> = lines
        .iter()
        .map(|l| {
            let font = if l.mono {
                egui::FontId::monospace(l.size)
            } else {
                egui::FontId::proportional(l.size)
            };
            let pill = l
                .badge
                .map(|(text, colors)| (pill_galley(ui, text), colors));
            let pill_w = pill
                .as_ref()
                .map_or(0.0, |(g, _)| pill_size(g).x + PILL_GAP);
            let text = elided(ui, l.text, font, l.color, (max_w - pill_w).max(0.0));
            CellLine { text, pill }
        })
        .collect();
    let gap = 2.0;
    let w = laid
        .iter()
        .map(|l| l.size().x)
        .fold(0.0_f32, f32::max)
        .min(max_w);
    let h =
        laid.iter().map(|l| l.size().y).sum::<f32>() + gap * laid.len().saturating_sub(1) as f32;
    let (rect, response) = ui.allocate_exact_size(vec2(w, h), Sense::hover());
    let right_aligned = ui.layout().horizontal_placement() == Align::Max;
    let mut y = rect.top();
    for (line, l) in laid.into_iter().zip(lines) {
        let size = line.size();
        let x = if right_aligned {
            rect.right() - size.x
        } else {
            rect.left()
        };
        let cy = y + size.y / 2.0;
        let text_w = line.text.size().x;
        let text_h = line.text.size().y;
        ui.painter()
            .galley(pos2(x, cy - text_h / 2.0), line.text, l.color);
        if let Some((g, colors)) = line.pill {
            let s = pill_size(&g);
            let r = Rect::from_min_size(pos2(x + text_w + PILL_GAP, cy - s.y / 2.0), s);
            paint_pill(ui, r, g, colors);
        }
        y += size.y + gap;
    }
    response
}

/// One laid-out [`cell_text`] line: its text and optional trailing pill.
struct CellLine {
    text: std::sync::Arc<egui::Galley>,
    pill: Option<(std::sync::Arc<egui::Galley>, PillColors)>,
}

impl CellLine {
    fn size(&self) -> Vec2 {
        match &self.pill {
            Some((g, _)) => {
                let s = pill_size(g);
                vec2(
                    self.text.size().x + PILL_GAP + s.x,
                    self.text.size().y.max(s.y),
                )
            }
            None => self.text.size(),
        }
    }
}

/// How a small inline pill is painted — a [`CellText::badge`], a
/// [`ResultRow::badge`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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
struct PillColors {
    fill: Color32,
    ink: Color32,
    stroke: Option<Color32>,
}

impl PillColors {
    fn of(t: &Tokens, style: PillStyle) -> Self {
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
const PILL_GAP: f32 = 6.0;
/// A pill's padding around its caption.
const PILL_PAD: Vec2 = vec2(8.0, 3.0);

fn pill_galley(ui: &Ui, text: &str) -> std::sync::Arc<egui::Galley> {
    ui.painter().layout_no_wrap(
        text.to_owned(),
        TextStyle::Small.resolve(ui.style()),
        Color32::PLACEHOLDER,
    )
}

fn pill_size(galley: &egui::Galley) -> Vec2 {
    vec2(
        galley.size().x + PILL_PAD.x * 2.0,
        galley.size().y.max(11.0) + PILL_PAD.y * 2.0,
    )
}

fn paint_pill(ui: &Ui, rect: Rect, galley: std::sync::Arc<egui::Galley>, colors: PillColors) {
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
    let pad = vec2(8.0, 3.0);
    let (rect, response) = ui.allocate_exact_size(galley.size() + pad * 2.0, Sense::hover());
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
    let galley =
        ui.painter()
            .layout_no_wrap(text, egui::FontId::proportional(12.0), Color32::PLACEHOLDER);
    let size = vec2(galley.size().x + 20.0 + (height - 26.0).max(0.0), height);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let hv = hover_t(ui, response.id, response.hovered());
    let radius = rect.height() * 0.5;
    if selected {
        ui.painter().rect_filled(rect, radius, t.card_hover);
        ui.painter().rect_stroke(
            rect.shrink(0.5),
            radius,
            Stroke::new(1.0, t.border),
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

/// A right-hand detail sheet that slides in beside the content that follows
/// it (which narrows to make room) — an inspector for the selected row of a
/// table. Call it **before** laying out the neighbouring content in the same
/// `ui`. `open` animates the slide; the sheet never closes itself (wire Esc
/// / a close button in `add_contents`). Returns `add_contents`' value while
/// the sheet is at least partly visible.
pub fn side_sheet<R>(
    ui: &mut Ui,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    open: bool,
    width: f32,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> Option<R> {
    let mut expanded = open;
    egui::Panel::right(egui::Id::new(id_source))
        .exact_size(width)
        .resizable(false)
        .show_separator_line(true)
        .frame(egui::Frame::new().fill(t.bg).inner_margin(egui::Margin {
            left: 28,
            right: 20,
            top: 4,
            bottom: 8,
        }))
        .show_collapsible(ui, &mut expanded, add_contents)
        .map(|r| r.inner)
}

/// Reserve a bottom footer before laying out a neighbouring scrolling body.
/// Call this before [`scrollable_content`]; the footer stays reachable while
/// long inspector content scrolls independently above it.
pub fn docked_footer<R>(
    ui: &mut Ui,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    height: f32,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> R {
    let height = height.clamp(0.0, ui.available_height().max(0.0));
    egui::Panel::bottom(egui::Id::new(id_source))
        .exact_size(height)
        .resizable(false)
        .show_separator_line(false)
        .frame(egui::Frame::new().fill(t.bg).inner_margin(egui::Margin {
            top: t.space_2 as i8,
            ..Default::default()
        }))
        .show(ui, |ui| {
            egui::ScrollArea::vertical()
                .id_salt("footer_scroll")
                .max_height(ui.available_height().max(0.0))
                .auto_shrink([false, false])
                .show(ui, add_contents)
                .inner
        })
        .inner
}

/// A vertically scrollable body bounded by its allocated viewport. Compose
/// after [`docked_footer`] so content cannot push persistent actions off-screen.
pub fn scrollable_content<R>(
    ui: &mut Ui,
    _t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> R {
    egui::ScrollArea::vertical()
        .id_salt(id_source)
        .auto_shrink([false, false])
        .max_height(ui.available_height().max(0.0))
        .show(ui, add_contents)
        .inner
}

#[cfg(test)]
mod docked_footer_tests {
    use super::*;

    #[test]
    fn real_input_and_card_text_cannot_escape_body_clip_57() {
        for size in [vec2(280.0, 360.0), vec2(520.0, 800.0)] {
            let ctx = egui::Context::default();
            let t = Tokens::dark();
            for _ in 0..3 {
                let mut body_clip = Rect::NOTHING;
                let output = ctx.run_ui(
                    egui::RawInput {
                        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
                        ..Default::default()
                    },
                    |ui| {
                        docked_footer(ui, &t, "footer", 80.0, |ui| {
                            ui.label("Persistent footer");
                        });
                        scrollable_content(ui, &t, "body", |ui| {
                            body_clip = ui.clip_rect();
                            for index in 0..30 {
                                let mut value = format!("CLIP_GUARD input {index}");
                                text_input(ui, &t, index, &mut value, "", 180.0);
                                card(ui, &t, vec2(200.0, 60.0), |ui| {
                                    ui.label(format!("CLIP_GUARD card {index}"));
                                });
                            }
                        });
                    },
                );
                let mut checked = 0;
                for clipped in &output.shapes {
                    if let egui::epaint::Shape::Text(text) = &clipped.shape {
                        if text.galley.job.text.contains("CLIP_GUARD")
                            && clipped.clip_rect.is_positive()
                        {
                            assert!(
                                body_clip.expand(1.0).contains_rect(clipped.clip_rect),
                                "nested text enlarged parent clip: {:?} outside {:?}",
                                clipped.clip_rect,
                                body_clip
                            );
                            checked += 1;
                        }
                    }
                }
                assert!(checked > 0, "real primitive text was rendered");
            }
        }
    }

    #[test]
    fn long_body_cannot_push_footer_outside_short_or_narrow_viewport() {
        for size in [vec2(280.0, 360.0), vec2(520.0, 800.0)] {
            let ctx = egui::Context::default();
            let t = Tokens::dark();
            for _ in 0..3 {
                let mut footer = Rect::NOTHING;
                let mut body_clip = Rect::NOTHING;
                let _ = ctx.run_ui(
                    egui::RawInput {
                        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
                        ..Default::default()
                    },
                    |ui| {
                        docked_footer(ui, &t, "footer", 80.0, |ui| {
                            footer =
                                text_button(ui, &t, ButtonKind::Secondary, "All issues", 34.0).rect;
                        });
                        scrollable_content(ui, &t, "body", |ui| {
                            body_clip = ui.clip_rect();
                            for _ in 0..60 {
                                ui.label("Long component property");
                            }
                        });
                    },
                );
                assert!(Rect::from_min_size(Pos2::ZERO, size).contains_rect(footer));
                assert!(body_clip.bottom() <= footer.top());
                assert!(body_clip.height() > 0.0);
            }
        }
    }
}

/// A rounded square tile with a short centred caption (a package name,
/// "LQFP-48") or, when `text` is empty, a centred Phosphor `glyph` — the
/// visual anchor at the head of a detail view.
pub fn label_tile(ui: &mut Ui, t: &Tokens, text: &str, glyph: &str, side: f32) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(side), Sense::hover());
    ui.painter()
        .rect_filled(rect, t.rounding_md(), t.card_hover);
    ui.painter().rect_stroke(
        rect.shrink(0.5),
        t.rounding_md(),
        Stroke::new(1.0, t.border),
        egui::StrokeKind::Inside,
    );
    if text.is_empty() {
        ui.painter().text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            glyph,
            icons::font(side * 0.4),
            t.text_2,
        );
    } else {
        let g = elided(
            ui,
            text,
            egui::FontId::proportional(11.0),
            t.text_2,
            side - 8.0,
        );
        ui.painter()
            .galley(rect.center() - g.size() / 2.0, g, t.text_2);
    }
    response
}

/// A small caption-over-value tile (`caption` muted, `value` in primary
/// ink), `width` wide — one tier in a row of price breaks, one figure in a
/// stat strip. `highlighted` marks the one in use with an accent wash and
/// border.
///
/// `clickable` makes it a button (a price-break tier that jumps to that
/// quantity): it senses clicks, eases a hover wash and border in, darkens
/// while pressed and shows a pointing-hand cursor. A plain figure passes
/// `false` and stays inert — no hover state that promises an action.
pub fn stat_tile(
    ui: &mut Ui,
    t: &Tokens,
    caption: &str,
    value: &str,
    highlighted: bool,
    width: f32,
    clickable: bool,
) -> Response {
    let cap = elided(
        ui,
        caption,
        egui::FontId::proportional(11.5),
        t.text_2,
        width - 20.0,
    );
    let val = elided(
        ui,
        value,
        egui::FontId::proportional(13.0),
        t.text,
        width - 20.0,
    );
    let h = 10.0 + cap.size().y + 2.0 + val.size().y + 10.0;
    let sense = if clickable {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(vec2(width, h), sense);
    let (hv, pressed) = if clickable {
        if response.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        (
            hover_t(ui, response.id, response.hovered()),
            response.is_pointer_button_down_on(),
        )
    } else {
        (0.0, false)
    };
    let (mut fill, border) = if highlighted {
        (
            lerp_color(t.accent_soft.gamma_multiply(0.75), t.accent_soft, hv),
            Some(t.accent.gamma_multiply(0.45 + 0.35 * hv)),
        )
    } else if hv > 0.001 {
        (
            lerp_color(t.card, t.card_hover, hv),
            Some(t.border.gamma_multiply(hv)),
        )
    } else {
        (t.card, None)
    };
    if pressed {
        fill = lerp_color(fill, t.bg, 0.35);
    }
    ui.painter().rect_filled(rect, t.rounding_sm(), fill);
    if let Some(b) = border {
        ui.painter().rect_stroke(
            rect.shrink(0.5),
            t.rounding_sm(),
            Stroke::new(1.0, b),
            egui::StrokeKind::Inside,
        );
    }
    let cap_h = cap.size().y;
    ui.painter()
        .galley(pos2(rect.left() + 10.0, rect.top() + 10.0), cap, t.text_2);
    ui.painter().galley(
        pos2(rect.left() + 10.0, rect.top() + 10.0 + cap_h + 2.0),
        val,
        t.text,
    );
    response
}

/// A bordered, rounded card with **no** inner padding, clipping its
/// children to the rounded rect — for full-bleed content (a caption strip +
/// a nested unframed [`data_table`]). Padded content belongs in
/// [`content_card`].
pub fn flush_card<R>(ui: &mut Ui, t: &Tokens, add_contents: impl FnOnce(&mut Ui) -> R) -> R {
    egui::Frame::new()
        .fill(t.bg_chrome)
        .corner_radius(t.rounding_md())
        .stroke(Stroke::new(1.0, t.border_soft))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 0.0;
            add_contents(ui)
        })
        .inner
}

/// A studio-tab heading: a 22 px title over one muted meta line
/// ("7 lines · 15 parts per board · India ₹ · INR"), with `add_actions`
/// laid out right-to-left on the same band, bottom-aligned with the meta
/// line — the first action added is the right-most (the primary one).
pub fn tab_header(
    ui: &mut Ui,
    t: &Tokens,
    title: &str,
    meta: &str,
    add_actions: impl FnOnce(&mut Ui),
) {
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 4.0;
            ui.label(RichText::new(title).size(22.0).strong().color(t.text));
            if !meta.is_empty() {
                ui.label(RichText::new(meta).size(12.5).color(t.text_2));
            }
        });
        ui.with_layout(Layout::right_to_left(Align::Max), |ui| {
            ui.spacing_mut().item_spacing.x = t.space_2;
            add_actions(ui);
        });
    });
}

/// One full-width toolbar row, `height` tall, every control on one vertical
/// centre line: `add_left` lays out left-to-right from the left edge
/// (filter chips, a filter field), `add_right` right-to-left from the right
/// edge — the first control added is the right-most (the primary action).
/// Both groups space their controls by `t.space_2`.
///
/// The right group is laid out first and keeps its full width; the left
/// group gets what is left (minus a `t.space_4` gap) and is clipped to it,
/// so a field sized from `ui.available_width()` there is what shrinks when
/// the row narrows. Give every control the same `height` (34 matches
/// [`search_field`], [`NumberInputStyle::Field`] and 34 px buttons).
pub fn toolbar(
    ui: &mut Ui,
    t: &Tokens,
    height: f32,
    add_left: impl FnOnce(&mut Ui),
    add_right: impl FnOnce(&mut Ui),
) -> Response {
    let (row, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    let clip = row.intersect(ui.clip_rect());
    let mut right = ui.new_child(
        UiBuilder::new()
            .max_rect(row)
            .layout(Layout::right_to_left(Align::Center)),
    );
    right.set_clip_rect(clip);
    right.spacing_mut().item_spacing.x = t.space_2;
    add_right(&mut right);
    let right_left = if right.min_rect().width() > 0.0 {
        right.min_rect().left() - t.space_4
    } else {
        row.right()
    };
    let left_rect = Rect::from_min_max(row.min, pos2(right_left.max(row.left()), row.bottom()));
    let mut left = ui.new_child(
        UiBuilder::new()
            .max_rect(left_rect)
            .layout(Layout::left_to_right(Align::Center)),
    );
    left.set_clip_rect(left_rect.intersect(clip));
    left.spacing_mut().item_spacing.x = t.space_2;
    add_left(&mut left);
    response
}

// ---------------------------------------------------------------------------
// toast
// ---------------------------------------------------------------------------

/// Visual + semantic kind of a [`Toast`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ToastKind {
    #[default]
    Info,
    Success,
    Warning,
    Error,
}

impl ToastKind {
    /// Leading Phosphor glyph painted beside the message.
    fn icon(self) -> &'static str {
        match self {
            ToastKind::Info => icons::ph::INFO,
            ToastKind::Success => icons::ph::CHECK_CIRCLE,
            ToastKind::Warning => icons::ph::WARNING,
            ToastKind::Error => icons::ph::WARNING_CIRCLE,
        }
    }

    /// The kind's accent colour (icon, border).
    fn accent(self, t: &Tokens) -> Color32 {
        match self {
            ToastKind::Info => t.accent,
            ToastKind::Success => t.success,
            ToastKind::Warning => t.warning,
            ToastKind::Error => t.danger,
        }
    }

    /// Whether a toast of this kind persists until manually dismissed.
    /// Errors and warnings are actionable, so they stick; transient
    /// info/success toasts auto-expire after [`ToastStack::DEFAULT_TTL`].
    fn sticky(self) -> bool {
        matches!(self, ToastKind::Error | ToastKind::Warning)
    }
}

/// One notification message.
#[derive(Debug, Clone)]
pub struct Toast {
    /// Stable identity, used to dismiss a specific toast.
    id: u64,
    /// Optional dedupe key. A keyed toast replaces any existing toast with
    /// the same key instead of stacking a duplicate — for live status that
    /// updates in place (e.g. an ERC summary) rather than discrete events.
    key: Option<String>,
    /// What the user sees.
    pub message: String,
    /// Visual + semantic class.
    pub kind: ToastKind,
    /// When this toast auto-expires. `None` means it sticks until the user
    /// dismisses it with the ✕ button (errors and warnings).
    until: Option<std::time::Instant>,
    /// An optional one-click action: a button label plus an opaque tag the
    /// caller chose. `toast_overlay` doesn't interpret the tag — it just
    /// reports it back (see [`ToastActionClick`]) so the holder can carry
    /// whatever it needs to undo/follow up (e.g. `"bom_undo_boards:<id>:4"`).
    action: Option<(String, String)>,
    /// How [`toast_overlay`] lays it out.
    style: ToastStyle,
    /// For a keyed toast: how long its key stays quiet after the toast goes
    /// away (dismissed or cleared) — see
    /// [`ToastStack::set_keyed_with_cooldown`]. `Duration::ZERO` for none.
    cooldown: Duration,
}

/// How [`toast_overlay`] lays a toast out.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
enum ToastStyle {
    /// A 300 px card: kind icon, the wrapped message and a ✕, then the
    /// action button (if any) on its own row.
    #[default]
    Card,
    /// One compact row (~38 px): a small kind icon, the message on a single
    /// line (ellipsised past a max width) and the action button inline on
    /// the right — [`ToastStack::push_action_line`].
    Line,
}

/// Widest a [`ToastStyle::Line`] toast's message gets before it ellipsises.
const TOAST_LINE_MAX_TEXT: f32 = 320.0;

/// Reported by [`toast_overlay`] when a toast's action button is clicked
/// this frame — see [`ToastStack::push_with_action`].
#[derive(Debug, Clone)]
pub struct ToastActionClick {
    pub toast_id: u64,
    pub action_tag: String,
}

/// A queue of [`Toast`]s, drained by [`toast_overlay`].
///
/// Holders own this struct in their app state and call `push` from anywhere
/// in the update loop; once per frame they hand it to [`toast_overlay`] to
/// paint. Expired entries are pruned automatically; sticky entries stay until
/// dismissed.
#[derive(Debug, Default, Clone)]
pub struct ToastStack {
    items: Vec<Toast>,
    next_id: u64,
    /// Keys that may not re-show yet, with the instant they may again. Fed
    /// when a keyed toast with a cooldown goes away; bounded by
    /// [`ToastStack::MAX_RETAINED`].
    quiet: std::collections::HashMap<String, std::time::Instant>,
}

impl ToastStack {
    /// Default visible time per non-sticky toast — currently 4 seconds.
    pub const DEFAULT_TTL: std::time::Duration = std::time::Duration::from_secs(4);

    /// Visible time for a non-sticky toast carrying an action button
    /// ([`Self::push_with_action`]) — long enough to read the message and
    /// reach the button (an "Undo" gone in 4 s is barely an undo).
    pub const ACTION_TTL: std::time::Duration = std::time::Duration::from_secs(10);

    /// Newest toasts rendered at once; older live ones queue behind them.
    pub const MAX_VISIBLE: usize = 5;

    /// Hard cap on retained toasts, visible or not. `push`/`set_keyed` evict
    /// down to this once it's exceeded, so a recurring non-keyed
    /// `push_error`/`push_warning` (sticky, never auto-expiring) can't grow
    /// `items` without bound over a long-running session. The currently
    /// *visible* window (the newest [`Self::MAX_VISIBLE`] toasts, including
    /// sticky errors) is never evicted — only older, already-invisible
    /// entries are dropped, oldest/already-expired first.
    pub const MAX_RETAINED: usize = 100;

    fn alloc_id(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id = self.next_id.wrapping_add(1);
        id
    }

    fn expiry(kind: ToastKind) -> Option<std::time::Instant> {
        if kind.sticky() {
            None
        } else {
            Some(std::time::Instant::now() + Self::DEFAULT_TTL)
        }
    }

    /// Push a new toast. Sticky kinds (error/warning) persist until dismissed;
    /// others auto-expire after [`Self::DEFAULT_TTL`].
    pub fn push(&mut self, message: impl Into<String>, kind: ToastKind) {
        let id = self.alloc_id();
        self.items.push(Toast {
            id,
            key: None,
            message: message.into(),
            kind,
            until: Self::expiry(kind),
            action: None,
            style: ToastStyle::Card,
            cooldown: Duration::ZERO,
        });
        self.enforce_capacity();
    }

    /// Push a toast with a one-click action button (e.g. "Undo"). The
    /// `action_tag` is returned verbatim by `toast_overlay` through
    /// [`ToastActionClick`] when the button is clicked, so the caller can
    /// carry whatever state it needs to act on it — `toast_overlay` never
    /// interprets it. The action button dismisses the toast when clicked.
    /// A non-sticky action toast lives [`Self::ACTION_TTL`].
    /// Returns the new toast's id.
    pub fn push_with_action(
        &mut self,
        message: impl Into<String>,
        kind: ToastKind,
        action_label: impl Into<String>,
        action_tag: impl Into<String>,
    ) -> u64 {
        let id = self.alloc_id();
        self.items.push(Toast {
            id,
            key: None,
            message: message.into(),
            kind,
            until: (!kind.sticky()).then(|| std::time::Instant::now() + Self::ACTION_TTL),
            action: Some((action_label.into(), action_tag.into())),
            style: ToastStyle::Card,
            cooldown: Duration::ZERO,
        });
        self.enforce_capacity();
        id
    }

    /// Push a **compact, keyed** action toast: one ~38 px row — a small
    /// kind icon, `message` on a single line (ellipsised if long) and the
    /// action button inline on the right; no title row, no ✕. For a quick
    /// "did X · Undo" confirmation that shouldn't cover half the window.
    ///
    /// If a live toast with `key` is already showing, it is **replaced in
    /// place** — new message, kind, label and tag, and its timer reset to
    /// the full [`Self::ACTION_TTL`] — instead of stacking another. To carry
    /// state across replacements (an undo that should restore the value
    /// from before the *first* change), read the showing toast's tag with
    /// [`Self::live_action_tag`] before pushing. The tag is reported back
    /// through [`ToastActionClick`] exactly as for
    /// [`Self::push_with_action`], and the button dismisses the toast.
    /// Returns the toast's id (unchanged on a replace).
    pub fn push_action_line(
        &mut self,
        key: impl Into<String>,
        message: impl Into<String>,
        kind: ToastKind,
        action_label: impl Into<String>,
        action_tag: impl Into<String>,
    ) -> u64 {
        let key = key.into();
        let until = (!kind.sticky()).then(|| std::time::Instant::now() + Self::ACTION_TTL);
        let action = Some((action_label.into(), action_tag.into()));
        let message = message.into();
        if let Some(existing) = self
            .items
            .iter_mut()
            .find(|t| t.key.as_deref() == Some(key.as_str()))
        {
            existing.message = message;
            existing.kind = kind;
            existing.until = until;
            existing.action = action;
            existing.style = ToastStyle::Line;
            return existing.id;
        }
        let id = self.alloc_id();
        self.items.push(Toast {
            id,
            key: Some(key),
            message,
            kind,
            until,
            action,
            style: ToastStyle::Line,
            cooldown: Duration::ZERO,
        });
        self.enforce_capacity();
        id
    }

    /// The action tag of the toast with `key`, if one is still showing —
    /// `None` once it expired, was dismissed, or its action was clicked.
    /// Lets a caller of [`Self::push_action_line`] merge a new event into
    /// the payload of the run already on screen.
    pub fn live_action_tag(&self, key: &str) -> Option<&str> {
        let now = std::time::Instant::now();
        self.items
            .iter()
            .filter(|t| t.until.is_none_or(|u| u > now))
            .find(|t| t.key.as_deref() == Some(key))
            .and_then(|t| t.action.as_ref())
            .map(|(_, tag)| tag.as_str())
    }

    /// Upsert a **keyed** toast: if one with `key` already exists its message
    /// and kind are updated in place; otherwise a new one is inserted. Use for
    /// live status that changes over time rather than discrete events, so it
    /// never stacks duplicates. Keyed toasts are always sticky.
    pub fn set_keyed(
        &mut self,
        key: impl Into<String>,
        message: impl Into<String>,
        kind: ToastKind,
    ) {
        self.set_keyed_with_cooldown(key, message, kind, Duration::ZERO);
    }

    /// [`Self::set_keyed`] with a **cooldown**: once the keyed toast goes
    /// away (the user dismissed it, it was cleared), the same `key` is
    /// ignored for `cooldown`, so a failure that recurs every few seconds
    /// can't re-show the toast the user just closed. While the toast is
    /// still showing, a re-push updates it in place and never stacks.
    ///
    /// Returns `true` if the toast is retained afterwards, `false` if the
    /// push was suppressed by the cooldown. A zero `cooldown` never
    /// suppresses.
    pub fn set_keyed_with_cooldown(
        &mut self,
        key: impl Into<String>,
        message: impl Into<String>,
        kind: ToastKind,
        cooldown: Duration,
    ) -> bool {
        let key = key.into();
        let message = message.into();
        if let Some(existing) = self
            .items
            .iter_mut()
            .find(|t| t.key.as_deref() == Some(&key))
        {
            existing.message = message;
            existing.kind = kind;
            existing.until = None;
            existing.action = None;
            existing.style = ToastStyle::Card;
            existing.cooldown = cooldown;
            return true;
        }
        let now = std::time::Instant::now();
        if self.quiet.get(&key).is_some_and(|&until| until > now) {
            return false;
        }
        self.quiet.remove(&key);
        let id = self.alloc_id();
        self.items.push(Toast {
            id,
            key: Some(key),
            message,
            kind,
            until: None,
            action: None,
            style: ToastStyle::Card,
            cooldown,
        });
        self.enforce_capacity();
        true
    }

    /// Remove the keyed toast with `key`, if present. No-op otherwise. The
    /// key's cooldown (if it had one) starts now, so clearing on recovery
    /// also silences a failure that comes straight back.
    pub fn clear_keyed(&mut self, key: &str) {
        self.retire(|t| t.key.as_deref() == Some(key));
    }

    /// Push an [`ToastKind::Info`] toast.
    pub fn push_info(&mut self, message: impl Into<String>) {
        self.push(message, ToastKind::Info);
    }

    /// Push a [`ToastKind::Success`] toast.
    pub fn push_success(&mut self, message: impl Into<String>) {
        self.push(message, ToastKind::Success);
    }

    /// Push a [`ToastKind::Warning`] toast.
    pub fn push_warning(&mut self, message: impl Into<String>) {
        self.push(message, ToastKind::Warning);
    }

    /// Push a [`ToastKind::Error`] toast.
    pub fn push_error(&mut self, message: impl Into<String>) {
        self.push(message, ToastKind::Error);
    }

    /// True when there are no live toasts.
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// How many toasts are retained (showing or queued behind the visible
    /// window). A timed toast past its expiry still counts until the next
    /// [`toast_overlay`] frame prunes it. For tests: "the status code
    /// raised no toast" is `stack.count() == 0`.
    pub fn count(&self) -> usize {
        self.items.len()
    }

    /// How many retained toasts have a key starting with `prefix` — e.g.
    /// `count_for_prefix("sync:")` for a test asserting that sync code
    /// raised none.
    pub fn count_for_prefix(&self, prefix: &str) -> usize {
        self.items
            .iter()
            .filter(|t| t.key.as_deref().is_some_and(|k| k.starts_with(prefix)))
            .count()
    }

    fn prune(&mut self) {
        let now = std::time::Instant::now();
        self.retire(|t| t.until.is_some_and(|u| u <= now));
    }

    /// Remove every toast matching `gone`, starting the cooldown of each
    /// keyed one that has a cooldown. The path for every removal the user or
    /// the caller causes (dismiss, clear, expiry); capacity eviction of
    /// off-screen entries deliberately records no quiet period.
    fn retire(&mut self, gone: impl Fn(&Toast) -> bool) {
        let now = std::time::Instant::now();
        let quiet = &mut self.quiet;
        self.items.retain(|t| {
            if !gone(t) {
                return true;
            }
            if let (Some(key), false) = (&t.key, t.cooldown.is_zero()) {
                quiet.insert(key.clone(), now + t.cooldown);
            }
            false
        });
        if self.quiet.len() > Self::MAX_RETAINED {
            self.quiet.retain(|_, until| *until > now);
            while self.quiet.len() > Self::MAX_RETAINED {
                let Some(soonest) = self
                    .quiet
                    .iter()
                    .min_by_key(|(_, until)| **until)
                    .map(|(k, _)| k.clone())
                else {
                    break;
                };
                self.quiet.remove(&soonest);
            }
        }
    }

    /// Bound `items` to [`Self::MAX_RETAINED`] after an insert.
    ///
    /// `items` is oldest-first (pushes append), and [`toast_overlay`] renders
    /// the newest [`Self::MAX_VISIBLE`] — that tail is the "currently
    /// visible" window and is never touched here, so a live sticky error on
    /// screen can never be evicted out from under the user. Already-expired
    /// entries are dropped first (mirrors [`Self::prune`], since `push` can
    /// run several times between overlay frames); if that alone isn't enough,
    /// the oldest remaining invisible entries are dropped next, regardless of
    /// kind — an off-screen sticky error the user will never scroll back to
    /// is retained no better than a duplicate one further down the queue.
    fn enforce_capacity(&mut self) {
        if self.items.len() <= Self::MAX_RETAINED {
            return;
        }
        let now = std::time::Instant::now();
        self.items.retain(|t| t.until.is_none_or(|u| u > now));

        let visible = Self::MAX_VISIBLE.min(self.items.len());
        while self.items.len() > Self::MAX_RETAINED {
            let evictable = self.items.len() - visible;
            if evictable == 0 {
                // Nothing left outside the visible window to evict — the cap
                // is smaller than MAX_VISIBLE (misconfiguration); stop rather
                // than evict something on screen.
                break;
            }
            self.items.remove(0);
        }
    }
}

/// Paint live toasts anchored to the bottom-right of the egui screen.
///
/// Call once per frame. The stack is mutated in place: expired (non-sticky)
/// toasts are pruned, toasts the user dismisses via the ✕ button are removed,
/// and egui is asked to repaint while a timed toast is still live so its
/// auto-dismissal happens on time. Each toast shows a kind icon, the message
/// (there is no "Error"/"Warning" header: the message is the title) and a
/// dismiss button.
pub fn toast_overlay(
    ctx: &egui::Context,
    t: &Tokens,
    stack: &mut ToastStack,
) -> Vec<ToastActionClick> {
    stack.prune();
    if stack.is_empty() {
        return Vec::new();
    }

    // Keep repainting only while a *timed* toast is live, so it vanishes on
    // time even when nothing else moves; all-sticky stacks need no ticking.
    if stack.items.iter().any(|toast| toast.until.is_some()) {
        ctx.request_repaint_after(std::time::Duration::from_millis(100));
    }

    let mut dismiss: Option<u64> = None;
    let mut acted = Vec::new();
    const ACTION_BUTTON_H: f32 = 26.0;
    egui::Area::new(egui::Id::new("tokito_ui_toasts"))
        .anchor(egui::Align2::RIGHT_BOTTOM, [-16.0, -16.0])
        .show(ctx, |ui| {
            // (A right-aligned layout here would claim the Area's whole
            // max width; the Area sizes itself to the widest toast.)
            ui.vertical(|ui| {
                // Newest-first: most-recent push appears on top.
                for (i, toast) in stack
                    .items
                    .iter()
                    .rev()
                    .take(ToastStack::MAX_VISIBLE)
                    .enumerate()
                {
                    // Gaps only *between* toasts, so the Area hugs the
                    // bottom one.
                    if i > 0 {
                        ui.add_space(t.space_2);
                    }
                    let accent = toast.kind.accent(t);
                    if toast.style == ToastStyle::Line {
                        if let Some(tag) = toast_line(ui, t, toast, accent, ACTION_BUTTON_H) {
                            acted.push(ToastActionClick {
                                toast_id: toast.id,
                                action_tag: tag,
                            });
                            dismiss = Some(toast.id);
                        }
                        continue;
                    }
                    egui::Frame::popup(ui.style())
                        .fill(t.card)
                        .stroke(Stroke::new(1.0, accent))
                        .corner_radius(t.rounding_md())
                        .inner_margin(egui::Margin::symmetric((12.0) as i8, (10.0) as i8))
                        .show(ui, |ui| {
                            ui.set_width(300.0);
                            // The message is the title: icon · message · ✕ on
                            // one row (the message wraps in the space between).
                            let icon_w = 15.0;
                            let close_w = 20.0;
                            let message_w = 300.0 - icon_w - close_w - t.space_2 * 2.0;
                            ui.horizontal_top(|ui| {
                                ui.spacing_mut().item_spacing.x = 0.0;
                                ui.label(
                                    RichText::new(toast.kind.icon())
                                        .color(accent)
                                        .font(icons::font(icon_w)),
                                );
                                ui.add_space(t.space_2);
                                ui.allocate_ui_with_layout(
                                    vec2(message_w, 0.0),
                                    Layout::top_down(Align::Min),
                                    |ui| {
                                        // Keep the slot full width so the ✕ stays flush right.
                                        ui.set_min_width(message_w);
                                        ui.add(
                                            egui::Label::new(
                                                RichText::new(&toast.message).color(t.text),
                                            )
                                            .wrap(),
                                        );
                                    },
                                );
                                ui.add_space(t.space_2);
                                if icon_button(ui, t, icons::ph::X, close_w, t.text_3).clicked() {
                                    dismiss = Some(toast.id);
                                }
                            });
                            if let Some((label, tag)) = &toast.action {
                                ui.add_space(t.space_1);
                                // A row of exactly the button's height. A bare
                                // `with_layout` here claimed the Area's whole
                                // available height and centred the button in
                                // it, and since the Area is anchored
                                // bottom-right its size fed back into its own
                                // position — the toast grew every frame.
                                ui.allocate_ui_with_layout(
                                    vec2(ui.available_width(), ACTION_BUTTON_H),
                                    Layout::right_to_left(Align::Center),
                                    |ui| {
                                        if text_button(
                                            ui,
                                            t,
                                            ButtonKind::Secondary,
                                            label,
                                            ACTION_BUTTON_H,
                                        )
                                        .clicked()
                                        {
                                            acted.push(ToastActionClick {
                                                toast_id: toast.id,
                                                action_tag: tag.clone(),
                                            });
                                            dismiss = Some(toast.id);
                                        }
                                    },
                                );
                            }
                        });
                }
            });
        });

    if let Some(id) = dismiss {
        stack.retire(|toast| toast.id == id);
    }
    acted
}

/// One [`ToastStyle::Line`] toast: icon · single-line message · action
/// button, in a compact frame sized to its content. Returns the action tag
/// when the button was clicked this frame.
fn toast_line(
    ui: &mut Ui,
    t: &Tokens,
    toast: &Toast,
    accent: Color32,
    button_h: f32,
) -> Option<String> {
    let mut clicked = None;
    egui::Frame::popup(ui.style())
        .fill(t.card)
        .stroke(Stroke::new(1.0, accent.gamma_multiply(0.7)))
        .corner_radius(t.rounding_md())
        .inner_margin(egui::Margin::symmetric(10, 5))
        .show(ui, |ui| {
            // A row of exactly the button's height — see the card's action
            // row in `toast_overlay` for why the height must be fixed.
            let message = elided(
                ui,
                &toast.message,
                egui::FontId::proportional(13.0),
                t.text,
                TOAST_LINE_MAX_TEXT,
            );
            let label = toast.action.as_ref().map(|(label, _)| label.as_str());
            let icon_w = 14.0;
            let button_w = label.map_or(0.0, |l| {
                ui.painter()
                    .layout_no_wrap(
                        l.to_owned(),
                        TextStyle::Button.resolve(ui.style()),
                        Color32::PLACEHOLDER,
                    )
                    .size()
                    .x
                    + t.space_4 * 2.0
                    + t.space_3
            });
            let w = icon_w + t.space_2 + message.size().x + button_w;
            ui.allocate_ui_with_layout(
                vec2(w, button_h),
                Layout::left_to_right(Align::Center),
                |ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    ui.label(
                        RichText::new(toast.kind.icon())
                            .color(accent)
                            .font(icons::font(icon_w)),
                    );
                    ui.add_space(t.space_2);
                    ui.add(egui::Label::new(message).selectable(false));
                    if let Some((label, tag)) = &toast.action {
                        ui.add_space(t.space_3);
                        if text_button(ui, t, ButtonKind::Secondary, label, button_h).clicked() {
                            clicked = Some(tag.clone());
                        }
                    }
                },
            );
        });
    clicked
}

#[cfg(test)]
mod toast_stack_tests {
    use super::*;

    /// A keyed line toast pushed again while showing is replaced in place
    /// — same id, new text and tag, timer back to the full action TTL —
    /// rather than stacked; other keys still stack.
    #[test]
    fn a_keyed_action_line_replaces_in_place_and_resets_its_timer() {
        let mut stack = ToastStack::default();
        let id = stack.push_action_line("k", "first", ToastKind::Info, "Undo", "t1");
        assert_eq!(stack.live_action_tag("k"), Some("t1"));
        // Age it to a second before expiry.
        let now = std::time::Instant::now();
        stack.items[0].until = Some(now + std::time::Duration::from_secs(1));
        let again = stack.push_action_line("k", "second", ToastKind::Info, "Undo", "t2");
        assert_eq!(again, id, "a replace keeps the toast's identity");
        assert_eq!(stack.items.len(), 1, "a keyed push stacked");
        assert_eq!(stack.items[0].message, "second");
        assert_eq!(stack.live_action_tag("k"), Some("t2"));
        let until = stack.items[0].until.expect("an info line toast is timed");
        assert!(
            until >= now + ToastStack::ACTION_TTL - std::time::Duration::from_millis(500),
            "the timer wasn't reset to the full TTL"
        );
        // A different key is a different toast.
        stack.push_action_line("other", "x", ToastKind::Info, "Undo", "t3");
        assert_eq!(stack.items.len(), 2);
    }

    /// An expired line toast's payload is gone even before the overlay
    /// prunes it, so the next change starts a fresh run.
    #[test]
    fn an_expired_action_line_has_no_live_tag() {
        let mut stack = ToastStack::default();
        stack.push_action_line("k", "m", ToastKind::Info, "Undo", "t1");
        stack.items[0].until =
            Some(std::time::Instant::now() - std::time::Duration::from_millis(1));
        assert_eq!(stack.live_action_tag("k"), None);
        assert_eq!(stack.live_action_tag("missing"), None);
    }

    /// A recurring failure condition (e.g. repeated catalog-transport
    /// errors) hammering `push_error` for a long-running session must not
    /// grow `items` without bound — that was the whole bug (#26).
    #[test]
    fn push_error_is_bounded_under_hammering() {
        let mut stack = ToastStack::default();
        for i in 0..10_000 {
            stack.push_error(format!("error {i}"));
        }
        assert!(
            stack.items.len() <= ToastStack::MAX_RETAINED,
            "items grew unbounded: {} entries after 10k pushes",
            stack.items.len()
        );
    }

    /// Same hammering, mixing in warnings (also sticky) and infos (timed) —
    /// the mix shouldn't change the bound.
    #[test]
    fn mixed_kinds_stay_bounded_under_hammering() {
        let mut stack = ToastStack::default();
        for i in 0..10_000 {
            match i % 3 {
                0 => stack.push_error(format!("error {i}")),
                1 => stack.push_warning(format!("warning {i}")),
                _ => stack.push_info(format!("info {i}")),
            }
        }
        assert!(stack.items.len() <= ToastStack::MAX_RETAINED);
    }

    /// `toast_overlay` renders `items.iter().rev().take(MAX_VISIBLE)` — the
    /// newest `MAX_VISIBLE` toasts. Those must survive eviction even under
    /// heavy hammering, so a sticky error currently on screen never
    /// disappears out from under the user.
    #[test]
    fn newest_visible_stickies_survive_hammering() {
        let mut stack = ToastStack::default();
        for i in 0..10_000u32 {
            stack.push_error(format!("error {i}"));
        }
        let visible: Vec<&str> = stack
            .items
            .iter()
            .rev()
            .take(ToastStack::MAX_VISIBLE)
            .map(|t| t.message.as_str())
            .collect();
        let expected: Vec<String> = (10_000 - ToastStack::MAX_VISIBLE as u32..10_000)
            .rev()
            .map(|i| format!("error {i}"))
            .collect();
        assert_eq!(visible, expected);
    }

    /// Dismissing a toast (the ✕ button in `toast_overlay`, reproduced here
    /// via the same `retain(|t| t.id != id)` it uses) drops it immediately —
    /// it must not linger invisibly waiting for capacity eviction.
    #[test]
    fn dismissed_toast_is_removed_immediately() {
        let mut stack = ToastStack::default();
        stack.push_error("first");
        stack.push_error("second");
        stack.push_error("third");
        assert_eq!(stack.items.len(), 3);

        let dismiss_id = stack.items[1].id;
        stack.items.retain(|t| t.id != dismiss_id);

        assert_eq!(stack.items.len(), 2);
        assert!(stack.items.iter().all(|t| t.id != dismiss_id));
        assert_eq!(stack.items[0].message, "first");
        assert_eq!(stack.items[1].message, "third");
    }

    /// When eviction is forced, an already-expired (but not yet pruned)
    /// entry goes before any live one, even an older live one.
    #[test]
    fn capacity_eviction_prefers_expired_over_oldest_live() {
        let mut stack = ToastStack::default();
        stack.push_info("stale");
        stack.items[0].until = Some(std::time::Instant::now() - std::time::Duration::from_secs(1));

        for i in 0..ToastStack::MAX_RETAINED {
            stack.push_error(format!("error {i}"));
        }

        assert!(stack.items.len() <= ToastStack::MAX_RETAINED);
        assert!(
            stack.items.iter().all(|t| t.kind == ToastKind::Error),
            "expired info toast should have been evicted before any live error"
        );
    }

    /// `set_keyed` goes through the same capacity enforcement as `push`.
    #[test]
    fn set_keyed_is_bounded_under_hammering() {
        let mut stack = ToastStack::default();
        for i in 0..10_000 {
            stack.set_keyed(format!("key-{i}"), format!("status {i}"), ToastKind::Error);
        }
        assert!(stack.items.len() <= ToastStack::MAX_RETAINED);
    }
}

#[cfg(test)]
mod toast_overlay_tests {
    use super::*;
    use egui_kittest::{kittest::Queryable, Harness};

    struct ToastApp {
        stack: ToastStack,
        clicks: Vec<ToastActionClick>,
        rects: Vec<egui::Rect>,
    }

    impl eframe::App for ToastApp {
        fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
            let ctx = ui.ctx().clone();
            let tokens = Tokens::dark();
            crate::theme::apply(&ctx, &tokens);
            self.clicks
                .extend(toast_overlay(&ctx, &tokens, &mut self.stack));
            if let Some(r) = ctx.memory(|m| m.area_rect(egui::Id::new("tokito_ui_toasts"))) {
                self.rects.push(r);
            }
        }
    }

    fn harness_with_action_toast() -> Harness<'static, ToastApp> {
        let mut stack = ToastStack::default();
        stack.push_with_action(
            "Boards set to 25 to reach this price break — every line was re-priced for \
             the whole design.",
            ToastKind::Info,
            "Undo · back to 10",
            "undo:10",
        );
        harness_with_stack(stack)
    }

    fn harness_with_stack(stack: ToastStack) -> Harness<'static, ToastApp> {
        Harness::builder()
            .with_size(vec2(1400.0, 900.0))
            .build_eframe(move |cc| {
                let mut fonts = egui::FontDefinitions::default();
                crate::theme::add_phosphor(&mut fonts);
                cc.egui_ctx.set_fonts(fonts);
                ToastApp {
                    stack,
                    clicks: Vec::new(),
                    rects: Vec::new(),
                }
            })
    }

    /// TokitoAI/tokito BOM check: the action row used a bare
    /// `right_to_left(Align::Center)` layout in the toast's vertical body,
    /// which claimed the whole available height and centred the button in
    /// it — a window-tall panel, its message clipped off the top, and an
    /// anchored Area whose size fed back into its own position each frame.
    /// An action toast must stay a compact card, fully on screen, and hold
    /// still.
    #[test]
    fn action_toast_is_compact_on_screen_and_stable() {
        let mut harness = harness_with_action_toast();
        for _ in 0..6 {
            harness.step();
        }
        let rects = harness.state().rects.clone();
        let last = *rects.last().expect("toast area painted");
        assert!(
            last.height() < 200.0,
            "action toast is {} px tall — should be a compact card ({rects:?})",
            last.height()
        );
        assert!(
            last.width() < 400.0,
            "action toast is {} px wide",
            last.width()
        );
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(1400.0, 900.0));
        assert!(
            screen.contains_rect(last),
            "toast {last:?} leaves the screen"
        );
        for pair in rects[rects.len() - 3..].windows(2) {
            assert_eq!(pair[0], pair[1], "toast area moves between frames");
        }
    }

    /// Clicking the action button reports its tag exactly once and
    /// dismisses the toast.
    #[test]
    fn action_button_click_reports_its_tag_and_dismisses() {
        let mut harness = harness_with_action_toast();
        for _ in 0..4 {
            harness.step();
        }
        harness.get_by_label("Undo · back to 10").click();
        for _ in 0..3 {
            harness.step();
        }
        let clicks = &harness.state().clicks;
        assert_eq!(clicks.len(), 1, "expected one action click, got {clicks:?}");
        assert_eq!(clicks[0].action_tag, "undo:10");
        assert!(harness.state().stack.is_empty(), "toast not dismissed");
    }

    /// Joel's live check: an "Undo" toast was a 120 px card (title row,
    /// two-line message, its own button row) and a second change stacked
    /// another. A line toast is one short row — message and button side by
    /// side — that holds still, and replacing it keeps it one toast.
    #[test]
    fn a_line_toast_is_one_short_row_and_a_keyed_push_never_stacks() {
        let mut stack = ToastStack::default();
        stack.push_action_line(
            "boards",
            "Boards 10 → 25 · all lines repriced",
            ToastKind::Info,
            "Undo",
            "undo:10",
        );
        let mut harness = harness_with_stack(stack);
        harness.run_steps(6);
        let rects = harness.state().rects.clone();
        let last = *rects.last().expect("toast area painted");
        assert!(
            last.height() < 44.0,
            "line toast is {} px tall ({rects:?})",
            last.height()
        );
        assert!(
            last.width() < 460.0,
            "line toast is {} px wide",
            last.width()
        );
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(1400.0, 900.0));
        assert!(
            screen.contains_rect(last),
            "toast {last:?} leaves the screen"
        );
        for pair in rects[rects.len() - 3..].windows(2) {
            assert_eq!(pair[0], pair[1], "toast area moves between frames");
        }
        // Message and button share one row.
        let undo = harness.get_by_label("Undo").rect();
        let text = harness
            .get_by_label("Boards 10 → 25 · all lines repriced")
            .rect();
        assert!(
            (undo.center().y - text.center().y).abs() < 2.0 && undo.left() > text.right(),
            "button {undo:?} isn't inline right of the message {text:?}"
        );

        // A second change while it shows replaces it: still one toast.
        harness.state_mut().stack.push_action_line(
            "boards",
            "Boards 10 → 50 · all lines repriced",
            ToastKind::Info,
            "Undo",
            "undo:10",
        );
        harness.run_steps(3);
        assert_eq!(harness.get_all_by_label("Undo").count(), 1);
        harness.get_by_label("Boards 10 → 50 · all lines repriced");
        harness.get_by_label("Undo").click();
        harness.run_steps(3);
        let clicks = &harness.state().clicks;
        assert_eq!(clicks.len(), 1);
        assert_eq!(clicks[0].action_tag, "undo:10");
        assert!(harness.state().stack.is_empty(), "Undo left the toast up");
    }
}

#[cfg(test)]
mod modal_tests {
    use super::*;
    use egui_kittest::{kittest::Queryable, Harness};

    #[derive(Default)]
    struct ModalApp {
        open: bool,
        clicks: usize,
        background_escapes: usize,
        button_center: Option<egui::Pos2>,
        dialog_is_top_layer: bool,
    }

    impl eframe::App for ModalApp {
        fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
            let ctx = ui.ctx();
            let tokens = Tokens::dark();
            crate::theme::apply(ctx, &tokens);
            modal(ctx, &tokens, &mut self.open, "Settings", 360.0, |ui| {
                let response = ui.button("Interactive setting");
                self.button_center = Some(response.rect.center());
                if response.clicked() {
                    self.clicks += 1;
                }
            });
            if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
                self.background_escapes += 1;
            }
            if let Some(pos) = self.button_center {
                self.dialog_is_top_layer = ctx.layer_id_at(pos)
                    == Some(egui::LayerId::new(
                        egui::Order::Tooltip,
                        egui::Id::new(("tokito_ui_modal", "Settings")),
                    ));
            }
        }
    }

    /// TokitoAI/tokito#785: Escape must not leave retained Area ordering in
    /// a state where the next modal instance is visible but its controls are
    /// covered by the full-screen backdrop.
    #[test]
    fn modal_controls_remain_clickable_after_escape_and_reopen() {
        let mut harness = Harness::builder().build_eframe(|cc| {
            let mut fonts = egui::FontDefinitions::default();
            crate::theme::add_phosphor(&mut fonts);
            cc.egui_ctx.set_fonts(fonts);
            ModalApp {
                open: true,
                clicks: 0,
                background_escapes: 0,
                button_center: None,
                dialog_is_top_layer: false,
            }
        });
        harness.run();

        harness.key_press(egui::Key::Escape);
        harness.run();
        assert!(!harness.state().open);
        assert_eq!(
            harness.state().background_escapes,
            0,
            "modal dismissal leaked to workspace"
        );

        harness.state_mut().open = true;
        harness.run();
        harness.get_by_label("Interactive setting").click();
        harness.run();

        assert_eq!(harness.state().clicks, 1);
        assert!(harness.state().open);
        assert!(harness.state().dialog_is_top_layer);
        harness.key_press(egui::Key::Escape);
        harness.run();
        assert!(!harness.state().open);
        assert_eq!(harness.state().background_escapes, 0);
        harness.key_press(egui::Key::Escape);
        harness.run();
        assert_eq!(
            harness.state().background_escapes,
            1,
            "closed modal swallowed workspace input"
        );
    }

    struct SelectInModalApp {
        open: bool,
        picked: Option<usize>,
        trigger: Option<Rect>,
        rows: Vec<Rect>,
    }

    const NETS: [&str; 4] = ["GND", "+3V3", "+5V", "VBUS"];

    impl eframe::App for SelectInModalApp {
        fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
            let ctx = ui.ctx().clone();
            let tokens = Tokens::dark();
            crate::theme::apply(&ctx, &tokens);
            let current = self.picked.map_or("Choose a net", |i| NETS[i]);
            let mut rows = Vec::new();
            let mut picked = None;
            let mut trigger = None;
            modal(&ctx, &tokens, &mut self.open, "Create zone", 320.0, |ui| {
                let response = select(ui, &tokens, "zone_net", current, 288.0, |ui| {
                    for (i, net) in NETS.iter().enumerate() {
                        let before = ui.cursor().min;
                        if select_option(ui, &tokens, net, self.picked == Some(i)) {
                            picked = Some(i);
                        }
                        rows.push(Rect::from_min_max(
                            before,
                            pos2(ui.min_rect().right(), ui.cursor().min.y),
                        ));
                    }
                });
                trigger = Some(response.rect);
                // Priority / connection fields sit under the net picker in
                // the real Create Zone dialog; the open list overlaps them.
                ui.add_space(160.0);
            });
            self.rows = rows;
            self.trigger = trigger;
            if picked.is_some() {
                self.picked = picked;
            }
        }
    }

    fn click_at(harness: &mut Harness<'_, SelectInModalApp>, pos: egui::Pos2) {
        harness.event(egui::Event::PointerMoved(pos));
        for pressed in [true, false] {
            harness.event(egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            });
        }
        harness.run();
    }

    /// TokitoAI/tokito#1026: a select inside a modal must open above the
    /// dialog, so its option labels are visible and clickable across the
    /// whole row instead of being painted over by the modal body.
    #[test]
    fn select_options_open_above_modal() {
        let mut harness = Harness::builder()
            .with_size(vec2(640.0, 480.0))
            .build_eframe(|cc| {
                let mut fonts = egui::FontDefinitions::default();
                crate::theme::add_phosphor(&mut fonts);
                cc.egui_ctx.set_fonts(fonts);
                SelectInModalApp {
                    open: true,
                    picked: None,
                    trigger: None,
                    rows: Vec::new(),
                }
            });
        harness.run();
        let trigger = harness.state().trigger.expect("select drawn").center();
        click_at(&mut harness, trigger);

        let rows = harness.state().rows.clone();
        assert_eq!(rows.len(), NETS.len(), "select did not open");
        let popup = egui::Id::new("zone_net");
        // Probe the label text and the middle of each row, not only an edge
        // that happens to stick out past the dialog.
        let probes = |row: &Rect| [row.left_center() + vec2(28.0, 0.0), row.center()];
        for (row, net) in rows.iter().zip(NETS) {
            for point in probes(row) {
                assert_eq!(
                    harness.ctx.layer_id_at(point).map(|layer| layer.id),
                    Some(popup),
                    "modal covers the {net} option at {point:?}"
                );
            }
        }

        click_at(&mut harness, rows[2].center());
        assert_eq!(harness.state().picked, Some(2));
        assert!(harness.state().open, "picking a net closed the modal");
        assert!(harness.state().rows.is_empty(), "select stayed open");

        // Escape still dismisses the modal after the popup closed.
        harness.key_press(egui::Key::Escape);
        harness.run();
        assert!(!harness.state().open);
    }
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
        egui::Button::new(RichText::new(label).size(11.0).color(ink))
            .fill(fill)
            .stroke(Stroke::new(1.0, stroke_color))
            .corner_radius(t.rounding_sm())
            .min_size(vec2(0.0, 28.0)),
    );
    resp.clicked()
}

// ---------------------------------------------------------------------------
// content_card
// ---------------------------------------------------------------------------

/// A bordered, padded panel for grouping content — the typical "section in a
/// settings page" or "block in a side panel" container.
///
/// Unlike [`card`], `content_card` is **not** click-able and **not** fixed
/// size: it grows to fit `add_contents`. Width is whatever the parent layout
/// gives it. Padding is `space_4` on all sides.
pub fn content_card(ui: &mut Ui, t: &Tokens, add_contents: impl FnOnce(&mut Ui)) {
    egui::Frame::new()
        .fill(t.card)
        .corner_radius(t.rounding_md())
        .inner_margin(egui::Margin::same((t.space_4) as i8))
        .stroke(Stroke::new(1.0, t.border))
        .show(ui, |ui| {
            add_contents(ui);
        });
}

// ---------------------------------------------------------------------------
// inspector_row
// ---------------------------------------------------------------------------

/// A label-on-the-left, value-on-the-right key/value row.
///
/// Used in inspector / property panels and detail cards. The label is muted
/// (`text_2`), the value uses the primary `text` colour. Both are small.
/// Long values wrap within their column instead of overlapping the label.
pub fn inspector_row(ui: &mut Ui, t: &Tokens, label: &str, value: impl Into<String>) {
    let value = value.into();
    ui.columns(2, |columns| {
        columns[0].add(egui::Label::new(RichText::new(label).small().color(t.text_2)).wrap());
        columns[1].with_layout(Layout::top_down(Align::Max), |ui| {
            ui.add(egui::Label::new(RichText::new(value).small().color(t.text)).wrap());
        });
    });
    ui.add_space(2.0);
}

#[cfg(test)]
mod inspector_row_tests {
    use super::*;

    #[test]
    fn long_values_wrap_without_overlapping_labels() {
        let label = "Catalog part";
        let value = "Device:R 330 [Resistor_SMD:R_0603_1608Metric]";
        for width in [180.0, 300.0, 600.0] {
            for tokens in [Tokens::dark(), Tokens::light()] {
                let ctx = egui::Context::default();
                let output = ctx.run_ui(Default::default(), |ui| {
                    ui.set_width(width);
                    inspector_row(ui, &tokens, label, value);
                });
                let text_rect = |needle: &str| {
                    output
                        .shapes
                        .iter()
                        .find_map(|clipped| match &clipped.shape {
                            egui::epaint::Shape::Text(text) if text.galley.job.text == needle => {
                                Some(text.galley.rect.translate(text.pos.to_vec2()))
                            }
                            _ => None,
                        })
                        .expect("label retains the complete text")
                };
                let key = text_rect(label);
                let val = text_rect(value);
                assert!(key.right() <= val.left(), "key/value overlap at {width}");
                assert!(val.right() - key.left() <= width + 1.0);
                if width <= 300.0 {
                    assert!(val.height() > key.height(), "long value should wrap");
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// list_section_label
// ---------------------------------------------------------------------------

/// A small "Symbols (24)" style label that groups items in a list / side
/// panel.
///
/// Smaller and lighter than [`section_header`] — meant for use within a
/// dense scrollable list, not as a top-of-page heading. The count appears
/// in parentheses after the label.
pub fn list_section_label(ui: &mut Ui, t: &Tokens, label: &str, count: usize) {
    ui.add_space(4.0);
    ui.label(
        RichText::new(format!("{label} ({count})"))
            .small()
            .strong()
            .color(t.text_2),
    );
    ui.add_space(4.0);
}

// ---------------------------------------------------------------------------
// empty_state
// ---------------------------------------------------------------------------

/// A muted "nothing to show here" placeholder card.
///
/// Used as the body content of a panel that would otherwise be empty
/// (no search results, no items in the list, no recent files). Centred
/// text, soft card background, no border.
pub fn empty_state(ui: &mut Ui, t: &Tokens, message: &str) {
    egui::Frame::new()
        .fill(t.card)
        .corner_radius(t.rounding_sm())
        .inner_margin(egui::Margin::same((14.0) as i8))
        .show(ui, |ui| {
            ui.centered_and_justified(|ui| {
                ui.label(RichText::new(message).size(12.0).color(t.text_2));
            });
        });
}

// ---------------------------------------------------------------------------
// gate_overlay
// ---------------------------------------------------------------------------

/// A full-bleed gated / locked state: a heavy tinted scrim filling `ui`'s
/// current available rect, with a centred vertical stack — a rounded
/// brand-tile visual carrying a small corner badge glyph, a display-weight
/// heading, one muted subline, and a primary CTA with a leading icon.
///
/// egui has no real backdrop blur, so the scrim is approximated with a
/// high-opacity base fill plus a soft two-layer accent glow behind the
/// card for depth, rather than a translucent wash over live content —
/// give this its own `Ui` scoped to exactly the region that should read as
/// gated (e.g. a `CentralPanel` spanning a message list *and* its
/// composer), not a thin strip over just part of it.
///
/// Generalized on purpose: only the icon, heading, body copy, and button
/// icon/label are baked in here — what the button *does* is entirely the
/// caller's concern. Today's only consumer is the chat panel's Tokito
/// Cloud sign-in gate, but any future gated/empty chrome state (a locked
/// feature, an unconfigured integration, …) can reuse this unchanged.
///
/// Returns `true` on the frame the CTA is clicked.
#[allow(clippy::too_many_arguments)]
pub fn gate_overlay(
    ui: &mut Ui,
    t: &Tokens,
    badge_icon: &str,
    heading: &str,
    body: &str,
    button_icon: &str,
    button_label: &str,
) -> bool {
    let rect = ui.available_rect_before_wrap();
    // Claim the whole area as click-and-drag so nothing behind it is
    // clickable while gated — `Sense::hover()` alone does not intercept
    // clicks under egui 0.35's hit-testing (a hover-only rect never blocks
    // a click from reaching whatever egui would otherwise hit at that
    // position), so it would silently fail to actually gate the area.
    ui.allocate_rect(rect, Sense::click_and_drag());

    // Layer 1: a near-opaque base — the closest egui gets to a heavy
    // backdrop scrim without real blur support.
    let scrim = if t.dark {
        t.bg.gamma_multiply(0.97)
    } else {
        t.bg
    };
    ui.painter().rect_filled(rect, 0.0, scrim);

    // Layer 2: a soft accent glow centred behind the card, for depth — not
    // a real blur, but a multi-step alpha ramp (several concentric fills,
    // each fainter and larger than the last) reads as a soft falloff
    // rather than the hard-edged concentric rings a single pair of flat
    // circles produced. Colour drifts from `accent` at the rim to
    // `accent_2` at the core so the glow itself carries the two-tone brand
    // gradient instead of a flat wash.
    let glow_r = (rect.width().min(rect.height()) * 0.42).max(120.0);
    const GLOW_STEPS: usize = 7;
    for step in 0..GLOW_STEPS {
        // `f` sweeps 0.0 (outermost, faintest) .. 1.0 (innermost, most
        // saturated) — painted in that order so each smaller, stronger
        // ring layers on top of the softer ones behind it.
        let f = step as f32 / (GLOW_STEPS - 1) as f32;
        let r = glow_r * (1.0 - f * 0.8);
        let colour = lerp_color(t.accent_soft, t.accent_2_soft, f);
        let step_colour = colour.gamma_multiply(0.3 + 0.7 * f);
        ui.painter().circle_filled(rect.center(), r, step_colour);
    }

    let mut clicked = false;
    ui.scope_builder(UiBuilder::new().max_rect(rect), |ui| {
        ui.allocate_ui_with_layout(rect.size(), Layout::top_down(Align::Center), |ui| {
            ui.add_space((rect.height() * 0.5 - 150.0).max(rect.height() * 0.12));

            // Visual: the brand tile with a small lock badge overlapped at
            // its bottom-right corner (falls back to a plain rounded tile
            // if the caller ever needs a badge-less variant — not needed
            // today, so not parameterised yet).
            let tile_side = 72.0;
            let tile_resp = crate::brand::brand_tile(ui, tile_side);
            let badge_d = 30.0;
            let badge_c = tile_resp.rect.right_bottom() - Vec2::splat(badge_d * 0.32);
            // Separation ring so the badge reads as sitting *on* the tile
            // rather than merging into it.
            ui.painter()
                .circle_filled(badge_c, badge_d * 0.5 + 3.0, scrim);
            ui.painter().circle_filled(badge_c, badge_d * 0.5, t.accent);
            ui.painter().text(
                badge_c,
                egui::Align2::CENTER_CENTER,
                badge_icon,
                icons::font(badge_d * 0.56),
                t.accent_ink,
            );

            ui.add_space(t.space_5);
            ui.label(
                RichText::new(heading)
                    .text_style(TextStyle::Heading)
                    .strong()
                    .color(t.text),
            );
            ui.add_space(t.space_2);
            ui.label(RichText::new(body).size(14.0).color(t.text_2));
            ui.add_space(t.space_5);
            if icon_text_button(ui, t, ButtonKind::Primary, button_icon, button_label, 38.0)
                .clicked()
            {
                clicked = true;
            }
        });
    });
    clicked
}

// ---------------------------------------------------------------------------
// save_status
// ---------------------------------------------------------------------------

/// Whether a [`SaveStatusView`] wants the person's attention.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SaveTone {
    /// Calm: nothing to do.
    #[default]
    Neutral,
    /// Something needs a look: a small `warning` dot leads the glyph. The
    /// text itself stays calm — it never turns red or amber.
    Attention,
}

/// What [`save_status`] shows. The app derives one of these from its sync
/// state; the widget holds none of that state itself.
#[derive(Clone, Copy, Debug)]
pub struct SaveStatusView<'a> {
    /// A Phosphor glyph (`icons::ph::CLOUD_CHECK`, …).
    pub glyph: &'a str,
    /// A short label beside the glyph, or `None` for the glyph alone.
    pub label: Option<&'a str>,
    /// Whether to flag the status with an attention dot.
    pub tone: SaveTone,
    /// Spin the glyph (1 revolution per second) while work is in flight.
    pub busy: bool,
}

/// How long the label cross-fade (and the width easing with it) takes.
const SAVE_STATUS_FADE: f64 = 0.3;
/// The same, when the label appears or disappears entirely.
const SAVE_STATUS_COLLAPSE: f64 = 0.2;

/// Per-widget animation memory for [`save_status`], kept in egui's temp data.
#[derive(Clone, Debug, PartialEq)]
struct SaveStatusAnim {
    /// The label currently targeted.
    shown: Option<String>,
    /// The label fading out.
    prev: Option<String>,
    /// Label-slot width when the current fade started.
    from_w: f32,
    /// `ui.input(|i| i.time)` when the current fade started.
    start: f64,
    /// Label-slot width drawn last frame.
    last_w: f32,
    /// Gap between glyph and label when the current fade started.
    from_gap: f32,
    /// Gap drawn last frame.
    last_gap: f32,
    /// Opacity the outgoing label had when the current fade started (it
    /// fades out from there, not from full).
    prev_alpha: f32,
    /// Opacity the incoming label was drawn at last frame.
    last_alpha: f32,
}

impl SaveStatusAnim {
    /// A settled state showing `label` with no fade in flight.
    fn settled(label: Option<&str>, width: f32, gap: f32, now: f64) -> Self {
        Self {
            shown: label.map(str::to_owned),
            prev: label.map(str::to_owned),
            from_w: width,
            start: now - SAVE_STATUS_FADE,
            last_w: width,
            from_gap: gap,
            last_gap: gap,
            prev_alpha: 1.0,
            last_alpha: 1.0,
        }
    }

    /// Advance to `now` showing `label`: when the label changed, start a new
    /// fade from whatever width, gap and opacity were last drawn. Returns the eased progress
    /// `0.0..=1.0` of the fade.
    fn advance(&mut self, label: Option<&str>, now: f64) -> f32 {
        if self.shown.as_deref() != label {
            self.prev = self.shown.take();
            self.shown = label.map(str::to_owned);
            self.from_w = self.last_w;
            self.from_gap = self.last_gap;
            self.prev_alpha = self.last_alpha;
            self.start = now;
        }
        let duration = if self.prev.is_none() || self.shown.is_none() {
            SAVE_STATUS_COLLAPSE
        } else {
            SAVE_STATUS_FADE
        };
        let p = ((now - self.start) / duration).clamp(0.0, 1.0) as f32;
        p * p * (3.0 - 2.0 * p)
    }
}

/// The header's save status: a glyph, an optional short label and an
/// optional attention dot, in calm `text_2` ink.
///
/// A pure view — the app derives a [`SaveStatusView`] from its own state
/// (with whatever debounce it wants) and passes it in each frame; nothing
/// here times or decides anything. When the label changes it cross-fades
/// over 300 ms while the widget's width eases to fit, so the neighbours
/// don't jump; a `None` label collapses to the glyph alone over 200 ms.
/// Pass stable text: a label that changes every frame never finishes
/// fading in. A `tone` change (the attention dot) is not eased.
/// Hover paints a `card_hover` pill. `busy` spins the glyph.
///
/// The returned [`Response`] is the trigger: `response.clicked()` is the
/// "popover requested" signal — pair it with [`popover`]. `id_source` must
/// be stable and unique (it keys the fade state).
pub fn save_status(
    ui: &mut Ui,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    view: &SaveStatusView<'_>,
) -> Response {
    save_status_with(ui, t, id_source, view, view.label, f32::INFINITY)
}

/// The save status's own measurements, shared with the header's width budget
/// so a restyle cannot desynchronise them.
const SAVE_STATUS_HEIGHT: f32 = 28.0;
const SAVE_STATUS_GLYPH: f32 = 14.0;
const SAVE_STATUS_DOT: f32 = 6.0;
const SAVE_STATUS_FONT: f32 = 12.5;

/// Total width of a save status with the given label slot width and gap.
fn save_status_width(t: &Tokens, tone: SaveTone, gap: f32, label_w: f32) -> f32 {
    let dot_w = if tone == SaveTone::Attention {
        SAVE_STATUS_DOT + t.space_2
    } else {
        0.0
    };
    t.space_2 + dot_w + SAVE_STATUS_GLYPH + gap + label_w + t.space_2
}

/// Width of the label text at the save status's font.
fn save_status_label_width(ui: &Ui, t: &Tokens, label: &str) -> f32 {
    ui.painter()
        .layout_no_wrap(
            label.to_owned(),
            egui::FontId::proportional(SAVE_STATUS_FONT),
            t.text_2,
        )
        .size()
        .x
}

/// The width a save status settles at for `view`.
fn save_status_target_width(ui: &Ui, t: &Tokens, view: &SaveStatusView<'_>) -> f32 {
    let label_w = view
        .label
        .map_or(0.0, |l| save_status_label_width(ui, t, l));
    let gap = if view.label.is_some() { t.space_2 } else { 0.0 };
    save_status_width(t, view.tone, gap, label_w)
}

/// The width the save status with `id_source` drew last frame (mid-fade it is
/// wider or narrower than its settled width), if it has drawn at all.
fn save_status_drawn_width(
    ui: &Ui,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    tone: SaveTone,
) -> Option<f32> {
    let id = ui.make_persistent_id(id_source);
    ui.data(|d| d.get_temp::<SaveStatusAnim>(id))
        .map(|a| save_status_width(t, tone, a.last_gap, a.last_w))
}

/// [`save_status`] with the accessible label given separately, for a header
/// that shows a shortened label but keeps the full text for assistive tech.
fn save_status_with(
    ui: &mut Ui,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    view: &SaveStatusView<'_>,
    a11y_label: Option<&str>,
    max_w: f32,
) -> Response {
    const HEIGHT: f32 = SAVE_STATUS_HEIGHT;
    const GLYPH: f32 = SAVE_STATUS_GLYPH;
    const DOT: f32 = SAVE_STATUS_DOT;
    let id = ui.make_persistent_id(id_source);
    let now = ui.input(|i| i.time);
    let font = egui::FontId::proportional(SAVE_STATUS_FONT);
    let ink = t.text_2;

    let measure = ui.painter().clone();
    let galley_of = |text: &str, alpha: f32| {
        measure.layout_no_wrap(text.to_owned(), font.clone(), ink.gamma_multiply(alpha))
    };
    let target_w = view.label.map_or(0.0, |l| galley_of(l, 1.0).size().x);
    let target_gap = if view.label.is_some() { t.space_2 } else { 0.0 };
    let mut anim = ui
        .data(|d| d.get_temp::<SaveStatusAnim>(id))
        .unwrap_or_else(|| SaveStatusAnim::settled(view.label, target_w, target_gap, now));
    let e = anim.advance(view.label, now);
    // The fade starts from the width actually on screen, not the old target,
    // so a change mid-fade doesn't jump.
    let label_w = anim.from_w + (target_w - anim.from_w) * e;
    anim.last_w = label_w;
    let gap = anim.from_gap + (target_gap - anim.from_gap) * e;
    anim.last_gap = gap;
    anim.last_alpha = if anim.shown.is_some() { e } else { 0.0 };

    // Never wider than the room it was given (a sharp resize mid-fade).
    let width = save_status_width(t, view.tone, gap, label_w).min(max_w);
    // The click target gets an id from `id_source`, not the next automatic
    // one, so it doesn't shift when widgets before it come and go.
    let (rect, _) = ui.allocate_exact_size(vec2(width, HEIGHT), Sense::hover());
    let response = ui.interact(rect, id.with("hit"), Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::WidgetType::Button, true, a11y_label.unwrap_or(""))
    });
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }

    if ui.is_rect_visible(rect) {
        let hv = hover_t(ui, response.id, response.hovered());
        let painter = ui.painter();
        if hv > 0.0 {
            painter.rect_filled(rect, t.rounding_sm(), t.card_hover.gamma_multiply(hv));
        }
        let cy = rect.center().y;
        let mut x = rect.left() + t.space_2;
        if view.tone == SaveTone::Attention {
            painter.circle_filled(pos2(x + DOT / 2.0, cy), DOT / 2.0, t.warning);
            x += DOT + t.space_2;
        }
        let glyph = painter.layout_no_wrap(view.glyph.to_owned(), icons::font(GLYPH), ink);
        let at = pos2(x + GLYPH / 2.0, cy) - glyph.size() / 2.0;
        let mut shape = egui::epaint::TextShape::new(at, glyph, ink);
        if view.busy {
            let angle = (now.fract() as f32) * std::f32::consts::TAU;
            shape = shape.with_angle_and_anchor(angle, egui::Align2::CENTER_CENTER);
            // ~30 fps is plenty for a slow spin and keeps an idle-looking
            // header cheap.
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(33));
        }
        painter.add(shape);
        x += GLYPH + gap;

        // Label slot, clipped to its eased width; old fades out as new fades in.
        let slot = Rect::from_min_max(
            pos2(x, rect.top()),
            pos2((x + label_w).min(rect.right() - t.space_2), rect.bottom()),
        );
        let clipped = painter.with_clip_rect(slot);
        if let Some(prev) = anim.prev.as_deref() {
            if e < 1.0 {
                let g = galley_of(prev, anim.prev_alpha * (1.0 - e));
                clipped.galley(pos2(x, cy - g.size().y / 2.0), g, ink);
            }
        }
        if let Some(cur) = anim.shown.as_deref() {
            let g = galley_of(cur, e);
            clipped.galley(pos2(x, cy - g.size().y / 2.0), g, ink);
        }
    }

    if e < 1.0 {
        ui.ctx().request_repaint();
    }
    ui.data_mut(|d| d.insert_temp(id, anim));
    response
}

// ---------------------------------------------------------------------------
// app_header
// ---------------------------------------------------------------------------

/// Actions emitted by [`app_header`] in a single frame.
#[derive(Clone, Debug, Default)]
pub struct AppHeaderActions {
    /// User clicked the back chevron.
    pub back: bool,
    /// The person chose something in the header's account slot (the gear
    /// reports [`AccountAction::OpenSettings`]).
    pub account: Option<AccountAction>,
    /// User committed an inline rename (Enter on a non-empty trimmed string).
    /// The new name is already written into the `project_name` buffer the
    /// caller passed in; this is just the signal to persist.
    pub renamed: bool,
    /// The [`save_status`] widget's response when a status was passed —
    /// `status_response.clicked()` is the "popover requested" signal, and
    /// the response is the trigger to hand to [`popover`].
    pub status_response: Option<Response>,
    /// The account menu's plan line was clicked ([`app_header_with`]).
    pub open_billing: bool,
    /// The usage ring's response, when it was drawn ([`app_header_with`]).
    pub usage_response: Option<Response>,
}

/// The room the project name is given before anything else shrinks. Below it
/// the name keeps shrinking, but only after the chip and the status label
/// have; under [`NAME_HIDE`] it is not drawn at all.
const NAME_MIN: f32 = 80.0;
const NAME_HIDE: f32 = 24.0;

/// A shorter form of a status label, cut only at an explicit break (a comma,
/// a colon, an en or em dash): "Offline, your work is safe" becomes
/// "Offline". With no break the short form is the label itself, because
/// cutting at a space would change the meaning ("Saved on this computer"
/// must not become "Saved"). Fixed per label, so a resize never changes the
/// text mid-fade.
fn short_status_label(label: &str) -> &str {
    match label.find([',', ':', '–', '—']) {
        Some(cut) if !label[..cut].trim().is_empty() => label[..cut].trim(),
        _ => label,
    }
}

/// How much of the save status the header shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum StatusStep {
    Full,
    Short,
    GlyphOnly,
    Hidden,
}

/// What the header gives each part, decided from settled widths only (so the
/// choice is stable while a status fades).
#[derive(Clone, Copy, Debug)]
struct HeaderBudget {
    step: StatusStep,
    /// Width kept for the account slot.
    account_w: f32,
}

/// Decide the header's shrink order for `avail` px: the project name is
/// elided down to [`NAME_MIN`]; then the account chip collapses; then the
/// status label shortens, then goes; then the name shrinks below its minimum
/// down to hidden; then the status glyph goes. The slot's room is reserved
/// first, and every other part is clamped to what remains.
fn header_budget(
    avail: f32,
    gap: f32,
    account_full: f32,
    account_least: f32,
    status_widths: Option<[f32; 3]>, // full, short, glyph-only
) -> HeaderBudget {
    let status_w = |step: StatusStep| match (step, status_widths) {
        (StatusStep::Full, Some(w)) => w[0] + gap,
        (StatusStep::Short, Some(w)) => w[1] + gap,
        (StatusStep::GlyphOnly, Some(w)) => w[2] + gap,
        _ => 0.0,
    };
    let need = |step: StatusStep, account: f32| NAME_MIN + gap + status_w(step) + account;
    let mut step = if status_widths.is_some() {
        StatusStep::Full
    } else {
        StatusStep::Hidden
    };
    let mut account_w = account_full;
    let mut deficit = need(step, account_w) - avail;
    if deficit > 0.0 {
        account_w = (account_full - deficit).max(account_least);
        deficit = need(step, account_w) - avail;
    }
    while deficit > 0.0 && matches!(step, StatusStep::Full | StatusStep::Short) {
        // A label with no short form goes straight from full to the glyph.
        step = match (step, status_widths) {
            (StatusStep::Full, Some(w)) if w[1] < w[0] => StatusStep::Short,
            _ => StatusStep::GlyphOnly,
        };
        deficit = need(step, account_w) - avail;
    }
    // The name may now shrink below its minimum, down to nothing; only if
    // that is still not enough does the status glyph go.
    deficit -= NAME_MIN;
    if deficit > 0.0 && step != StatusStep::Hidden {
        step = StatusStep::Hidden;
    }
    HeaderBudget { step, account_w }
}

/// The top studio header: back chevron · brand · `|` · project name · save
/// status · account slot.
///
/// The project name is **inline-editable**: pass `&mut project_name` and a
/// `&mut is_editing` flag. Click the name to enter edit mode, Enter to commit
/// (returns `renamed: true`), Esc to cancel (caller restores the previous
/// name from its own copy if needed).
/// `status` optionally renders a [`save_status`] beside the name (its
/// response comes back in [`AppHeaderActions::status_response`]).
///
/// `account` is the top-right slot: [`AccountSlot::SignedIn`] shows the avatar
/// and org chip with its menu, [`AccountSlot::SignedOut`] a "Sign in" button,
/// and [`AccountSlot::Gear`] the plain settings gear for a host with no
/// account. `account_id` keys the account menu's open state.
///
/// **Narrow windows.** The row is budgeted before it is drawn and the account
/// slot's room is reserved first and every other part is clamped to what
/// remains. Order of giving way: the project name is
/// elided down to 80 px; then the account chip collapses (its name, then the
/// org); then the status label shortens ("Offline, your work is safe" becomes
/// "Offline") and then goes, leaving the glyph; then the project name shrinks
/// below 80 px, and is not drawn at all under 24 px; last, the status glyph
/// goes. The label is cut at fixed steps from settled widths, so resizing
/// never restarts its fade; the full text stays the accessible label.
///
/// The brand block paints the Tokito mark (via [`crate::brand_mark`]); the
/// mark itself carries the wordmark, so no system-font label is rendered.
pub fn app_header(
    ui: &mut Ui,
    t: &Tokens,
    project_name: &mut String,
    is_editing: &mut bool,
    status: Option<&SaveStatusView<'_>>,
    account_id: impl Hash + std::fmt::Debug,
    account: &AccountSlot<'_>,
) -> AppHeaderActions {
    app_header_with(
        ui,
        t,
        project_name,
        is_editing,
        status,
        account_id,
        account,
        &crate::account::AccountExtras::default(),
    )
}

/// [`app_header`] whose account slot carries the billing extras: the usage
/// ring left of the chip, the plan line in the menu, the attention dot.
pub fn app_header_with(
    ui: &mut Ui,
    t: &Tokens,
    project_name: &mut String,
    is_editing: &mut bool,
    status: Option<&SaveStatusView<'_>>,
    account_id: impl Hash + std::fmt::Debug,
    account: &AccountSlot<'_>,
    extras: &crate::account::AccountExtras<'_>,
) -> AppHeaderActions {
    let mut actions = AppHeaderActions::default();
    let height = 52.0;

    egui::Frame::new()
        .fill(t.bg_chrome)
        .inner_margin(egui::Margin::symmetric((t.space_3) as i8, (0.0) as i8))
        .show(ui, |ui| {
            ui.set_height(height);
            ui.horizontal_centered(|ui| {
                if icon_button(ui, t, icons::ph::CARET_LEFT, 32.0, t.text_2).clicked() {
                    actions.back = true;
                }
                ui.add_space(t.space_2);

                // Brand block: the "App icon" lockup (dark tile + mark).
                // The mark itself carries the wordmark in the design, so
                // no system-font label is rendered alongside.
                crate::brand::brand_tile(ui, 34.0);

                // Divider `|`.
                ui.add_space(t.space_3);
                let (sep_rect, _) =
                    ui.allocate_exact_size(vec2(1.0, height - 24.0), Sense::hover());
                ui.painter().line_segment(
                    [sep_rect.center_top(), sep_rect.center_bottom()],
                    Stroke::new(1.0, t.border),
                );
                ui.add_space(t.space_3);

                // Budget the row before drawing it (see `header_budget` for the
                // shrink order). The slot keeps its room, so it is never
                // overlapped or pushed off; the name and status give way.
                let sp = ui.spacing().item_spacing.x;
                let avail = ui.available_width();
                let (acct_full, acct_least) =
                    crate::account::slot_widths_with(ui, t, account, sp, extras);
                let status_gap = t.space_2 + sp;
                let full_label = status.and_then(|v| v.label);
                let short_label = full_label.map(short_status_label);
                let status_widths = status.map(|v| {
                    let w = |label: Option<&str>| {
                        save_status_target_width(ui, t, &SaveStatusView { label, ..*v })
                    };
                    [w(full_label), w(short_label), w(None)]
                });
                let budget = header_budget(avail, status_gap, acct_full, acct_least, status_widths);
                let shown: Option<SaveStatusView<'_>> = status.and_then(|v| match budget.step {
                    StatusStep::Full => Some(*v),
                    StatusStep::Short => Some(SaveStatusView {
                        label: short_label,
                        ..*v
                    }),
                    StatusStep::GlyphOnly => Some(SaveStatusView { label: None, ..*v }),
                    StatusStep::Hidden => None,
                });
                // What the status will occupy this frame: the larger of its
                // settled width and what it drew last frame (it fades).
                let status_budget = shown.as_ref().map_or(0.0, |v| {
                    let target = save_status_target_width(ui, t, v);
                    let drawn = save_status_drawn_width(ui, t, "app_header_status", v.tone)
                        .unwrap_or(target);
                    target.max(drawn) + status_gap
                });
                let name_cap = (avail - status_budget - budget.account_w - sp).clamp(0.0, 420.0);
                // Too little room for even "a…": the name is not drawn.
                let show_name = name_cap >= NAME_HIDE;
                if !show_name {
                    // nothing to draw
                } else if *is_editing {
                    let resp = ui.add(
                        egui::TextEdit::singleline(project_name)
                            .desired_width(name_cap.min(260.0))
                            .margin(egui::Margin::symmetric((8.0) as i8, (4.0) as i8)),
                    );
                    if resp.lost_focus() {
                        *is_editing = false;
                        if ui.input(|i| i.key_pressed(egui::Key::Enter))
                            && !project_name.trim().is_empty()
                        {
                            actions.renamed = true;
                        }
                    } else if !resp.has_focus() {
                        resp.request_focus();
                    }
                } else {
                    let galley = crate::account::elided_galley(
                        ui,
                        project_name.as_str(),
                        TextStyle::Body.resolve(ui.style()),
                        t.text_2,
                        name_cap,
                    );
                    let (rect, resp) = ui.allocate_exact_size(galley.size(), Sense::click());
                    resp.widget_info(|| {
                        egui::WidgetInfo::labeled(
                            egui::WidgetType::Button,
                            true,
                            project_name.as_str(),
                        )
                    });
                    ui.painter().galley(rect.min, galley, t.text_2);
                    if resp.clicked() {
                        *is_editing = true;
                    }
                }

                if let Some(view) = shown.as_ref() {
                    ui.add_space(t.space_2);
                    // What is left once the slot's room is kept: the status
                    // is clamped to it, so a sharp resize mid-fade cannot push
                    // it over the slot or out of the window. Under the glyph's
                    // own width it is not drawn this frame.
                    let room = ui.available_width() - budget.account_w - sp;
                    if room >= save_status_width(t, view.tone, 0.0, 0.0) {
                        actions.status_response = Some(save_status_with(
                            ui,
                            t,
                            "app_header_status",
                            view,
                            full_label,
                            room,
                        ));
                    }
                }

                // Right side: the account slot.
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let out = crate::account::account_slot_with(
                        ui,
                        t,
                        account_id,
                        account,
                        budget.account_w,
                        extras,
                    );
                    actions.account = out.action;
                    actions.open_billing = out.open_billing;
                    actions.usage_response = out.usage;
                });
            });
        });

    actions
}

// ---------------------------------------------------------------------------
// tab_bar
// ---------------------------------------------------------------------------

/// One entry in a [`tab_bar`]: either a tab with an icon + label, or a
/// vertical divider for visual grouping.
#[derive(Clone, Copy, Debug)]
pub enum TabItem<'a> {
    Tab {
        icon: &'a str,
        label: &'a str,
    },
    /// A thin vertical separator. Visually groups tabs (e.g.
    /// `Chat · Plan · Artifacts | Schematic · PCB · BOM · …`).
    Divider,
}

/// Flat top-of-page tab strip.
///
/// `items` is the ordered slice of tabs / dividers. `selected` is the **index
/// into `items`** of the active tab (dividers count as positions for
/// counting purposes; they're never selected).
///
/// Returns the clicked tab's index in `items`, or `None` if no tab was
/// clicked this frame.
///
/// Visual: selected tab is a filled accent pill; unselected tabs render an
/// icon + label in muted ink with a subtle hover wash.
/// When the full strip does not fit, retain the labels, omit decorative
/// icons and dividers, and wrap only if the text-only strip still needs room.
pub fn tab_bar(ui: &mut Ui, t: &Tokens, items: &[TabItem<'_>], selected: usize) -> Option<usize> {
    let mut clicked = None;
    egui::Frame::new()
        .fill(t.bg_chrome)
        .stroke(Stroke::new(1.0, t.border_soft))
        .inner_margin(egui::Margin::symmetric(
            (t.space_3) as i8,
            (t.space_1) as i8,
        ))
        .show(ui, |ui| {
            let full_width = items
                .iter()
                .map(|item| match item {
                    TabItem::Tab { label, .. } => tab_pill_width(ui, label, true),
                    TabItem::Divider => t.space_2 * 2.0 + 1.0,
                })
                .sum::<f32>()
                + items.len().saturating_sub(1) as f32 * t.space_1;
            let compact = full_width > ui.available_width();
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = t.space_1;
                for (i, item) in items.iter().enumerate() {
                    match item {
                        TabItem::Tab { icon, label } => {
                            if tab_pill(ui, t, (!compact).then_some(*icon), label, selected == i) {
                                clicked = Some(i);
                            }
                        }
                        TabItem::Divider if !compact => {
                            ui.add_space(t.space_2);
                            let (rect, _) = ui.allocate_exact_size(vec2(1.0, 18.0), Sense::hover());
                            ui.painter().line_segment(
                                [rect.center_top(), rect.center_bottom()],
                                Stroke::new(1.0, t.border),
                            );
                            ui.add_space(t.space_2);
                        }
                        // Keep the tab IDs (and keyboard focus) unchanged
                        // when crossing the compact breakpoint.
                        TabItem::Divider => ui.skip_ahead_auto_ids(1),
                    }
                }
            });
        });
    clicked
}

const TAB_PAD: f32 = 12.0;
const TAB_ICON_W: f32 = 18.0;
const TAB_ICON_GAP: f32 = 6.0;

fn tab_pill_width(ui: &Ui, label: &str, with_icon: bool) -> f32 {
    let text = ui
        .painter()
        .layout_no_wrap(
            label.to_owned(),
            TextStyle::Body.resolve(ui.style()),
            Color32::WHITE,
        )
        .size()
        .x;
    2.0 * TAB_PAD
        + text
        + if with_icon {
            TAB_ICON_W + TAB_ICON_GAP
        } else {
            0.0
        }
}

fn tab_pill(ui: &mut Ui, t: &Tokens, icon: Option<&str>, label: &str, selected: bool) -> bool {
    let h = 30.0;
    let w = tab_pill_width(ui, label, icon.is_some());

    let (rect, response) = ui.allocate_exact_size(vec2(w, h), Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::selected(
            egui::WidgetType::SelectableLabel,
            ui.is_enabled(),
            selected,
            label,
        )
    });
    let hv = hover_t(ui, response.id, response.hovered());

    // Active tab reads as a *defined* tinted pill (soft accent wash + 1px
    // accent border + accent ink), not a solid-mint slab. Keeps mint as a
    // hierarchy signal instead of flooding it across the chrome — the same
    // "soft tint + border" language the active thread row uses.
    let fill = if selected {
        t.accent_soft
    } else {
        lerp_color(Color32::TRANSPARENT, t.card_hover, hv)
    };
    let ink = if selected {
        t.accent
    } else {
        lerp_color(t.text_2, t.text, hv)
    };

    ui.painter().rect_filled(rect, t.rounding_sm(), fill);
    if selected || response.has_focus() {
        ui.painter().rect_stroke(
            rect.shrink(0.5),
            t.rounding_sm(),
            Stroke::new(if response.has_focus() { 2.0 } else { 1.0 }, t.accent),
            egui::StrokeKind::Outside,
        );
    }

    let mut x = rect.left() + TAB_PAD;
    let center_y = rect.center().y;
    if let Some(icon) = icon {
        ui.painter().text(
            pos2(x + TAB_ICON_W * 0.5, center_y),
            egui::Align2::CENTER_CENTER,
            icon,
            icons::font(15.0),
            ink,
        );
        x += TAB_ICON_W + TAB_ICON_GAP;
    }
    ui.painter().text(
        pos2(x, center_y),
        egui::Align2::LEFT_CENTER,
        label,
        TextStyle::Body.resolve(ui.style()),
        ink,
    );

    response.clicked()
}

#[cfg(test)]
mod tab_bar_tests {
    use super::*;
    use crate::icons::ph;
    use egui_kittest::{kittest::Queryable, Harness};

    #[test]
    fn studio_tabs_keep_labels_and_actions_reachable_when_narrow() {
        let items = [
            TabItem::Tab {
                icon: ph::CHAT_CIRCLE,
                label: "Chat",
            },
            TabItem::Divider,
            TabItem::Tab {
                icon: ph::TREE_STRUCTURE,
                label: "Schematic",
            },
            TabItem::Tab {
                icon: ph::CPU,
                label: "PCB",
            },
            TabItem::Tab {
                icon: ph::SHOPPING_CART,
                label: "BOM",
            },
            TabItem::Tab {
                icon: ph::DOWNLOAD_SIMPLE,
                label: "Export",
            },
        ];
        for width in [240.0, 430.0, 800.0] {
            let t = Tokens::dark();
            let mut initialized_fonts = false;
            let mut harness = Harness::builder()
                .with_size(vec2(width, 160.0))
                .build_ui_state(
                    |ui, clicked| {
                        if !initialized_fonts {
                            let mut fonts = egui::FontDefinitions::default();
                            crate::theme::add_phosphor(&mut fonts);
                            ui.ctx().set_fonts(fonts);
                            initialized_fonts = true;
                            ui.ctx().request_repaint();
                            return;
                        }
                        if let Some(index) = tab_bar(ui, &t, &items, 3) {
                            *clicked = Some(index);
                        }
                    },
                    None,
                );
            harness.run();
            for label in ["Chat", "Schematic", "PCB", "BOM", "Export"] {
                let rect = harness.get_by_label(label).rect();
                assert!(
                    rect.left() >= 0.0 && rect.right() <= width,
                    "{label} at {width}: {rect:?}"
                );
            }
            let chat = harness.get_by_label("Chat").rect();
            let export = harness.get_by_label("Export").rect();
            assert_eq!(export.top() > chat.top(), width == 240.0);
            harness.get_by_label("Export").click();
            harness.run();
            assert_eq!(*harness.state(), Some(5));
        }
    }
}

// ---------------------------------------------------------------------------
// chat surface — avatar, bubble, composer
// ---------------------------------------------------------------------------

/// The party a [`chat_bubble`] or [`chat_avatar`] belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BubbleKind {
    Assistant,
    /// Structured assistant content that needs a contained surface, such as
    /// an engineering plan or an approval gate.
    AssistantPanel,
    User,
}

/// Avatar disc shown next to a [`chat_bubble`]. The assistant variant paints
/// a sparkle glyph; the user variant paints a person glyph.
pub fn chat_avatar(ui: &mut Ui, t: &Tokens, kind: BubbleKind, _initials: &str) -> Response {
    let side = 28.0;
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(side), Sense::hover());
    let (fill, ink, glyph_size) = match kind {
        BubbleKind::Assistant | BubbleKind::AssistantPanel => (t.chat_avatar_bg, t.accent, 14.0),
        BubbleKind::User => (t.chat_avatar_bg_user, t.text, 12.0),
    };
    ui.painter().circle_filled(rect.center(), side * 0.5, fill);
    match kind {
        BubbleKind::Assistant | BubbleKind::AssistantPanel => {
            ui.painter().text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                icons::ph::SPARKLE,
                icons::font(glyph_size),
                ink,
            );
        }
        BubbleKind::User => {
            ui.painter().text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                icons::ph::USER,
                icons::font(glyph_size),
                ink,
            );
        }
    }
    response
}

/// A standalone Phosphor glyph centered in a tinted disc — the hero/greeting
/// avatar used by empty states (e.g. the chat "What do you want to build
/// today?" surface). Unlike [`chat_avatar`] this is not tied to a
/// [`BubbleKind`]: the caller picks the `glyph` and `diameter`, and the disc
/// uses the chat-avatar fill with the brand `accent` ink. The glyph scales to
/// ~46 % of the disc so larger avatars stay visually balanced.
pub fn icon_avatar(ui: &mut Ui, t: &Tokens, glyph: &str, diameter: f32) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(diameter), Sense::hover());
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

/// A single chat message bubble.
///
/// The bubble is left-aligned with the assistant avatar for `Assistant`, and
/// right-aligned (avatar on the right) for `User`. `body` runs inside the
/// bubble's content rect — it can render plain text, markdown later, or
/// stacked widgets (tool-call cards, mutation cards). The bubble grows to
/// fit; the caller controls the column width via the surrounding `Ui`.
///
/// `initials` is retained for API compatibility; user bubbles render the
/// shared person glyph so identity remains recognizable at small sizes.
pub fn chat_bubble(
    ui: &mut Ui,
    t: &Tokens,
    kind: BubbleKind,
    initials: &str,
    body: impl FnOnce(&mut Ui),
) {
    let layout = match kind {
        BubbleKind::Assistant | BubbleKind::AssistantPanel => Layout::left_to_right(Align::Min),
        BubbleKind::User => Layout::right_to_left(Align::Min),
    };
    ui.with_layout(layout, |ui| {
        chat_avatar(ui, t, kind, initials);
        ui.add_space(t.space_3);
        let fill = match kind {
            BubbleKind::Assistant => Color32::TRANSPARENT,
            BubbleKind::AssistantPanel => t.chat_bubble_bg,
            BubbleKind::User => t.chat_bubble_bg_user,
        };
        let stroke = if kind == BubbleKind::AssistantPanel {
            Stroke::new(1.0, t.border)
        } else {
            Stroke::NONE
        };
        let margin = match kind {
            BubbleKind::Assistant => egui::Margin::ZERO,
            BubbleKind::AssistantPanel => {
                egui::Margin::symmetric((t.space_4) as i8, (t.space_4) as i8)
            }
            BubbleKind::User => egui::Margin::symmetric((t.space_4) as i8, (t.space_3) as i8),
        };
        let max_bubble_width = if kind == BubbleKind::User {
            (ui.available_width() * 0.72).min(880.0)
        } else {
            ui.available_width()
        };
        ui.scope(|ui| {
            ui.set_max_width(max_bubble_width);
            egui::Frame::new()
                .fill(fill)
                .stroke(stroke)
                .corner_radius(if kind == BubbleKind::User {
                    egui::CornerRadius::same(16)
                } else {
                    t.rounding_md()
                })
                .inner_margin(margin)
                .show(ui, |ui| {
                    // The outer user row is right-to-left only to anchor the
                    // bubble. Message content itself retains normal
                    // left-to-right reading order and left alignment.
                    ui.with_layout(Layout::top_down(Align::Min), body);
                });
        });
    });
}

/// A right-anchored user message that hugs short text and wraps long text.
///
/// Unlike the generic [`chat_bubble`] composition surface, this primitive
/// owns text measurement so a short prompt does not expand to the desktop
/// width. It grows with its content until the smaller of 72% of the host row
/// or 880 px, then wraps. The user avatar stays on the trailing edge.
pub fn chat_user_message(ui: &mut Ui, t: &Tokens, text: &str) {
    ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
        chat_avatar(ui, t, BubbleKind::User, "");
        ui.add_space(t.space_3);

        let horizontal_margin = t.space_4;
        let max_outer_width = (ui.available_width() * 0.72).min(880.0);
        let max_text_width = (max_outer_width - horizontal_margin * 2.0).max(1.0);
        let font_id = TextStyle::Body.resolve(ui.style());
        let galley =
            ui.fonts_mut(|fonts| fonts.layout(text.to_owned(), font_id, t.text, max_text_width));

        egui::Frame::new()
            .fill(t.chat_bubble_bg_user)
            .corner_radius(egui::CornerRadius::same(16))
            .inner_margin(egui::Margin::symmetric(
                horizontal_margin as i8,
                t.space_3 as i8,
            ))
            .show(ui, |ui| {
                ui.add(egui::Label::new(galley).selectable(true));
            });
    });
}

/// Quiet, readable transcript metadata for tool activity and system events.
/// Unlike a chat bubble this is deliberately low-chrome, but it keeps the
/// same avatar gutter so the transcript reads as one aligned conversation.
/// Named for accessibility / kittest so screen readers hear the real brief
/// (including collapsed “{brief} · N steps” and empty-end system notes).
pub fn chat_event(ui: &mut Ui, t: &Tokens, glyph: &str, text: &str) {
    ui.horizontal(|ui| {
        ui.add_space(40.0);
        ui.label(icons::icon(glyph, 13.0, t.text_3));
        ui.add_space(t.space_1);
        let response = ui.add(
            egui::Label::new(RichText::new(text).size(13.0).color(t.text_2))
                .wrap()
                .selectable(false),
        );
        response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Label, true, text));
    });
}

/// In-flight tool progress — same gutter as [`chat_event`], but an accent
/// spinner replaces the static glyph so a long catalog search cannot look
/// identical to finished history. `elapsed` (`47s`, `1m 12s`) trails in the
/// quieter `text_3` ink: the label says what, the clock proves it is alive.
///
/// Requests a short repaint so the spinner and the clock keep moving even
/// when the host receives no new events.
pub fn chat_live_event(ui: &mut Ui, t: &Tokens, text: &str, elapsed: Option<&str>) {
    ui.ctx().request_repaint_after(Duration::from_millis(50));
    ui.horizontal(|ui| {
        ui.add_space(40.0);
        // Same 13 px box as chat_event's glyph so live and finished rows
        // share one text column.
        spinner(ui, t, 13.0);
        ui.add_space(t.space_1);
        let font = egui::FontId::proportional(13.0);
        let mut job = egui::text::LayoutJob::default();
        job.append(
            text,
            0.0,
            egui::TextFormat {
                font_id: font.clone(),
                color: t.text_2,
                ..Default::default()
            },
        );
        if let Some(elapsed) = elapsed.filter(|e| !e.trim().is_empty()) {
            job.append(
                &format!(" · {elapsed}"),
                0.0,
                egui::TextFormat {
                    font_id: font,
                    color: t.text_3,
                    ..Default::default()
                },
            );
        }
        ui.add(egui::Label::new(job).wrap().selectable(false));
    });
}

/// Assistant activity bubble for slow background work.
///
/// This is the "premium but quiet" loading state for chat: normal assistant
/// bubble chrome, a compact status row, three breathing dots, and product-
/// facing detail copy. It deliberately avoids backend/provider wording; the
/// host supplies the `label` and `detail` copy.
///
/// `id_source` scopes child ids so multiple activity bubbles can coexist
/// without reflow making their animation state fight.
pub fn chat_activity(
    ui: &mut Ui,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    label: &str,
    detail: &str,
) {
    ui.ctx().request_repaint_after(Duration::from_millis(50));
    ui.push_id(id_source, |ui| {
        chat_bubble(ui, t, BubbleKind::AssistantPanel, "", |ui| {
            let available = ui.available_width().max(0.0);
            let content_width = if available < 240.0 {
                available
            } else {
                available.min(420.0)
            };
            let time = ui.ctx().input(|i| i.time) as f32;
            ui.allocate_ui_with_layout(
                vec2(content_width, 0.0),
                Layout::top_down(Align::Min).with_cross_justify(true),
                |ui| {
                    ui.horizontal(|ui| {
                        badge(ui, t, label);
                        ui.add_space(t.space_1);
                        activity_dots(ui, t, time);
                    });

                    if !detail.trim().is_empty() {
                        ui.add_space(t.space_2);
                        ui.add(
                            egui::Label::new(RichText::new(detail).italics().color(t.text_2))
                                .wrap(),
                        );
                    }
                },
            );
        });
    });
}

fn activity_dots(ui: &mut Ui, t: &Tokens, time: f32) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(34.0, 14.0), Sense::hover());
    let painter = ui.painter();
    for i in 0..3 {
        let x = rect.left() + 7.0 + i as f32 * 10.0;
        let wave = ((time * 2.8 + i as f32 * 0.72).sin() * 0.5 + 0.5).clamp(0.0, 1.0);
        let radius = 2.0 + wave * 1.2;
        let ink = lerp_color(t.text_3, t.accent, 0.35 + wave * 0.55);
        painter.circle_filled(pos2(x, rect.center().y), radius, ink.gamma_multiply(0.75));
    }
    response
}

/// State for [`chat_composer`].
#[derive(Clone, Debug, Default)]
pub struct ChatComposerState {
    /// The current draft text.
    pub text: String,
    /// `true` while the assistant is streaming — flips the send glyph to a
    /// Stop affordance and disables submit on Enter.
    pub streaming: bool,
    /// Sending is held (out of credits): the draft stays editable, but Enter
    /// and the Send button do nothing and Send is drawn disabled. A gate
    /// above the composer says why.
    pub held: bool,
}

/// Composer actions emitted in a single frame.
#[derive(Clone, Debug)]
pub enum ComposerAction {
    /// User submitted the draft. The state's `text` has already been cleared.
    Submit(String),
    /// User pressed the Stop affordance while streaming.
    Stop,
}

/// Resting editor height (~2 body lines). Grows with content up to
/// [`CHAT_COMPOSER_EDITOR_MAX_H`], then scrolls inside.
pub const CHAT_COMPOSER_EDITOR_MIN_H: f32 = 44.0;
/// Cap before internal scroll (~8 body lines).
pub const CHAT_COMPOSER_EDITOR_MAX_H: f32 = 160.0;
/// Card chrome around the editor: 1px stroke ×2 + `space_3` vertical margin ×2.
pub const CHAT_COMPOSER_CHROME_H: f32 = 26.0;

/// Outer card height for a given editor height (stroke + vertical margins).
pub fn chat_composer_card_height(editor_h: f32) -> f32 {
    CHAT_COMPOSER_CHROME_H + editor_h
}

/// Measure how tall the editor should be for `text` at `wrap_width`, clamped
/// to the grow-then-scroll band. Hosts that reserve a bottom panel call this
/// before painting the composer.
pub fn chat_composer_editor_height(ui: &Ui, text: &str, wrap_width: f32) -> f32 {
    let font = TextStyle::Body.resolve(ui.style());
    let line = ui.fonts_mut(|f| f.row_height(&font)).max(1.0);
    if text.is_empty() {
        return CHAT_COMPOSER_EDITOR_MIN_H;
    }
    let galley = ui.fonts_mut(|fonts| {
        fonts.layout(text.to_owned(), font, Color32::WHITE, wrap_width.max(1.0))
    });
    (galley.size().y + line * 0.25).clamp(CHAT_COMPOSER_EDITOR_MIN_H, CHAT_COMPOSER_EDITOR_MAX_H)
}

/// Multi-line chat composer with a Send / Stop affordance.
///
/// Enter submits; Shift+Enter inserts a newline. Submitting clears the text
/// buffer and returns the submitted string in `ComposerAction::Submit`. While
/// `state.streaming` is `true`, the trailing button paints as a Stop glyph
/// and Enter no longer submits — clicking emits `ComposerAction::Stop`.
///
/// Height **grows with the draft** from ~2 lines to ~8, then **scrolls
/// inside** the field. The widget allocates exactly that height so a parent
/// bottom panel can reserve matching room.
pub fn chat_composer(
    ui: &mut Ui,
    t: &Tokens,
    state: &mut ChatComposerState,
    hint: &str,
) -> Option<ComposerAction> {
    let mut action = None;

    egui::Frame::new()
        .fill(t.card)
        .stroke(Stroke::new(1.0, t.border))
        .corner_radius(16.0)
        .inner_margin(egui::Margin::symmetric(
            (t.space_4) as i8,
            (t.space_3) as i8,
        ))
        .show(ui, |ui| {
            ui.with_layout(Layout::left_to_right(Align::Max), |ui| {
                // The gaps below are explicit; item spacing would push the
                // send button past the frame's edge.
                ui.spacing_mut().item_spacing.x = 0.0;
                let send_side = 36.0;
                let composer_w = (ui.available_width() - send_side - t.space_3).max(0.0);
                let editor_height = chat_composer_editor_height(ui, &state.text, composer_w);
                let edit_id = ui.id().with("chat_composer_edit");
                // Held: a plain Enter does nothing at all, so it neither sends
                // nor piles blank lines into the kept draft.
                // Shift+Enter still adds a line: `consume_key` ignores Shift
                // when matching, so check it first.
                if state.held && ui.memory(|m| m.has_focus(edit_id)) {
                    ui.input_mut(|i| {
                        if !i.modifiers.shift {
                            i.consume_key(egui::Modifiers::NONE, egui::Key::Enter);
                        }
                    });
                }
                let (edit_rect, _) =
                    ui.allocate_exact_size(vec2(composer_w, editor_height), Sense::hover());
                let mut edit_ui = ui.new_child(
                    UiBuilder::new()
                        .max_rect(edit_rect)
                        .layout(Layout::top_down(Align::Min)),
                );
                edit_ui.set_clip_rect(edit_rect.intersect(ui.clip_rect()));
                let edit = egui::TextEdit::multiline(&mut state.text)
                    .id(edit_id)
                    .frame(egui::Frame::NONE)
                    .desired_width(composer_w)
                    .hint_text(egui::RichText::new(hint).color(t.text_3));
                let resp = egui::ScrollArea::vertical()
                    .id_salt(edit_id.with("scroll"))
                    .max_height(editor_height)
                    .min_scrolled_height(editor_height)
                    .auto_shrink([false, false])
                    .stick_to_bottom(true)
                    .show(&mut edit_ui, |ui| ui.add(edit))
                    .inner;

                // Enter to submit (Shift+Enter falls through to TextEdit and
                // inserts a newline). Only when not streaming.
                let pressed_enter =
                    ui.input(|i| i.key_pressed(egui::Key::Enter) && !i.modifiers.shift);
                if resp.has_focus()
                    && pressed_enter
                    && !state.streaming
                    && !state.held
                    && !state.text.trim().is_empty()
                {
                    let submitted = std::mem::take(&mut state.text);
                    action = Some(ComposerAction::Submit(submitted.trim().to_string()));
                }

                ui.add_space(t.space_3);
                // Send / Stop button.
                let (glyph, enabled) = if state.streaming {
                    (icons::ph::STOP, true)
                } else {
                    (
                        icons::ph::PAPER_PLANE_RIGHT,
                        !state.held && !state.text.trim().is_empty(),
                    )
                };
                if send_button(ui, t, glyph, send_side, enabled).clicked() {
                    if state.streaming {
                        action = Some(ComposerAction::Stop);
                    } else if enabled {
                        let submitted = std::mem::take(&mut state.text);
                        action = Some(ComposerAction::Submit(submitted.trim().to_string()));
                    }
                }
            });
        });

    action
}

#[cfg(test)]
mod chat_composer_tests {
    use super::*;

    #[test]
    fn empty_composer_rests_at_min_editor_height() {
        let ctx = egui::Context::default();
        let mut h = 0.0;
        let _ = ctx.run_ui(Default::default(), |ui| {
            h = chat_composer_editor_height(ui, "", 480.0);
        });
        assert_eq!(h, CHAT_COMPOSER_EDITOR_MIN_H);
    }

    #[test]
    fn long_paste_grows_then_caps_instead_of_unbounded() {
        let ctx = egui::Context::default();
        let paste = (0..40)
            .map(|n| format!("Requirement line {n}: 3.3 V LDO SOT-23-5 AP2112-class with 0603 LED"))
            .collect::<Vec<_>>()
            .join("\n");
        let mut editor_h = 0.0;
        let mut card_h = 0.0;
        let _ = ctx.run_ui(Default::default(), |ui| {
            editor_h = chat_composer_editor_height(ui, &paste, 480.0);
            card_h = chat_composer_card_height(editor_h);
        });
        assert!(editor_h <= CHAT_COMPOSER_EDITOR_MAX_H + 0.5);
        assert!(editor_h >= CHAT_COMPOSER_EDITOR_MIN_H);
        assert!(card_h <= chat_composer_card_height(CHAT_COMPOSER_EDITOR_MAX_H) + 0.5);
    }

    #[test]
    fn host_panel_reserve_for_long_paste_stays_within_grow_band() {
        let ctx = egui::Context::default();
        let paste = (0..50)
            .map(|n| format!("USB demo board line {n} with Schottky SOD-123 and 0603 LED"))
            .collect::<Vec<_>>()
            .join("\n");
        let mut reserved = 0.0;
        let _ = ctx.run_ui(Default::default(), |ui| {
            let editor = chat_composer_editor_height(ui, &paste, 640.0);
            reserved = chat_composer_card_height(editor);
            let (rect, _) = ui.allocate_exact_size(vec2(640.0, reserved), Sense::hover());
            assert!(rect.height() <= chat_composer_card_height(CHAT_COMPOSER_EDITOR_MAX_H) + 0.5);
        });
        assert!(reserved <= chat_composer_card_height(CHAT_COMPOSER_EDITOR_MAX_H) + 0.5);
    }
}

fn send_button(ui: &mut Ui, t: &Tokens, glyph: &str, side: f32, enabled: bool) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(side), Sense::click());
    let name = if glyph == icons::ph::STOP {
        "Stop"
    } else {
        "Send"
    };
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, name));
    let hv = if enabled {
        hover_t(ui, response.id, response.hovered())
    } else {
        0.0
    };
    let fill = if enabled {
        lerp_color(t.accent, t.accent.gamma_multiply(1.15), hv)
    } else {
        t.card_hover
    };
    let ink = if enabled {
        t.accent_ink
    } else {
        t.text_disabled
    };
    ui.painter().circle_filled(rect.center(), side * 0.5, fill);
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        glyph,
        icons::font(16.0),
        ink,
    );
    response
}

// ---------------------------------------------------------------------------
// floating_help_button
// ---------------------------------------------------------------------------

/// The bottom-right circular `?` affordance that opens a help overlay.
///
/// Render this in an [`egui::Area`] anchored to the bottom-right of the
/// surface — the primitive itself just paints the button.
pub fn floating_help_button(ui: &mut Ui, t: &Tokens) -> Response {
    let side = 32.0;
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(side), Sense::click());
    let hv = hover_t(ui, response.id, response.hovered());
    let fill = lerp_color(t.card, t.card_hover, hv);
    let border = lerp_color(t.border, t.border_strong, hv);
    ui.painter().circle_filled(rect.center(), side * 0.5, fill);
    ui.painter()
        .circle_stroke(rect.center(), side * 0.5 - 0.5, Stroke::new(1.0, border));
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        "?",
        TextStyle::Body.resolve(ui.style()),
        t.text_2,
    );
    response
}

// ---------------------------------------------------------------------------
// ai_helper_rail
// ---------------------------------------------------------------------------

/// Visibility / size state of the [`ai_helper_rail`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AiHelperRailState {
    /// Not rendered at all.
    Hidden,
    /// Thin (~44 px) icon-only rail with a single sparkle button to expand.
    CollapsedGlyph,
    /// Full ~280 px rail with suggestions and a quick composer.
    Expanded,
}

/// Action emitted by the [`ai_helper_rail`] in a single frame.
#[derive(Clone, Debug)]
pub enum AiHelperRailAction {
    /// The user clicked a suggestion chip; index into the slice passed in.
    SuggestionClicked(usize),
    /// The rail's quick composer submitted.
    Submit(String),
    /// The rail's quick composer Stop button pressed.
    Stop,
    /// The user hit the `×` to fully hide the rail.
    Close,
    /// The user hit the collapse button → caller should set state to
    /// `CollapsedGlyph`.
    Collapse,
    /// The user clicked the collapsed glyph → caller should set state to
    /// `Expanded`.
    Expand,
}

/// AI Helper rail — a slim right-side surface present on every studio tab.
///
/// Three visual states:
///
/// - [`AiHelperRailState::Hidden`] — the primitive returns immediately
///   without drawing.
/// - [`AiHelperRailState::CollapsedGlyph`] — paints a single ~44 px column
///   with a sparkle icon button; clicking emits `Expand`.
/// - [`AiHelperRailState::Expanded`] — paints the full rail: header with
///   close + collapse, a stack of suggestion chips, and a quick composer.
///
/// The caller is expected to host this in an [`egui::Panel::right`] (or
/// equivalent) and adjust the panel's `exact_size` to match the current
/// state.
pub fn ai_helper_rail(
    ui: &mut Ui,
    t: &Tokens,
    state: AiHelperRailState,
    suggestions: &[&str],
    composer: &mut ChatComposerState,
) -> Option<AiHelperRailAction> {
    match state {
        AiHelperRailState::Hidden => None,
        AiHelperRailState::CollapsedGlyph => collapsed_glyph_rail(ui, t),
        AiHelperRailState::Expanded => expanded_rail(ui, t, suggestions, composer),
    }
}

fn collapsed_glyph_rail(ui: &mut Ui, t: &Tokens) -> Option<AiHelperRailAction> {
    let mut out = None;
    egui::Frame::new()
        .fill(t.bg_chrome)
        .inner_margin(egui::Margin::symmetric((6.0) as i8, (t.space_3) as i8))
        .show(ui, |ui| {
            ui.vertical_centered(|ui| {
                if icon_button(ui, t, icons::ph::SPARKLE, 32.0, t.accent).clicked() {
                    out = Some(AiHelperRailAction::Expand);
                }
            });
        });
    out
}

fn expanded_rail(
    ui: &mut Ui,
    t: &Tokens,
    suggestions: &[&str],
    composer: &mut ChatComposerState,
) -> Option<AiHelperRailAction> {
    let mut out = None;
    egui::Frame::new()
        .fill(t.bg_chrome)
        .stroke(Stroke::new(1.0, t.border_soft))
        .inner_margin(egui::Margin::same((t.space_3) as i8))
        .show(ui, |ui| {
            // Header — title + collapse + close.
            ui.horizontal(|ui| {
                ui.label(icons::icon_text(
                    icons::ph::SPARKLE,
                    14.0,
                    "AI Helper",
                    13.0,
                    t.text,
                ));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if icon_button(ui, t, icons::ph::X, 24.0, t.text_2).clicked() {
                        out = Some(AiHelperRailAction::Close);
                    }
                    if icon_button(ui, t, icons::ph::CARET_DOUBLE_RIGHT, 24.0, t.text_2).clicked() {
                        out = Some(AiHelperRailAction::Collapse);
                    }
                });
            });
            ui.add_space(t.space_2);
            ui.label(
                RichText::new("Ask Tokito to modify your design instead of hunting through panels")
                    .size(12.0)
                    .color(t.text_3),
            );
            ui.add_space(t.space_3);

            // Suggestion chips — stacked vertically.
            for (i, s) in suggestions.iter().enumerate() {
                if rail_suggestion(ui, t, s).clicked() {
                    out = Some(AiHelperRailAction::SuggestionClicked(i));
                }
                ui.add_space(t.space_1);
            }

            // Composer at bottom — push to bottom of available space.
            ui.with_layout(
                Layout::bottom_up(Align::Min).with_cross_justify(true),
                |ui| {
                    if let Some(action) =
                        chat_composer(ui, t, composer, "Ask Tokito to change something…")
                    {
                        out = Some(match action {
                            ComposerAction::Submit(s) => AiHelperRailAction::Submit(s),
                            ComposerAction::Stop => AiHelperRailAction::Stop,
                        });
                    }
                },
            );
        });
    out
}

fn rail_suggestion(ui: &mut Ui, t: &Tokens, label: &str) -> Response {
    let h = 38.0;
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), h), Sense::click());
    let hv = hover_t(ui, response.id, response.hovered());
    let fill = lerp_color(t.card, t.card_hover, hv);
    let border = lerp_color(t.border, t.border_strong, hv);
    ui.painter().rect_filled(rect, t.rounding_sm(), fill);
    ui.painter().rect_stroke(
        rect.shrink(0.5),
        t.rounding_sm(),
        Stroke::new(1.0, border),
        egui::StrokeKind::Outside,
    );
    ui.painter().text(
        pos2(rect.left() + 12.0, rect.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        TextStyle::Body.resolve(ui.style()),
        t.text,
    );
    response
}

// ---------------------------------------------------------------------------
// thread_row + conversation_sidebar
// ---------------------------------------------------------------------------

/// One row in the [`conversation_sidebar`] list.
///
/// Two-line layout: title (bold when `selected`) + relative time on top,
/// muted preview snippet underneath. Set `workshop = true` to paint a globe
/// glyph beside the title for the cross-design Workshop thread.
pub fn thread_row(
    ui: &mut Ui,
    t: &Tokens,
    title: &str,
    preview: &str,
    time: &str,
    selected: bool,
    workshop: bool,
) -> Response {
    let h = 56.0;
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), h), Sense::click());
    let hv = hover_t(ui, response.id, response.hovered());
    let fill = if selected {
        t.accent_soft
    } else {
        lerp_color(Color32::TRANSPARENT, t.card_hover, hv)
    };
    ui.painter().rect_filled(rect, t.rounding_sm(), fill);
    // Active row: 1px accent border turns the soft wash into a defined card
    // instead of a muddy slab (matches the active tab pill).
    if selected {
        ui.painter().rect_stroke(
            rect.shrink(0.5),
            t.rounding_sm(),
            Stroke::new(1.0, t.accent),
            egui::StrokeKind::Outside,
        );
    }

    let pad = t.space_2;
    let inner = rect.shrink2(vec2(pad + 4.0, pad));
    let painter = ui.painter().with_clip_rect(inner);
    let mut top = inner.left_top();
    let title_y = top.y + 8.0;
    let preview_y = top.y + 28.0;

    if workshop {
        painter.text(
            pos2(top.x, title_y),
            egui::Align2::LEFT_CENTER,
            icons::ph::GLOBE,
            icons::font(13.0),
            if selected { t.accent } else { t.text_2 },
        );
        top.x += 18.0;
    }
    // Selected vs unselected uses the row's wash (`accent_soft`) as the
    // signal; title text stays the same ink either way for legibility.
    let time_font = TextStyle::Small.resolve(ui.style());
    let time_width = if time.is_empty() {
        0.0
    } else {
        ui.painter()
            .layout_no_wrap(time.to_owned(), time_font.clone(), Color32::WHITE)
            .size()
            .x
            + t.space_2
    };
    let title_width = (inner.right() - time_width - top.x).max(0.0);
    painter.text(
        pos2(top.x, title_y),
        egui::Align2::LEFT_CENTER,
        truncate_for(ui, title, TextStyle::Body, title_width),
        TextStyle::Body.resolve(ui.style()),
        t.text,
    );

    // Time right-aligned on the top row.
    painter.text(
        pos2(inner.right(), title_y),
        egui::Align2::RIGHT_CENTER,
        time,
        time_font,
        t.text_3,
    );

    // Preview -- single-line, hard truncate.
    painter.text(
        pos2(inner.left(), preview_y),
        egui::Align2::LEFT_CENTER,
        truncate_for(ui, preview, TextStyle::Small, inner.width()),
        TextStyle::Small.resolve(ui.style()),
        if selected { t.text_2 } else { t.text_3 },
    );

    response
}

fn truncate_for(ui: &Ui, s: &str, text_style: TextStyle, max_w: f32) -> String {
    if max_w <= 0.0 {
        return String::new();
    }
    let one_line = s.split_whitespace().collect::<Vec<_>>().join(" ");
    let s = one_line.trim();
    if s.is_empty() {
        return String::new();
    }
    let style = text_style.resolve(ui.style());
    let galley = ui
        .painter()
        .layout_no_wrap(s.to_string(), style.clone(), Color32::WHITE);
    if galley.size().x <= max_w {
        return s.to_string();
    }
    let mut buf = String::new();
    for ch in s.chars() {
        buf.push(ch);
        let g = ui
            .painter()
            .layout_no_wrap(format!("{buf}…"), style.clone(), Color32::WHITE);
        if g.size().x > max_w {
            buf.pop();
            buf.push('…');
            return buf;
        }
    }
    buf
}

/// Actions emitted by the [`conversation_sidebar`] header / chrome (not the
/// individual rows — those return their own `Response`).
#[derive(Clone, Debug)]
pub enum SidebarAction {
    /// User hit "+ New conversation".
    NewConversation,
    /// User collapsed the sidebar.
    Collapse,
}

/// The Chat-tab conversation sidebar.
///
/// Chrome only — the caller paints the rows inside `body` by calling
/// [`thread_row`]. The expected layout is: design-scoped threads, then
/// [`sidebar_divider`], then the pinned Workshop row.
pub fn conversation_sidebar(
    ui: &mut Ui,
    t: &Tokens,
    body: impl FnOnce(&mut Ui),
) -> Option<SidebarAction> {
    let mut out = None;
    egui::Frame::new()
        .fill(t.bg_chrome)
        .stroke(Stroke::new(1.0, t.border_soft))
        .inner_margin(egui::Margin::same((t.space_2) as i8))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Conversations")
                        .small()
                        .strong()
                        .color(t.text_2),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = t.space_1;
                    if icon_button(ui, t, icons::ph::CARET_DOUBLE_LEFT, 26.0, t.text_2)
                        .on_hover_text("Collapse sidebar")
                        .clicked()
                    {
                        out = Some(SidebarAction::Collapse);
                    }
                    if icon_button(ui, t, icons::ph::PLUS, 26.0, t.text_2)
                        .on_hover_text("New conversation")
                        .clicked()
                    {
                        out = Some(SidebarAction::NewConversation);
                    }
                });
            });
            // Ground the title + buttons as a header band with a hairline,
            // so the controls stop reading as floating glyphs.
            ui.add_space(t.space_1);
            ui.separator();
            ui.add_space(t.space_2);

            egui::ScrollArea::vertical()
                .id_salt("sidebar_threads")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    body(ui);
                });
        });
    out
}

/// Hairline divider intended for use inside the [`conversation_sidebar`]
/// body, between the design-scoped threads and the pinned Workshop row.
pub fn sidebar_divider(ui: &mut Ui, t: &Tokens) {
    ui.add_space(t.space_2);
    ui.separator();
    ui.add_space(t.space_1);
}

// ---------------------------------------------------------------------------
// suggestion_card
// ---------------------------------------------------------------------------

/// Lifecycle of a [`suggestion_card`] — drives status badge styling + which
/// footer buttons are enabled.
///
/// The caller owns this state and updates it in response to user interaction
/// (Apply / Discard) and to drift events from the document layer (stale-on-
/// apply rejection).
#[derive(Clone, Debug)]
pub enum SuggestionCardStatus {
    /// User has not acted yet; Apply / Discard buttons are live.
    Pending,
    /// Every op in the batch applied successfully.
    AppliedAll,
    /// Some ops applied, others were unchecked before apply.
    AppliedPartial { applied: usize, total: usize },
    /// User dismissed the proposal without applying any op.
    Discarded,
    /// Apply was attempted but the underlying document had drifted since
    /// the batch was proposed (see `docs/CHAT_SCHEMATIC_CONTROL.md`
    /// §Snapshot + staleness). The card is now read-only.
    StaleRejected,
    /// Application was refused without document drift. Recovery belongs to
    /// the host's durable failure card; this proposal must not offer Apply.
    ApplyBlocked,
}

/// Per-row state for [`suggestion_card`]. The caller initialises one entry
/// per op (typically `vec![true; ops.len()]`) and the card mutates the
/// selected flag in place as the user toggles per-op checkboxes.
#[derive(Clone, Debug, Default)]
pub struct SuggestionCardState {
    /// One entry per op in the batch. `true` means the op will be applied
    /// when the user clicks "Apply selected".
    pub op_selected: Vec<bool>,
    /// Last-hovered op index — reported back to the caller via
    /// [`SuggestionCardAction::HoverOp`] so the host can mirror the hover
    /// state into a canvas highlight without a second pass.
    pub last_hover: Option<usize>,
}

impl SuggestionCardState {
    /// Default state for a batch of `n` ops: all selected, no hover.
    pub fn all_selected(n: usize) -> Self {
        Self {
            op_selected: vec![true; n],
            last_hover: None,
        }
    }
}

/// One op row inside a [`suggestion_card`].
///
/// `summary` is the human-readable description (e.g. `"Add U3 (LM2596) at
/// (120, 140)"`) — usually `SchematicEditOp::summary()` upstream.
/// `provenance_label` is the short chip text (e.g. `"AI model"`, `"BOM"`,
/// `"ERC fix"`) — typically derived from `EditProvenance` via the host's
/// own label function.
pub struct SuggestionOpRow<'a> {
    pub summary: &'a str,
    pub provenance_label: &'a str,
}

/// Events emitted by [`suggestion_card`] in a single frame. The card never
/// mutates host state beyond the per-row selection flags; everything else
/// is reported back via this enum so the host can decide what to do.
#[derive(Clone, Debug)]
pub enum SuggestionCardAction {
    /// Hover landed on a different op row (or left the card). The host
    /// uses this to highlight the affected element on the canvas — see
    /// `docs/CHAT_SCHEMATIC_CONTROL.md` §Ghost preview on canvas — deferred.
    HoverOp(Option<usize>),
    /// "Apply selected" pressed. The host reads `state.op_selected` for
    /// the accepted subset.
    ApplySelected,
    /// "Discard all" pressed.
    DiscardAll,
}

/// The "AI proposes, you approve" surface — one bordered card showing a
/// proposed batch of typed edit operations with per-op accept/reject
/// checkboxes and a footer of bulk actions.
///
/// Rendered inline in chat (when the editor agent emits a Suggestion event)
/// and also in the Build review panel. The card is the single primitive
/// every AI mutation surface in Tokito routes through — keeping the apply
/// gate consistent with the spec.
///
/// **Status semantics.** Apply / Discard buttons are enabled only while
/// `status` is [`SuggestionCardStatus::Pending`]. Other states render as
/// a read-only badge ("Applied", "Applied 2 of 3", "Discarded", "Stale —
/// schematic changed; re-ask").
///
/// **Per-row vs bulk.** The footer's "Apply selected" applies only the ops
/// whose `state.op_selected[i]` is `true`. The Discard button always
/// discards the whole batch regardless of per-row state.
///
/// **Hover → canvas highlight.** When the user hovers a row, the function
/// returns [`SuggestionCardAction::HoverOp`] with `Some(i)`; when hover
/// leaves every row, the variant carries `None`. Host surfaces use this
/// to flash the affected refdes / net on the canvas (a cheap V1
/// substitute for full ghost-preview rendering; the desktop's ghost
/// preview is tokito-brain `topics/product/ai/harness.md` §B).
pub fn suggestion_card(
    ui: &mut Ui,
    t: &Tokens,
    header: &str,
    status: SuggestionCardStatus,
    ops: &[SuggestionOpRow<'_>],
    state: &mut SuggestionCardState,
) -> Option<SuggestionCardAction> {
    // Defensive: keep per-row state in sync with the ops slice the caller
    // passed this frame. Callers that mutate the batch shouldn't have to
    // reach into op_selected manually.
    if state.op_selected.len() != ops.len() {
        state.op_selected.resize(ops.len(), true);
    }

    let mut action: Option<SuggestionCardAction> = None;
    let interactive = matches!(status, SuggestionCardStatus::Pending);
    let mut hover_this_frame: Option<usize> = None;

    egui::Frame::new()
        .fill(t.card)
        .corner_radius(t.rounding_md())
        .inner_margin(egui::Margin::same((t.space_4) as i8))
        .stroke(Stroke::new(1.0, t.border))
        .show(ui, |ui| {
            // Header row: title + status badge on the right.
            ui.horizontal(|ui| {
                ui.label(RichText::new(header).strong().color(t.text));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    suggestion_status_badge(ui, t, &status);
                });
            });
            ui.add_space(t.space_2);

            // Per-row chips only earn their place when they DIFFER across rows
            // (e.g. a partial apply: some "Applied", some "Skipped"). When every
            // row carries the same label it just parrots the header status badge
            // in a noisy, far-floating column — drop it entirely.
            let distinct_labels: std::collections::HashSet<&str> = ops
                .iter()
                .map(|o| o.provenance_label)
                .filter(|s| !s.is_empty())
                .collect();
            let show_row_badges = distinct_labels.len() > 1;

            // Op rows.
            for (i, op) in ops.iter().enumerate() {
                let row_resp = render_op_row(
                    ui,
                    t,
                    i,
                    op,
                    &mut state.op_selected[i],
                    interactive,
                    show_row_badges,
                );
                if row_resp.hovered() {
                    hover_this_frame = Some(i);
                }
            }

            if interactive && !ops.is_empty() {
                ui.add_space(t.space_2);
                ui.separator();
                ui.add_space(t.space_2);
            }

            // Footer: Apply selected / Discard all.
            if interactive {
                ui.horizontal(|ui| {
                    let applied_count = state.op_selected.iter().filter(|b| **b).count();
                    let apply_enabled = applied_count > 0;

                    let apply_label = if applied_count == ops.len() || applied_count == 0 {
                        "Apply selected".to_string()
                    } else {
                        format!("Apply selected ({applied_count})")
                    };

                    let apply_kind = if apply_enabled {
                        ButtonKind::Primary
                    } else {
                        ButtonKind::Secondary
                    };
                    let apply = text_button(ui, t, apply_kind, &apply_label, 32.0);
                    if apply.clicked() && apply_enabled {
                        action = Some(SuggestionCardAction::ApplySelected);
                    }

                    let discard = text_button(ui, t, ButtonKind::Secondary, "Discard all", 32.0);
                    if discard.clicked() {
                        action = Some(SuggestionCardAction::DiscardAll);
                    }
                });
            }
        });

    // Report hover change.
    if hover_this_frame != state.last_hover {
        state.last_hover = hover_this_frame;
        if action.is_none() {
            action = Some(SuggestionCardAction::HoverOp(hover_this_frame));
        }
    }

    action
}

/// One op row: checkbox + summary, and — only when `show_badge` is set — a
/// right-justified provenance/status chip. The chip uses the existing
/// [`badge`] primitive so it picks up the same border / fill / typography as
/// elsewhere. `show_badge` is false when every row shares the same label, so
/// the card doesn't repeat the header status on every line.
fn render_op_row(
    ui: &mut Ui,
    t: &Tokens,
    _index: usize,
    op: &SuggestionOpRow<'_>,
    selected: &mut bool,
    interactive: bool,
    show_badge: bool,
) -> Response {
    // Reserve a horizontal row, allocate the whole strip as a hoverable
    // sense rect so we can report hover even when the user moves between
    // the checkbox and the label.
    let row_height = 28.0;
    let (rect, response) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), row_height), Sense::hover());

    ui.scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| {
        ui.horizontal(|ui| {
            ui.add_space(2.0);
            // Per-row checkbox (egui's native — cheap; the bespoke
            // tokito_ui::checkbox is heavier-weight than needed here).
            let cb = ui.add_enabled(interactive, egui::Checkbox::new(selected, ""));
            ui.add_space(t.space_2);
            ui.label(RichText::new(op.summary).color(t.text));
            if show_badge && !op.provenance_label.is_empty() {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    badge(ui, t, op.provenance_label);
                });
            }
            let _ = cb;
        });
    });

    response
}

fn suggestion_status_badge(ui: &mut Ui, t: &Tokens, status: &SuggestionCardStatus) {
    let label = match status {
        SuggestionCardStatus::Pending => "Pending review",
        SuggestionCardStatus::AppliedAll => "Applied",
        SuggestionCardStatus::AppliedPartial { .. } => "Applied partial",
        SuggestionCardStatus::Discarded => "Discarded",
        SuggestionCardStatus::StaleRejected => "Stale — schematic changed",
        SuggestionCardStatus::ApplyBlocked => "Apply blocked",
    };
    let text = match status {
        SuggestionCardStatus::AppliedPartial { applied, total } => {
            format!("Applied {applied}/{total}")
        }
        _ => label.to_string(),
    };
    badge(ui, t, &text);
}

#[cfg(test)]
mod blocked_suggestion_tests {
    use super::*;
    use egui_kittest::kittest::Queryable;

    #[test]
    fn blocked_application_is_read_only_without_claiming_document_drift() {
        let mut harness = egui_kittest::Harness::builder().build_ui_state(
            |ui, state: &mut SuggestionCardState| {
                let action = suggestion_card(
                    ui,
                    &Tokens::dark(),
                    "Proposed schematic edit",
                    SuggestionCardStatus::ApplyBlocked,
                    &[SuggestionOpRow {
                        summary: "Connect verified pins",
                        provenance_label: "",
                    }],
                    state,
                );
                assert!(!matches!(
                    action,
                    Some(SuggestionCardAction::ApplySelected)
                        | Some(SuggestionCardAction::DiscardAll)
                ));
            },
            SuggestionCardState::all_selected(1),
        );
        harness.run();
        harness.get_by_label("Connect verified pins");
        assert!(harness.query_by_label("Apply selected").is_none());
        assert!(harness.query_by_label("Discard all").is_none());
        assert!(harness
            .query_by_label("Stale — schematic changed")
            .is_none());
        // Badges are painter primitives, not AccessKit labels. Verify the
        // actual emitted text rather than querying an absent semantic node.
        let ctx = egui::Context::default();
        let output = ctx.run_ui(Default::default(), |ui| {
            suggestion_status_badge(ui, &Tokens::dark(), &SuggestionCardStatus::ApplyBlocked);
        });
        assert!(output.shapes.iter().any(|shape| matches!(&shape.shape, egui::epaint::Shape::Text(text) if text.galley.text() == "Apply blocked")));
    }
}

/// The width [`banner_actions`] takes, from the buttons' own sizing.
fn banner_actions_width(ui: &Ui, t: &Tokens, actions: BannerActions<'_>) -> f32 {
    let spacing = ui.spacing().item_spacing.x;
    let mut widths = Vec::new();
    if actions.dismissible {
        widths.push(24.0);
    }
    if let Some((_, label)) = actions.primary {
        let galley = button_galley(ui, ButtonKind::Primary, None, label);
        widths.push(icon_text_button_width(t, None, &galley, BANNER_BUTTON_H));
    }
    if let Some(label) = actions.secondary {
        let galley = button_galley(ui, ButtonKind::Secondary, None, label);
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
                let dismiss = icon_button(ui, t, icons::ph::X, 24.0, t.text_2);
                dismiss.widget_info(|| {
                    egui::WidgetInfo::labeled(egui::WidgetType::Button, true, "Dismiss")
                });
                out.dismissed = dismiss.on_hover_text("Dismiss").clicked();
            }
            1 => {
                if let Some((icon, label)) = actions.primary {
                    out.primary =
                        icon_text_button(ui, t, ButtonKind::Primary, icon, label, BANNER_BUTTON_H)
                            .clicked();
                }
            }
            _ => {
                if let Some(label) = actions.secondary {
                    out.secondary =
                        text_button(ui, t, ButtonKind::Secondary, label, BANNER_BUTTON_H).clicked();
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod action_banner_tests {
    use super::*;
    use egui_kittest::{kittest::Queryable, Harness};

    struct State {
        out: BannerResponse,
        banner: Rect,
        fonts: bool,
    }

    fn harness(width: f32, actions: BannerActions<'static>) -> Harness<'static, State> {
        Harness::builder()
            .with_size(vec2(width, 240.0))
            .build_ui_state(
                move |ui, state: &mut State| {
                    if !state.fonts {
                        // The fonts take effect next frame; draw nothing first.
                        state.fonts = true;
                        let mut fonts = egui::FontDefinitions::default();
                        crate::theme::add_phosphor(&mut fonts);
                        ui.ctx().set_fonts(fonts);
                        return;
                    }
                    let top = ui.cursor().top();
                    let out = action_banner_with(
                        ui,
                        &Tokens::dark(),
                        BannerKind::Warning,
                        icons::ph::WARNING,
                        "You've been signed out",
                        "Your work is saved on this computer. Sign in to keep saving to Tokito Cloud.",
                        actions,
                    );
                    state.banner = Rect::from_x_y_ranges(
                        ui.min_rect().x_range(),
                        top..=ui.min_rect().bottom(),
                    );
                    state.out.primary |= out.primary;
                    state.out.secondary |= out.secondary;
                    state.out.dismissed |= out.dismissed;
                },
                State {
                    out: BannerResponse::default(),
                    banner: Rect::NOTHING,
                    fonts: false,
                },
            )
    }

    const ALL: BannerActions<'static> = BannerActions {
        primary: Some((icons::ph::SIGN_IN, "Sign in")),
        secondary: Some("Later"),
        dismissible: true,
    };

    /// A narrow window wraps the body; every control stays inside the banner.
    #[test]
    fn a_narrow_banner_keeps_its_controls_inside() {
        let mut h = harness(380.0, ALL);
        h.run();
        let banner = h.state().banner;
        for label in ["Sign in", "Later", "Dismiss"] {
            let rect = h.get_by_label(label).rect();
            assert!(
                banner.contains_rect(rect),
                "{label} at {rect:?} is outside the banner {banner:?}"
            );
        }
        let body = h.get_by_label_contains("Sign in to keep saving").rect();
        let sign_in = h.get_by_label("Sign in").rect();
        assert!(
            body.right() <= sign_in.left(),
            "the body runs under the buttons"
        );
        assert!(body.height() > 20.0, "the body did not wrap: {body:?}");
    }

    #[test]
    fn each_control_reports_its_click() {
        for (label, check) in [
            (
                "Sign in",
                (|o: &BannerResponse| o.primary) as fn(&BannerResponse) -> bool,
            ),
            ("Later", |o| o.secondary),
            ("Dismiss", |o| o.dismissed),
        ] {
            let mut h = harness(900.0, ALL);
            h.run();
            h.get_by_label(label).click();
            h.run();
            assert!(check(&h.state().out), "{label} click not reported");
            let others = [
                h.state().out.primary,
                h.state().out.secondary,
                h.state().out.dismissed,
            ];
            assert_eq!(
                others.iter().filter(|c| **c).count(),
                1,
                "{label}: {:?}",
                h.state().out
            );
        }
    }

    /// Given a tall area, the banner is as tall as its text, and its
    /// actions sit on the text's row, centred.
    #[test]
    fn a_banner_is_as_tall_as_its_text() {
        let mut h = harness(900.0, ALL);
        h.run();
        let banner = h.state().banner;
        assert!(banner.height() < 80.0, "the banner grew to {banner:?}");
        let title = h.get_by_label("You've been signed out").rect();
        let body = h.get_by_label_contains("Sign in to keep saving").rect();
        let text_mid = (title.top() + body.bottom()) / 2.0;
        let sign_in = h.get_by_label("Sign in").rect();
        assert!(
            (sign_in.center().y - text_mid).abs() < 3.0,
            "Sign in at {sign_in:?}, text centred at {text_mid}"
        );
    }

    #[test]
    fn without_the_flag_there_is_no_dismiss() {
        let mut h = harness(900.0, BannerActions::default());
        h.run();
        assert!(h.query_by_label("Dismiss").is_none());
    }
}

// ---------------------------------------------------------------------------
// data display: status badge, skeleton, spinner, number input, result row,
// action banner, empty panel
// ---------------------------------------------------------------------------

/// The accent colour a [`BannerKind`] maps to — shared by the tone-aware
/// data-display primitives below.
fn kind_accent(t: &Tokens, kind: BannerKind) -> Color32 {
    match kind {
        BannerKind::Success => t.success,
        BannerKind::Danger => t.danger,
        BannerKind::Warning => t.warning,
        BannerKind::Info => t.text_2,
        BannerKind::Accent => t.accent,
    }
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
    let icon_w = if glyph.is_some() { 11.0 + 4.0 } else { 0.0 };
    let pad = vec2(8.0, 3.0);
    let size = vec2(
        galley.size().x + icon_w + pad.x * 2.0,
        galley.size().y.max(11.0) + pad.y * 2.0,
    );
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
    let fill = if kind == BannerKind::Info {
        t.card
    } else {
        accent.gamma_multiply(if t.dark { 0.18 } else { 0.12 })
    };
    ui.painter().rect_filled(rect, rect.height() * 0.5, fill);
    if kind == BannerKind::Info {
        ui.painter().rect_stroke(
            rect.shrink(0.5),
            rect.height() * 0.5,
            Stroke::new(1.0, t.border),
            egui::StrokeKind::Outside,
        );
    }
    let mut x = rect.left() + pad.x;
    if let Some(glyph) = glyph {
        ui.painter().text(
            pos2(x, rect.center().y),
            egui::Align2::LEFT_CENTER,
            glyph,
            icons::font(11.0),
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
    let time = ui.input(|i| i.time) as f32;
    let pulse = 0.5 + 0.5 * (time * 3.2).sin();
    let base = if t.dark { t.card_hover } else { t.border_soft };
    let fill = lerp_color(base, t.border_strong, pulse * 0.45);
    ui.painter().rect_filled(rect, t.rounding_xs(), fill);
    ui.ctx().request_repaint_after(Duration::from_millis(33));
    response
}

/// An accent-tinted indeterminate spinner, `size` px square.
pub fn spinner(ui: &mut Ui, t: &Tokens, size: f32) -> Response {
    ui.add(egui::Spinner::new().size(size).color(t.accent))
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
    let time = ui.input(|i| i.time) as f32;
    let start = time * std::f32::consts::TAU * 1.1;
    let n = 12;
    let pts: Vec<egui::Pos2> = (0..=n)
        .map(|i| {
            let a = start + (i as f32 / n as f32) * std::f32::consts::FRAC_PI_2;
            center + vec2(a.cos(), a.sin()) * r
        })
        .collect();
    ui.painter()
        .add(egui::Shape::line(pts, Stroke::new(stroke_w, ink)));
    ui.ctx().request_repaint_after(Duration::from_millis(33));
}

/// Result of a [`number_input`] frame.
pub struct NumberInputResponse {
    /// The inner text edit's response (focus, hover — attach tooltips here).
    pub response: Response,
    /// `Some(new)` on the frame the user commits a changed value (Enter or
    /// focus loss). `None` while editing, on Escape (which reverts), and
    /// when the committed value equals the current one.
    pub committed: Option<u64>,
}

/// Look of a [`number_input`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NumberInputStyle {
    /// Reads as plain text until hovered / focused — an editable table cell
    /// (a BOM line quantity). 28 px tall.
    Inline,
    /// An always-bordered form field — a toolbar setting ("Boards").
    /// 34 px tall, the height of [`search_field`] / [`text_input`] and a
    /// toolbar's 34 px buttons, so it lines up in a [`toolbar`] row.
    Field,
}

/// How long a [`number_input`] waits after the last keystroke before
/// auto-committing, even while still focused — see the debounce note on
/// [`number_input`] itself.
const NUMBER_INPUT_DEBOUNCE: std::time::Duration = std::time::Duration::from_millis(600);

/// A compact, right-aligned integer field — inline table editing (a BOM
/// quantity) or a small toolbar setting, per [`NumberInputStyle`].
///
/// It edits a private text buffer while focused and only reports a value
/// when the user **commits** — Enter, clicking away, or (new) a short pause
/// with no further keystrokes — so a caller can persist on commit without
/// per-keystroke writes or a separate Save button. Escape reverts.
/// Non-digits are ignored; the committed value is clamped to `min..=max`.
///
/// The debounced auto-commit exists because blur alone isn't a reliable
/// signal: a host that stops rendering this widget (e.g. switching away
/// from the tab/page it lives on) never produces a `lost_focus` event, so a
/// typed-but-uncommitted value used to simply vanish. After a short pause
/// (`NUMBER_INPUT_DEBOUNCE`, an internal constant) of no new keystrokes it
/// commits anyway, while the widget is still being drawn — it cannot fire
/// once the host stops calling this function, so a switch within the
/// debounce window can still lose a very recent keystroke, but every other
/// case now survives.
///
/// `id_source` must be stable and unique per row (e.g. `("bom_qty",
/// line_id)`) — the edit buffer is keyed off it.
pub fn number_input(
    ui: &mut Ui,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    value: u64,
    min: u64,
    max: u64,
    width: f32,
    style: NumberInputStyle,
) -> NumberInputResponse {
    let id = egui::Id::new(id_source);
    let buf_id = id.with("number_input_buf");
    let last_edit_id = id.with("number_input_last_edit");
    let last_committed_id = id.with("number_input_committed_buf");
    let height = match style {
        NumberInputStyle::Inline => 28.0,
        NumberInputStyle::Field => 34.0,
    };
    let (rect, frame_resp) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    let focused = ui.memory(|m| m.has_focus(id));
    let hv = hover_t(ui, id.with("hover"), frame_resp.hovered() || focused);

    let mut buf: String = if focused {
        ui.data(|d| d.get_temp::<String>(buf_id))
            .unwrap_or_else(|| value.to_string())
    } else {
        value.to_string()
    };

    let (fill, border) = match style {
        NumberInputStyle::Inline => (
            lerp_color(Color32::TRANSPARENT, t.bg_chrome, hv),
            lerp_color(Color32::TRANSPARENT, t.border_strong, hv),
        ),
        NumberInputStyle::Field => (t.card, lerp_color(t.border, t.border_strong, hv)),
    };
    if fill.a() > 0 {
        ui.painter().rect_filled(rect, t.rounding_sm(), fill);
    }
    let border = if focused { t.accent } else { border };
    ui.painter().rect_stroke(
        rect.shrink(0.5),
        t.rounding_sm(),
        Stroke::new(1.0, border),
        egui::StrokeKind::Outside,
    );
    let edit_rect = rect.shrink2(vec2(8.0, 0.0));
    let mut edit_ui = ui.new_child(
        UiBuilder::new()
            .max_rect(edit_rect)
            .layout(Layout::right_to_left(Align::Center)),
    );
    let response = edit_ui.add(
        egui::TextEdit::singleline(&mut buf)
            .id(id)
            .frame(egui::Frame::NONE)
            .horizontal_align(Align::Max)
            .char_limit(9)
            .desired_width(edit_rect.width()),
    );
    buf.retain(|c| c.is_ascii_digit());

    let mut committed = None;
    if response.lost_focus() {
        let escaped = ui.input(|i| i.key_pressed(egui::Key::Escape));
        if !escaped {
            if let Ok(parsed) = buf.parse::<u64>() {
                let parsed = parsed.clamp(min, max);
                if parsed != value {
                    committed = Some(parsed);
                }
            }
        }
        ui.data_mut(|d| {
            d.remove::<String>(buf_id);
            d.remove::<f64>(last_edit_id);
            d.remove::<String>(last_committed_id);
        });
    } else if response.has_focus() {
        let now = ui.input(|i| i.time);
        if response.changed() {
            ui.data_mut(|d| d.insert_temp(last_edit_id, now));
        }
        ui.data_mut(|d| d.insert_temp(buf_id, buf.clone()));

        let last_edit: f64 = ui.data(|d| d.get_temp(last_edit_id)).unwrap_or(now);
        let already_committed: String = ui
            .data(|d| d.get_temp::<String>(last_committed_id))
            .unwrap_or_default();
        let elapsed = (now - last_edit).max(0.0);
        if elapsed >= NUMBER_INPUT_DEBOUNCE.as_secs_f64() && buf != already_committed {
            if let Ok(parsed) = buf.parse::<u64>() {
                let parsed = parsed.clamp(min, max);
                if parsed != value {
                    committed = Some(parsed);
                }
            }
            ui.data_mut(|d| d.insert_temp(last_committed_id, buf));
        } else {
            // A focused `TextEdit` already repaints for cursor blink, but
            // don't depend on that happening to land this check — ask
            // explicitly for a repaint right when the debounce window ends.
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_secs_f64(
                    (NUMBER_INPUT_DEBOUNCE.as_secs_f64() - elapsed).max(0.0),
                ));
        }
    }
    NumberInputResponse {
        response,
        committed,
    }
}

// ---------------------------------------------------------------------------
// tier_slider
// ---------------------------------------------------------------------------

/// One stop on a [`tier_slider`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TierStop {
    /// The value this stop sets (a board count, a quantity). A slider's stops
    /// are ascending and distinct, and every value is at least 1 (the track
    /// is log-scaled).
    pub value: u64,
    /// Short tick label under the stop — compact digits ("10", "1k"). Labels
    /// that would overlap a neighbour are skipped at narrow widths; the stop
    /// keeps its tick and still previews on hover.
    pub label: String,
    /// The one line shown under the track while this stop is under a drag
    /// or a hovering pointer ("₹15.10 / unit · ₹377.42 line").
    pub detail: String,
}

/// Result of a [`tier_slider`] frame.
pub struct TierSliderResponse {
    /// The track's response: focusable and named `caption` for
    /// accessibility (and kittest queries). Attach tooltips here.
    pub response: Response,
    /// `Some(i)` on the frame the user commits stop `i` — pointer release
    /// after a drag, a click on the track, or an arrow / Home / End key
    /// while focused. Never on an intermediate drag frame, never after
    /// Escape cancelled the drag, and never for a stop whose value equals
    /// `current` (nothing would change).
    pub committed: Option<usize>,
    /// The stop whose numbers are on show instead of `current`'s: the one
    /// under a press or drag, else the one nearest a hovering pointer.
    /// `None` at rest.
    pub preview: Option<usize>,
}

/// Radius of a [`tier_slider`]'s thumb.
const TIER_THUMB_RADIUS: f32 = 8.0;

/// Where `value` sits on a log-scaled track spanning `lo..=hi`, as a
/// `0.0..=1.0` fraction. Values outside the span clamp to its ends; a
/// single-value span (one stop) puts everything mid-track.
fn tier_fraction(lo: u64, hi: u64, value: u64) -> f32 {
    let (lo, hi) = (lo.max(1) as f64, hi.max(1) as f64);
    if hi <= lo {
        return 0.5;
    }
    let v = (value.max(1) as f64).clamp(lo, hi);
    ((v.ln() - lo.ln()) / (hi.ln() - lo.ln())) as f32
}

/// The stop whose x is nearest `x` (the lower one on an exact tie).
fn nearest_tier(xs: &[f32], x: f32) -> Option<usize> {
    xs.iter()
        .enumerate()
        .min_by(|a, b| (a.1 - x).abs().total_cmp(&(b.1 - x).abs()))
        .map(|(i, _)| i)
}

/// The stop `steps` stops away from `current` (positive = up). From a
/// value between two stops, one step up lands on the stop above it and one
/// step down on the stop below. `None` when the first step already runs
/// off an end.
fn tier_step(values: &[u64], current: u64, steps: i32) -> Option<usize> {
    let mut at = current;
    let mut landed = None;
    for _ in 0..steps.unsigned_abs() {
        let next = if steps > 0 {
            values.iter().position(|&v| v > at)
        } else {
            values.iter().rposition(|&v| v < at)
        };
        match next {
            Some(i) => {
                at = values[i];
                landed = Some(i);
            }
            None => break,
        }
    }
    landed
}

/// Centre x for each tick label, or `None` where it would collide. Labels
/// are placed in `priority` order first, then left to right; each is
/// clamped inside `left..=right` and kept `gap` clear of every label
/// already placed. A zero width means "no label".
fn place_tier_labels(
    xs: &[f32],
    widths: &[f32],
    priority: &[usize],
    left: f32,
    right: f32,
    gap: f32,
) -> Vec<Option<f32>> {
    let mut out = vec![None; xs.len()];
    let mut placed: Vec<(f32, f32)> = Vec::new();
    for i in priority.iter().copied().chain(0..xs.len()) {
        if i >= xs.len() || out[i].is_some() || widths[i] <= 0.0 {
            continue;
        }
        let half = widths[i] / 2.0;
        let cx = xs[i].clamp(left + half, (right - half).max(left + half));
        let (a, b) = (cx - half, cx + half);
        if placed
            .iter()
            .all(|&(pa, pb)| b + gap <= pa || a >= pb + gap)
        {
            placed.push((a, b));
            out[i] = Some(cx);
        }
    }
    out
}

/// A horizontal, log-scaled slider whose only stops are `stops` — pick a
/// tier, not an arbitrary value (a BOM's price breaks over its board
/// count).
///
/// ```text
/// Boards  25
/// ●━━━━●━━━━◉─────────●─────●────●
/// 1    10   25        100   250  500
/// ₹15.10 / unit · ₹377.42 line
/// ```
///
/// A caption with the value on show, the full-width track with a tick and
/// compact label under each stop, then one detail line. At rest the thumb
/// sits at `current`'s log position — between two stops when `current` is
/// not a stop value — and the line reads `current_detail`. Dragging snaps
/// the thumb to the nearest stop and previews that stop's value and
/// [`TierStop::detail`]; hovering previews the nearest stop without moving
/// the thumb. `marked` rings one stop (the tier in use).
///
/// It commits only on release — never per drag frame — or on a click, or
/// on ←/→ (also ↓/↑, Home, End, and accessibility increment / decrement)
/// while focused, which step to the neighbouring stop and commit at once.
/// Escape during a drag cancels it. See [`TierSliderResponse`].
///
/// `stops` must be ascending and distinct; with none, only the caption and
/// `current_detail` are drawn and nothing can be committed. `id_source`
/// must be stable and unique — drag state is keyed off it. The widget is
/// named `caption` with a slider role and its value, so kittest can find it
/// by label.
pub fn tier_slider(
    ui: &mut Ui,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    caption: &str,
    stops: &[TierStop],
    current: u64,
    current_detail: &str,
    marked: Option<usize>,
) -> TierSliderResponse {
    let id = egui::Id::new(id_source);
    let drag_id = id.with("tier_slider_drag");
    let cancel_id = id.with("tier_slider_cancelled");
    let cap_font = egui::FontId::proportional(11.5);
    let value_font = egui::FontId::proportional(13.0);
    let tick_font = egui::FontId::proportional(11.0);
    let detail_font = egui::FontId::proportional(12.0);
    let (tick_row, detail_row) =
        ui.fonts_mut(|f| (f.row_height(&tick_font), f.row_height(&detail_font)));

    let header_h = 18.0;
    let band_h = TIER_THUMB_RADIUS * 2.0 + 4.0;
    let tick_len = 4.0;
    let has_track = !stops.is_empty();
    let (track_h, label_h) = if has_track {
        (band_h, 1.0 + tick_len + 2.0 + tick_row)
    } else {
        (0.0, 0.0)
    };
    let total_h = header_h + t.space_1 + track_h + label_h + t.space_2 + detail_row;
    let width = ui.available_width().max(4.0 * TIER_THUMB_RADIUS);
    let (rect, _) = ui.allocate_exact_size(vec2(width, total_h), Sense::hover());

    let band_top = rect.top() + header_h + t.space_1;
    let band = Rect::from_min_max(
        pos2(rect.left(), band_top),
        pos2(rect.right(), band_top + track_h + label_h),
    );
    let track_y = band_top + band_h / 2.0;
    let track_l = rect.left() + TIER_THUMB_RADIUS + 2.0;
    let track_r = rect.right() - TIER_THUMB_RADIUS - 2.0;
    let (lo, hi) = (
        stops.first().map_or(1, |s| s.value),
        stops.last().map_or(1, |s| s.value),
    );
    let x_of = |v: u64| egui::lerp(track_l..=track_r, tier_fraction(lo, hi, v));
    let xs: Vec<f32> = stops.iter().map(|s| x_of(s.value)).collect();
    let values: Vec<u64> = stops.iter().map(|s| s.value).collect();

    let sense = if has_track {
        Sense::click_and_drag()
    } else {
        Sense::hover()
    };
    let mut response = ui.interact(band, id, sense);
    let mut committed = None;
    let mut preview = None;
    let mut dragging = false;

    if has_track {
        // Pointer: preview while pressed / dragged, commit on release.
        let pointer_x = response.interact_pointer_pos().map(|p| p.x);
        let was_cancelled = ui.data(|d| d.get_temp::<bool>(cancel_id)).unwrap_or(false);
        let held = response.is_pointer_button_down_on() || response.dragged();
        let released = response.clicked() || response.drag_stopped();
        // Escape aborts the drag (egui itself ends it this frame, reporting
        // `drag_stopped`), and the cancel holds until the button comes up.
        let escape = (held || released) && ui.input(|i| i.key_pressed(egui::Key::Escape));
        if escape {
            ui.data_mut(|d| {
                d.insert_temp(cancel_id, true);
                d.remove::<usize>(drag_id);
            });
        }
        let cancelled = was_cancelled || escape;
        if held && !cancelled {
            if let Some(i) = pointer_x.and_then(|x| nearest_tier(&xs, x)) {
                ui.data_mut(|d| d.insert_temp(drag_id, i));
                preview = Some(i);
                dragging = true;
            }
        }
        if released {
            // A fake click (Space / Enter / accesskit) carries no pointer
            // position and commits nothing — keys step instead.
            let real_pointer = pointer_x.is_some() || response.drag_stopped();
            if real_pointer {
                let at = pointer_x
                    .and_then(|x| nearest_tier(&xs, x))
                    .or_else(|| ui.data(|d| d.get_temp::<usize>(drag_id)));
                if !cancelled {
                    committed = at.filter(|&i| values[i] != current);
                }
                response.request_focus();
            }
            ui.data_mut(|d| d.remove::<usize>(drag_id));
            if !escape {
                ui.data_mut(|d| d.remove::<bool>(cancel_id));
            }
            preview = None;
            dragging = false;
        } else if !held && was_cancelled {
            ui.data_mut(|d| d.remove::<bool>(cancel_id));
        }

        // Focus from the press on, so a host that hands Escape / arrows to
        // whatever is focused (a side sheet that closes on Escape) leaves
        // them to the slider mid-drag. While held, Escape keeps focus here —
        // it cancels the drag instead of blurring.
        if held && !response.has_focus() {
            response.request_focus();
        }
        let focused = response.has_focus();
        if focused {
            ui.memory_mut(|m| {
                m.set_focus_lock_filter(
                    id,
                    egui::EventFilter {
                        horizontal_arrows: true,
                        vertical_arrows: true,
                        escape: held,
                        ..Default::default()
                    },
                );
            });
        }

        // Keyboard / accessibility stepping: commit at once.
        let (steps, home, end) = ui.input(|i| {
            use egui::accesskit::Action;
            let mut steps = i.num_accesskit_action_requests(id, Action::Increment) as i32
                - i.num_accesskit_action_requests(id, Action::Decrement) as i32;
            let (mut home, mut end) = (false, false);
            if focused {
                steps += (i.num_presses(egui::Key::ArrowRight) + i.num_presses(egui::Key::ArrowUp))
                    as i32;
                steps -= (i.num_presses(egui::Key::ArrowLeft) + i.num_presses(egui::Key::ArrowDown))
                    as i32;
                home = i.key_pressed(egui::Key::Home);
                end = i.key_pressed(egui::Key::End);
            }
            (steps, home, end)
        });
        if committed.is_none() && !dragging {
            let target = if home {
                Some(0)
            } else if end {
                Some(stops.len() - 1)
            } else if steps != 0 {
                tier_step(&values, current, steps)
            } else {
                None
            };
            committed = target.filter(|&i| values[i] != current);
        }

        // Hover preview — no button held on this or any other widget.
        if !dragging && committed.is_none() && response.hovered() {
            if let Some(p) = ui.input(|i| i.pointer.hover_pos()) {
                preview = nearest_tier(&xs, p.x);
            }
        }
        if dragging {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
        } else if response.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
    }
    if committed.is_some() {
        response.mark_changed();
    }

    // The value on show: a previewed stop, else what was just committed,
    // else `current`.
    let shown = preview.or(committed);
    let shown_value = shown.map_or(current, |i| values[i]);
    response.widget_info(|| egui::WidgetInfo::slider(true, shown_value as f64, caption));
    if has_track {
        ui.ctx().accesskit_node_builder(id, |b| {
            use egui::accesskit::Action;
            b.set_min_numeric_value(lo as f64);
            b.set_max_numeric_value(hi as f64);
            if values.iter().any(|&v| v > current) {
                b.add_action(Action::Increment);
            }
            if values.iter().any(|&v| v < current) {
                b.add_action(Action::Decrement);
            }
        });
    }

    // ---- paint ----------------------------------------------------------
    let painter = ui.painter_at(rect.expand(2.0));
    let previewing = shown.is_some_and(|i| values[i] != current);
    let header_mid = rect.top() + header_h / 2.0;
    let cap = painter.layout_no_wrap(caption.to_owned(), cap_font, t.text_2);
    let cap_w = cap.size().x;
    painter.galley(
        pos2(rect.left(), header_mid - cap.size().y / 2.0),
        cap,
        t.text_2,
    );
    let value_ink = if previewing { t.accent } else { t.text };
    let val = painter.layout_no_wrap(shown_value.to_string(), value_font, value_ink);
    painter.galley(
        pos2(
            rect.left() + cap_w + t.space_2,
            header_mid - val.size().y / 2.0,
        ),
        val,
        value_ink,
    );

    if has_track {
        let hv = hover_t(ui, id, response.hovered() || dragging);
        let thumb_target = match (dragging, preview) {
            (true, Some(i)) => xs[i],
            _ => x_of(current),
        };
        let thumb_x =
            ui.ctx()
                .animate_value_with_time(id.with("tier_slider_thumb"), thumb_target, 0.08);

        // Track, filled up to the thumb.
        let rail = Rect::from_min_max(pos2(track_l, track_y - 2.0), pos2(track_r, track_y + 2.0));
        painter.rect_filled(rail, egui::CornerRadius::same(2), t.border);
        let filled = Rect::from_min_max(rail.min, pos2(thumb_x.max(track_l), rail.max.y));
        painter.rect_filled(filled, egui::CornerRadius::same(2), t.accent);

        // Stops: a dot on the track and a tick under it; the marked one
        // gets a ring and an accent tick.
        let tick_top = band_top + band_h + 1.0;
        for (i, &x) in xs.iter().enumerate() {
            let is_marked = Some(i) == marked;
            let dot = if x <= thumb_x + 0.5 {
                lerp_color(t.accent, t.accent_ink, 0.35)
            } else {
                t.border_strong
            };
            painter.circle_filled(pos2(x, track_y), 3.0, dot);
            let tick_ink = if is_marked { t.accent } else { t.border_strong };
            painter.line_segment(
                [pos2(x, tick_top), pos2(x, tick_top + tick_len)],
                Stroke::new(1.0, tick_ink),
            );
            if is_marked {
                painter.circle_stroke(pos2(x, track_y), 5.5, Stroke::new(1.5, t.accent));
            }
        }
        // Hover preview: a soft ghost thumb on the stop.
        if let (false, Some(i)) = (dragging, preview) {
            painter.circle_filled(pos2(xs[i], track_y), TIER_THUMB_RADIUS, t.accent_soft);
        }

        // Thumb, with a focus ring.
        let thumb = pos2(thumb_x, track_y);
        if response.has_focus() {
            painter.circle_stroke(
                thumb,
                TIER_THUMB_RADIUS + 3.5,
                Stroke::new(2.0, t.accent.gamma_multiply(0.45)),
            );
        }
        let r = TIER_THUMB_RADIUS + hv;
        painter.circle_filled(thumb, r, Color32::from_rgb(0xfa, 0xfb, 0xfc));
        painter.circle_stroke(thumb, r, Stroke::new(2.0, t.accent));

        // Tick labels: the marked stop, the stop on show and both ends win
        // a collision; the rest fill in wherever they fit.
        let on_stop = values.iter().position(|&v| v == current);
        let emphasised = shown.or(on_stop);
        let galleys: Vec<_> = stops
            .iter()
            .enumerate()
            .map(|(i, s)| {
                let ink = if Some(i) == marked {
                    t.accent
                } else if Some(i) == emphasised {
                    t.text
                } else {
                    t.text_3
                };
                let g = painter.layout_no_wrap(s.label.clone(), tick_font.clone(), ink);
                (g, ink)
            })
            .collect();
        let widths: Vec<f32> = galleys
            .iter()
            .zip(stops)
            .map(|((g, _), s)| if s.label.is_empty() { 0.0 } else { g.size().x })
            .collect();
        let mut priority: Vec<usize> = Vec::new();
        priority.extend(marked);
        priority.extend(emphasised);
        priority.extend([0, stops.len() - 1]);
        let centres = place_tier_labels(&xs, &widths, &priority, rect.left(), rect.right(), 6.0);
        let label_top = tick_top + tick_len + 2.0;
        for ((galley, ink), cx) in galleys.into_iter().zip(centres) {
            if let Some(cx) = cx {
                let w = galley.size().x;
                painter.galley(pos2(cx - w / 2.0, label_top), galley, ink);
            }
        }
    }

    // Detail line: the stop on show, else the current value's own numbers.
    let detail = match shown {
        Some(i) if previewing => stops[i].detail.as_str(),
        _ => current_detail,
    };
    if !detail.is_empty() {
        let ink = if previewing { t.text } else { t.text_2 };
        let line = elided(ui, detail, detail_font, ink, rect.width());
        painter.galley(pos2(rect.left(), rect.bottom() - detail_row), line, ink);
    }

    TierSliderResponse {
        response,
        committed,
        preview,
    }
}

/// Lay `text` out on one line, eliding with `…` past `max_width`.
pub(crate) fn elided(
    ui: &Ui,
    text: &str,
    font: egui::FontId,
    color: Color32,
    max_width: f32,
) -> std::sync::Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::single_section(
        text.to_owned(),
        egui::text::TextFormat {
            font_id: font,
            color,
            ..Default::default()
        },
    );
    job.wrap = egui::text::TextWrapping {
        max_width: max_width.max(0.0),
        max_rows: 1,
        break_anywhere: true,
        overflow_character: Some('…'),
    };
    ui.fonts_mut(|f| f.layout_job(job))
}

/// Height of every [`result_row`] (and [`result_row_skeleton`]).
pub const RESULT_ROW_HEIGHT: f32 = 56.0;

/// What one [`result_row`] shows. Build with [`ResultRow::new`] and the
/// chained setters; everything but the title is optional.
///
/// ```text
/// TITLE  aside  [badge] [badge]                    meta
/// subtitle                                       [chip]
/// ```
#[derive(Clone, Default)]
pub struct ResultRow<'a> {
    title: &'a str,
    mono: bool,
    aside: &'a str,
    badges: Vec<(&'a str, PillStyle)>,
    subtitle: &'a str,
    meta: &'a str,
    chip: &'a str,
    selected: bool,
}

impl<'a> ResultRow<'a> {
    /// A row headed by `title` (13.5 px, primary ink).
    pub fn new(title: &'a str) -> Self {
        Self {
            title,
            ..Default::default()
        }
    }

    /// Render the title in the monospace family (a part number).
    pub fn mono(mut self) -> Self {
        self.mono = true;
        self
    }

    /// Muted text right after the title on the first line (a manufacturer).
    /// Elides before the title does.
    pub fn aside(mut self, text: &'a str) -> Self {
        self.aside = text;
        self
    }

    /// A pill after the title (and aside) on the first line — "Exact",
    /// "Obsolete". Pills are never elided; the text gives way.
    pub fn badge(mut self, text: &'a str, style: PillStyle) -> Self {
        self.badges.push((text, style));
        self
    }

    /// The muted second line (a description).
    pub fn subtitle(mut self, text: &'a str) -> Self {
        self.subtitle = text;
        self
    }

    /// Right-aligned text on the first line ("₹787.33 · 7,606 in stock").
    pub fn meta(mut self, text: &'a str) -> Self {
        self.meta = text;
        self
    }

    /// A neutral pill right-aligned on the second line (a package, "0603").
    pub fn chip(mut self, text: &'a str) -> Self {
        self.chip = text;
        self
    }

    /// Paint the row with the accent wash (the picked / in-progress row).
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }
}

/// A full-width, two-line, hover-highlighted clickable row for search
/// results and pickers — see [`ResultRow`] for what it can show. Every text
/// run elides with `…` rather than wrapping, so rows keep a fixed
/// [`RESULT_ROW_HEIGHT`] rhythm; pills never elide.
///
/// `id_source` must be stable per row (results reorder between queries).
pub fn result_row(
    ui: &mut Ui,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    row: &ResultRow<'_>,
) -> Response {
    let width = ui.available_width();
    let rect = ui.allocate_space(vec2(width, RESULT_ROW_HEIGHT)).1;
    let response = ui.interact(rect, egui::Id::new(id_source), Sense::click());
    let hv = hover_t(ui, response.id, response.hovered());
    let bg = if row.selected {
        t.accent_soft
    } else {
        t.card_hover.gamma_multiply(hv)
    };
    if bg.a() > 0 {
        ui.painter().rect_filled(rect, t.rounding_sm(), bg);
    }
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let pad = 12.0;
    let gap = 8.0;
    let small = TextStyle::Small.resolve(ui.style());

    // Right column: meta over chip.
    let meta_g = (!row.meta.is_empty()).then(|| {
        elided(
            ui,
            row.meta,
            egui::FontId::proportional(12.5),
            t.text_2,
            width * 0.4,
        )
    });
    let chip = (!row.chip.is_empty()).then(|| {
        (
            pill_galley(ui, row.chip),
            PillColors::of(t, PillStyle::Tone(BannerKind::Info)),
        )
    });
    let right_w = meta_g
        .as_ref()
        .map_or(0.0, |g| g.size().x)
        .max(chip.as_ref().map_or(0.0, |(g, _)| pill_size(g).x));
    let text_w = (width - pad * 2.0 - if right_w > 0.0 { right_w + 16.0 } else { 0.0 }).max(0.0);

    // First line: title, aside, then the pills.
    let pills: Vec<_> = row
        .badges
        .iter()
        .map(|(text, style)| (pill_galley(ui, text), PillColors::of(t, *style)))
        .collect();
    let pills_w: f32 = pills.iter().map(|(g, _)| pill_size(g).x + gap).sum();
    let title_font = if row.mono {
        egui::FontId::monospace(13.5)
    } else {
        egui::FontId::proportional(13.5)
    };
    let title_g = elided(
        ui,
        row.title,
        title_font,
        t.text,
        (text_w - pills_w).max(0.0),
    );
    let aside_room = text_w - pills_w - title_g.size().x - gap;
    let aside_g = (!row.aside.is_empty() && aside_room >= 24.0).then(|| {
        elided(
            ui,
            row.aside,
            egui::FontId::proportional(12.5),
            t.text_2,
            aside_room,
        )
    });
    let sub_g = elided(ui, row.subtitle, small, t.text_3, text_w);

    let pill_h = pills
        .iter()
        .map(|(g, _)| pill_size(g).y)
        .chain(chip.as_ref().map(|(g, _)| pill_size(g).y))
        .fold(0.0_f32, f32::max);
    let line1_h = title_g.size().y.max(pill_h);
    let line2_h = if row.subtitle.is_empty() && chip.is_none() {
        0.0
    } else {
        sub_g
            .size()
            .y
            .max(chip.as_ref().map_or(0.0, |(g, _)| pill_size(g).y))
    };
    let line_gap = if line2_h > 0.0 { 4.0 } else { 0.0 };
    let top = rect.center().y - (line1_h + line_gap + line2_h) / 2.0;
    let y1 = top + line1_h / 2.0;
    let y2 = top + line1_h + line_gap + line2_h / 2.0;

    let painter = ui.painter();
    let mut x = rect.left() + pad;
    let title_size = title_g.size();
    painter.galley(pos2(x, y1 - title_size.y / 2.0), title_g, t.text);
    x += title_size.x + gap;
    if let Some(g) = aside_g {
        let s = g.size();
        painter.galley(pos2(x, y1 - s.y / 2.0), g, t.text_2);
        x += s.x + gap;
    }
    for (g, colors) in pills {
        let s = pill_size(&g);
        paint_pill(
            ui,
            Rect::from_min_size(pos2(x, y1 - s.y / 2.0), s),
            g,
            colors,
        );
        x += s.x + gap;
    }
    if line2_h > 0.0 {
        let s = sub_g.size();
        ui.painter()
            .galley(pos2(rect.left() + pad, y2 - s.y / 2.0), sub_g, t.text_3);
    }
    let right = rect.right() - pad;
    if let Some(g) = meta_g {
        let s = g.size();
        ui.painter()
            .galley(pos2(right - s.x, y1 - s.y / 2.0), g, t.text_2);
    }
    if let Some((g, colors)) = chip {
        let s = pill_size(&g);
        paint_pill(
            ui,
            Rect::from_min_size(pos2(right - s.x, y2 - s.y / 2.0), s),
            g,
            colors,
        );
    }
    response
}

/// A [`result_row`]-sized loading placeholder: pulsing bars where the title,
/// subtitle and meta will be. Show a few while a search is in flight.
pub fn result_row_skeleton(ui: &mut Ui, t: &Tokens, index: usize) -> Response {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(vec2(width, RESULT_ROW_HEIGHT), Sense::hover());
    let time = ui.input(|i| i.time) as f32;
    // Stagger rows so the list shimmers rather than blinking in unison.
    let pulse = 0.5 + 0.5 * (time * 3.2 - index as f32 * 0.6).sin();
    let base = if t.dark { t.card_hover } else { t.border_soft };
    let fill = lerp_color(base, t.border_strong, pulse * 0.45);
    let pad = 12.0;
    // Vary the bar lengths a little per row.
    let vary = [1.0, 0.8, 0.9, 0.7][index % 4];
    let bars = [
        Rect::from_min_size(
            pos2(rect.left() + pad, rect.center().y - 14.0),
            vec2(150.0 * vary, 12.0),
        ),
        Rect::from_min_size(
            pos2(rect.left() + pad, rect.center().y + 4.0),
            vec2((width * 0.5 * vary).min(320.0), 10.0),
        ),
        Rect::from_min_size(
            pos2(rect.right() - pad - 110.0, rect.center().y - 14.0),
            vec2(110.0, 12.0),
        ),
    ];
    for bar in bars {
        ui.painter().rect_filled(bar, t.rounding_xs(), fill);
    }
    ui.ctx().request_repaint_after(Duration::from_millis(33));
    response
}

/// A full-width, tone-tinted callout with an optional trailing action
/// button: leading icon, bold `title`, a muted `body`, and — when
/// `action` is `Some((icon, label))` — a primary [`icon_text_button`] on the
/// right. For one concise page-level state ("Sign in to see live prices")
/// that has a single fix; per-item states belong next to their item.
///
/// Returns `true` on the frame the action is clicked. [`action_banner_with`]
/// adds a secondary action and a dismiss button.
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
pub struct BannerActions<'a> {
    /// A primary [`icon_text_button`]: `(glyph, label)`.
    pub primary: Option<(&'a str, &'a str)>,
    /// A quieter [`text_button`] left of the primary one.
    pub secondary: Option<&'a str>,
    /// A trailing ✕ that dismisses the banner. The caller remembers the
    /// dismissal and stops drawing it.
    pub dismissible: bool,
}

/// What was clicked on an [`action_banner_with`] this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BannerResponse {
    pub primary: bool,
    pub secondary: bool,
    pub dismissed: bool,
}

/// Height of an [`action_banner_with`]'s buttons.
const BANNER_BUTTON_H: f32 = 32.0;

/// [`action_banner`] with up to two actions and an optional dismiss ✕: a
/// page-level callout for a state that has a fix ("Sign in") and that the
/// person may put away once read.
///
/// The text wraps in what the actions leave (from the buttons' own sizing),
/// so a narrow window wraps the body instead of pushing the buttons
/// out of the banner, and the actions centre on the row the text made. The
/// banner is as tall as its text, whatever room it is given.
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
    let accent = kind_accent(t, kind);
    let mut out = BannerResponse::default();
    egui::Frame::new()
        .fill(accent.gamma_multiply(if t.dark { 0.10 } else { 0.07 }))
        .stroke(Stroke::new(1.0, accent.gamma_multiply(0.45)))
        .corner_radius(t.rounding_md())
        .inner_margin(egui::Margin::symmetric(14, 10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            // How wide the actions are, so the text wraps before them.
            let actions_w = banner_actions_width(ui, t, actions);
            let has_actions = actions.primary.is_some() || actions.secondary.is_some();
            let gap = if has_actions || actions.dismissible {
                t.space_3
            } else {
                0.0
            };
            const ICON: f32 = 18.0;
            const ICON_GAP: f32 = 4.0;
            let spacing = ui.spacing().item_spacing.x;
            let text_w = (ui.available_width() - ICON - ICON_GAP - spacing * 2.0 - actions_w - gap)
                .max(80.0);
            // The row is as tall as the wrapped text or the buttons, and
            // everything centres in it.
            let title_job = RichText::new(title).strong().color(t.text);
            let body_job = RichText::new(body).size(12.0).color(t.text_2);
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
                    2.0 + wrapped(body_job.clone())
                };
            let row_h = text_h.max(BANNER_BUTTON_H);
            ui.allocate_ui_with_layout(
                vec2(ui.available_width(), row_h),
                Layout::left_to_right(Align::Center),
                |ui| {
                    ui.label(icons::icon(glyph, ICON, accent));
                    ui.add_space(ICON_GAP);
                    ui.allocate_ui_with_layout(
                        vec2(text_w, text_h),
                        Layout::top_down(Align::Min),
                        |ui| {
                            ui.set_max_width(text_w);
                            ui.spacing_mut().item_spacing.y = 2.0;
                            ui.add(egui::Label::new(title_job).wrap_mode(egui::TextWrapMode::Wrap));
                            if !body.is_empty() {
                                ui.add(
                                    egui::Label::new(body_job).wrap_mode(egui::TextWrapMode::Wrap),
                                );
                            }
                        },
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        out = banner_actions(ui, t, actions);
                    });
                },
            );
        });
    out
}

/// A designed empty state that fills `ui`'s available rect: a round icon
/// badge, a display-weight `heading`, one muted `body` line, and a centred
/// row of caller-supplied actions (`add_actions` — typically one primary
/// and one secondary [`text_button`] / [`icon_text_button`]).
///
/// Unlike [`gate_overlay`] this has no scrim — it is the content of an empty
/// page, not a lock over live content. `id_source` keys the one-frame
/// width measurement used to centre the action row.
pub fn empty_panel(
    ui: &mut Ui,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    glyph: &str,
    heading: &str,
    body: &str,
    add_actions: impl FnOnce(&mut Ui),
) {
    let avail = ui.available_size();
    let width_id = egui::Id::new(id_source).with("empty_panel_actions_w");
    ui.allocate_ui_with_layout(avail, Layout::top_down(Align::Center), |ui| {
        ui.add_space((avail.y * 0.22).max(t.space_5));
        icon_avatar(ui, t, glyph, 64.0);
        ui.add_space(t.space_4);
        ui.label(
            RichText::new(heading)
                .text_style(TextStyle::Heading)
                .strong()
                .color(t.text),
        );
        ui.add_space(t.space_2);
        ui.add(
            egui::Label::new(RichText::new(body).size(14.0).color(t.text_2))
                .wrap_mode(egui::TextWrapMode::Wrap),
        );
        ui.add_space(t.space_5);
        // Centre an unknown-width row: measure it one frame, offset the
        // next. Settles on the second frame; repaint once if it moved.
        let prev_w: f32 = ui.data(|d| d.get_temp(width_id)).unwrap_or(0.0);
        let row = ui.horizontal(|ui| {
            ui.add_space(((ui.available_width() - prev_w) * 0.5).max(0.0));
            let start = ui.cursor().left();
            ui.spacing_mut().item_spacing.x = t.space_2;
            add_actions(ui);
            ui.min_rect().right() - start
        });
        let w = row.inner;
        if (w - prev_w).abs() > 0.5 {
            ui.data_mut(|d| d.insert_temp(width_id, w));
            ui.ctx().request_repaint();
        }
    });
}

#[cfg(test)]
mod data_table_tests {
    use super::*;

    #[test]
    fn flex_columns_take_the_remainder_but_never_drop_below_their_minimum() {
        let cols = [
            DataColumn::new("a", ColumnWidth::Fixed(100.0)),
            DataColumn::new("b", ColumnWidth::Flex(50.0)),
            DataColumn::new("c", ColumnWidth::Flex(150.0)),
        ];
        let w = column_widths(&cols, &[], 500.0);
        assert_eq!(w, vec![100.0, 100.0, 300.0]);
        // Narrower than the fixed + minimums: minimums hold (content clips).
        let w = column_widths(&cols, &[], 200.0);
        assert_eq!(w, vec![100.0, 50.0, 150.0]);
    }

    #[test]
    fn toolbar_controls_share_one_centre_line_and_the_left_field_shrinks() {
        let ctx = egui::Context::default();
        let t = Tokens::dark();
        let mut fonts = egui::FontDefinitions::default();
        crate::theme::add_phosphor(&mut fonts);
        ctx.set_fonts(fonts);
        let _ = ctx.run_ui(egui::RawInput::default(), |_| {});
        let mut widths = Vec::new();
        for width in [900.0_f32, 520.0] {
            let (mut chip, mut field, mut field_w) = (Rect::NOTHING, Rect::NOTHING, 0.0);
            let (mut add, mut more, mut boards) = (Rect::NOTHING, Rect::NOTHING, Rect::NOTHING);
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(width, 200.0))),
                ..Default::default()
            };
            let _ = ctx.run_ui(input, |ui| {
                let mut q = String::new();
                toolbar(
                    ui,
                    &t,
                    34.0,
                    |ui| {
                        chip = filter_chip(ui, &t, "All", Some(7), true, None, 34.0).rect;
                        field_w = ui.available_width().min(280.0);
                        field = search_field(ui, &t, "tb_q", &mut q, "Filter", field_w).rect;
                    },
                    |ui| {
                        add = text_button(ui, &t, ButtonKind::Primary, "Add part", 34.0).rect;
                        more = icon_text_button(ui, &t, ButtonKind::Secondary, "x", "", 34.0).rect;
                        // The inner text edit's rect: centred in the 34 px field.
                        boards =
                            number_input(ui, &t, "tb_n", 1, 1, 9, 64.0, NumberInputStyle::Field)
                                .response
                                .rect;
                    },
                );
            });
            let cy = chip.center().y;
            for r in [chip, field, add, more, boards] {
                assert!((r.center().y - cy).abs() < 0.5, "{r:?} off the centre line");
            }
            // (`search_field` / `number_input` report their inner text
            // edit, centred in a 34 px frame; the rest are the control.)
            for r in [chip, add, more] {
                assert!((r.height() - 34.0).abs() < 0.5, "{r:?} not 34 tall");
            }
            // The "⋯" is a square button.
            assert!((more.width() - 34.0).abs() < 0.5);
            // The field (chip, gap, then `field_w` wide) never runs under
            // the right-hand group, and is what gives way when narrow.
            let right_start = [add, more, boards]
                .iter()
                .map(|r| r.left())
                .fold(f32::MAX, f32::min);
            let field_right = chip.right() + t.space_2 + field_w;
            assert!(
                field_right <= right_start - t.space_4 + 0.5,
                "field ends at {field_right}, right group starts at {right_start}"
            );
            widths.push(field_w);
        }
        assert_eq!(widths[0], 280.0);
        assert!(widths[1] < 280.0, "the field shrinks first: {widths:?}");
    }

    #[test]
    fn a_column_is_never_narrower_than_its_header_needs() {
        let cols = [
            DataColumn::new("a", ColumnWidth::Fixed(60.0)),
            DataColumn::new("b", ColumnWidth::Flex(50.0)),
            DataColumn::new("c", ColumnWidth::Fixed(100.0)),
        ];
        // A 60 px fixed column whose caption needs 72 grows to 72; the flex
        // column's minimum rises to its caption too and it absorbs the rest.
        let w = column_widths(&cols, &[72.0, 90.0, 40.0], 400.0);
        assert_eq!(w, vec![72.0, 228.0, 100.0]);
        let w = column_widths(&cols, &[72.0, 90.0, 40.0], 100.0);
        assert_eq!(w, vec![72.0, 90.0, 100.0]);
    }

    #[test]
    fn headers_fit_their_columns_in_a_rendered_table() {
        // "Priced" in a 60 px column with 14 px cell padding used to render
        // as "RICED": the caption was clipped to the 32 px inner rect.
        let ctx = egui::Context::default();
        let t = Tokens::dark();
        let mut checked = false;
        let _ = ctx.run_ui(egui::RawInput::default(), |ui| {
            let cols = [
                DataColumn::new("Distributor", ColumnWidth::Flex(110.0)).unsorted(),
                DataColumn::numeric("Unit @2500", ColumnWidth::Fixed(60.0)).unsorted(),
                DataColumn::numeric("Priced", ColumnWidth::Fixed(60.0)).unsorted(),
            ];
            let need = header_min_widths(ui, &t, &cols, 14.0);
            let widths = column_widths(&cols, &need, 420.0);
            for (col, (w, n)) in cols.iter().zip(widths.iter().zip(&need)) {
                // The caption's own width fits inside the padded cell.
                let g = ui.fonts_mut(|f| f.layout_job(caption_job(col.label, t.text_2)));
                assert!(*w - 28.0 + 0.5 >= g.size().x, "{} clips", col.label);
                assert!(*w >= *n);
            }
            assert!(widths[2] > 60.0, "\"Priced\" needed more than 60 px");
            checked = true;
        });
        assert!(checked);
    }

    #[test]
    fn a_fit_column_widens_to_its_widest_value() {
        let ctx = egui::Context::default();
        let t = Tokens::dark();
        let mut checked = false;
        let _ = ctx.run_ui(egui::RawInput::default(), |ui| {
            let totals = vec!["₹4,840.00".to_string(), "₹9,50,681.25".to_string()];
            let cols = [
                DataColumn::new("Distributor", ColumnWidth::Flex(110.0)).unsorted(),
                DataColumn::numeric("Total", ColumnWidth::Fixed(60.0))
                    .unsorted()
                    .fit_values(&totals),
            ];
            let need = header_min_widths(ui, &t, &cols, 10.0);
            let widths = column_widths(&cols, &need, 420.0);
            let widest = ui
                .painter()
                .layout_no_wrap(
                    totals[1].clone(),
                    egui::FontId::proportional(13.0),
                    Color32::WHITE,
                )
                .size()
                .x;
            assert!(widths[1] - 20.0 + 0.5 >= widest, "{widths:?} < {widest}");
            // The flex column gives way.
            assert!((widths[0] + widths[1] - 420.0).abs() < 0.5);
            checked = true;
        });
        assert!(checked);
    }

    /// Paint `lines` in a `width`-wide left-to-right cell; return what the
    /// cell allocated.
    fn cell_rect(width: f32, lines: impl Fn(&Tokens) -> Vec<CellText<'static>>) -> Rect {
        let ctx = egui::Context::default();
        let t = Tokens::dark();
        let mut out = Rect::NOTHING;
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(width, 200.0))),
            ..Default::default()
        };
        let _ = ctx.run_ui(input, |ui| {
            out = cell_text(ui, &lines(&t)).rect;
        });
        out
    }

    #[test]
    fn a_line_badge_sits_on_its_own_line_and_never_elides_the_others() {
        let sku = |t: &Tokens| CellText::new("497-6063-1-ND", t.text_3).size(11.0).mono();
        // Without a badge: the SKU line's width.
        let plain = cell_rect(400.0, |t| vec![CellText::new("DigiKey", t.text), sku(t)]);
        // With a badge on the first line only: the block widens to the
        // badged line, but no wider than needed — the SKU keeps its width.
        let badged = cell_rect(400.0, |t| {
            vec![
                CellText::new("DigiKey", t.text).badge(t, "Best", PillStyle::Solid),
                sku(t),
            ]
        });
        assert!(badged.width() >= plain.width());
        let ctx = egui::Context::default();
        let _ = ctx.run_ui(egui::RawInput::default(), |ui| {
            let sku_w = ui
                .painter()
                .layout_no_wrap(
                    "497-6063-1-ND".into(),
                    egui::FontId::monospace(11.0),
                    Color32::WHITE,
                )
                .size()
                .x;
            assert!(badged.width() >= sku_w - 0.5, "SKU line was squeezed");
        });
        // The pill is taller than a 13 px line, so the badged line grows
        // the block a little rather than overlapping the SKU below.
        assert!(badged.height() >= plain.height());
    }

    #[test]
    fn result_rows_keep_one_height_with_or_without_extras() {
        let ctx = egui::Context::default();
        let t = Tokens::dark();
        let mut heights = Vec::new();
        let _ = ctx.run_ui(egui::RawInput::default(), |ui| {
            let plain = result_row(ui, &t, "a", &ResultRow::new("LM358"));
            let rich = result_row(
                ui,
                &t,
                "b",
                &ResultRow::new("STM32F103C8T6")
                    .mono()
                    .aside("STMicroelectronics")
                    .badge("Exact", PillStyle::Tone(BannerKind::Accent))
                    .badge("Obsolete", PillStyle::Tone(BannerKind::Warning))
                    .subtitle("ARM Cortex-M3 MCU")
                    .meta("₹787.33 · 7,606 in stock")
                    .chip("LQFP-48"),
            );
            let skeleton = result_row_skeleton(ui, &t, 0);
            heights = vec![
                plain.rect.height(),
                rich.rect.height(),
                skeleton.rect.height(),
            ];
        });
        assert_eq!(heights, vec![RESULT_ROW_HEIGHT; 3]);
    }
}

#[cfg(test)]
mod tier_slider_tests {
    use super::*;
    use egui_kittest::{
        kittest::{NodeT, Queryable},
        Harness,
    };

    fn stops(values: &[u64]) -> Vec<TierStop> {
        values
            .iter()
            .map(|&v| TierStop {
                value: v,
                label: v.to_string(),
                detail: format!("at {v}"),
            })
            .collect()
    }

    #[test]
    fn log_position_maps_stops_to_the_ends_and_spaces_decades_evenly() {
        assert_eq!(tier_fraction(1, 1000, 1), 0.0);
        assert_eq!(tier_fraction(1, 1000, 1000), 1.0);
        assert!((tier_fraction(1, 1000, 10) - 1.0 / 3.0).abs() < 1e-6);
        assert!((tier_fraction(1, 1000, 100) - 2.0 / 3.0).abs() < 1e-6);
        // A value between two stops sits strictly between them.
        let (a, b, c) = (
            tier_fraction(1, 1000, 25),
            tier_fraction(1, 1000, 37),
            tier_fraction(1, 1000, 100),
        );
        assert!(a < b && b < c, "{a} {b} {c}");
        // Outside the span clamps; one stop sits mid-track; 0 reads as 1.
        assert_eq!(tier_fraction(10, 1000, 2), 0.0);
        assert_eq!(tier_fraction(10, 1000, 5000), 1.0);
        assert_eq!(tier_fraction(25, 25, 400), 0.5);
        assert_eq!(tier_fraction(0, 100, 0), 0.0);
    }

    #[test]
    fn a_position_snaps_to_the_nearest_stop() {
        let xs = [0.0, 100.0, 140.0, 300.0];
        assert_eq!(nearest_tier(&xs, -20.0), Some(0));
        assert_eq!(nearest_tier(&xs, 49.0), Some(0));
        assert_eq!(nearest_tier(&xs, 51.0), Some(1));
        assert_eq!(nearest_tier(&xs, 121.0), Some(2));
        assert_eq!(nearest_tier(&xs, 1000.0), Some(3));
        // Exact tie: the lower stop.
        assert_eq!(nearest_tier(&xs, 50.0), Some(0));
        assert_eq!(nearest_tier(&[], 50.0), None);
    }

    #[test]
    fn keyboard_steps_move_between_stops_from_on_and_off_stop_values() {
        let v = [1, 10, 25, 100, 1000];
        assert_eq!(tier_step(&v, 25, 1), Some(3));
        assert_eq!(tier_step(&v, 25, -1), Some(1));
        assert_eq!(tier_step(&v, 25, 2), Some(4));
        // Off a stop (Boards typed as 37): up is 100, down is 25.
        assert_eq!(tier_step(&v, 37, 1), Some(3));
        assert_eq!(tier_step(&v, 37, -1), Some(2));
        // Past the ends: stays put, or stops at the end.
        assert_eq!(tier_step(&v, 1000, 1), None);
        assert_eq!(tier_step(&v, 1, -1), None);
        assert_eq!(tier_step(&v, 100, 5), Some(4));
        // Below / above every stop.
        assert_eq!(tier_step(&[10, 100], 3, 1), Some(0));
        assert_eq!(tier_step(&[10, 100], 3000, -1), Some(1));
    }

    #[test]
    fn tick_labels_never_overlap_and_priority_labels_always_show() {
        // Seven stops crammed into 120 px: 1, 10, 25, 100, 250, 500, 1k.
        let xs = [0.0, 40.0, 56.0, 80.0, 96.0, 108.0, 120.0];
        let widths = [6.0, 12.0, 12.0, 18.0, 18.0, 18.0, 14.0];
        let marked = 2;
        let out = place_tier_labels(&xs, &widths, &[marked, 0, 6], 0.0, 120.0, 6.0);
        assert!(out[marked].is_some() && out[0].is_some() && out[6].is_some());
        assert!(
            out.iter().any(Option::is_none),
            "nothing was skipped: {out:?}"
        );
        let spans: Vec<(f32, f32)> = out
            .iter()
            .zip(widths)
            .filter_map(|(c, w)| c.map(|c| (c - w / 2.0, c + w / 2.0)))
            .collect();
        for (i, a) in spans.iter().enumerate() {
            assert!(a.0 >= 0.0 && a.1 <= 120.0, "{a:?} leaves the track");
            for b in &spans[i + 1..] {
                assert!(a.1 + 6.0 <= b.0 || b.1 + 6.0 <= a.0, "{a:?} overlaps {b:?}");
            }
        }
        // Wide enough: every label shows, centred on its stop.
        let xs = [0.0, 100.0, 200.0];
        let out = place_tier_labels(&xs, &[10.0; 3], &[], 0.0, 200.0, 6.0);
        assert_eq!(out, vec![Some(5.0), Some(100.0), Some(195.0)]);
    }

    struct St {
        stops: Vec<TierStop>,
        current: u64,
        commits: Vec<usize>,
        previews: Vec<Option<usize>>,
        /// Escapes the host took — it closes on an unmodified Escape when
        /// nothing is focused, as the BOM's side sheet does.
        host_escapes: usize,
    }

    fn harness(values: &[u64], current: u64) -> Harness<'static, St> {
        let mut first = true;
        Harness::builder()
            .with_size(vec2(520.0, 160.0))
            .build_ui_state(
                move |ui: &mut Ui, st: &mut St| {
                    let t = Tokens::dark();
                    if first {
                        crate::theme::apply(ui.ctx(), &t);
                        first = false;
                    }
                    if ui.memory(|m| m.focused().is_none())
                        && ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape))
                    {
                        st.host_escapes += 1;
                    }
                    let detail = format!("now {}", st.current);
                    let r = tier_slider(
                        ui,
                        &t,
                        "test_tiers",
                        "Boards",
                        &st.stops,
                        st.current,
                        &detail,
                        st.stops.iter().rposition(|s| s.value <= st.current),
                    );
                    st.previews.push(r.preview);
                    if let Some(i) = r.committed {
                        st.commits.push(i);
                        // As a caller would: the commit becomes `current`.
                        st.current = st.stops[i].value;
                    }
                },
                St {
                    stops: stops(values),
                    current,
                    commits: Vec::new(),
                    previews: Vec::new(),
                    host_escapes: 0,
                },
            )
    }

    /// Screen x of stop `i`, mirroring the slider's own layout: the track
    /// is the widget's width inset by the thumb radius + 2 px each side.
    fn stop_x(h: &Harness<'_, St>, i: usize) -> f32 {
        let rect = h.get_by_label("Boards").rect();
        let st = h.state();
        let (lo, hi) = (st.stops[0].value, st.stops.last().unwrap().value);
        let inset = TIER_THUMB_RADIUS + 2.0;
        egui::lerp(
            (rect.left() + inset)..=(rect.right() - inset),
            tier_fraction(lo, hi, st.stops[i].value),
        )
    }

    /// The slider's accessible numeric value — the value on show.
    fn slider_value(h: &Harness<'_, St>) -> Option<f64> {
        h.get_by_label("Boards").accesskit_node().numeric_value()
    }

    fn track_y(h: &Harness<'_, St>) -> f32 {
        let rect = h.get_by_label("Boards").rect();
        rect.top() + TIER_THUMB_RADIUS + 2.0
    }

    #[test]
    fn a_drag_previews_each_stop_but_commits_once_on_release() {
        let mut h = harness(&[1, 10, 25, 100, 250, 500, 1000], 10);
        h.run_steps(2);
        let y = track_y(&h);
        let start = pos2(stop_x(&h, 1), y);
        h.hover_at(start);
        h.run_steps(1);
        h.drag_at(start);
        h.run_steps(2);
        // Sweep right across several stops, a few frames each.
        for i in 2..=5 {
            let p = pos2(stop_x(&h, i) + 3.0, y);
            h.hover_at(p);
            h.run_steps(3);
            assert_eq!(h.state().commits, Vec::<usize>::new(), "committed mid-drag");
            assert_eq!(
                *h.state().previews.last().unwrap(),
                Some(i),
                "preview at {i}"
            );
        }
        h.drop_at(pos2(stop_x(&h, 5) + 3.0, y));
        h.run_steps(3);
        assert_eq!(h.state().commits, vec![5], "exactly one commit, on release");
        assert_eq!(h.state().current, 500);
        assert_eq!(*h.state().previews.last().unwrap(), None);
    }

    #[test]
    fn a_click_on_a_stop_commits_it_and_the_current_stop_commits_nothing() {
        let mut h = harness(&[1, 10, 25, 100], 10);
        h.run_steps(2);
        let y = track_y(&h);
        let click = |h: &mut Harness<'_, St>, x: f32| {
            h.hover_at(pos2(x, y));
            h.event(egui::Event::PointerButton {
                pos: pos2(x, y),
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            });
            h.event(egui::Event::PointerButton {
                pos: pos2(x, y),
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            });
            h.run_steps(3);
        };
        let x = stop_x(&h, 3) - 4.0;
        click(&mut h, x);
        assert_eq!(h.state().commits, vec![3]);
        let x = stop_x(&h, 3);
        click(&mut h, x);
        assert_eq!(
            h.state().commits,
            vec![3],
            "re-clicking the current stop committed"
        );
    }

    /// Escape mid-drag cancels it: no commit on release. The slider holds
    /// focus from the press, so a host that closes on Escape when nothing
    /// is focused (the BOM inspector) leaves that Escape alone — egui ends
    /// the drag itself on Escape, and a slider that never saw the key used
    /// to commit on the resulting `drag_stopped`.
    #[test]
    fn escape_during_a_drag_cancels_it_and_stays_with_the_slider() {
        let mut h = harness(&[1, 10, 25, 100], 1);
        h.run_steps(2);
        let y = track_y(&h);
        let start = pos2(stop_x(&h, 0), y);
        h.hover_at(start);
        h.drag_at(start);
        h.run_steps(2);
        h.hover_at(pos2(stop_x(&h, 3), y));
        h.run_steps(2);
        assert_eq!(*h.state().previews.last().unwrap(), Some(3));
        h.key_press(egui::Key::Escape);
        h.run_steps(2);
        assert_eq!(h.state().host_escapes, 0, "the host took the drag's Escape");
        h.drop_at(pos2(stop_x(&h, 3), y));
        h.run_steps(2);
        assert_eq!(h.state().commits, Vec::<usize>::new());
        assert_eq!(h.state().current, 1);
        // At rest, Escape is the host's again (one press blurs the slider
        // and reaches the host).
        h.key_press(egui::Key::Escape);
        h.run_steps(2);
        assert_eq!(h.state().host_escapes, 1);
    }

    #[test]
    fn arrow_keys_step_between_stops_and_commit_when_focused() {
        // Boards typed as 37, between the 25 and 100 stops.
        let mut h = harness(&[1, 10, 25, 100, 1000], 37);
        h.run_steps(2);
        // Not focused: arrows do nothing.
        h.key_press(egui::Key::ArrowRight);
        h.run_steps(2);
        assert_eq!(h.state().commits, Vec::<usize>::new());

        h.get_by_label("Boards").focus();
        h.run_steps(2);
        assert!(
            h.get_by_label("Boards").is_focused(),
            "slider isn't focusable"
        );
        h.key_press(egui::Key::ArrowRight);
        h.run_steps(2);
        assert_eq!(h.state().commits, vec![3], "37 → up lands on 100");
        h.key_press(egui::Key::ArrowLeft);
        h.run_steps(2);
        h.key_press(egui::Key::ArrowLeft);
        h.run_steps(2);
        assert_eq!(h.state().commits, vec![3, 2, 1]);
        h.key_press(egui::Key::End);
        h.run_steps(2);
        h.key_press(egui::Key::ArrowRight);
        h.run_steps(2);
        assert_eq!(
            h.state().commits,
            vec![3, 2, 1, 4],
            "stepping past the end moved"
        );
        assert!(
            h.get_by_label("Boards").is_focused(),
            "arrows moved focus away"
        );
        // The accessible value tracks the committed stop.
        assert_eq!(slider_value(&h), Some(1000.0));
    }

    #[test]
    fn hovering_previews_the_nearest_stop_without_committing() {
        let mut h = harness(&[1, 10, 100], 1);
        h.run_steps(2);
        let y = track_y(&h);
        h.hover_at(pos2(stop_x(&h, 2) - 2.0, y));
        h.run_steps(2);
        assert_eq!(*h.state().previews.last().unwrap(), Some(2));
        assert_eq!(h.state().commits, Vec::<usize>::new());
        assert_eq!(slider_value(&h), Some(100.0));
        h.remove_cursor();
        h.run_steps(2);
        assert_eq!(*h.state().previews.last().unwrap(), None);
        assert_eq!(slider_value(&h), Some(1.0));
    }

    #[test]
    fn a_single_stop_or_none_renders_without_panicking() {
        let mut h = harness(&[25], 4);
        h.run_steps(2);
        let y = track_y(&h);
        let x = stop_x(&h, 0);
        h.hover_at(pos2(x, y));
        h.drag_at(pos2(x, y));
        h.drop_at(pos2(x, y));
        h.run_steps(2);
        assert_eq!(h.state().commits, vec![0]);

        let mut h = harness(&[], 4);
        h.run_steps(2);
        h.key_press(egui::Key::ArrowRight);
        h.run_steps(2);
        assert_eq!(h.state().commits, Vec::<usize>::new());
    }
}

#[cfg(test)]
mod keyed_toast_tests {
    use super::*;
    use egui_kittest::{kittest::Queryable, Harness};

    fn install_phosphor(ctx: &egui::Context) {
        let mut fonts = egui::FontDefinitions::default();
        crate::theme::add_phosphor(&mut fonts);
        ctx.set_fonts(fonts);
    }

    const COOLDOWN: Duration = Duration::from_secs(30);

    /// A re-push of a showing key updates it in place; it never stacks.
    #[test]
    fn a_showing_key_updates_in_place() {
        let mut stack = ToastStack::default();
        assert!(stack.set_keyed_with_cooldown("sync:a", "one", ToastKind::Warning, COOLDOWN));
        assert!(stack.set_keyed_with_cooldown("sync:a", "two", ToastKind::Error, COOLDOWN));
        assert_eq!(stack.count(), 1);
        assert_eq!(stack.items[0].message, "two");
        assert_eq!(stack.items[0].kind, ToastKind::Error);
    }

    /// Dismissing a keyed toast silences its key for the cooldown; other
    /// keys are unaffected.
    #[test]
    fn a_dismissed_key_cannot_reshow_within_its_cooldown() {
        let mut stack = ToastStack::default();
        stack.set_keyed_with_cooldown("k", "m", ToastKind::Warning, COOLDOWN);
        stack.clear_keyed("k");
        assert_eq!(stack.count(), 0);
        assert!(!stack.set_keyed_with_cooldown("k", "again", ToastKind::Warning, COOLDOWN));
        assert_eq!(stack.count(), 0, "the cooldown let a re-push through");
        assert!(stack.set_keyed_with_cooldown("other", "m", ToastKind::Warning, COOLDOWN));
        assert_eq!(stack.count(), 1);
    }

    /// Once the cooldown has elapsed the key shows again.
    #[test]
    fn a_key_shows_again_after_its_cooldown() {
        let mut stack = ToastStack::default();
        stack.set_keyed_with_cooldown("k", "m", ToastKind::Warning, COOLDOWN);
        stack.clear_keyed("k");
        *stack.quiet.get_mut("k").expect("cooldown recorded") =
            std::time::Instant::now() - Duration::from_millis(1);
        assert!(stack.set_keyed_with_cooldown("k", "again", ToastKind::Warning, COOLDOWN));
        assert_eq!(stack.count(), 1);
        assert!(stack.quiet.is_empty(), "an elapsed cooldown lingered");
    }

    /// The overlay's ✕ retires by id, the same path `clear_keyed` takes.
    #[test]
    fn retiring_a_toast_by_id_starts_the_cooldown() {
        let mut stack = ToastStack::default();
        stack.set_keyed_with_cooldown("k", "m", ToastKind::Warning, COOLDOWN);
        let id = stack.items[0].id;
        stack.retire(|t| t.id == id);
        assert!(!stack.set_keyed_with_cooldown("k", "m", ToastKind::Warning, COOLDOWN));
    }

    /// A plain `set_keyed` has no cooldown, as before.
    #[test]
    fn set_keyed_has_no_cooldown() {
        let mut stack = ToastStack::default();
        stack.set_keyed("k", "m", ToastKind::Info);
        stack.clear_keyed("k");
        stack.set_keyed("k", "m", ToastKind::Info);
        assert_eq!(stack.count(), 1);
    }

    /// The cooldown table is bounded even when every key is distinct.
    #[test]
    fn the_cooldown_table_is_bounded() {
        let mut stack = ToastStack::default();
        for i in 0..1_000 {
            let key = format!("k{i}");
            stack.set_keyed_with_cooldown(key.clone(), "m", ToastKind::Warning, COOLDOWN);
            stack.clear_keyed(&key);
        }
        assert!(stack.quiet.len() <= ToastStack::MAX_RETAINED);
    }

    #[test]
    fn count_helpers_see_keys_by_prefix() {
        let mut stack = ToastStack::default();
        stack.set_keyed("sync:a", "m", ToastKind::Warning);
        stack.set_keyed("sync:b", "m", ToastKind::Warning);
        stack.set_keyed("history:restore", "m", ToastKind::Info);
        stack.push_info("plain");
        assert_eq!(stack.count(), 4);
        assert_eq!(stack.count_for_prefix("sync:"), 2);
        assert_eq!(stack.count_for_prefix("nope:"), 0);
    }

    /// The card has no "Error"/"Warning" header: the message is the title.
    #[test]
    fn a_card_toast_shows_the_message_without_a_header_word() {
        let mut stack = ToastStack::default();
        stack.push_error("Couldn't save the part");
        stack.push_warning("Heads up");
        let mut fonts_ready = false;
        let mut h = Harness::builder()
            .with_size(vec2(800.0, 600.0))
            .build_ui_state(
                |ui, stack: &mut ToastStack| {
                    if !fonts_ready {
                        // Fonts apply from the next frame.
                        install_phosphor(ui.ctx());
                        fonts_ready = true;
                        ui.ctx().request_repaint();
                        return;
                    }
                    let t = Tokens::dark();
                    crate::theme::apply(ui.ctx(), &t);
                    toast_overlay(&ui.ctx().clone(), &t, stack);
                },
                stack,
            );
        h.run_steps(3);
        h.get_by_label("Couldn't save the part");
        h.get_by_label("Heads up");
        // The ✕ stays flush right even for a one-word message: a click on
        // the card's top-right corner dismisses the top (newest) toast.
        let area = h
            .ctx
            .memory(|m| m.area_rect(egui::Id::new("tokito_ui_toasts")))
            .expect("toast area");
        let pos = egui::pos2(area.right() - 12.0 - 10.0, area.top() + 10.0 + 10.0);
        h.hover_at(pos);
        h.run_steps(1);
        for pressed in [true, false] {
            h.event(egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            });
            h.run_steps(1);
        }
        h.run_steps(2);
        assert!(
            h.query_by_label("Heads up").is_none(),
            "the ✕ was not at the card's right edge"
        );
        assert!(h.query_by_label("Couldn't save the part").is_some());
        for word in ["Error", "Warning", "Info", "Success"] {
            assert!(h.query_by_label(word).is_none(), "header word {word:?}");
        }
    }
}

#[cfg(test)]
mod save_status_tests {
    use super::*;
    use crate::icons::ph;
    use egui_kittest::{kittest::Queryable, Harness};

    fn install_phosphor(ctx: &egui::Context) {
        let mut fonts = egui::FontDefinitions::default();
        crate::theme::add_phosphor(&mut fonts);
        ctx.set_fonts(fonts);
    }

    #[test]
    fn a_label_change_fades_over_300ms_and_settles() {
        let mut a = SaveStatusAnim::settled(Some("Saved"), 40.0, 8.0, 10.0);
        assert_eq!(a.advance(Some("Saved"), 10.0), 1.0, "settled starts done");
        let start = a.advance(Some("Saving"), 11.0);
        assert_eq!(start, 0.0);
        assert_eq!(a.from_w, a.last_w);
        let mid = a.advance(Some("Saving"), 11.15);
        assert!(mid > 0.3 && mid < 0.7, "mid-fade progress was {mid}");
        assert_eq!(a.advance(Some("Saving"), 11.3), 1.0);
        assert_eq!(a.prev.as_deref(), Some("Saved"));
    }

    #[test]
    fn reversing_a_collapse_keeps_gap_and_opacity_continuous() {
        let mut a = SaveStatusAnim::settled(Some("Saved"), 40.0, 8.0, 0.0);
        a.advance(None, 1.0);
        // Halfway through the collapse, as the widget would have drawn it.
        a.last_gap = 4.0;
        a.last_alpha = 0.0;
        a.advance(Some("Saved"), 1.1);
        assert_eq!(a.from_gap, 4.0, "the gap restarted instead of continuing");
        a.last_alpha = 0.4;
        a.advance(Some("Other"), 1.2);
        assert_eq!(a.prev_alpha, 0.4, "the outgoing label popped to full");
    }

    #[test]
    fn collapsing_the_label_is_faster_than_a_cross_fade() {
        let mut a = SaveStatusAnim::settled(Some("Saved"), 40.0, 8.0, 0.0);
        a.advance(None, 1.0);
        assert_eq!(a.advance(None, 1.2), 1.0, "collapse takes 200 ms");
        let mut b = SaveStatusAnim::settled(Some("Saved"), 40.0, 8.0, 0.0);
        b.advance(Some("Saving"), 1.0);
        assert!(b.advance(Some("Saving"), 1.2) < 1.0);
    }

    #[test]
    fn a_change_mid_fade_starts_from_the_width_on_screen() {
        let mut a = SaveStatusAnim::settled(Some("Saved"), 40.0, 8.0, 0.0);
        a.advance(Some("Saving"), 1.0);
        a.last_w = 55.0;
        a.advance(Some("Offline"), 1.1);
        assert_eq!(a.from_w, 55.0);
        assert_eq!(a.prev.as_deref(), Some("Saving"));
    }

    fn view<'a>(label: Option<&'a str>, tone: SaveTone) -> SaveStatusView<'a> {
        SaveStatusView {
            glyph: ph::CLOUD_CHECK,
            label,
            tone,
            busy: false,
        }
    }

    struct App {
        label: Option<&'static str>,
        tone: SaveTone,
        width: f32,
        clicks: u32,
        popover_clicks: u32,
    }

    fn harness(label: Option<&'static str>, tone: SaveTone) -> Harness<'static, App> {
        Harness::builder()
            .with_size(vec2(600.0, 300.0))
            .build_eframe(move |cc| {
                let mut fonts = egui::FontDefinitions::default();
                crate::theme::add_phosphor(&mut fonts);
                cc.egui_ctx.set_fonts(fonts);
                App {
                    label,
                    tone,
                    width: 0.0,
                    clicks: 0,
                    popover_clicks: 0,
                }
            })
    }

    impl eframe::App for App {
        fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
            let t = Tokens::dark();
            crate::theme::apply(ui.ctx(), &t);
            ui.horizontal(|ui| {
                let r = save_status(ui, &t, "s", &view(self.label, self.tone));
                self.width = r.rect.width();
                if r.clicked() {
                    self.clicks += 1;
                }
                popover(&r, "pop", 200.0, |ui| {
                    if text_button(ui, &t, ButtonKind::Secondary, "Retry now", 28.0).clicked() {
                        self.popover_clicks += 1;
                    }
                });
            });
        }
    }

    #[test]
    fn width_eases_to_the_new_label_and_the_dot_adds_room() {
        let mut h = harness(Some("Saved"), SaveTone::Neutral);
        h.run_steps(3);
        let saved = h.state().width;
        h.state_mut().label = Some("Offline, your work is safe");
        h.step();
        let first = h.state().width;
        assert!(
            (first - saved).abs() < 0.5,
            "width jumped from {saved} to {first}"
        );
        h.run();
        let wide = h.state().width;
        assert!(wide > saved + 40.0, "{wide} vs {saved}");
        h.state_mut().label = None;
        h.run();
        let glyph_only = h.state().width;
        assert!(glyph_only < saved, "{glyph_only} vs {saved}");
        h.state_mut().tone = SaveTone::Attention;
        h.run_steps(2);
        assert!((h.state().width - glyph_only - 14.0).abs() < 0.5);
    }

    #[test]
    fn clicking_requests_the_popover_which_stays_open_for_inner_clicks() {
        let mut h = harness(Some("Saved"), SaveTone::Neutral);
        h.run_steps(3);
        h.get_by_label("Saved").click();
        h.run_steps(3);
        assert_eq!(h.state().clicks, 1);
        h.get_by_label("Retry now").click();
        h.run_steps(3);
        assert_eq!(h.state().popover_clicks, 1);
        assert!(
            h.query_by_label("Retry now").is_some(),
            "popover closed on an inner click"
        );
        h.get_by_label("Retry now").click();
        h.run_steps(3);
        assert_eq!(h.state().popover_clicks, 2);
        // The trigger toggles it closed.
        h.get_by_label("Saved").click();
        h.run_steps(3);
        assert!(h.query_by_label("Retry now").is_none());
    }

    #[test]
    fn app_header_hands_back_the_status_response() {
        let t = Tokens::dark();
        let mut name = String::from("Board");
        let mut editing = false;
        let mut got = false;
        let mut fonts_ready = false;
        let mut h = Harness::builder()
            .with_size(vec2(800.0, 200.0))
            .build_ui(|ui| {
                if !fonts_ready {
                    // Fonts apply from the next frame.
                    install_phosphor(ui.ctx());
                    fonts_ready = true;
                    ui.ctx().request_repaint();
                    return;
                }
                crate::theme::apply(ui.ctx(), &t);
                let v = view(Some("Saved"), SaveTone::Neutral);
                let a = app_header(
                    ui,
                    &t,
                    &mut name,
                    &mut editing,
                    Some(&v),
                    "acct",
                    &AccountSlot::Gear,
                );
                got = a.status_response.is_some();
                let none = app_header(
                    ui,
                    &t,
                    &mut name,
                    &mut editing,
                    None,
                    "acct",
                    &AccountSlot::Gear,
                );
                assert!(none.status_response.is_none());
            });
        h.run_steps(3);
        drop(h);
        assert!(got);
    }
}

// ---------------------------------------------------------------------------
// inline_gate
// ---------------------------------------------------------------------------

/// A compact card that asks for something before an action can go ahead,
/// without covering the surface it sits on: an icon and bold `title`, a
/// muted `body`, an optional `note` line, and one primary button.
///
/// Dock it above the control the action came from (a chat composer): what
/// the person typed stays visible below it, and ignoring the card leaves
/// everything as it was. Returns `true` on the frame the button is clicked.
pub fn inline_gate(
    ui: &mut Ui,
    t: &Tokens,
    glyph: &str,
    title: &str,
    body: &str,
    note: Option<&str>,
    button_label: &str,
) -> bool {
    inline_gate_with(
        ui,
        t,
        InlineGate {
            glyph: Some(glyph),
            title,
            body,
            note,
            button: Some((ButtonKind::Primary, button_label)),
            link: None,
        },
    )
    .button
}

/// What an [`inline_gate_with`] shows.
#[derive(Clone, Copy, Debug)]
pub struct InlineGate<'a> {
    /// A 16 pt accent glyph before the title. `None` when the title says it
    /// all (out of credits: "You've used this week's 12 credits").
    pub glyph: Option<&'a str>,
    /// 13 / 600.
    pub title: &'a str,
    /// 12.5 in `text_2`, wrapping.
    pub body: &'a str,
    /// A quieter line under the body, 12 in `text_3`.
    pub note: Option<&'a str>,
    /// The action, Sm (30).
    pub button: Option<(ButtonKind, &'a str)>,
    /// A [`quiet_link`](crate::billing::quiet_link) after the button (or alone).
    pub link: Option<&'a str>,
}

/// What was clicked in an [`inline_gate_with`] this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct InlineGateResponse {
    pub button: bool,
    pub link: bool,
}

/// [`inline_gate`] with its parts optional: a card (radius 12, padding 12 /
/// 14) with the title, the body, an optional note, then a button and/or a
/// quiet link 12 apart.
pub fn inline_gate_with(ui: &mut Ui, t: &Tokens, gate: InlineGate<'_>) -> InlineGateResponse {
    let mut out = InlineGateResponse::default();
    egui::Frame::new()
        .fill(t.card)
        .stroke(Stroke::new(1.0, t.border))
        .corner_radius(t.rounding_md())
        .inner_margin(egui::Margin::symmetric(14, 12))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing = vec2(8.0, 0.0);
            ui.horizontal(|ui| {
                if let Some(glyph) = gate.glyph {
                    ui.label(icons::icon(glyph, 16.0, t.accent));
                }
                ui.label(crate::theme::weight(
                    RichText::new(gate.title).size(13.0).color(t.text),
                    crate::theme::W_SEMIBOLD,
                ));
            });
            ui.add_space(4.0);
            ui.label(
                RichText::new(gate.body)
                    .size(12.5)
                    .line_height(Some(18.0))
                    .color(t.text_2),
            );
            if let Some(note) = gate.note {
                ui.add_space(4.0);
                ui.label(RichText::new(note).size(12.0).color(t.text_3));
            }
            if gate.button.is_some() || gate.link.is_some() {
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 12.0;
                    if let Some((kind, label)) = gate.button {
                        out.button =
                            text_button_sized(ui, t, kind, ButtonSize::Sm, label).clicked();
                    }
                    if let Some(label) = gate.link {
                        out.link = crate::billing::quiet_link(ui, t, label).clicked();
                    }
                });
            }
        });
    out
}

#[cfg(test)]
mod inline_gate_tests {
    use super::*;
    use egui_kittest::{kittest::Queryable, Harness};

    struct App {
        clicks: usize,
    }

    impl eframe::App for App {
        fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
            let t = Tokens::dark();
            crate::theme::apply(ui.ctx(), &t);
            if inline_gate(
                ui,
                &t,
                icons::ph::LOCK_KEY,
                "Sign in to send this",
                "The AI assistant needs an account.",
                Some("Kept. This sends right after you sign in."),
                "Sign in or create an account",
            ) {
                self.clicks += 1;
            }
        }
    }

    #[test]
    fn the_card_shows_its_note_and_reports_the_button() {
        let mut h = Harness::builder().build_eframe(|cc| {
            let mut fonts = egui::FontDefinitions::default();
            crate::theme::add_phosphor(&mut fonts);
            cc.egui_ctx.set_fonts(fonts);
            App { clicks: 0 }
        });
        h.run();
        assert!(h
            .query_by_label_contains("Kept. This sends right after you sign in.")
            .is_some());
        h.get_by_label("Sign in or create an account").click();
        h.run();
        assert_eq!(h.state().clicks, 1);
    }
}

#[cfg(test)]
mod any_modal_tests {
    use super::*;
    use egui_kittest::{kittest::Queryable, Harness};

    struct App {
        show: bool,
        seen: bool,
    }

    impl eframe::App for App {
        fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
            let t = Tokens::dark();
            crate::theme::apply(ui.ctx(), &t);
            self.seen = any_modal_open(ui.ctx());
            let mut open = self.show;
            modal(ui.ctx(), &t, &mut open, "Anything", 200.0, |_| {});
        }
    }

    #[test]
    fn a_modal_shown_last_frame_is_reported_and_forgotten_after_it_closes() {
        let mut h = Harness::builder().build_eframe(|cc| {
            let mut fonts = egui::FontDefinitions::default();
            crate::theme::add_phosphor(&mut fonts);
            cc.egui_ctx.set_fonts(fonts);
            App {
                show: true,
                seen: false,
            }
        });
        h.step();
        h.step();
        assert!(h.state().seen, "shown last frame");
        h.state_mut().show = false;
        for _ in 0..6 {
            h.step();
        }
        assert!(!h.state().seen, "forgotten once it has been closed a while");
    }

    struct Locked {
        open: bool,
    }

    impl eframe::App for Locked {
        fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
            let t = Tokens::dark();
            crate::theme::apply(ui.ctx(), &t);
            modal_closable(ui.ctx(), &t, &mut self.open, "Busy", 240.0, false, |ui| {
                ui.label("Saving");
            });
        }
    }

    /// An ordinary modal does draw its close button (so the locked test above
    /// proves the button's absence, not a missing label).
    #[test]
    fn an_ordinary_modal_has_a_close_button() {
        struct Plain;
        impl eframe::App for Plain {
            fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
                let t = Tokens::dark();
                crate::theme::apply(ui.ctx(), &t);
                let mut open = true;
                modal(ui.ctx(), &t, &mut open, "Plain", 240.0, |_| {});
            }
        }
        let mut h = Harness::builder().build_eframe(|cc| {
            let mut fonts = egui::FontDefinitions::default();
            crate::theme::add_phosphor(&mut fonts);
            cc.egui_ctx.set_fonts(fonts);
            Plain
        });
        h.run();
        assert!(h.query_by_label("Close").is_some());
    }

    /// A modal that is not closable ignores Escape and a scrim click and
    /// stays open, without a flicker frame.
    #[test]
    fn a_locked_modal_ignores_escape_and_the_scrim() {
        let mut h = Harness::builder().build_eframe(|cc| {
            let mut fonts = egui::FontDefinitions::default();
            crate::theme::add_phosphor(&mut fonts);
            cc.egui_ctx.set_fonts(fonts);
            Locked { open: true }
        });
        h.run();
        h.key_press(egui::Key::Escape);
        h.run();
        assert!(h.state().open, "Escape did nothing");
        assert!(
            h.query_by_label("Close").is_none(),
            "no close button when locked"
        );
        assert!(h.query_by_label("Saving").is_some(), "still on screen");
        h.get_by_label("Saving").click(); // inside the dialog
        h.run();
        // A click on the scrim, far from the dialog.
        let pos = egui::pos2(5.0, 5.0);
        h.event(egui::Event::PointerMoved(pos));
        for pressed in [true, false] {
            h.event(egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Default::default(),
            });
            h.run();
        }
        h.run();
        assert!(h.state().open);
    }
}

#[cfg(test)]
mod short_status_label_tests {
    use super::short_status_label;

    /// Real labels: cut only at an explicit break; otherwise the full label
    /// is the short form (a word cut must not change the meaning).
    #[test]
    fn only_an_explicit_break_shortens_a_label() {
        for full in [
            "Saved on this computer",
            "Not saving to your account",
            "A change wasn't added",
            "Saved",
        ] {
            assert_eq!(short_status_label(full), full, "{full}");
        }
        assert_eq!(short_status_label("Offline, your work is safe"), "Offline");
        assert_eq!(short_status_label("Sync paused: sign in"), "Sync paused");
        assert_eq!(short_status_label("Offline — your work is safe"), "Offline");
        assert_eq!(
            short_status_label(", odd"),
            ", odd",
            "an empty head is no short form"
        );
    }
}
