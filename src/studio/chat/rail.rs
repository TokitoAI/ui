//! The AI helper rail: a slim side surface with suggestion chips and a quick
//! composer, present on every studio tab.

use super::*;
use crate::components::*;
use crate::studio::labels::StudioLabels;
use crate::tokens::Tokens;
use crate::{icons, lerp_color};
use egui::{pos2, vec2, Align, Layout, Response, RichText, Sense, Stroke, TextStyle, Ui};

/// Visibility and size state of the [`ai_helper_rail`]. The host stores it
/// and updates it from the rail's [`AiHelperRailAction`]s.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum AiHelperRailState {
    /// Not rendered at all.
    Hidden,
    /// Thin icon-only rail with a single sparkle button to expand. It is
    /// `t.studio.kit.rail_collapsed_width` wide.
    CollapsedGlyph,
    /// Full rail with suggestions and a quick composer. It is
    /// `t.studio.kit.rail_expanded_width` wide.
    Expanded,
}

/// Action emitted by the [`ai_helper_rail`] in a single frame.
#[derive(Clone, Debug)]
#[non_exhaustive]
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
    /// The remove button of the attachment with this id, when the host put
    /// attachments in the rail's composer.
    RemoveAttachment(u64),
    /// The composer's attach button, when the host enabled it.
    AttachClicked,
}

/// Draw the AI Helper rail: a slim side surface present on every studio tab.
///
/// Three visual states:
///
/// - [`AiHelperRailState::Hidden`]: the primitive returns immediately
///   without drawing.
/// - [`AiHelperRailState::CollapsedGlyph`]: paints a single column,
///   `t.studio.kit.rail_collapsed_width` wide, with a sparkle icon button;
///   clicking emits `Expand`.
/// - [`AiHelperRailState::Expanded`]: paints the full rail,
///   `t.studio.kit.rail_expanded_width` wide: header with close + collapse, a
///   stack of suggestion chips, and a quick composer.
///
/// The rail takes the width of its state, or the room the host leaves when
/// that is less. The caller is expected to host this in an
/// [`egui::Panel::right`] (or equivalent) and size the panel to the same two
/// tokens for the current state. It returns at most one [`AiHelperRailAction`] per frame; apply it
/// to your state.
///
/// # Keyboard
///
/// Every control is a button that takes Tab focus; Enter or Space presses
/// it. The quick composer follows [`chat_composer`]: Enter sends and
/// Shift+Enter adds a newline.
///
/// # Accessibility
///
/// The rail is a `Role::Complementary` landmark named "AI Helper". The
/// collapsed glyph reports `expanded = false` and the collapse button reports
/// `expanded = true`. The suggestions are a named `Role::List` of buttons.
///
/// ```
/// # use tokito_ui::{studio::*, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// let mut state = AiHelperRailState::Expanded;
/// let mut composer = ChatComposerState::default();
/// match ai_helper_rail(ui, &t, state, &["Check my power budget"], &mut composer) {
///     Some(AiHelperRailAction::Collapse) => state = AiHelperRailState::CollapsedGlyph,
///     Some(AiHelperRailAction::Expand) => state = AiHelperRailState::Expanded,
///     Some(AiHelperRailAction::Close) => state = AiHelperRailState::Hidden,
///     Some(AiHelperRailAction::Submit(text)) => println!("send {text}"),
///     _ => {}
/// }
/// assert_eq!(state, AiHelperRailState::Expanded);
/// # });
/// ```
pub fn ai_helper_rail(
    ui: &mut Ui,
    t: &Tokens,
    state: AiHelperRailState,
    suggestions: &[&str],
    composer: &mut ChatComposerState,
) -> Option<AiHelperRailAction> {
    let width = match state {
        AiHelperRailState::Hidden => return None,
        AiHelperRailState::CollapsedGlyph => t.studio.kit.rail_collapsed_width,
        AiHelperRailState::Expanded => t.studio.kit.rail_expanded_width,
    };
    ui.scope(|ui| {
        ui.set_max_width(width.min(ui.available_width()));
        match state {
            AiHelperRailState::CollapsedGlyph => collapsed_glyph_rail(ui, t),
            _ => expanded_rail(ui, t, suggestions, composer),
        }
    })
    .inner
}

