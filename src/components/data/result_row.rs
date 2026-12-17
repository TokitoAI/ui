//! Two-line rows for search results and pickers, and their loading placeholder.
//!
//! Use [`result_row`] for each hit in a result list, and [`result_row_skeleton`]
//! to fill the list while a search is still running.
use super::*;
use crate::components::*;
use crate::lerp_color;
use crate::tokens::Tokens;
use egui::{pos2, vec2, Rect, Response, Sense, TextStyle, Ui};
use std::hash::Hash;

/// What one [`result_row`] shows. Build with [`ResultRow::new`] and the
/// chained setters; everything but the title is optional.
///
/// ```text
/// TITLE  aside  [badge] [badge]                    meta
/// subtitle                                       [chip]
/// ```
#[derive(Clone, Default)]
#[non_exhaustive]
#[must_use]
pub struct ResultRow<'a> {
    title: &'a str,
    mono: bool,
    aside: &'a str,
    badges: Vec<(&'a str, PillStyle)>,
    subtitle: &'a str,
    meta: &'a str,
    chip: &'a str,
    selected: bool,
}

impl<'a> ResultRow<'a> {
    /// A row headed by `title` (13.5 px, primary ink).
    pub fn new(title: &'a str) -> Self {
        Self {
            title,
            ..Default::default()
        }
    }

    /// Render the title in the monospace family (a part number).
    pub fn mono(mut self) -> Self {
        self.mono = true;
        self
    }

    /// Muted text right after the title on the first line (a manufacturer).
    /// Elides before the title does.
    pub fn aside(mut self, text: &'a str) -> Self {
        self.aside = text;
        self
    }

    /// A pill after the title (and aside) on the first line — "Exact",
    /// "Obsolete". Pills are never elided; the text gives way.
    pub fn badge(mut self, text: &'a str, style: PillStyle) -> Self {
        self.badges.push((text, style));
        self
    }

    /// The muted second line (a description).
    pub fn subtitle(mut self, text: &'a str) -> Self {
        self.subtitle = text;
        self
    }

    /// Right-aligned text on the first line ("₹787.33 · 7,606 in stock").
    pub fn meta(mut self, text: &'a str) -> Self {
        self.meta = text;
        self
    }

    /// A neutral pill right-aligned on the second line (a package, "0603").
    pub fn chip(mut self, text: &'a str) -> Self {
        self.chip = text;
        self
    }

    /// Paint the row with the accent wash (the picked / in-progress row).
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }
}

