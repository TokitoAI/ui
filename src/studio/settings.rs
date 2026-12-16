//! Settings-page building blocks: a page title, section labels, grouped
//! cards of label-left / control-right rows, footnotes, a neutral pill and an
//! autosaving inline text field.
//!
//! A page is `settings_page` → (`settings_section` → `settings_card` →
//! `settings_row`…, `settings_footnote`)…. Every row carries real data or a
//! real control; there is no explanatory filler paragraph.
//!
//! The primitives allocate exact sizes and add their own gaps, so they expect
//! zero vertical item spacing; [`settings_page`] sets that up.

use crate::components::hover_t;
use crate::studio::account::{paint_avatar, paint_provider_mark, ProviderMark};
use crate::theme::{text_format, weighted_galley, W_MEDIUM, W_REGULAR, W_SEMIBOLD};
use crate::{icons, Tokens};
use egui::{
    pos2, vec2, Align, Color32, CornerRadius, Layout, Rect, Response, Sense, Stroke, StrokeKind,
    Ui, UiBuilder,
};
use std::hash::Hash;
use std::sync::Arc;
use std::time::Instant;

/// Regular text for a wrapping paragraph (a row description, a gate's body):
/// `size` on a 1.4 line, so two or three lines don't read cramped.
pub(crate) fn para_format(size: f32, color: Color32) -> egui::text::TextFormat {
    egui::text::TextFormat {
        line_height: Some((size * 1.4).round()),
        ..text_format(size, color, W_REGULAR)
    }
}

/// A one-line-or-wrapped galley of `text` for the given format.
fn fit_galley(
    ui: &Ui,
    text: &str,
    fmt: egui::text::TextFormat,
    max_w: f32,
    max_rows: usize,
) -> Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::single_section(text.to_owned(), fmt);
    job.wrap.max_width = max_w.max(1.0);
    job.wrap.max_rows = max_rows;
    job.wrap.break_anywhere = max_rows == 1;
    ui.fonts_mut(|f| f.layout_job(job))
}

/// A settings page: the title ("Account", 18 / 600, 20 below) and `add_contents`
/// with vertical item spacing zeroed, so the primitives below set every gap.
pub fn settings_page<R>(
    ui: &mut Ui,
    t: &Tokens,
    title: &str,
    add_contents: impl FnOnce(&mut Ui) -> R,
) -> R {
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        let g = weighted_galley(ui, title, t.icon_button, W_SEMIBOLD, t.text);
        let (rect, response) =
            ui.allocate_exact_size(vec2(ui.available_width(), g.size().y), Sense::hover());
        response.widget_info(|| crate::a11y::labeled(egui::Role::Label, true, title));
        ui.painter().galley(rect.min, g, t.text);
        ui.add_space(t.space_4_5);
        add_contents(ui)
    })
    .inner
}

/// A section label, 13 / 600, with 8 below and **24 above**. Use
/// [`settings_section_first`] for the first section under the page title.
pub fn settings_section(ui: &mut Ui, t: &Tokens, title: &str) {
    ui.add_space(t.space_5);
    settings_section_first(ui, t, title);
}

/// [`settings_section`] with nothing above it.
pub fn settings_section_first(ui: &mut Ui, t: &Tokens, title: &str) {
    let g = weighted_galley(ui, title, t.typography.label, W_SEMIBOLD, t.text);
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), g.size().y), Sense::hover());
    response.widget_info(|| crate::a11y::labeled(egui::Role::Label, true, title));
    ui.painter().galley(rect.min, g, t.text);
    ui.add_space(t.space_2);
}

/// [`settings_section`] with a quiet note on the right of the label row, 12
/// in `text_2` ("Charged monthly in INR").
pub fn settings_section_note(ui: &mut Ui, t: &Tokens, title: &str, note: &str) {
    ui.add_space(t.space_5);
    let g = weighted_galley(ui, title, t.typography.label, W_SEMIBOLD, t.text);
    let ng = weighted_galley(ui, note, t.typography.small, W_REGULAR, t.text_2);
    let h = g.size().y.max(ng.size().y).max(t.icon_button);
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), h), Sense::hover());
    response.widget_info(|| crate::a11y::labeled(egui::Role::Label, true, title));
    ui.painter().galley(
        pos2(rect.left(), rect.center().y - g.size().y / 2.0),
        g,
        t.text,
    );
    let nr = Rect::from_min_size(
        pos2(
            rect.right() - ng.size().x,
            rect.center().y - ng.size().y / 2.0,
        ),
        ng.size(),
    );
    ui.interact(nr, response.id.with("note"), Sense::hover())
        .widget_info(|| crate::a11y::labeled(egui::Role::Label, true, note));
    ui.painter().galley(nr.min, ng, t.text_2);
    ui.add_space(t.space_2);
}

/// A small note under a card: 12 in `text_2`, wrapping, 8 above.
pub fn settings_footnote(ui: &mut Ui, t: &Tokens, text: &str) {
    ui.add_space(t.space_2);
    let g = fit_galley(
        ui,
        text,
        text_format(t.typography.small, t.text_2, W_REGULAR),
        ui.available_width() - t.space_1,
        usize::MAX,
    );
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), g.size().y), Sense::hover());
    response.widget_info(|| crate::a11y::labeled(egui::Role::Label, true, text));
    ui.painter()
        .galley(rect.min + vec2(t.space_half, 0.0), g, t.text_2);
}

fn card_count_id(card: egui::Id) -> egui::Id {
    card.with("settings_row_count")
}

fn card_total_id(card: egui::Id) -> egui::Id {
    card.with("settings_row_total")
}

/// Claim the next row slot of the [`settings_card`] `ui` is in: the card's
/// id, the row's index, and whether it was the card's last row last frame.
/// Every row-like primitive in a card calls this once, so hairlines and the
/// hover corners stay right when rows of different kinds mix.
pub(crate) fn next_card_row(ui: &Ui) -> (egui::Id, usize, bool) {
    let card = ui.scope_id();
    let idx = ui.data_mut(|d| {
        let n = d.get_temp_mut_or_default::<usize>(card_count_id(card));
        let i = *n;
        *n += 1;
        i
    });
    let is_last = ui
        .data(|d| d.get_temp::<usize>(card_total_id(card)))
        .is_some_and(|total| idx + 1 == total);
    (card, idx, is_last)
}

