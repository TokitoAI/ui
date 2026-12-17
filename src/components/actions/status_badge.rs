//! A tone-tinted pill for per-row states.
use crate::components::*;
use crate::icons;
use crate::tokens::Tokens;
use egui::{pos2, vec2, Response, Sense, Stroke, TextStyle, Ui};

/// A tone-tinted status pill: an optional leading [`icons::ph`] glyph and a
/// short label, filled with a soft wash of the [`BannerKind`] accent and
/// inked in the accent itself. Use for per-row states in tables ("In stock",
/// "Low stock", "No price found"); neutral counts belong in [`badge`].
///
/// Senses hover, so callers can attach an explanation with
/// `.on_hover_text(..)`.
///
/// [`BannerKind::Info`] is a neutral bordered pill instead of a wash. The
/// pill is not focusable. It reports a label named by `text`; the glyph is
/// not part of the name.
///
/// ```
/// # use tokito_ui::{components::{status_badge, BannerKind}, icons::ph, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// status_badge(ui, &t, BannerKind::Success, Some(ph::CHECK), "In stock");
/// # });
/// ```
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
        t.typography.caption + t.spacing.s1
    } else {
        0.0
    };
    let pad = vec2(t.spacing.s2, t.spacing.s1 - t.sizes.stroke);
    let size = vec2(
        galley.size().x + icon_w + pad.x * 2.0,
        galley.size().y.max(t.typography.caption) + pad.y * 2.0,
    );
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
    crate::a11y::describe(&response, egui::Role::Label, text);
    let fill = if kind == BannerKind::Info {
        t.colors.card
    } else {
        accent.gamma_multiply(t.opacity.badge)
    };
    ui.painter().rect_filled(rect, rect.height() * 0.5, fill);
    if kind == BannerKind::Info {
        ui.painter().rect_stroke(
            rect.shrink(t.sizes.stroke * 0.5),
            rect.height() * 0.5,
            Stroke::new(t.sizes.stroke, t.colors.border),
            egui::StrokeKind::Outside,
        );
    }
    let rtl = crate::theme::is_rtl(ui.ctx());
    let mut inset = pad.x;
    if let Some(glyph) = glyph {
        let (x, anchor) = if rtl {
            (rect.right() - inset, egui::Align2::RIGHT_CENTER)
        } else {
            (rect.left() + inset, egui::Align2::LEFT_CENTER)
        };
        ui.painter().text(
            pos2(x, rect.center().y),
            anchor,
            glyph,
            icons::font(t.typography.caption),
            accent,
        );
        inset += icon_w;
    }
    let text_x = if rtl {
        rect.right() - inset - galley.size().x
    } else {
        rect.left() + inset
    };
    ui.painter().galley(
        pos2(text_x, rect.center().y - galley.size().y / 2.0),
        galley,
        accent,
    );
    response
}