/// A full-width, two-line, hover-highlighted clickable row for search
/// results and pickers — see [`ResultRow`] for what it can show. Every text
/// run elides with `…` rather than wrapping, so rows keep a fixed
/// `sizes.result_row_height` rhythm; pills never elide.
///
/// `id_source` must be stable per row (results reorder between queries).
///
/// # Keyboard
///
/// The row is a tab stop, and Enter or Space clicks it, as for any egui click
/// target.
///
/// # Accessibility
///
/// The row has the `ListBoxOption` role with the title as its name and a selected
/// state. Its description joins the aside, subtitle, meta, chip and badge texts
/// with commas.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// # use tokito_ui::{components::*, icons::ph};
/// let t = tokito_ui::theme::tokens(ui.ctx());
/// result_row(ui,&t,"r1",&ResultRow::new("R1").subtitle("Resistor"));
/// # });
/// ```
pub fn result_row(
    ui: &mut Ui,
    t: &Tokens,
    id_source: impl Hash + std::fmt::Debug,
    row: &ResultRow<'_>,
) -> Response {
    let width = ui.available_width();
    let rect = ui.allocate_space(vec2(width, t.sizes.result_row_height)).1;
    let response = ui.interact(rect, ui.make_persistent_id(id_source), Sense::click());
    crate::a11y::describe(&response, egui::Role::ListBoxOption, row.title);
    crate::a11y::selected(&response, row.selected);
    let detail = [row.aside, row.subtitle, row.meta, row.chip]
        .into_iter()
        .chain(row.badges.iter().map(|b| b.0))
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(", ");
    crate::a11y::node(&response, |n| n.set_description(detail));
    crate::focus::ring(ui, &response);
    let hv = crate::motion::hover(ui, response.id, response.hovered());
    let bg = if row.selected {
        t.colors.primary_soft
    } else {
        t.colors.card_hover.gamma_multiply(hv)
    };
    if bg.a() > 0 {
        ui.painter().rect_filled(rect, t.radius.rounding_sm(), bg);
    }
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let pad = t.spacing.s3;
    let gap = t.spacing.s2;
    let small = TextStyle::Small.resolve(ui.style());

    // Right column: meta over chip.
    let meta_g = (!row.meta.is_empty()).then(|| {
        elided(
            ui,
            row.meta,
            egui::FontId::proportional(t.typography.compact),
            t.colors.subtle_foreground,
            width * 0.4,
        )
    });
    let chip = (!row.chip.is_empty()).then(|| {
        (
            pill_galley(ui, row.chip),
            PillColors::of(t, PillStyle::Tone(BannerKind::Info)),
        )
    });
    let right_w = meta_g
        .as_ref()
        .map_or(0.0, |g| g.size().x)
        .max(chip.as_ref().map_or(0.0, |(g, _)| pill_size(t, g).x));
    let text_w = (width
        - pad * 2.0
        - if right_w > 0.0 {
            right_w + t.spacing.s4
        } else {
            0.0
        })
    .max(0.0);

    // First line: title, aside, then the pills.
    let pills: Vec<_> = row
        .badges
        .iter()
        .map(|(text, style)| (pill_galley(ui, text), PillColors::of(t, *style)))
        .collect();
    let pills_w: f32 = pills.iter().map(|(g, _)| pill_size(t, g).x + gap).sum();
    let title_font = if row.mono {
        egui::FontId::monospace(t.typography.button)
    } else {
        egui::FontId::proportional(t.typography.button)
    };
    let title_g = elided(
        ui,
        row.title,
        title_font,
        t.colors.foreground,
        (text_w - pills_w).max(0.0),
    );
    let aside_room = text_w - pills_w - title_g.size().x - gap;
    let aside_g = (!row.aside.is_empty() && aside_room >= t.spacing.s5).then(|| {
        elided(
            ui,
            row.aside,
            egui::FontId::proportional(t.typography.compact),
            t.colors.subtle_foreground,
            aside_room,
        )
    });
    let sub_g = elided(ui, row.subtitle, small, t.colors.muted_foreground, text_w);

    let pill_h = pills
        .iter()
        .map(|(g, _)| pill_size(t, g).y)
        .chain(chip.as_ref().map(|(g, _)| pill_size(t, g).y))
        .fold(0.0_f32, f32::max);
    let line1_h = title_g.size().y.max(pill_h);
    let line2_h = if row.subtitle.is_empty() && chip.is_none() {
        0.0
    } else {
        sub_g
            .size()
            .y
            .max(chip.as_ref().map_or(0.0, |(g, _)| pill_size(t, g).y))
    };
    let line_gap = if line2_h > 0.0 { t.spacing.s1 } else { 0.0 };
    let top = rect.center().y - (line1_h + line_gap + line2_h) / 2.0;
    let y1 = top + line1_h / 2.0;
    let y2 = top + line1_h + line_gap + line2_h / 2.0;

    let rtl = crate::theme::is_rtl(ui.ctx());
    let place = |x: f32, w: f32| {
        if rtl {
            rect.left() + rect.right() - x - w
        } else {
            x
        }
    };
    let painter = ui.painter_at(rect);
    let mut x = rect.left() + pad;
    let title_size = title_g.size();
    painter.galley(
        pos2(place(x, title_size.x), y1 - title_size.y / 2.0),
        title_g,
        t.colors.foreground,
    );
    x += title_size.x + gap;
    if let Some(g) = aside_g {
        let s = g.size();
        painter.galley(
            pos2(place(x, s.x), y1 - s.y / 2.0),
            g,
            t.colors.subtle_foreground,
        );
        x += s.x + gap;
    }
    for (g, colors) in pills {
        let s = pill_size(t, &g);
        paint_pill(
            t,
            ui,
            Rect::from_min_size(pos2(place(x, s.x), y1 - s.y / 2.0), s),
            g,
            colors,
        );
        x += s.x + gap;
    }
    if line2_h > 0.0 {
        let s = sub_g.size();
        ui.painter().galley(
            pos2(place(rect.left() + pad, s.x), y2 - s.y / 2.0),
            sub_g,
            t.colors.muted_foreground,
        );
    }
    let right = rect.right() - pad;
    if let Some(g) = meta_g {
        let s = g.size();
        ui.painter().galley(
            pos2(place(right - s.x, s.x), y1 - s.y / 2.0),
            g,
            t.colors.subtle_foreground,
        );
    }
    if let Some((g, colors)) = chip {
        let s = pill_size(t, &g);
        paint_pill(
            t,
            ui,
            Rect::from_min_size(pos2(place(right - s.x, s.x), y2 - s.y / 2.0), s),
            g,
            colors,
        );
    }
    response
}

