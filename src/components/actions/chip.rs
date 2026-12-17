//! Narrow toggleable pills for filters and tags.
//!
//! [`chip`] is a plain on/off pill. [`filter_chip`] adds a trailing count and
//! an optional tone, for a row of filters over a list or table.
use crate::components::*;
use crate::lerp_color;
use crate::tokens::Tokens;
use egui::{vec2, Color32, Response, RichText, Sense, Stroke, Ui};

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
///
/// # Keyboard
///
/// The chip is a tab stop. Enter and Space click it.
///
/// # Accessibility
///
/// It reports a button named `label` (the count is not part of the name) with
/// a pressed state that follows `selected`.
///
/// ```
/// # use tokito_ui::{components::{filter_chip, BannerKind}, Tokens};
/// # let mut only_warnings = false;
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// let chip = filter_chip(ui, &t, "Needs attention", Some(3), only_warnings, Some(BannerKind::Warning), 26.0);
/// if chip.clicked() {
///     only_warnings = !only_warnings;
/// }
/// # });
/// ```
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
        galley.size().x + t.spacing.s4_5 + (height - (t.spacing.s5 + t.spacing.half)).max(0.0),
        height,
    );
    let (rect, response) = ui.allocate_exact_size(crate::focus::target(t, size), Sense::click());
    crate::focus::ring(ui, &response);
    crate::a11y::toggle(&response, label, selected);
    let hv = crate::motion::hover(ui, response.id, response.hovered());
    let radius = rect.height() * 0.5;
    if selected {
        ui.painter().rect_filled(rect, radius, t.colors.card_hover);
        ui.painter().rect_stroke(
            rect.shrink(t.sizes.stroke * 0.5),
            radius,
            Stroke::new(t.sizes.stroke, t.colors.border),
            egui::StrokeKind::Inside,
        );
    } else if hv > 0.001 {
        ui.painter()
            .rect_filled(rect, radius, t.colors.card_hover.gamma_multiply(hv));
    }
    let ink = if selected {
        t.colors.foreground
    } else {
        match tone {
            Some(kind) => kind_accent(t, kind),
            None => lerp_color(t.colors.subtle_foreground, t.colors.foreground, hv),
        }
    };
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    ui.painter()
        .galley(rect.center() - galley.size() / 2.0, galley, ink);
    response
}

/// A small toggleable pill — like [`badge`], but clickable and with a
/// selected state.
///
/// Used for filter chips, tag pills, and any narrow on/off control where a
/// full [`toggle`] is too heavy. Returns `true` on the frame the chip is
/// clicked; the caller flips its own `selected` state.
///
/// # Keyboard
///
/// The chip is a tab stop. Enter and Space click it.
///
/// # Accessibility
///
/// It reports a button named `label` with a pressed state that follows `selected`.
///
/// ```
/// # use tokito_ui::{components::chip, Tokens};
/// # let mut urgent = false;
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// if chip(ui, &t, "Urgent", urgent) {
///     urgent = !urgent;
/// }
/// # });
/// ```
pub fn chip(ui: &mut Ui, t: &Tokens, label: &str, selected: bool) -> bool {
    let (fill, stroke_color, ink) = if selected {
        (t.colors.primary_soft, t.colors.primary, t.colors.foreground)
    } else {
        (t.colors.card, t.colors.border, t.colors.subtle_foreground)
    };
    let resp = ui.add(
        egui::Button::new(RichText::new(label).size(t.typography.caption).color(ink))
            .fill(fill)
            .stroke(Stroke::new(t.sizes.stroke, stroke_color))
            .corner_radius(t.radius.rounding_sm())
            .min_size(crate::focus::target(
                t,
                vec2(t.sizes.target_size, t.sizes.control_compact),
            )),
    );
    crate::a11y::toggle(&resp, label, selected);
    crate::focus::ring(ui, &resp);
    resp.clicked()
}
