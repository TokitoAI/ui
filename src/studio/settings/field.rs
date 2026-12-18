//! The settings field that saves itself, and the status it reports.
use crate::theme::weighted_galley;
use crate::{icons, Tokens};
use egui::{pos2, vec2, Align, Color32, Rect, Response, Sense, Stroke, StrokeKind, Ui, UiBuilder};
use std::hash::Hash;
use web_time::Instant;

/// What an [`inline_text_field`] says about its value.
///
/// ```
/// # use tokito_ui::studio::FieldStatus;
/// let status = FieldStatus::Invalid("Use at most 40 characters.");
/// assert_eq!(status.message(), Some("Use at most 40 characters."));
/// assert_eq!(FieldStatus::Idle.message(), None);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum FieldStatus<'a> {
    /// Nothing to report: the plain field.
    Idle,
    /// A trailing spinner and "Saving".
    Saving,
    /// A trailing check and "Saved", fading out two seconds after `Instant`.
    Saved(Instant),
    /// A `destructive` border and ring, and the message under the row. The
    /// value was not sent.
    Invalid(&'a str),
    /// The save did not go through (the network or the server, not the
    /// person's doing): a normal border and a `warning` glyph in the field; the
    /// message goes under the row in `warning` ([`SettingsRow::warning`](crate::studio::SettingsRow::warning)). The
    /// typed value is kept.
    Failed(&'a str),
}

impl<'a> FieldStatus<'a> {
    /// The message to show under the field's row, for `Invalid` and `Failed`.
    pub fn message(&self) -> Option<&'a str> {
        match self {
            FieldStatus::Invalid(m) | FieldStatus::Failed(m) => Some(m),
            _ => None,
        }
    }
}