/// A card for rows: `card` fill, 1 px `border`, `radius_md`, no padding (each
/// [`settings_row`] pads itself and draws the hairline above it). Rows must
/// be direct children of `add_contents`' ui.
pub fn settings_card<R>(ui: &mut Ui, t: &Tokens, add_contents: impl FnOnce(&mut Ui) -> R) -> R {
    // Each card keys its row state by its own id: two cards on a page must
    // not share it (sibling frames' ui ids are not unique).
    let key = ui.next_auto_id();
    ui.push_id(key, |ui| {
        egui::Frame::new()
            .fill(t.card)
            .stroke(Stroke::new(t.stroke, t.border))
            .corner_radius(t.rounding_md())
            .inner_margin(egui::Margin::ZERO)
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = 0.0;
                let card = ui.scope_id();
                ui.data_mut(|d| d.insert_temp(card_count_id(card), 0usize));
                let out = add_contents(ui);
                let n = ui
                    .data(|d| d.get_temp::<usize>(card_count_id(card)))
                    .unwrap_or(0);
                ui.data_mut(|d| d.insert_temp(card_total_id(card), n));
                out
            })
            .inner
    })
    .inner
}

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

const FACT_MIN_H: f32 = 34.0;

/// A value column narrower than this goes under its label instead.
const STACK_BELOW_W: f32 = 120.0;

/// Compact key/value lines inside a [`settings_card`]: the label 13 in
/// `text_2` on the left, the value 13 in `text` right-aligned (wrapping when
/// long), at least 34 tall, 16 side padding and no hairline between facts. A
/// hairline separates the block from any row above it. For data that is read,
/// not edited; use [`settings_row`] for anything with a control.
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
        let (rect, _) = ui.allocate_exact_size(vec2(w, t.stroke), Sense::hover());
        ui.painter().hline(
            rect.left()..=rect.right(),
            rect.center().y,
            Stroke::new(t.stroke, t.border_soft),
        );
    }
    ui.add_space(t.space_1_5);
    for fact in facts {
        let label = weighted_galley(ui, fact.label, t.typography.label, W_REGULAR, t.text_2);
        let side_w = ui.available_width() - t.space_6 - label.size().x - t.space_4;
        // Under about 120 pt the value goes under its label, at full width.
        let stacked = side_w < STACK_BELOW_W;
        let value_w = if stacked {
            ui.available_width() - t.space_6
        } else {
            side_w
        }
        .max(t.space_7);
        let mut format = text_format(t.typography.label, t.text, W_REGULAR);
        if fact.mono {
            format.font_id = egui::FontId::monospace(t.typography.compact);
        }
        let mut job = egui::text::LayoutJob::single_section(fact.value.to_owned(), format);
        job.wrap.max_width = value_w;
        let value = ui.fonts_mut(|f| f.layout_job(job));
        let h = if stacked {
            (value.size().y + label.size().y + t.space_half + t.space_3_5).max(FACT_MIN_H)
        } else {
            (value.size().y + t.space_3_5).max(FACT_MIN_H)
        };
        let (rect, response) =
            ui.allocate_exact_size(vec2(ui.available_width(), h), Sense::hover());
        response.widget_info(|| crate::a11y::labeled(egui::Role::Label, true, fact.label));

        let (label_pos, value_min) = if stacked {
            let top = rect.top() + (t.space_2 - t.stroke);
            (
                pos2(rect.left() + t.space_4, top),
                pos2(rect.left() + t.space_4, top + label.size().y + t.space_half),
            )
        } else {
            let top = rect.center().y - value.size().y / 2.0;
            (
                // The label sits on the value's first line.
                pos2(rect.left() + t.space_4, top),
                pos2(rect.right() - t.space_4 - value.size().x, top),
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
                pos2(value_rect.max.x + t.space_1_5, value_rect.max.y + t.space_5),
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
                        .color(t.text),
                )
                .selectable(true)
                .wrap_mode(egui::TextWrapMode::Wrap),
            );
        } else {
            // Named for assistive tech (and tests), like the label.
            ui.interact(value_rect, response.id.with("value"), Sense::hover())
                .widget_info(|| crate::a11y::labeled(egui::Role::Label, true, fact.value));
            ui.painter().galley(value_rect.min, value, t.text);
        }
        ui.painter().galley(label_pos, label, t.text_2);
    }
    ui.add_space(t.space_1_5);
}

/// The leading visual of a [`SettingsRow`].
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
pub enum Leading<'a> {
    /// A round [`avatar`](crate::components::avatar()) of `diameter`: its colour
    /// from `seed` (the email), its initials from `name` (the display name, or
    /// the email when there is none). `picture`, when the caller has loaded
    /// one, replaces the initials.
    Avatar {
        seed: &'a str,
        name: &'a str,
        diameter: f32,
        picture: Option<crate::studio::account::AvatarPicture>,
    },
    /// A 32 pt tile (radius 8, `bg` fill, 1 px `border`) holding a 16 pt
    /// Phosphor glyph in `text_2`.
    Glyph(&'a str),
    /// A 32 pt tile holding a sign-in provider's mark.
    Provider(ProviderMark),
    /// The Tokito brand tile, `side` pt square.
    Brand(f32),
    /// A [`plan_icon`](crate::brand::plan_icon) `size` pt tall, no tile: 28 in
    /// a plan row, 24 in the Team row.
    Plan {
        icon: crate::brand::PlanIcon,
        size: f32,
    },
}

impl Leading<'_> {
    /// The leading visual's height.
    fn size(&self) -> f32 {
        match self {
            Leading::Avatar { diameter, .. } => *diameter,
            Leading::Glyph(_) | Leading::Provider(_) => 32.0,
            Leading::Brand(side) => *side,
            Leading::Plan { size, .. } => *size,
        }
    }

    /// The leading visual's width.
    fn width(&self) -> f32 {
        match self {
            Leading::Plan { size, .. } => crate::brand::plan_icon_width(*size),
            other => other.size(),
        }
    }
}

/// A status pill beside a [`SettingsRow`]'s label (see [`row_badge`]).
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
#[must_use]
pub struct RowBadge<'a> {
    pub kind: crate::components::BannerKind,
    pub text: &'a str,
    /// A 10 pt spinner inside the pill, before the text: the one animated
    /// thing on a row that is waiting for something ("Activating").
    pub spinner: bool,
}

impl<'a> RowBadge<'a> {
    /// A stationary status badge.
    pub fn new(kind: crate::components::BannerKind, text: &'a str) -> Self {
        Self {
            kind,
            text,
            spinner: false,
        }
    }
}

