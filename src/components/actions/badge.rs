use crate::tokens::Tokens;
use egui::{vec2, Color32, Response, Sense, Stroke, TextStyle, Ui};

/// A small bordered pill — a count or status chip, e.g. next to a heading.
pub fn badge(ui: &mut Ui, t: &Tokens, text: &str) -> Response {
    let galley = ui.painter().layout_no_wrap(
        text.to_owned(),
        TextStyle::Small.resolve(ui.style()),
        t.colors.muted_foreground,
    );
    let pad = vec2(t.spacing.s2 + t.sizes.stroke, t.spacing.s1);
    let (rect, response) = ui.allocate_exact_size(galley.size() + pad * 2.0, Sense::hover());
    crate::a11y::describe(&response, egui::Role::Label, text);
    ui.painter()
        .rect_filled(rect, t.radius.rounding_sm(), t.colors.card);
    ui.painter().rect_stroke(
        rect.shrink(t.sizes.stroke * 0.5),
        t.radius.rounding_sm(),
        Stroke::new(t.sizes.stroke, t.colors.border),
        egui::StrokeKind::Outside,
    );
    ui.painter().galley(
        rect.center() - galley.size() / 2.0,
        galley,
        t.colors.muted_foreground,
    );
    response
}

/// A solid accent pill with accent ink — marks the one recommended item in a
/// list ("Best"). Tone washes for states belong in [`status_badge`](crate::components::status_badge).
pub fn accent_badge(ui: &mut Ui, t: &Tokens, text: &str) -> Response {
    let galley = ui.painter().layout_no_wrap(
        text.to_owned(),
        TextStyle::Small.resolve(ui.style()),
        t.colors.primary_foreground,
    );
    let pad = vec2(t.spacing.s2, t.spacing.s1 - t.sizes.stroke);
    let (rect, response) = ui.allocate_exact_size(galley.size() + pad * 2.0, Sense::hover());
    crate::a11y::describe(&response, egui::Role::Label, text);
    ui.painter()
        .rect_filled(rect, rect.height() * 0.5, t.colors.primary);
    ui.painter().galley(
        rect.center() - galley.size() / 2.0,
        galley,
        t.colors.primary_foreground,
    );
    response
}

/// A badge in one of the shared variants. Link badges are keyboard links.
/// The others are static text.
///
/// ```
/// # fn demo(ui: &mut egui::Ui, t: &tokito_ui::Tokens) {
/// let _ = tokito_ui::components::Badge::new("New")
///     .variant(tokito_ui::components::BadgeVariant::Secondary)
///     .show(ui, t);
/// # }
/// ```
#[derive(Clone, Copy, Debug)]
#[must_use]
pub struct Badge<'a> {
    text: &'a str,
    variant: super::BadgeVariant,
    icon: Option<&'a str>,
}

impl<'a> Badge<'a> {
    pub fn new(text: &'a str) -> Self {
        Self {
            text,
            variant: super::BadgeVariant::Default,
            icon: None,
        }
    }

    pub fn variant(mut self, variant: super::BadgeVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn icon(mut self, glyph: &'a str) -> Self {
        self.icon = Some(glyph);
        self
    }

    #[must_use]
    pub fn show(self, ui: &mut Ui, t: &Tokens) -> Response {
        let galley = ui.painter().layout_no_wrap(
            self.text.to_owned(),
            TextStyle::Small.resolve(ui.style()),
            Color32::PLACEHOLDER,
        );
        let icon = self.icon.map(|glyph| (glyph, t.sizes.icon_sm));
        let icon_w = icon.map(|(_, px)| px + t.spacing.s1).unwrap_or(0.0);
        let pad = t.spacing.pill_padding;
        let mut size = galley.size() + pad * 2.0;
        size.x += icon_w;
        let link = self.variant == super::BadgeVariant::Link;
        let sense = if link { Sense::click() } else { Sense::hover() };
        let allocated = if link {
            crate::focus::target(t, size)
        } else {
            size
        };
        let (rect, mut response) = ui.allocate_exact_size(allocated, sense);
        if link && ui.input(|i| i.key_pressed(egui::Key::Space) && !i.key_pressed(egui::Key::Enter))
        {
            response.flags -= egui::response::Flags::FAKE_PRIMARY_CLICKED;
        }
        if link {
            crate::a11y::link(&response, self.text);
            crate::focus::ring(ui, &response);
        } else {
            crate::a11y::describe(&response, egui::Role::Label, self.text);
        }
        let (fill, ink, border) = match self.variant {
            super::BadgeVariant::Default => (t.colors.primary, t.colors.primary_foreground, None),
            super::BadgeVariant::Secondary => (t.colors.muted, t.colors.foreground, None),
            super::BadgeVariant::Destructive => {
                (t.colors.destructive_soft, t.colors.destructive, None)
            }
            super::BadgeVariant::Outline => (
                t.colors.card,
                t.colors.muted_foreground,
                Some(t.colors.border),
            ),
            super::BadgeVariant::Ghost => (Color32::TRANSPARENT, t.colors.foreground, None),
            super::BadgeVariant::Link => (Color32::TRANSPARENT, t.colors.primary, None),
        };
        let radius = egui::CornerRadius::same((rect.height() * 0.5) as u8);
        ui.painter().rect_filled(rect, radius, fill);
        if let Some(color) = border {
            ui.painter().rect_stroke(
                rect.shrink(t.sizes.stroke * 0.5),
                radius,
                Stroke::new(t.sizes.stroke, color),
                egui::StrokeKind::Outside,
            );
        }
        let rtl = crate::theme::is_rtl(ui.ctx());
        let mut x = if rtl {
            rect.right() - pad.x
        } else {
            rect.left() + pad.x
        };
        if let Some((glyph, px)) = icon {
            if rtl {
                x -= px;
            }
            ui.painter().text(
                egui::pos2(x, rect.center().y),
                egui::Align2::LEFT_CENTER,
                glyph,
                crate::icons::font(px),
                ink,
            );
            if rtl {
                x -= t.spacing.s1;
            } else {
                x += icon_w;
            }
        }
        if rtl {
            x -= galley.size().x;
        }
        ui.painter().galley(
            egui::pos2(x, rect.center().y - galley.size().y * 0.5),
            galley,
            ink,
        );
        response
    }
}
