use crate::components::*;
use crate::tokens::Tokens;
use crate::{icons, lerp_color};
use egui::{vec2, Color32, Rect, Response, RichText, Sense, Stroke, Ui, Vec2};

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
    let (rect, mut response) =
        ui.allocate_exact_size(crate::focus::target(t, Vec2::splat(side)), Sense::click());
    crate::focus::ring(ui, t, &response);
    crate::a11y::describe(
        &response,
        egui::Role::Button,
        if tooltip.is_empty() { "Tool" } else { tooltip },
    );
    crate::a11y::checked(&response, selected);

    let factor = hover_t(ui, response.id, response.hovered());
    let painter = ui.painter();

    let (fill, stroke) = if selected {
        let stroke = Stroke::new(1.2, t.accent);
        let fill = lerp_color(t.accent_soft, lighten(t.accent_soft, 0.10), factor);
        (fill, stroke)
    } else {
        let fill = lerp_color(t.card, t.card_hover, factor);
        let stroke_color = lerp_color(t.border, t.border_strong, factor);
        let stroke = Stroke::new(t.stroke, stroke_color);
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
#[non_exhaustive]
#[must_use]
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
    /// A [`quiet_link`](crate::studio::billing::quiet_link) after the button (or alone).
    pub link: Option<&'a str>,
}

impl<'a> InlineGate<'a> {
    /// A gate with a title and body. Set optional actions on the returned value.
    pub fn new(title: &'a str, body: &'a str) -> Self {
        Self {
            title,
            body,
            glyph: None,
            note: None,
            button: None,
            link: None,
        }
    }
}

/// What was clicked in an [`inline_gate_with`] this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[must_use]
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
        .stroke(Stroke::new(t.stroke, t.border))
        .corner_radius(t.rounding_md())
        .inner_margin(egui::Margin::symmetric(t.space_3_5 as i8, t.space_3 as i8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing = vec2(t.space_2, 0.0);
            ui.horizontal(|ui| {
                if let Some(glyph) = gate.glyph {
                    ui.label(icons::icon(glyph, t.typography.subtitle, t.accent));
                }
                ui.label(crate::theme::weight(
                    RichText::new(gate.title)
                        .size(t.typography.label)
                        .color(t.text),
                    crate::theme::W_SEMIBOLD,
                ));
            });
            ui.add_space(t.space_1);
            ui.label(
                RichText::new(gate.body)
                    .size(t.typography.compact)
                    .line_height(Some(t.icon_button))
                    .color(t.text_2),
            );
            if let Some(note) = gate.note {
                ui.add_space(t.space_1);
                ui.label(RichText::new(note).size(t.typography.small).color(t.text_3));
            }
            if gate.button.is_some() || gate.link.is_some() {
                ui.add_space(t.space_2_5);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = t.space_3;
                    if let Some((kind, label)) = gate.button {
                        out.button =
                            text_button_sized(ui, t, kind, ButtonSize::Sm, label).clicked();
                    }
                    if let Some(label) = gate.link {
                        out.link = crate::studio::billing::quiet_link(ui, t, label).clicked();
                    }
                });
            }
        });
    out
}

#[cfg(all(test, feature = "testing"))]
mod inline_gate_tests {
    use super::*;
    use egui_kittest::kittest::Queryable;

    struct App {
        clicks: usize,
    }

    impl eframe::App for App {
        fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
            let t = crate::testing::test_tokens();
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
        crate::testing::both(|| {
            let mut h = crate::testing::case_builder().build_eframe(|cc| {
                cc.egui_ctx.set_fonts(crate::testing::fonts());
                App { clicks: 0 }
            });
            h.run();
            crate::testing::capture(
                &mut h,
                "studio/the_card_shows_its_note_and_reports_the_button-1-rest",
            );
            assert!(h
                .query_by_label_contains("Kept. This sends right after you sign in.")
                .is_some());
            h.get_by_label("Sign in or create an account").click();
            h.run();
            assert_eq!(h.state().clicks, 1);
            crate::testing::capture(
                &mut h,
                "studio/the_card_shows_its_note_and_reports_the_button",
            );
        });
    }
}