/// What a [`settings_row`] shows on its left.
#[derive(Clone, Copy, Debug, Default)]
#[non_exhaustive]
#[must_use]
pub struct SettingsRow<'a> {
    pub label: &'a str,
    /// A wrapping description under the label, 12 in `text_2`.
    pub description: Option<&'a str>,
    /// The whole row is a button: `row_hover` on hover and a trailing caret.
    pub clickable: bool,
    pub leading: Option<Leading<'a>>,
    /// An identity row: taller (68), the label at 14 / 600.
    pub prominent: bool,
    /// A problem with the row's value, in `danger` under the description,
    /// left-aligned with the label (see [`FieldStatus::message`]).
    pub error: Option<&'a str>,
    /// A problem that is not the person's doing (a failed save), in `warning`,
    /// placed like `error`. `error` wins when both are set.
    pub warning: Option<&'a str>,
    /// A clickable row that opens or closes what follows it: its caret points
    /// down while `Some(true)` and right while `Some(false)`.
    pub expanded: Option<bool>,
    /// A status pill after the label, 8 pt to its right.
    pub badge: Option<RowBadge<'a>>,
    /// The start of the description in `warning`, the rest following in
    /// `text_2` on the same line ("12 expire on Wed, Dec 16. The other …").
    /// For a time-bound fact the person should act on; a problem with the
    /// value goes in `error` or `warning`.
    pub description_lead: Option<&'a str>,
    /// Keep the control centred in the row's resting height (56, or 68 when
    /// `prominent`) however tall the row grows. For a confirm that replaces a
    /// trigger: its buttons stay exactly where the trigger was, so a
    /// double-click on the trigger lands on the button in its slot.
    pub control_at_rest: bool,
}