/// A single-line field that saves itself (no Save button): 32 tall,
/// `radius_sm`, `background` fill. Hover → `border_strong`; focus → `primary` border
/// plus a 3 pt `primary_soft` ring; `Invalid` → a `destructive` border and ring;
/// `Failed` → a `warning` glyph in the field and no danger styling. `status`
/// draws the trailing state inside the field; a message goes in the row
/// ([`SettingsRow::error`](crate::studio::SettingsRow::error) for `Invalid`, [`SettingsRow::warning`](crate::studio::SettingsRow::warning) for
/// `Failed`), not under the field. The *caller* decides when to
/// commit (Enter, or focus lost) and handles Escape: while the field has focus
/// an enclosing modal does not close on Escape, so the caller reverts the text
/// and calls `response.surrender_focus()`. Returns the text edit's response.
///
/// `width` is the field's width in points. `hint` is the placeholder text.
/// `id_source` keys the text edit and must be stable.
///
/// ```
/// # use tokito_ui::{studio::{inline_text_field, FieldStatus}, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// let mut name = String::from("Ada");
/// let r = inline_text_field(ui, &t, "display_name", &mut name, "Display name", 240.0, FieldStatus::Idle);
/// if r.lost_focus() {
///     // Save `name`, then show FieldStatus::Saving and FieldStatus::Saved.
/// }
/// # });
/// ```
///
/// # Keyboard
///
/// It is a normal text edit. While it has focus it claims Escape (see
/// [`claim_escape`](crate::keyboard::claim_escape)), so an enclosing modal
/// does not close; the caller decides what Escape and Enter mean. While an
/// input method is composing, Enter is left to it.
///
/// # Accessibility
///
/// The text edit is named by `hint`, or by the `value` label when `hint` is
/// empty. It is marked invalid while the status is `Invalid` and busy while
/// it is `Saving`.
pub fn inline_text_field(
    ui: &mut Ui,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    value: &mut String,
    hint: &str,
    width: f32,
    status: FieldStatus<'_>,
) -> Response {
    let id = egui::Id::unique(id_source);
    let (rect, _) = ui.allocate_exact_size(vec2(width, t.spacing.s6), Sense::hover());
    let focused = ui.memory(|m| m.has_focus(id));
    if focused {
        crate::keyboard::claim_escape(ui.ctx(), id);
    }
    let hovered = ui.is_enabled() && ui.rect_contains_pointer(rect);
    let invalid = matches!(status, FieldStatus::Invalid(_));
    let r = t.radius.rounding_sm();
    if invalid {
        let ring = t.colors.destructive.gamma_multiply(t.opacity.invalid_ring);
        ui.painter().rect_stroke(
            rect,
            r,
            Stroke::new(t.spacing.s1 - t.sizes.stroke, ring),
            StrokeKind::Outside,
        );
    }
    ui.painter().rect_filled(rect, r, t.colors.background);
    let border = if invalid {
        t.colors.destructive
    } else if focused {
        t.colors.primary
    } else if hovered {
        t.colors.border_strong
    } else {
        t.colors.border
    };
    ui.painter().rect_stroke(
        rect,
        r,
        Stroke::new(t.sizes.stroke, border),
        StrokeKind::Inside,
    );

    let labels = crate::studio::labels::StudioLabels::get(ui.ctx());
    // Trailing state, inside the field at its end edge, laid out from there
    // toward the start edge.
    let rtl = crate::theme::is_rtl(ui.ctx());
    let pad = t.spacing.s2_5;
    let mut run = crate::theme::Run::new(!rtl, rect, pad);
    let first = run.x();
    let glyph_align = if rtl {
        egui::Align2::LEFT_CENTER
    } else {
        egui::Align2::RIGHT_CENTER
    };
    let trail = |ui: &mut Ui,
                 run: &mut crate::theme::Run,
                 glyph: Option<&str>,
                 text: &str,
                 ink: Color32| {
        let g = weighted_galley(
            ui,
            text,
            t.typography.small,
            t.typography.weight_regular,
            ink,
        );
        let w = g.size().x;
        ui.painter().galley(
            pos2(run.left(w), rect.center().y - g.size().y / 2.0),
            g,
            ink,
        );
        run.advance(w);
        if let Some(glyph) = glyph {
            run.advance(t.spacing.s1);
            ui.painter().text(
                pos2(run.x(), rect.center().y),
                glyph_align,
                glyph,
                icons::font(t.sizes.icon_sm),
                ink,
            );
            run.advance(t.spacing.s3);
        }
    };
    match status {
        FieldStatus::Saving => {
            trail(
                ui,
                &mut run,
                None,
                &labels.saving,
                t.colors.subtle_foreground,
            );
            run.advance(t.spacing.s1);
            let sp = Rect::from_center_size(
                pos2(
                    run.x() + if rtl { t.spacing.s1_5 } else { -t.spacing.s1_5 },
                    rect.center().y,
                ),
                vec2(t.spacing.s3, t.spacing.s3),
            );
            crate::components::paint_spinner(ui, t, sp.center(), t.sizes.icon_sm, t.colors.primary);
            run.advance(t.spacing.s3);
        }
        FieldStatus::Saved(since) => {
            let age = since.elapsed();
            let visible = age < t.studio.saved_duration;
            let a = crate::motion::animate(ui.ctx(), id.with("saved_fade"), visible, t.motion.slow);
            if visible {
                ui.ctx()
                    .request_repaint_after(t.studio.saved_duration - age);
            }
            if a > 0.0 {
                trail(
                    ui,
                    &mut run,
                    Some(icons::ph::CHECK),
                    &labels.saved,
                    t.colors.success.gamma_multiply(a),
                );
            }
        }
        FieldStatus::Failed(_) => {
            ui.painter().text(
                pos2(run.x(), rect.center().y),
                glyph_align,
                icons::ph::WARNING_CIRCLE,
                icons::font(t.sizes.icon_base),
                t.colors.warning,
            );
            run.advance(t.spacing.s3_5);
        }
        FieldStatus::Idle | FieldStatus::Invalid(_) => {}
    }

    // The text edit takes the rest, from the start edge up to the trailing state.
    let mut edit_end = run;
    if edit_end.x() != first {
        edit_end.advance(t.spacing.s1_5);
    }
    let edit_rect = if rtl {
        Rect::from_min_max(
            pos2(edit_end.x().min(rect.right() - t.spacing.s7), rect.top()),
            pos2(rect.right() - pad, rect.bottom()),
        )
    } else {
        Rect::from_min_max(
            pos2(rect.left() + pad, rect.top()),
            pos2(edit_end.x().max(rect.left() + t.spacing.s7), rect.bottom()),
        )
    };
    // Centre the capitals, not the line box: the line box reserves room for
    // descenders, which sits the ink about a pixel high.
    let probe = ui.fonts_mut(|f| {
        f.layout_no_wrap(
            "H".to_owned(),
            egui::FontId::proportional(t.typography.label),
            egui::Color32::PLACEHOLDER,
        )
    });
    let line_top = edit_rect.center().y - probe.size().y / 2.0;
    let edit_rect = edit_rect.translate(vec2(
        0.0,
        rect.center().y - crate::theme::cap_center_y(&probe, pos2(0.0, line_top)),
    ));
    let mut edit_ui = ui.new_child(
        UiBuilder::new()
            .max_rect(edit_rect)
            .layout(crate::theme::horizontal(ui.ctx(), Align::Center)),
    );
    edit_ui.set_clip_rect(edit_rect.intersect(ui.clip_rect()));
    let mut edit = crate::keyboard::guard_enter(ui.ctx(), egui::TextEdit::singleline(value));
    edit = edit.align(if rtl {
        egui::Align2::RIGHT_CENTER
    } else {
        egui::Align2::LEFT_CENTER
    });
    let response = edit_ui.add(
        edit.clip_text(true)
            .id(id)
            .font(egui::FontId::proportional(t.typography.label))
            .hint_text(
                egui::RichText::new(hint)
                    .size(t.typography.label)
                    .color(t.colors.muted_foreground),
            )
            .frame(egui::Frame::NONE)
            .min_size(edit_rect.size())
            .desired_width(edit_rect.width()),
    );
    crate::a11y::node(&response, |n| {
        n.set_label(if hint.is_empty() {
            labels.value.as_str()
        } else {
            hint
        })
    });
    if matches!(status, FieldStatus::Invalid(_)) {
        crate::a11y::invalid(&response);
    }
    if matches!(status, FieldStatus::Saving) {
        crate::a11y::busy(&response);
    }
    crate::focus::ring_at(ui, &response, rect);
    response
}