/// A [`result_row`]-sized loading placeholder: pulsing bars where the title,
/// subtitle and meta will be. Show a few while a search is in flight. Pass each
/// one a different `index` so the pulses stagger and the bar lengths vary.
///
/// The placeholder has the `Status` role, named "Loading results", and is marked
/// busy.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// # use tokito_ui::{components::*, icons::ph};
/// let t = tokito_ui::theme::tokens(ui.ctx());
/// result_row_skeleton(ui,&t,0);
/// # });
/// ```
pub fn result_row_skeleton(ui: &mut Ui, t: &Tokens, index: usize) -> Response {
    let width = ui.available_width();
    let (rect, response) =
        ui.allocate_exact_size(vec2(width, t.sizes.result_row_height), Sense::hover());
    let time = crate::motion::time(ui);
    // Stagger rows so the list shimmers rather than blinking in unison.
    let pulse =
        0.5 + 0.5 * (time * t.motion.pulse_rate - index as f32 * t.motion.pulse_stagger).sin();
    let base = if t.colors.dark {
        t.colors.card_hover
    } else {
        t.colors.border
    };
    let fill = lerp_color(
        base,
        t.colors.border_strong,
        pulse * t.opacity.skeleton_pulse,
    );
    let pad = t.spacing.s3;
    // Vary the bar lengths a little per row.
    let vary = [1.0, 0.8, 0.9, 0.7][index % 4];
    let bars = [
        Rect::from_min_size(
            pos2(rect.left() + pad, rect.center().y - t.spacing.s3_5),
            vec2(t.sizes.skeleton_title_width * vary, t.spacing.s3),
        ),
        Rect::from_min_size(
            pos2(rect.left() + pad, rect.center().y + t.spacing.s1),
            vec2(
                (width * 0.5 * vary).min(t.sizes.skeleton_description_width),
                t.spacing.s2_5,
            ),
        ),
        Rect::from_min_size(
            pos2(
                rect.right() - pad - t.sizes.skeleton_body_width,
                rect.center().y - t.spacing.s3_5,
            ),
            vec2(t.sizes.skeleton_body_width, t.spacing.s3),
        ),
    ];
    crate::a11y::describe(&response, egui::Role::Status, "Loading results");
    crate::a11y::busy(&response);
    for mut bar in bars {
        if crate::theme::is_rtl(ui.ctx()) {
            bar = bar.translate(vec2(rect.center().x * 2. - bar.center().x * 2., 0.));
        }
        ui.painter().rect_filled(bar, t.radius.rounding_xs(), fill);
    }

    response
}