/// One row of a [`settings_card`]: leading visual, label and description on
/// the left, the control `add_control` lays out right-aligned and vertically
/// centred. At least 56 pt tall; a hairline above every row but the first.
/// Returns the row's response (a click when `clickable`).
///
/// The row's height follows its content from the previous frame (immediate
/// mode lays the control out after the row is sized), so a row that grows
/// settles in one extra frame.
pub fn settings_row(
    ui: &mut Ui,
    t: &Tokens,
    row: SettingsRow<'_>,
    add_control: impl FnOnce(&mut Ui),
) -> Response {
    let (card, idx, is_last) = next_card_row(ui);

    let min_h = if row.prominent { 68.0 } else { t.row_height_lg };
    let id = card.with(("settings_row", idx));
    let prev_h = ui.data(|d| d.get_temp::<f32>(id)).unwrap_or(min_h);
    let h = prev_h.max(min_h);
    let sense = if row.clickable {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(
        crate::focus::target(t, vec2(ui.available_width(), h)),
        sense,
    );
    crate::focus::ring(ui, t, &response);
    response.widget_info(|| {
        crate::a11y::labeled(
            if row.clickable {
                egui::Role::Button
            } else {
                egui::Role::Label
            },
            ui.is_enabled(),
            row.label,
        )
    });

    if idx > 0 {
        ui.painter().hline(
            rect.left()..=rect.right(),
            rect.top() + 0.5,
            Stroke::new(t.stroke, t.border_soft),
        );
    }
    if row.clickable {
        let hv = hover_t(ui, response.id, response.hovered());
        if hv > 0.001 {
            let inner_r = (t.radius_md - 1.0) as u8;
            let radius = CornerRadius {
                nw: if idx == 0 { inner_r } else { 0 },
                ne: if idx == 0 { inner_r } else { 0 },
                sw: if is_last { inner_r } else { 0 },
                se: if is_last { inner_r } else { 0 },
            };
            ui.painter()
                .rect_filled(rect, radius, t.row_hover.gamma_multiply(hv));
        }
        if response.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
    }

    let mut inner = rect.shrink2(vec2(t.space_4, t.space_2_5));
    if row.clickable {
        ui.painter().text(
            pos2(inner.right() - (t.space_2 - t.stroke), rect.center().y),
            egui::Align2::CENTER_CENTER,
            if row.expanded == Some(true) {
                icons::ph::CARET_DOWN
            } else {
                icons::ph::CARET_RIGHT
            },
            icons::font(t.icon_base),
            t.text_3,
        );
        inner.max.x -= t.space_3_5 + t.space_2;
    }

    // The control, from the right edge leftwards.
    let ctl_area = if row.control_at_rest {
        Rect::from_min_max(
            pos2(inner.left(), rect.top() + t.space_2_5),
            pos2(inner.right(), rect.top() + min_h - t.space_2_5),
        )
    } else {
        inner
    };
    let mut ctl = ui.new_child(
        UiBuilder::new()
            .max_rect(ctl_area)
            .layout(Layout::right_to_left(Align::Center)),
    );
    add_control(&mut ctl);
    let ctl_rect = ctl.min_rect();
    let left_limit = if ctl_rect.width() > 0.0 {
        ctl_rect.left() - t.space_3
    } else {
        inner.right()
    };

    // The leading visual, then the text stack.
    let mut text_x = inner.left();
    let mut lead_h = 0.0;
    if let Some(lead) = row.leading {
        let side = lead.size();
        let w = lead.width();
        lead_h = side;
        let lead_rect =
            Rect::from_center_size(pos2(inner.left() + w / 2.0, rect.center().y), vec2(w, side));
        paint_leading(ui, t, lead, lead_rect);
        text_x += w + t.space_3;
    }
    let text_w = (left_limit - text_x).max(t.space_7);
    let (l_size, l_w, d_size) = if row.prominent {
        (t.space_3_5, W_SEMIBOLD, t.typography.compact)
    } else {
        (t.typography.label, W_MEDIUM, t.space_3)
    };
    let badge_w = row
        .badge
        .map_or(0.0, |b| t.space_2 + row_badge_width(ui, b));
    let lg = fit_galley(
        ui,
        row.label,
        text_format(l_size, t.text, l_w),
        (text_w - badge_w).max(t.space_7),
        1,
    );
    let described_owned = match (row.description_lead, row.description) {
        (Some(lead), Some(d)) => Some(format!("{lead} {d}")),
        (Some(lead), None) => Some(lead.to_owned()),
        (None, d) => d.map(str::to_owned),
    };
    let described = described_owned.as_deref();
    let dg = described.map(|_| {
        let mut job = egui::text::LayoutJob::default();
        if let Some(lead) = row.description_lead {
            job.append(lead, 0.0, para_format(d_size, t.warning));
        }
        if let Some(d) = row.description {
            let gap = if row.description_lead.is_some() {
                t.space_1
            } else {
                0.0
            };
            job.append(d, gap, para_format(d_size, t.text_2));
        }
        job.wrap.max_width = text_w.max(1.0);
        ui.fonts_mut(|f| f.layout_job(job))
    });
    let (note, note_ink) = match (row.error, row.warning) {
        (Some(e), _) => (Some(e), t.danger),
        (None, w) => (w, t.warning),
    };
    let eg = note.map(|e| {
        fit_galley(
            ui,
            e,
            text_format(t.typography.small, note_ink, W_REGULAR),
            text_w,
            usize::MAX,
        )
    });
    let stack_h = lg.size().y
        + dg.as_ref().map_or(0.0, |g| 2.0 + g.size().y)
        + eg.as_ref().map_or(0.0, |g| t.space_1 + g.size().y);
    let mut y = rect.center().y - stack_h / 2.0;
    let lh = lg.size().y;
    let lw = lg.size().x;
    ui.painter().galley(pos2(text_x, y), lg, t.text);
    if let Some(b) = row.badge {
        let bw = row_badge_width(ui, b);
        let brect = Rect::from_min_size(
            pos2(text_x + lw + t.space_2, y + lh / 2.0 - ROW_BADGE_H / 2.0),
            vec2(bw, ROW_BADGE_H),
        );
        paint_row_badge(ui, t, b, brect);
        ui.interact(brect, id.with("badge"), Sense::hover())
            .widget_info(|| crate::a11y::labeled(egui::Role::Label, true, b.text));
    }
    y += lh;
    if let Some(dg) = dg {
        y += 2.0;
        let h = dg.size().y;
        // Named for assistive tech (and tests), like the label.
        let desc_rect = Rect::from_min_size(pos2(text_x, y), vec2(text_w, h));
        ui.interact(desc_rect, id.with("description"), Sense::hover())
            .widget_info(|| {
                crate::a11y::labeled(egui::Role::Label, true, described.unwrap_or_default())
            });
        ui.painter().galley(pos2(text_x, y), dg, t.text_2);
        y += h;
    }
    if let Some(eg) = eg {
        // Named for assistive tech (and tests), like the row's label.
        let err_rect = Rect::from_min_size(pos2(text_x, y + t.space_1), eg.size());
        let message = note.unwrap_or_default();
        ui.interact(err_rect, id.with("error"), Sense::hover())
            .widget_info(|| crate::a11y::labeled(egui::Role::Label, true, message));
        ui.painter().galley(err_rect.min, eg, note_ink);
    }

    let needed = min_h
        .max(stack_h + t.space_4_5)
        .max(ctl_rect.height() + t.space_4_5)
        .max(lead_h + t.space_4_5);
    if (needed - prev_h).abs() > 0.5 {
        ui.data_mut(|d| d.insert_temp(id, needed));
        ui.ctx().request_repaint();
    }
    response
}

fn paint_leading(ui: &mut Ui, t: &Tokens, lead: Leading<'_>, rect: Rect) {
    match lead {
        Leading::Avatar {
            seed,
            name,
            picture,
            ..
        } => paint_avatar(ui, t, rect, seed, name, picture),
        Leading::Glyph(_) | Leading::Provider(_) => {
            ui.painter()
                .rect_filled(rect, CornerRadius::same((t.space_2) as u8), t.bg);
            ui.painter().rect_stroke(
                rect.shrink(t.stroke * 0.5),
                CornerRadius::same((t.space_2) as u8),
                Stroke::new(t.stroke, t.border),
                StrokeKind::Outside,
            );
            match lead {
                Leading::Glyph(glyph) => {
                    ui.painter().text(
                        rect.center(),
                        egui::Align2::CENTER_CENTER,
                        glyph,
                        icons::font(t.icon_md),
                        t.text_2,
                    );
                }
                Leading::Provider(mark) => {
                    paint_provider_mark(ui, t, mark, rect.center(), t.space_4)
                }
                _ => {}
            }
        }
        Leading::Brand(side) => {
            let mut child = ui.new_child(UiBuilder::new().max_rect(rect));
            crate::brand_tile(&mut child, side);
        }
        Leading::Plan { icon, .. } => crate::brand::paint_plan_icon(ui, t, icon, rect),
    }
}

/// A [`RowBadge`]'s height.
const ROW_BADGE_H: f32 = 20.0;

fn row_badge_width(ui: &Ui, b: RowBadge<'_>) -> f32 {
    let g = weighted_galley(ui, b.text, 11.5, W_MEDIUM, Color32::PLACEHOLDER);
    g.size().x + 16.0 + if b.spinner { 10.0 + 5.0 } else { 0.0 }
}

/// Fill and ink of a status pill of `kind`.
pub(crate) fn badge_colors(
    t: &Tokens,
    kind: crate::components::BannerKind,
) -> (Color32, Color32, Option<Color32>) {
    use crate::components::BannerKind as K;
    let wash = |c: Color32| c.gamma_multiply(if t.dark { 0.18 } else { 0.12 });
    match kind {
        K::Info => (t.card, t.text_2, Some(t.border)),
        K::Accent => (t.accent_soft, t.accent, None),
        K::Warning => (wash(t.warning), t.warning, None),
        K::Danger => (wash(t.danger), t.danger, None),
        K::Success => (wash(t.success), t.success, None),
    }
}

fn paint_row_badge(ui: &Ui, t: &Tokens, b: RowBadge<'_>, rect: Rect) {
    let (fill, ink, stroke) = badge_colors(t, b.kind);
    let r = CornerRadius::same((ROW_BADGE_H / 2.0) as u8);
    ui.painter().rect_filled(rect, r, fill);
    if let Some(s) = stroke {
        ui.painter().rect_stroke(
            rect.shrink(t.stroke * 0.5),
            r,
            Stroke::new(t.stroke, s),
            StrokeKind::Outside,
        );
    }
    let mut x = rect.left() + t.space_2;
    if b.spinner {
        crate::components::paint_spinner(
            ui,
            pos2(x + (t.space_1 + t.stroke), rect.center().y),
            t.space_2_5,
            ink,
        );
        x += t.space_2_5 + (t.space_1 + t.stroke);
    }
    let g = weighted_galley(ui, b.text, t.typography.detail, W_MEDIUM, ink);
    ui.painter()
        .galley(pos2(x, rect.center().y - g.size().y / 2.0), g, ink);
}

/// A status pill on its own (20 tall, 11.5 / 500, no glyph): the same pill a
/// [`SettingsRow::badge`] draws, for a header ("Current plan") or a value.
pub fn row_badge(ui: &mut Ui, t: &Tokens, badge: RowBadge<'_>) -> Response {
    let w = row_badge_width(ui, badge);
    let (rect, response) = ui.allocate_exact_size(vec2(w, ROW_BADGE_H), Sense::hover());
    response.widget_info(|| crate::a11y::labeled(egui::Role::Label, true, badge.text));
    paint_row_badge(ui, t, badge, rect);
    response
}

/// A value shown in a settings row's control slot: 12.5 in `text_2`, named for
/// assistive tech. For a date or a short status ("Last used today").
pub fn settings_value(ui: &mut Ui, t: &Tokens, text: &str) -> Response {
    let g = weighted_galley(ui, text, t.typography.compact, W_REGULAR, t.text_2);
    let (rect, response) = ui.allocate_exact_size(g.size(), Sense::hover());
    response.widget_info(|| crate::a11y::labeled(egui::Role::Label, true, text));
    ui.painter().galley(rect.min, g, t.text_2);
    response
}

/// A neutral, round pill (22 tall): `row_hover` fill, 1 px `border`, 12 / 500
/// in `text_2`. For a plan or a status ("Free plan"); [`badge`](crate::components::badge)
/// stays for counts.
pub fn pill(ui: &mut Ui, t: &Tokens, text: &str) -> Response {
    let g = weighted_galley(ui, text, t.typography.small, W_MEDIUM, t.text_2);
    let (rect, response) = ui.allocate_exact_size(
        vec2(g.size().x + t.icon_button, t.space_5 - t.space_half),
        Sense::hover(),
    );
    response.widget_info(|| crate::a11y::labeled(egui::Role::Label, true, text));
    ui.painter().rect_filled(
        rect,
        CornerRadius::same((t.radius_md - t.stroke) as u8),
        t.row_hover,
    );
    ui.painter().rect_stroke(
        rect.shrink(t.stroke * 0.5),
        CornerRadius::same((t.radius_md - t.stroke) as u8),
        Stroke::new(t.stroke, t.border),
        StrokeKind::Outside,
    );
    ui.painter()
        .galley(rect.center() - g.size() / 2.0, g, t.text_2);
    response
}

/// What an [`inline_text_field`] says about its value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum FieldStatus<'a> {
    Idle,
    /// A trailing spinner and "Saving".
    Saving,
    /// A trailing check and "Saved", fading out two seconds after `Instant`.
    Saved(Instant),
    /// A `danger` border and ring, and the message under the row. The value
    /// was not sent.
    Invalid(&'a str),
    /// The save did not go through (the network or the server, not the
    /// person's doing): a normal border and a `warning` glyph in the field; the
    /// message goes under the row in `warning` ([`SettingsRow::warning`]). The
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
/// `radius_sm`, `bg` fill. Hover → `border_strong`; focus → `accent` border
/// plus a 3 pt `accent_soft` ring; `Invalid` → a `danger` border and ring;
/// `Failed` → a `warning` glyph in the field and no danger styling. `status`
/// draws the trailing state inside the field; a message goes in the row
/// ([`SettingsRow::error`] for `Invalid`, [`SettingsRow::warning`] for
/// `Failed`), not under the field. The *caller* decides when to
/// commit (Enter, or focus lost) and handles Escape: while the field has focus
/// an enclosing modal does not close on Escape, so the caller reverts the text
/// and calls `response.surrender_focus()`. Returns the text edit's response.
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
    let (rect, _) = ui.allocate_exact_size(vec2(width, t.space_6), Sense::hover());
    let focused = ui.memory(|m| m.has_focus(id));
    if focused {
        crate::keyboard::claim_escape(ui.ctx(), id);
    }
    let hovered = ui.is_enabled() && ui.rect_contains_pointer(rect);
    let invalid = matches!(status, FieldStatus::Invalid(_));
    let r = t.rounding_sm();
    if invalid {
        let ring = t.danger.gamma_multiply(0.16);
        ui.painter().rect_stroke(
            rect,
            r,
            Stroke::new(t.space_1 - t.stroke, ring),
            StrokeKind::Outside,
        );
    }
    ui.painter().rect_filled(rect, r, t.bg);
    let border = if invalid {
        t.danger
    } else if focused {
        t.accent
    } else if hovered {
        t.border_strong
    } else {
        t.border
    };
    ui.painter().rect_stroke(
        rect.shrink(t.stroke * 0.5),
        r,
        Stroke::new(t.stroke, border),
        StrokeKind::Outside,
    );

    // Trailing state, inside the field on the right.
    let mut right = rect.right() - t.space_2_5;
    let trail = |ui: &mut Ui, right: &mut f32, glyph: Option<&str>, text: &str, ink: Color32| {
        let g = weighted_galley(ui, text, t.typography.small, W_REGULAR, ink);
        let tx = *right - g.size().x;
        ui.painter()
            .galley(pos2(tx, rect.center().y - g.size().y / 2.0), g, ink);
        *right = tx;
        if let Some(glyph) = glyph {
            *right -= t.space_1;
            ui.painter().text(
                pos2(*right, rect.center().y),
                egui::Align2::RIGHT_CENTER,
                glyph,
                icons::font(t.icon_sm),
                ink,
            );
            *right -= t.space_3;
        }
    };
    match status {
        FieldStatus::Saving => {
            trail(ui, &mut right, None, "Saving", t.text_2);
            right -= t.space_1;
            let sp = Rect::from_center_size(
                pos2(right - t.space_1_5, rect.center().y),
                vec2(t.space_3, t.space_3),
            );
            crate::components::paint_spinner(ui, sp.center(), t.icon_sm, t.accent);
            right -= t.space_3;
        }
        FieldStatus::Saved(since) => {
            let age = since.elapsed();
            let visible = age < t.saved_duration;
            let a = crate::motion::animate(ui.ctx(), id.with("saved_fade"), visible, t.motion.slow);
            if visible {
                ui.ctx().request_repaint_after(t.saved_duration - age);
            }
            if a > 0.0 {
                trail(
                    ui,
                    &mut right,
                    Some(icons::ph::CHECK),
                    "Saved",
                    t.success.gamma_multiply(a),
                );
            }
        }
        FieldStatus::Failed(_) => {
            ui.painter().text(
                pos2(right, rect.center().y),
                egui::Align2::RIGHT_CENTER,
                icons::ph::WARNING_CIRCLE,
                icons::font(t.icon_base),
                t.warning,
            );
            right -= t.space_3_5;
        }
        FieldStatus::Idle | FieldStatus::Invalid(_) => {}
    }

    let edit_right = if right < rect.right() - t.space_2_5 {
        right - t.space_1_5
    } else {
        rect.right() - t.space_2_5
    };
    let edit_rect = Rect::from_min_max(
        pos2(rect.left() + t.space_2_5, rect.top()),
        pos2(edit_right.max(rect.left() + t.space_7), rect.bottom()),
    );
    let mut edit_ui = ui.new_child(
        UiBuilder::new()
            .max_rect(edit_rect)
            .layout(Layout::left_to_right(Align::Center)),
    );
    edit_ui.set_clip_rect(edit_rect.intersect(ui.clip_rect()));
    let response = edit_ui.add(
        crate::keyboard::guard_enter(ui.ctx(), egui::TextEdit::singleline(value))
            .clip_text(true)
            .id(id)
            .font(egui::FontId::proportional(t.typography.label))
            .hint_text(
                egui::RichText::new(hint)
                    .size(t.typography.label)
                    .color(t.text_3),
            )
            .frame(egui::Frame::NONE)
            .desired_width(edit_rect.width()),
    );
    crate::a11y::node(&response, |n| {
        n.set_label(if hint.is_empty() { "Value" } else { hint })
    });
    if matches!(status, FieldStatus::Invalid(_)) {
        crate::a11y::invalid(&response);
    }
    if matches!(status, FieldStatus::Saving) {
        crate::a11y::busy(&response);
    }
    crate::focus::ring_at(ui, t, &response, rect);
    response
}

/// A group label in a settings sidebar: sentence case, 11.5 / 500 in `text_3`,
/// 16 above and 6 below ("Organization · Personal", "App"). Pass `first` for
/// the group at the top, which has nothing above it.
pub fn nav_group_label(ui: &mut Ui, t: &Tokens, text: &str, first: bool) {
    if !first {
        ui.add_space(t.space_4);
    }
    let g = weighted_galley(ui, text, t.typography.detail, W_MEDIUM, t.text_3);
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), g.size().y), Sense::hover());
    response.widget_info(|| crate::a11y::labeled(egui::Role::Label, true, text));
    ui.painter()
        .galley(pos2(rect.left() + t.space_2, rect.top()), g, t.text_3);
    ui.add_space(t.space_1_5);
}

