//! The inline gate: a compact card above a control that asks for something
//! first.
use crate::components::*;
use crate::icons;
use crate::tokens::Tokens;
use egui::{vec2, RichText, Stroke, Ui};

/// A compact card that asks for something before an action can go ahead,
/// without covering the surface it sits on: an icon and bold `title`, a
/// muted `body`, an optional `note` line, and one primary button.
///
/// Dock it above the control the action came from (a chat composer): what
/// the person typed stays visible below it, and ignoring the card leaves
/// everything as it was. Returns `true` on the frame the button is clicked.
///
/// ```
/// # use tokito_ui::{icons, studio::inline_gate, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// if inline_gate(
///     ui,
///     &t,
///     icons::ph::LOCK,
///     "Sign in to continue",
///     "Your message is kept while you sign in.",
///     None,
///     "Sign in",
/// ) {
///     // Start the sign-in.
/// }
/// # });
/// ```
///
/// # Keyboard and accessibility
///
/// See [`inline_gate_with`]: this is the same card with one primary button.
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

/// What an [`inline_gate_with`] shows. Build it with [`InlineGate::new`] and set
/// the optional parts on the result.
///
/// ```
/// # use tokito_ui::{components::ButtonKind, studio::InlineGate};
/// let mut gate = InlineGate::new("Out of credits", "Credits reset on Monday.");
/// gate.button = Some((ButtonKind::Primary, "Upgrade"));
/// gate.link = Some("See usage");
/// ```
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
#[must_use]
pub struct InlineGate<'a> {
    /// A 16 pt accent glyph before the title. `None` when the title says it
    /// all (out of credits: "You've used this week's 12 credits").
    pub glyph: Option<&'a str>,
    /// 13 / 600.
    pub title: &'a str,
    /// 12.5 in `subtle_foreground`, wrapping.
    pub body: &'a str,
    /// A quieter line under the body, 12 in `muted_foreground`.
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
    /// The button was clicked this frame.
    pub button: bool,
    /// The quiet link was clicked this frame.
    pub link: bool,
}

/// [`inline_gate`] with its parts optional: a card (radius 12, padding 12 /
/// 14) with the title, the body, an optional note, then a button and/or a
/// quiet link 12 apart.
///
/// ```
/// # use tokito_ui::{components::ButtonKind, studio::{inline_gate_with, InlineGate}, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// let mut gate = InlineGate::new("Out of credits", "Credits reset on Monday.");
/// gate.button = Some((ButtonKind::Primary, "Upgrade"));
/// gate.link = Some("See usage");
/// let out = inline_gate_with(ui, &t, gate);
/// if out.button {
///     // Open the plans.
/// } else if out.link {
///     // Open the usage page.
/// }
/// # });
/// ```
///
/// # Keyboard
///
/// The button and the link each take Tab focus and show the focus ring; a
/// focused one is activated like any egui click target (Enter or Space).
///
/// # Accessibility
///
/// The card is an [`egui::Role::Group`] named by the title. The button is a
/// text button named by its label; the link is a [`egui::Role::Link`].
pub fn inline_gate_with(ui: &mut Ui, t: &Tokens, gate: InlineGate<'_>) -> InlineGateResponse {
    let mut out = InlineGateResponse::default();
    egui::Frame::new()
        .fill(t.colors.card)
        .stroke(Stroke::new(t.sizes.stroke, t.colors.surface_edge()))
        .corner_radius(t.radius.rounding_md())
        .inner_margin(egui::Margin::symmetric(
            t.spacing.s3_5 as i8,
            t.spacing.s3 as i8,
        ))
        .show(ui, |ui| {
            let id = ui.scope_id().with(("inline_gate", gate.title));
            crate::a11y::group(ui, id, egui::Role::Group, gate.title, |ui| {
                // The card's text starts at the start edge, in either direction.
                let column = crate::theme::vertical(ui.ctx());
                ui.with_layout(column, |ui| {
                    ui.set_width(ui.available_width());
                    ui.spacing_mut().item_spacing = vec2(t.spacing.s2, 0.0);
                    crate::theme::row(ui, |ui| {
                        if let Some(glyph) = gate.glyph {
                            ui.label(icons::icon(glyph, t.typography.subtitle, t.colors.primary));
                        }
                        ui.label(crate::theme::weight(
                            RichText::new(gate.title)
                                .size(t.typography.label)
                                .color(t.colors.foreground),
                            t.typography.weight_semibold,
                        ));
                    });
                    ui.add_space(t.spacing.s1);
                    ui.label(
                        RichText::new(gate.body)
                            .size(t.typography.compact)
                            .line_height(Some(t.sizes.icon_button))
                            .color(t.colors.subtle_foreground),
                    );
                    if let Some(note) = gate.note {
                        ui.add_space(t.spacing.s1);
                        ui.label(
                            RichText::new(note)
                                .size(t.typography.small)
                                .color(t.colors.muted_foreground),
                        );
                    }
                    if gate.button.is_some() || gate.link.is_some() {
                        ui.add_space(t.spacing.s2_5);
                        crate::theme::row(ui, |ui| {
                            ui.spacing_mut().item_spacing.x = t.spacing.s3;
                            if let Some((kind, label)) = gate.button {
                                out.button =
                                    text_button_sized(ui, t, kind, ButtonSize::Sm, label).clicked();
                            }
                            if let Some(label) = gate.link {
                                out.link =
                                    crate::studio::billing::quiet_link(ui, t, label).clicked();
                            }
                        });
                    }
                });
            });
        });
    out
}
