use super::card::card_count_id;
use crate::theme::{text_format, weighted_galley, W_REGULAR};
use crate::Tokens;
use egui::{pos2, vec2, Align, Layout, Rect, Sense, Stroke, Ui, UiBuilder};

/// One line of [`settings_facts`].
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
#[must_use]
pub struct Fact<'a> {
    pub label: &'a str,
    pub value: &'a str,
    /// The value is an identifier (a hash, a UUID): set in the monospace face.
    pub mono: bool,
}

impl<'a> Fact<'a> {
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

const FACT_MIN_H: f32 = crate::studio::tokens::metrics::FACT_MIN_H;

/// A value column narrower than this goes under its label instead.
const STACK_BELOW_W: f32 = crate::studio::tokens::metrics::STACK_BELOW_W;

/// Compact key/value lines inside a [`settings_card`](crate::studio::settings_card): the label 13 in
/// `text_2` on the left, the value 13 in `text` right-aligned (wrapping when
/// long), at least 34 tall, 16 side padding and no hairline between facts. A
/// hairline separates the block from any row above it. For data that is read,
/// not edited; use [`settings_row`](crate::studio::settings_row) for anything with a control.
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
            Stroke::new(t.sizes.stroke, t.colors.border),
        );
    }
    ui.add_space(t.spacing.s1_5);
    for fact in facts {
        let label = weighted_galley(
            ui,
            fact.label,
            t.typography.label,
            W_REGULAR,
            t.colors.subtle_foreground,
        );
        let side_w = ui.available_width() - t.spacing.s6 - label.size().x - t.spacing.s4;
        // Under about 120 pt the value goes under its label, at full width.
        let stacked = side_w < STACK_BELOW_W;
        let value_w = if stacked {
            ui.available_width() - t.spacing.s6
        } else {
            side_w
        }
        .max(t.spacing.s7);
        let mut format = text_format(t.typography.label, t.colors.foreground, W_REGULAR);
        if fact.mono {
            format.font_id = egui::FontId::monospace(t.typography.compact);
        }
        let mut job = egui::text::LayoutJob::single_section(fact.value.to_owned(), format);
        job.wrap.max_width = value_w;
        let value = ui.fonts_mut(|f| f.layout_job(job));
        let h = if stacked {
            (value.size().y + label.size().y + t.spacing.half + t.spacing.s3_5).max(FACT_MIN_H)
        } else {
            (value.size().y + t.spacing.s3_5).max(FACT_MIN_H)
        };
        let (rect, response) =
            ui.allocate_exact_size(vec2(ui.available_width(), h), Sense::hover());
        response.widget_info(|| crate::a11y::labelled(egui::Role::Label, true, fact.label));

        let (label_pos, value_min) = if stacked {
            let top = rect.top() + (t.spacing.s2 - t.sizes.stroke);
            (
                pos2(rect.left() + t.spacing.s4, top),
                pos2(
                    rect.left() + t.spacing.s4,
                    top + label.size().y + t.spacing.half,
                ),
            )
        } else {
            let top = rect.center().y - value.size().y / 2.0;
            (
                // The label sits on the value's first line.
                pos2(rect.left() + t.spacing.s4, top),
                pos2(rect.right() - t.spacing.s4 - value.size().x, top),
            )
        };
        let value_rect = Rect::from_min_size(value_min, value.size());
        if fact.mono {
            // An identifier can be selected and copied. A child ui, so the
            // row's cursor is not moved; its lines are left-aligned in the
            // block, which sits flush right when the value is on the label's
            // line.
            let wrap_rect = Rect::from_min_max(
                value_rect.min,
                pos2(
                    value_rect.max.x + t.spacing.s1_5,
                    value_rect.max.y + t.spacing.s5,
                ),
            );
            let mut child = ui.new_child(
                UiBuilder::new()
                    .max_rect(wrap_rect)
                    .layout(Layout::top_down(Align::Min)),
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
                .widget_info(|| crate::a11y::labelled(egui::Role::Label, true, fact.value));
            ui.painter()
                .galley(value_rect.min, value, t.colors.foreground);
        }
        ui.painter()
            .galley(label_pos, label, t.colors.subtle_foreground);
    }
    ui.add_space(t.spacing.s1_5);
}