/// The body of a settings dialog: a `sidebar_w` wide sidebar (12 / 10 pt
/// padding, a `border_soft` hairline on its right edge, 2 pt between rows)
/// beside a scrolling content area (24 pt above, 28 at the sides, 28 below),
/// `body_h` tall in all. `content_id` keys the scroll position, so a new page
/// starts at the top.
pub fn settings_shell(
    ui: &mut Ui,
    t: &Tokens,
    sidebar_w: f32,
    body_h: f32,
    content_id: impl Hash + std::fmt::Debug,
    add_sidebar: impl FnOnce(&mut Ui),
    add_content: impl FnOnce(&mut Ui),
) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), body_h), Sense::hover());
    let side = Rect::from_min_size(rect.min, vec2(sidebar_w, body_h));
    ui.painter().vline(
        side.right() - 0.5,
        side.top()..=side.bottom(),
        Stroke::new(t.stroke, t.border_soft),
    );
    let mut side_ui = ui.new_child(
        UiBuilder::new()
            .max_rect(side.shrink2(vec2(t.space_2_5, t.space_3)))
            .layout(Layout::top_down(Align::Min)),
    );
    side_ui.spacing_mut().item_spacing.y = t.space_half;
    add_sidebar(&mut side_ui);

    let main = Rect::from_min_max(pos2(side.right(), rect.top()), rect.max);
    let mut main_ui = ui.new_child(UiBuilder::new().max_rect(main));
    egui::ScrollArea::vertical()
        .id_salt(egui::Id::unique(content_id))
        .auto_shrink([false, false])
        .show(&mut main_ui, |ui| {
            egui::Frame::new()
                .inner_margin(egui::Margin {
                    left: 28,
                    right: 28,
                    top: 24,
                    bottom: 28,
                })
                .show(ui, add_content);
        });
}

