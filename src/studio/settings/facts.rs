//! Read-only key/value lines for a settings card.
use super::card::card_count_id;
use crate::theme::{text_format, weighted_galley};
use crate::Tokens;
use egui::{pos2, vec2, Rect, Sense, Stroke, Ui, UiBuilder};

/// One line of [`settings_facts`]. Build it with [`Fact::new`] or [`Fact::mono`].
///
/// ```
/// # use tokito_ui::studio::Fact;
/// let plan = Fact::new("Plan", "Pro");
/// let id = Fact::mono("Organization ID", "org_01HZX3");
/// assert!(!plan.mono && id.mono);
/// ```
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
#[must_use]
pub struct Fact<'a> {
    /// The fact's name, on the left.
    pub label: &'a str,
    /// The fact's value, right-aligned.
    pub value: &'a str,
    /// The value is an identifier (a hash, a UUID): set in the monospace face.
    pub mono: bool,
}

impl<'a> Fact<'a> {
    /// A fact whose value is plain text.
    pub fn new(label: &'a str, value: &'a str) -> Self {
        Self {
            label,
            value,
            mono: false,
        }
    }

    /// An identifier value, in monospace.
    pub fn mono(label: &'a str, value: &'a str) -> Self {
        Self {
            mono: true,
            ..Self::new(label, value)
        }
    }
}

/// Compact key/value lines inside a [`settings_card`](crate::studio::settings_card): the label 13 in
/// `subtle_foreground` on the left, the value 13 in `foreground` right-aligned (wrapping when
/// long), at least 34 tall, 16 side padding and no hairline between facts. A
/// hairline separates the block from any row above it. For data that is read,
/// not edited; use [`settings_row`](crate::studio::settings_row) for anything with a control.
///
/// When the room beside the label is under about 120 pt the value moves
/// under its label at full width. The whole block counts as one row of the card.
///
/// ```
/// # use tokito_ui::{studio::{settings_card, settings_facts, Fact}, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// settings_card(ui, &t, |ui| {
///     settings_facts(ui, &t, &[
///         Fact::new("Plan", "Pro"),
///         Fact::mono("Organization ID", "org_01HZX3"),
///     ]);
/// });
/// # });
/// ```
///
/// # Accessibility
///
/// Each label is reported as a term and a plain value as its definition. A
/// `mono` value is selectable text, so it can be copied.
pub fn settings_facts(ui: &mut Ui, t: &Tokens, facts: &[Fact<'_>]) {
    let card = ui.scope_id();
    // The block counts as one row, so a row after it keeps its hairline.
    let above = ui.data_mut(|d| {
        let n = d.get_temp_mut_or_default::<usize>(card_count_id(card));
        let before = *n;
        *n += 1;
        before
    });
    if above > 0 {
        let w = ui.available_width();
        let (rect, _) = ui.allocate_exact_size(vec2(w, t.sizes.stroke), Sense::hover());
        ui.painter().hline(
            rect.left()..=rect.right(),
            rect.center().y,
            Stroke::new(t.sizes.stroke, t.colors.surface_edge()),
        );
    }
    ui.add_space(t.spacing.s1_5);
    for fact in facts {
        let label = weighted_galley(
            ui,
            fact.label,
            t.typography.label,
            t.typography.weight_regular,
            t.colors.subtle_foreground,
        );
        let side_w = ui.available_width() - t.spacing.s6 - label.size().x - t.spacing.s4;
        // Under about 120 pt the value goes under its label, at full width.
        let stacked = side_w < t.studio.fact_stack_width;
        let value_w = if stacked {
            ui.available_width() - t.spacing.s6
        } else {
            side_w
        }
        .max(t.spacing.s7);
        let mut format = text_format(
            t.typography.label,
            t.colors.foreground,
            t.typography.weight_regular,
        );
        if fact.mono {
            format.font_id = egui::FontId::monospace(t.typography.compact);
        }
        let mut job = egui::text::LayoutJob::single_section(fact.value.to_owned(), format);
        job.wrap.max_width = value_w;
        let value = ui.fonts_mut(|f| f.layout_job(job));
        let h = if stacked {
            (value.size().y + label.size().y + t.spacing.half + t.spacing.s3_5)
                .max(t.studio.fact_min_height)
        } else {
            (value.size().y + t.spacing.s3_5).max(t.studio.fact_min_height)
        };
        let (rect, response) =
            ui.allocate_exact_size(vec2(ui.available_width(), h), Sense::hover());
        response.widget_info(|| crate::a11y::labelled(egui::Role::Term, true, fact.label));

        let rtl = crate::theme::is_rtl(ui.ctx());
        let label_x = crate::theme::start_x(rtl, rect, t.spacing.s4, label.size().x);
        let (label_pos, value_min) = if stacked {
            let top = rect.top() + (t.spacing.s2 - t.sizes.stroke);
            (
                pos2(label_x, top),
                pos2(
                    crate::theme::start_x(rtl, rect, t.spacing.s4, value.size().x),
                    top + label.size().y + t.spacing.half,
                ),
            )
        } else {
            let top = rect.center().y - value.size().y / 2.0;
            (
                // The label sits on the value's first line.
                pos2(label_x, top),
                pos2(
                    crate::theme::end_x(rtl, rect, t.spacing.s4, value.size().x),
                    top,
                ),
            )
        };
        let value_rect = Rect::from_min_size(value_min, value.size());
        if fact.mono {
            // An identifier can be selected and copied. A child ui, so the
            // row's cursor is not moved; its lines start at the start edge of
            // the block, which sits flush at the end edge when the value is on
            // the label's line.
            let wrap_rect = Rect::from_min_max(
                pos2(
                    value_rect.min.x - if rtl { t.spacing.s1_5 } else { 0.0 },
                    value_rect.min.y,
                ),
                pos2(
                    value_rect.max.x + if rtl { 0.0 } else { t.spacing.s1_5 },
                    value_rect.max.y + t.spacing.s5,
                ),
            );
            let mut child = ui.new_child(
                UiBuilder::new()
                    .max_rect(wrap_rect)
                    .layout(crate::theme::vertical(ui.ctx())),
            );
            child.add(
                egui::Label::new(
                    egui::RichText::new(fact.value)
                        .monospace()
                        .size(t.typography.compact)
                        .color(t.colors.foreground),
                )
                .selectable(true)
                .wrap_mode(egui::TextWrapMode::Wrap),
            );
        } else {
            // Named for assistive tech (and tests), like the label.
            ui.interact(value_rect, response.id.with("value"), Sense::hover())
                .widget_info(|| crate::a11y::labelled(egui::Role::Definition, true, fact.value));
            ui.painter()
                .galley(value_rect.min, value, t.colors.foreground);
        }
        ui.painter()
            .galley(label_pos, label, t.colors.subtle_foreground);
    }
    ui.add_space(t.spacing.s1_5);
}