fn collapsed_glyph_rail(ui: &mut Ui, t: &Tokens) -> Option<AiHelperRailAction> {
    let mut out = None;
    let labels = StudioLabels::get(ui.ctx());
    egui::Frame::new()
        .fill(t.colors.popover)
        .inner_margin(egui::Margin::symmetric(
            (t.spacing.s1_5) as i8,
            (t.spacing.s3) as i8,
        ))
        .show(ui, |ui| {
            let id = ui.scope_id().with("ai_helper_rail");
            crate::a11y::group(ui, id, egui::Role::Complementary, &labels.ai_helper, |ui| {
                ui.vertical_centered(|ui| {
                    let r = icon_button(ui, t, icons::ph::SPARKLE, t.spacing.s6, t.colors.primary)
                        .on_hover_text(&labels.open_ai_helper);
                    crate::a11y::button(&r, &labels.open_ai_helper);
                    crate::a11y::expanded(&r, false);
                    if r.clicked() {
                        out = Some(AiHelperRailAction::Expand);
                    }
                });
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
    let labels = StudioLabels::get(ui.ctx());
    egui::Frame::new()
        .fill(t.colors.popover)
        .stroke(Stroke::new(t.sizes.stroke, t.colors.surface_edge()))
        .inner_margin(egui::Margin::same((t.spacing.s3) as i8))
        .show(ui, |ui| {
            crate::a11y::group(
                ui,
                ui.scope_id().with("ai_helper_rail"),
                egui::Role::Complementary,
                &labels.ai_helper,
                |ui| {
                    // Header, title + collapse + close.
                    crate::theme::row(ui, |ui| {
                        ui.label(icons::icon_text(
                            icons::ph::SPARKLE,
                            t.typography.body,
                            &labels.ai_helper,
                            t.typography.label,
                            t.colors.foreground,
                        ));
                        let end = if crate::theme::is_rtl(ui.ctx()) {
                            Layout::left_to_right(Align::Center)
                        } else {
                            Layout::right_to_left(Align::Center)
                        };
                        ui.with_layout(end, |ui| {
                            let r = icon_button(
                                ui,
                                t,
                                icons::ph::X,
                                t.spacing.s5,
                                t.colors.subtle_foreground,
                            )
                            .on_hover_text(&labels.close_ai_helper);
                            crate::a11y::button(&r, &labels.close_ai_helper);
                            if r.clicked() {
                                out = Some(AiHelperRailAction::Close);
                            }
                            let glyph = crate::theme::directional_icon(
                                ui.ctx(),
                                icons::ph::CARET_DOUBLE_RIGHT,
                            );
                            let r =
                                icon_button(ui, t, glyph, t.spacing.s5, t.colors.subtle_foreground)
                                    .on_hover_text(&labels.collapse_ai_helper);
                            crate::a11y::button(&r, &labels.collapse_ai_helper);
                            crate::a11y::expanded(&r, true);
                            if r.clicked() {
                                out = Some(AiHelperRailAction::Collapse);
                            }
                        });
                    });
                    ui.add_space(t.spacing.s2);
                    ui.label(
                        RichText::new(&labels.ai_helper_welcome)
                            .size(t.typography.small)
                            .color(t.colors.muted_foreground),
                    );
                    ui.add_space(t.spacing.s3);

                    // Suggestion chips, stacked vertically.
                    crate::a11y::group(
                        ui,
                        ui.scope_id().with("ai_helper_suggestions"),
                        egui::Role::List,
                        &labels.suggestions,
                        |ui| {
                            for (i, s) in suggestions.iter().enumerate() {
                                if rail_suggestion(ui, t, s).clicked() {
                                    out = Some(AiHelperRailAction::SuggestionClicked(i));
                                }
                                ui.add_space(t.spacing.s1);
                            }
                        },
                    );

                    // The composer sits at the bottom of the rail. Its own stack
                    // reads top-down, so the bottom-anchored slot is sized from
                    // the card's height on the previous frame.
                    let ctx = ui.ctx().clone();
                    let height_id = ui.scope_id().with("ai_helper_composer_height");
                    let known = ctx
                        .data(|d| d.get_temp::<f32>(height_id))
                        .unwrap_or_else(|| {
                            chat_composer_card_height(t, t.studio.chat_composer_editor_min_height)
                        });
                    ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
                        let width = ui.available_width();
                        let slot = ui.allocate_ui_with_layout(
                            vec2(width, known),
                            Layout::top_down(Align::Min),
                            |ui| {
                                ui.set_width(width);
                                chat_composer(ui, t, composer, &labels.ai_helper_composer_hint)
                            },
                        );
                        let height = slot.response.rect.height();
                        if (height - known).abs() > 0.5 {
                            ctx.data_mut(|d| d.insert_temp(height_id, height));
                            ctx.request_repaint();
                        }
                        if let Some(action) = slot.inner {
                            match action {
                                ComposerAction::Submit(s) => {
                                    out = Some(AiHelperRailAction::Submit(s))
                                }
                                ComposerAction::Stop => out = Some(AiHelperRailAction::Stop),
                                ComposerAction::RemoveAttachment(id) => {
                                    out = Some(AiHelperRailAction::RemoveAttachment(id))
                                }
                                ComposerAction::AttachClicked => {
                                    out = Some(AiHelperRailAction::AttachClicked)
                                }
                            }
                        }
                    });
                },
            )
        });
    out
}

fn rail_suggestion(ui: &mut Ui, t: &Tokens, label: &str) -> Response {
    let h = t.sizes.control_lg - t.spacing.half;
    let (rect, response) = ui.allocate_exact_size(
        crate::focus::target(t, vec2(ui.available_width(), h)),
        Sense::click(),
    );
    crate::focus::ring(ui, &response);
    crate::a11y::describe(&response, egui::Role::Button, label);
    let hv = crate::motion::hover(ui, response.id, response.hovered());
    let fill = lerp_color(t.colors.card, t.colors.card_hover, hv);
    let border = lerp_color(t.colors.border, t.colors.border_strong, hv);
    ui.painter().rect_filled(rect, t.radius.rounding_sm(), fill);
    ui.painter().rect_stroke(
        rect,
        t.radius.rounding_sm(),
        Stroke::new(t.sizes.stroke, border),
        egui::StrokeKind::Inside,
    );
    let (x, anchor) = if crate::theme::is_rtl(ui.ctx()) {
        (rect.right() - t.spacing.s3, egui::Align2::RIGHT_CENTER)
    } else {
        (rect.left() + t.spacing.s3, egui::Align2::LEFT_CENTER)
    };
    ui.painter().text(
        pos2(x, rect.center().y),
        anchor,
        label,
        TextStyle::Body.resolve(ui.style()),
        t.colors.foreground,
    );
    response
}