/// How tall a collapsed notice row is.
pub(crate) const NOTICE_ROW_H: f32 = 52.0;
/// The body height assumed for an expanded row that has not been laid out yet.
pub(crate) const NOTICE_BODY_GUESS: f32 = 240.0;
/// How far outside the viewport a notice is still laid out, so a scroll never
/// shows an unpainted gap.
const NOTICE_MARGIN: f32 = 200.0;

/// What [`notices_view`] remembers between frames, per view.
#[derive(Clone, Default)]
struct NoticesState {
    filter: String,
    /// Indices (into the list passed in) of the rows that are expanded.
    open: std::collections::HashSet<usize>,
    /// The body height of an expanded row, with the width it was laid out at.
    body_h: std::collections::HashMap<usize, (f32, f32)>,
    /// A fingerprint of the notice set and scale; a different one clears the above.
    key: u64,
    /// The indices that match `filter` for the notice set `key`.
    matches: Option<(String, Vec<usize>)>,
}

/// The indices of the notices whose name or summary contains `needle`
/// (case-insensitive); all of them for an empty needle.
pub(crate) fn matching_notices(
    notices: &[&crate::studio::notices::Notice<'_>],
    needle: &str,
) -> Vec<usize> {
    let needle = needle.trim().to_lowercase();
    notices
        .iter()
        .enumerate()
        .filter(|(_, n)| {
            needle.is_empty()
                || n.name.to_lowercase().contains(&needle)
                || n.summary.to_lowercase().contains(&needle)
        })
        .map(|(i, _)| i)
        .collect()
}

/// FNV-1a over what identifies a notice set (names and lengths, not the long
/// texts) and the display scale.
fn notices_key(notices: &[&crate::studio::notices::Notice<'_>], ppp: f32) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325 ^ u64::from(ppp.to_bits());
    let mut eat = |bytes: &[u8]| {
        for b in bytes {
            h = (h ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3);
        }
    };
    for n in notices {
        eat(n.name.as_bytes());
        eat(&(n.summary.len() as u64).to_le_bytes());
        eat(&(n.text.len() as u64).to_le_bytes());
    }
    h
}

fn laid_out_id() -> egui::Id {
    egui::Id::unique("tokito_ui_notices_laid_out")
}

/// How many notice rows [`notices_view`] has laid out on `ctx` so far. A
/// diagnostic for tests: a long list must lay out only the rows near the
/// viewport.
pub fn notices_laid_out(ctx: &egui::Context) -> usize {
    ctx.data(|d| d.get_temp::<usize>(laid_out_id()))
        .unwrap_or(0)
}

/// The licence `notices` (see [`crate::studio::notices::THIRD_PARTY_NOTICES`]) as a
/// settings page body: a filter field, then one collapsible row per notice in
/// a card. A row shows its `name` and the first line of its `summary`
/// ("licence · copyright"); expanded, it shows the rest of the summary (the
/// crates and sources that use it) and the licence text. Put it inside a
/// scroll area, as [`settings_shell`]'s content already is.
///
/// The list can be long (hundreds of notices), so only the rows near the
/// visible part of the scroll area are laid out and painted: a collapsed row
/// has a fixed height, an expanded row's height is measured when it is laid
/// out and remembered. Every row still reports itself to accessibility.
pub fn notices_view<'a>(
    ui: &mut Ui,
    t: &Tokens,
    notices: impl IntoIterator<Item = &'a crate::studio::notices::Notice<'a>>,
) {
    let notices: Vec<&crate::studio::notices::Notice<'a>> = notices.into_iter().collect();
    let id = ui.make_persistent_id("notices_view");
    let mut st: NoticesState = ui.data(|d| d.get_temp(id)).unwrap_or_default();
    let key = notices_key(&notices, ui.ctx().pixels_per_point());
    if st.key != key {
        st = NoticesState {
            key,
            ..NoticesState::default()
        };
    }
    let w = ui.available_width();

    crate::components::search_field(
        ui,
        t,
        (id, "filter"),
        &mut st.filter,
        "Filter by crate or licence",
        w.min(360.0),
    );
    ui.add_space(t.space_3);
    if st.matches.as_ref().map(|(f, _)| f) != Some(&st.filter) {
        st.matches = Some((st.filter.clone(), matching_notices(&notices, &st.filter)));
    }
    let shown: Vec<usize> = st
        .matches
        .as_ref()
        .map(|(_, m)| m.clone())
        .unwrap_or_default();
    if !st.filter.trim().is_empty() {
        let g = fit_galley(
            ui,
            &format!("{} of {}", shown.len(), notices.len()),
            text_format(t.typography.small, t.text_2, W_REGULAR),
            w,
            1,
        );
        let (rect, _) = ui.allocate_exact_size(vec2(w, g.size().y + t.space_2), Sense::hover());
        ui.painter().galley(rect.min, g, t.text_2);
    }
    if shown.is_empty() {
        let g = fit_galley(
            ui,
            "No notices match.",
            text_format(t.typography.label, t.text_2, W_REGULAR),
            w,
            1,
        );
        let (rect, _) = ui.allocate_exact_size(vec2(w, g.size().y), Sense::hover());
        ui.painter().galley(rect.min, g, t.text_2);
        ui.data_mut(|d| d.insert_temp(id, st));
        return;
    }

    let visible = ui.clip_rect().expand2(vec2(0.0, NOTICE_MARGIN));
    egui::Frame::new()
        .fill(t.card)
        .stroke(Stroke::new(t.stroke, t.border))
        .corner_radius(t.rounding_md())
        .inner_margin(egui::Margin::ZERO)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 0.0;
            let last = shown.len() - 1;
            for (vi, &i) in shown.iter().enumerate() {
                let notice = notices[i];
                let open = st.open.contains(&i);
                let top = ui.cursor().top();
                let width = ui.available_width();
                let body = open.then(|| expanded_body_estimate(st.body_h.get(&i).copied(), width));
                let total = NOTICE_ROW_H + body.unwrap_or(0.0);
                let row_id = id.with(("notice", i));
                let toggled = if top > visible.bottom() || top + total < visible.top() {
                    notice_row_gap(ui, row_id, notice, open, body)
                } else {
                    let (toggled, body_h) =
                        paint_notice(ui, t, row_id, notice, open, vi == 0, vi == last, vi > 0);
                    if let Some(h) = body_h {
                        st.body_h.insert(i, (h, width));
                    }
                    toggled
                };
                if toggled {
                    if open {
                        st.open.remove(&i);
                    } else {
                        st.open.insert(i);
                    }
                }
            }
        });
    ui.data_mut(|d| d.insert_temp(id, st));
}

/// The height an expanded row's body is assumed to have at `width` before it
/// is laid out: the height it last had, scaled by the old width over the new
/// one (text gets taller as the width shrinks), or a guess if it never had one.
pub(crate) fn expanded_body_estimate(known: Option<(f32, f32)>, width: f32) -> f32 {
    match known {
        Some((h, w0)) => h * (w0 / width).clamp(0.5, 2.0),
        None => NOTICE_BODY_GUESS,
    }
}

/// The accessibility text of an expanded body: the sources and the text.
fn notice_body_label(notice: &crate::studio::notices::Notice<'_>) -> String {
    let rest = notice.summary.split_once('\n').map_or("", |(_, r)| r);
    format!("{}, licence text\n{rest}\n{}", notice.name, notice.text)
}

/// A row's header: its space, then a click-sensing widget with an id derived
/// from the row alone (never from how many rows were laid out before it), so
/// focus and accessibility ids survive scrolling. A row that gains focus is
/// scrolled into view.
fn notice_header(
    ui: &mut Ui,
    id: egui::Id,
    notice: &crate::studio::notices::Notice<'_>,
    open: bool,
) -> (Rect, Response) {
    let (_, rect) = ui.allocate_space(vec2(ui.available_width(), NOTICE_ROW_H));
    let response = ui.interact(rect, id, Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::Role::DisclosureTriangle, true, open, notice.name)
    });
    crate::a11y::expanded(&response, open);
    if response.gained_focus() {
        response.scroll_to_me(None);
    }
    (rect, response)
}

/// An expanded row's body space and its accessibility node, which carries the
/// licence text and the sources.
fn notice_body_space(
    ui: &mut Ui,
    id: egui::Id,
    notice: &crate::studio::notices::Notice<'_>,
    height: f32,
) -> Rect {
    let (_, rect) = ui.allocate_space(vec2(ui.available_width(), height));
    let response = ui.interact(rect, id.with("body"), Sense::hover());
    response
        .widget_info(|| crate::a11y::labeled(egui::Role::Label, true, notice_body_label(notice)));
    rect
}

/// A row outside the viewport: its space and its accessibility nodes.
fn notice_row_gap(
    ui: &mut Ui,
    id: egui::Id,
    notice: &crate::studio::notices::Notice<'_>,
    open: bool,
    body: Option<f32>,
) -> bool {
    let (_, response) = notice_header(ui, id, notice, open);
    if let Some(h) = body {
        notice_body_space(ui, id, notice, h);
    }
    response.clicked()
}

/// One notice row, and its body when expanded. Returns whether the row was
/// clicked and the body's height when it is expanded.
fn paint_notice(
    ui: &mut Ui,
    t: &Tokens,
    id: egui::Id,
    notice: &crate::studio::notices::Notice<'_>,
    open: bool,
    first: bool,
    last: bool,
    hairline: bool,
) -> (bool, Option<f32>) {
    ui.ctx().data_mut(|d| {
        *d.get_temp_mut_or_default::<usize>(laid_out_id()) += 1;
    });
    let (rect, response) = notice_header(ui, id, notice, open);
    if hairline {
        ui.painter().hline(
            rect.left()..=rect.right(),
            rect.top() + 0.5,
            Stroke::new(t.stroke, t.border_soft),
        );
    }
    let focused = response.has_focus();
    let hv = hover_t(ui, response.id, response.hovered() || focused);
    if hv > 0.001 {
        let r = (t.radius_md - 1.0) as u8;
        let radius = CornerRadius {
            nw: if first { r } else { 0 },
            ne: if first { r } else { 0 },
            sw: if last && !open { r } else { 0 },
            se: if last && !open { r } else { 0 },
        };
        ui.painter()
            .rect_filled(rect, radius, t.row_hover.gamma_multiply(hv));
    }
    crate::focus::ring(ui, t, &response);
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let inner = rect.shrink2(vec2(t.space_4, 0.0));
    ui.painter().text(
        pos2(inner.left() + t.space_1_5, rect.center().y),
        egui::Align2::CENTER_CENTER,
        if open {
            icons::ph::CARET_DOWN
        } else {
            icons::ph::CARET_RIGHT
        },
        icons::font(t.icon_sm),
        t.text_3,
    );
    let text_x = inner.left() + t.space_5;
    let text_w = (inner.right() - text_x).max(t.space_7);
    let (first_line, rest) = notice
        .summary
        .split_once('\n')
        .map_or((notice.summary, ""), |(a, b)| (a, b));
    let lg = fit_galley(
        ui,
        notice.name,
        text_format(t.typography.label, t.text, W_MEDIUM),
        text_w,
        1,
    );
    let sg = fit_galley(
        ui,
        first_line,
        text_format(t.typography.small, t.text_2, W_REGULAR),
        text_w,
        1,
    );
    let stack = lg.size().y + t.space_half + sg.size().y;
    let mut y = rect.center().y - stack / 2.0;
    let lh = lg.size().y;
    ui.painter().galley(pos2(text_x, y), lg, t.text);
    y += lh + t.space_half;
    ui.painter().galley(pos2(text_x, y), sg, t.text_2);

    if !open {
        return (response.clicked(), None);
    }
    // The body, aligned with the title (16 + 24 in): the rest of the summary,
    // then the text in an inset panel.
    let inner_w = ui.available_width() - t.space_7 - t.space_4;
    let rest_g = (!rest.is_empty()).then(|| {
        fit_galley(
            ui,
            rest,
            text_format(t.typography.small, t.text_2, W_REGULAR),
            inner_w,
            usize::MAX,
        )
    });
    let mut fmt = text_format(t.typography.micro, t.text_2, W_REGULAR);
    fmt.font_id = egui::FontId::monospace(t.typography.micro);
    let tg = fit_galley(ui, notice.text, fmt, inner_w - t.space_5, usize::MAX);
    let rest_h = rest_g.as_ref().map_or(0.0, |g| g.size().y + t.space_3);
    let panel_h = tg.size().y + t.space_5;
    let body_h = t.space_1 + rest_h + panel_h + t.space_4;
    let brect = notice_body_space(ui, id, notice, body_h);
    let mut y = brect.top() + t.space_1;
    if let Some(g) = rest_g {
        let h = g.size().y;
        ui.painter()
            .galley(pos2(brect.left() + t.space_7, y), g, t.text_2);
        y += h + t.space_3;
    }
    let panel = Rect::from_min_size(pos2(brect.left() + t.space_7, y), vec2(inner_w, panel_h));
    ui.painter().rect(
        panel,
        t.rounding_sm(),
        t.bg,
        Stroke::new(t.stroke, t.border_soft),
        StrokeKind::Inside,
    );
    ui.painter()
        .galley(panel.min + vec2(t.space_3, t.space_3), tg, t.text_2);
    (response.clicked(), Some(body_h))
}

#[cfg(all(test, feature = "testing"))]
mod facts_count_tests {
    use super::*;

    /// Facts count as a row of their card, so the row after them is not the
    /// first row (it keeps its hairline).
    #[test]
    fn facts_count_as_a_row_of_their_card() {
        crate::testing::both(|| {
            let t = crate::testing::test_tokens();
            let mut card_id = None;
            let mut done = false;
            let mut h = crate::testing::case_builder().build_ui(move |ui| {
                if !done {
                    done = true;
                    crate::theme::apply(ui.ctx(), &t);
                    return;
                }
                settings_card(ui, &t, |ui| {
                    card_id = Some(ui.scope_id());
                    settings_facts(ui, &t, &[Fact::new("A", "1")]);
                    settings_row(
                        ui,
                        &t,
                        SettingsRow {
                            label: "Row",
                            ..Default::default()
                        },
                        |_| {},
                    );
                });
                let card = card_id.unwrap();
                let total = ui.data(|d| d.get_temp::<usize>(card_total_id(card)));
                assert_eq!(total, Some(2), "facts and the row");
            });
            for _ in 0..4 {
                h.step();
            }
            crate::testing::capture(&mut h, "studio/facts_count_as_a_row_of_their_card");
        });
    }
}
