//! The settings row: a leading visual, a label and description, and a control.
use super::*;
use crate::components::actions::avatar::paint_avatar;
use crate::studio::account::{paint_provider_mark, ProviderMark};
use crate::theme::text_format;
use crate::{icons, Tokens};
use egui::{
    pos2, vec2, Align, CornerRadius, Layout, Rect, Response, Sense, Stroke, StrokeKind, Ui,
    UiBuilder,
};

/// The leading visual of a [`SettingsRow`].
///
/// ```
/// # use tokito_ui::{icons, studio::{Leading, SettingsRow}};
/// let mut row = SettingsRow::new("Language");
/// row.leading = Some(Leading::Glyph(icons::ph::GEAR_SIX));
/// ```
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
pub enum Leading<'a> {
    /// A round [`avatar`](crate::components::avatar()) of `diameter`: its colour
    /// from `seed` (the email), its initials from `name` (the display name, or
    /// the email when there is none). `picture`, when the caller has loaded
    /// one, replaces the initials.
    Avatar {
        /// What the avatar's colour comes from (the email).
        seed: &'a str,
        /// What the initials come from (the display name, or the email when
        /// there is none).
        name: &'a str,
        /// The avatar's diameter in points.
        diameter: f32,
        /// The person's decoded picture, shown in place of the initials.
        picture: Option<crate::components::actions::avatar::AvatarPicture>,
    },
    /// A 32 pt tile (radius 8, `background` fill, 1 pt `border`) holding a 16 pt
    /// Phosphor glyph in `subtle_foreground`.
    Glyph(&'a str),
    /// A 32 pt tile holding a sign-in provider's mark.
    Provider(ProviderMark),
    /// The Tokito brand tile, `side` pt square.
    Brand(f32),
    /// A [`plan_icon`](crate::brand::plan_icon) `size` pt tall, no tile: 28 in
    /// a plan row, 24 in the Team row.
    Plan {
        /// Which plan icon to draw.
        icon: crate::brand::PlanIcon,
        /// The icon's height in points.
        size: f32,
    },
}

impl Leading<'_> {
    /// The leading visual's height.
    fn size(&self, t: &Tokens) -> f32 {
        match self {
            Leading::Avatar { diameter, .. } => *diameter,
            Leading::Glyph(_) | Leading::Provider(_) => t.spacing.s6,
            Leading::Brand(side) => *side,
            Leading::Plan { size, .. } => *size,
        }
    }

    /// The leading visual's width.
    fn width(&self, t: &Tokens) -> f32 {
        match self {
            Leading::Plan { size, .. } => crate::brand::plan_icon_width(*size),
            other => other.size(t),
        }
    }
}

/// A status pill beside a [`SettingsRow`]'s label, or under it when the row is
/// too narrow (see [`row_badge`]). Build it with [`RowBadge::new`].
///
/// ```
/// # use tokito_ui::{components::BannerKind, studio::RowBadge};
/// let mut badge = RowBadge::new(BannerKind::Warning, "Activating");
/// badge.spinner = true;
/// ```
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
#[must_use]
pub struct RowBadge<'a> {
    /// The pill's tone: info, accent, warning, danger or success.
    pub kind: crate::components::BannerKind,
    /// The pill's text, 11.5 pt medium. It is the accessible name.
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

/// What a [`settings_row`] shows on its left. It is `#[non_exhaustive]`: start
/// from [`SettingsRow::new`] with the row's label and set the other fields you
/// need.
///
/// ```
/// # use tokito_ui::studio::SettingsRow;
/// let mut row = SettingsRow::new("Display name");
/// row.description = Some("Shown to your teammates.");
/// ```
#[derive(Clone, Copy, Debug, Default)]
#[non_exhaustive]
#[must_use]
pub struct SettingsRow<'a> {
    /// The row's name. It wraps rather than truncates, and a badge that doesn't
    /// fit beside it moves under it. It is the accessible name.
    pub label: &'a str,
    /// A wrapping description under the label, 12 in `subtle_foreground`.
    pub description: Option<&'a str>,
    /// The whole row is a button: `row_hover` on hover and a trailing caret.
    pub clickable: bool,
    /// A visual before the label: an avatar, a glyph tile, a provider mark, the
    /// brand tile or a plan icon.
    pub leading: Option<Leading<'a>>,
    /// An identity row: taller (68), the label at 14 / 600.
    pub prominent: bool,
    /// A problem with the row's value, in `destructive` under the description,
    /// left-aligned with the label (see [`FieldStatus::message`]).
    pub error: Option<&'a str>,
    /// A problem that is not the person's doing (a failed save), in `warning`,
    /// placed like `error`. `error` wins when both are set.
    pub warning: Option<&'a str>,
    /// A clickable row that opens or closes what follows it: its caret points
    /// down while `Some(true)` and right while `Some(false)`.
    pub expanded: Option<bool>,
    /// A status pill after the label, 8 pt to its right, or under it when the
    /// two don't fit side by side.
    pub badge: Option<RowBadge<'a>>,
    /// The start of the description in `warning`, the rest following in
    /// `subtle_foreground` on the same line ("12 expire on Wed, Dec 16. The other …").
    /// For a time-bound fact the person should act on; a problem with the
    /// value goes in `error` or `warning`.
    pub description_lead: Option<&'a str>,
    /// Keep the control centred in the row's resting height (56, or 68 when
    /// `prominent`) however tall the row grows. For a confirm that replaces a
    /// trigger: its buttons stay exactly where the trigger was, so a
    /// double-click on the trigger lands on the button in its slot.
    pub control_at_rest: bool,
}

impl<'a> SettingsRow<'a> {
    /// Start a row named `label`: no description, not clickable, no leading
    /// visual and no badge. The label is the row's accessible name, so a row
    /// always needs one. Set the other fields on the result.
    pub fn new(label: &'a str) -> Self {
        Self {
            label,
            ..Self::default()
        }
    }
}

/// One row of a [`settings_card`]: leading visual, label and description on
/// the left, the control `add_control` lays out right-aligned and vertically
/// centred. At least 56 pt tall; a hairline above every row but the first.
/// Returns the row's response (a click when `clickable`).
///
/// The row's height follows its content from the previous frame (immediate
/// mode lays the control out after the row is sized), so a row that grows
/// settles in one extra frame.
///
/// Call it as a direct child of [`settings_card`](crate::studio::settings_card).
///
/// ```
/// # use tokito_ui::{components::switch, studio::{settings_card, settings_row, SettingsRow}, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// let mut notify = true;
/// settings_card(ui, &t, |ui| {
///     let mut row = SettingsRow::new("Notifications");
///     row.description = Some("Tell me when a run finishes.");
///     settings_row(ui, &t, row, |ui| {
///         switch(ui, &t, &mut notify, "Notifications");
///     });
/// });
/// # });
/// ```
///
/// # Keyboard
///
/// A `clickable` row senses clicks: it takes Tab focus, draws the focus ring,
/// and a focused row is activated like any egui click target (Enter or
/// Space). A row that is not clickable is not a Tab stop; the controls in its
/// slot are.
///
/// # Accessibility
///
/// A clickable row is an [`egui::Role::Button`], any other row an
/// [`egui::Role::Label`], both named by `label`. The badge, the description
/// (with its lead) and the error or warning are separate labels.
///
/// The label never truncates: it wraps, and a badge that doesn't fit beside it
/// moves under it.
pub fn settings_row(
    ui: &mut Ui,
    t: &Tokens,
    row: SettingsRow<'_>,
    add_control: impl FnOnce(&mut Ui),
) -> Response {
    let (card, idx, is_last) = next_card_row(ui);

    let min_h = if row.prominent {
        t.studio.prominent_row_height
    } else {
        t.sizes.row_height_lg
    };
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
    crate::focus::ring(ui, &response);
    response.widget_info(|| {
        crate::a11y::labelled(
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
            Stroke::new(t.sizes.stroke, t.colors.surface_edge()),
        );
    }
    if row.clickable {
        let hv = crate::motion::hover(ui, response.id, response.hovered());
        if hv > 0.001 {
            let inner_r = (t.radius.md - 1.0) as u8;
            let radius = CornerRadius {
                nw: if idx == 0 { inner_r } else { 0 },
                ne: if idx == 0 { inner_r } else { 0 },
                sw: if is_last { inner_r } else { 0 },
                se: if is_last { inner_r } else { 0 },
            };
            ui.painter()
                .rect_filled(rect, radius, t.colors.row_hover.gamma_multiply(hv));
        }
        if response.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
    }

    let rtl = crate::theme::is_rtl(ui.ctx());
    let mut inner = rect.shrink2(vec2(t.spacing.s4, t.spacing.s2_5));
    if row.clickable {
        ui.painter().text(
            pos2(
                end_of(ui, inner, t.spacing.s2 - t.sizes.stroke, 0.0),
                rect.center().y,
            ),
            egui::Align2::CENTER_CENTER,
            if row.expanded == Some(true) {
                icons::ph::CARET_DOWN
            } else {
                crate::theme::directional_icon(ui.ctx(), icons::ph::CARET_RIGHT)
            },
            icons::font(t.sizes.icon_base),
            t.colors.muted_foreground,
        );
        if rtl {
            inner.min.x += t.spacing.s3_5 + t.spacing.s2;
        } else {
            inner.max.x -= t.spacing.s3_5 + t.spacing.s2;
        }
    }

    // The control, from the end edge toward the start.
    let ctl_area = if row.control_at_rest {
        Rect::from_min_max(
            pos2(inner.left(), rect.top() + t.spacing.s2_5),
            pos2(inner.right(), rect.top() + min_h - t.spacing.s2_5),
        )
    } else {
        inner
    };
    let mut ctl = ui.new_child(UiBuilder::new().max_rect(ctl_area).layout(if rtl {
        Layout::left_to_right(Align::Center)
    } else {
        Layout::right_to_left(Align::Center)
    }));
    add_control(&mut ctl);
    let ctl_rect = ctl.min_rect();
    // Where the text stops: before the control, or at the row's end edge.
    let text_far = match (rtl, ctl_rect.width() > 0.0) {
        (false, true) => ctl_rect.left() - t.spacing.s3,
        (false, false) => inner.right(),
        (true, true) => ctl_rect.right() + t.spacing.s3,
        (true, false) => inner.left(),
    };

    // The leading visual, then the text stack.
    let mut run = crate::theme::Run::new(rtl, inner, 0.0);
    let mut lead_h = 0.0;
    if let Some(lead) = row.leading {
        let side = lead.size(t);
        let w = lead.width(t);
        lead_h = side;
        let lead_rect = Rect::from_center_size(pos2(run.centre(w), rect.center().y), vec2(w, side));
        paint_leading(ui, t, lead, lead_rect);
        run.advance(w + t.spacing.s3);
    }
    // The text's start edge: its lines start here and run toward `text_far`.
    let text_x = run.x();
    let span = if rtl {
        text_x - text_far
    } else {
        text_far - text_x
    };
    let text_w = span.max(t.spacing.s7);
    // The left edge of an item `w` wide that starts at the text's start edge.
    let at_text = |w: f32| if rtl { text_x - w } else { text_x };
    let (l_size, l_w, d_size) = if row.prominent {
        (
            t.spacing.s3_5,
            t.typography.weight_semibold,
            t.typography.compact,
        )
    } else {
        (t.typography.label, t.typography.weight_medium, t.spacing.s3)
    };
    let badge_w = row
        .badge
        .map_or(0.0, |b| t.spacing.s2 + row_badge_width(ui, t, b));
    let l_fmt = text_format(l_size, t.colors.foreground, l_w);
    let full_w = fit_galley(ui, row.label, l_fmt.clone(), f32::INFINITY, 1)
        .size()
        .x;
    let fit = label_fit(full_w, badge_w, text_w);
    let lg = match fit {
        LabelFit::Inline => fit_galley(
            ui,
            row.label,
            l_fmt,
            (text_w - badge_w).max(t.spacing.s7),
            1,
        ),
        LabelFit::BadgeBelow => fit_galley(ui, row.label, l_fmt, text_w, 1),
        LabelFit::Wrap => fit_galley(ui, row.label, l_fmt, text_w, usize::MAX),
    };
    let badge_below = fit != LabelFit::Inline;
    let badge_line_h = if badge_below && row.badge.is_some() {
        t.spacing.s1 + t.studio.row_badge_height
    } else {
        0.0
    };
    let described_owned = match (row.description_lead, row.description) {
        (Some(lead), Some(d)) => Some(format!("{lead} {d}")),
        (Some(lead), None) => Some(lead.to_owned()),
        (None, d) => d.map(str::to_owned),
    };
    let described = described_owned.as_deref();
    let dg = described.map(|_| {
        let mut job = egui::text::LayoutJob::default();
        if let Some(lead) = row.description_lead {
            job.append(lead, 0.0, para_format(t, d_size, t.colors.warning));
        }
        if let Some(d) = row.description {
            let gap = if row.description_lead.is_some() {
                t.spacing.s1
            } else {
                0.0
            };
            job.append(d, gap, para_format(t, d_size, t.colors.subtle_foreground));
        }
        job.wrap.max_width = text_w.max(1.0);
        job.halign = start_align(ui);
        ui.fonts_mut(|f| f.layout_job(job))
    });
    let (note, note_ink) = match (row.error, row.warning) {
        (Some(e), _) => (Some(e), t.colors.destructive),
        (None, w) => (w, t.colors.warning),
    };
    let eg = note.map(|e| {
        fit_galley(
            ui,
            e,
            text_format(t.typography.small, note_ink, t.typography.weight_regular),
            text_w,
            usize::MAX,
        )
    });
    let stack_h = lg.size().y
        + badge_line_h
        + dg.as_ref().map_or(0.0, |g| t.spacing.half + g.size().y)
        + eg.as_ref().map_or(0.0, |g| t.spacing.s1 + g.size().y);
    let mut y = rect.center().y - stack_h / 2.0;
    let lh = lg.size().y;
    let lw = lg.size().x;
    ui.painter()
        .galley(pos2(text_x, y), lg, t.colors.foreground);
    if let Some(b) = row.badge {
        let bw = row_badge_width(ui, t, b);
        let brect = if badge_below {
            Rect::from_min_size(
                pos2(at_text(bw), y + lh + t.spacing.s1),
                vec2(bw, t.studio.row_badge_height),
            )
        } else {
            Rect::from_min_size(
                pos2(
                    if rtl {
                        text_x - lw - t.spacing.s2 - bw
                    } else {
                        text_x + lw + t.spacing.s2
                    },
                    y + lh / 2.0 - t.studio.row_badge_height / 2.0,
                ),
                vec2(bw, t.studio.row_badge_height),
            )
        };
        paint_row_badge(ui, t, b, brect);
        ui.interact(brect, id.with("badge"), Sense::hover())
            .widget_info(|| crate::a11y::labelled(egui::Role::Label, true, b.text));
    }
    y += lh + badge_line_h;
    if let Some(dg) = dg {
        y += 2.0;
        let h = dg.size().y;
        // Named for assistive tech (and tests), like the label.
        let desc_rect = Rect::from_min_size(pos2(at_text(text_w), y), vec2(text_w, h));
        ui.interact(desc_rect, id.with("description"), Sense::hover())
            .widget_info(|| {
                crate::a11y::labelled(egui::Role::Label, true, described.unwrap_or_default())
            });
        ui.painter()
            .galley(pos2(text_x, y), dg, t.colors.subtle_foreground);
        y += h;
    }
    if let Some(eg) = eg {
        // Named for assistive tech (and tests), like the row's label.
        let err_rect = Rect::from_min_size(pos2(at_text(eg.size().x), y + t.spacing.s1), eg.size());
        let message = note.unwrap_or_default();
        ui.interact(err_rect, id.with("error"), Sense::hover())
            .widget_info(|| crate::a11y::labelled(egui::Role::Label, true, message));
        ui.painter()
            .galley(pos2(text_x, err_rect.top()), eg, note_ink);
    }

    let needed = min_h
        .max(stack_h + t.spacing.s4_5)
        .max(ctl_rect.height() + t.spacing.s4_5)
        .max(lead_h + t.spacing.s4_5);
    if (needed - prev_h).abs() > 0.5 {
        ui.data_mut(|d| d.insert_temp(id, needed));
        ui.ctx().request_repaint();
    }
    response
}

/// Where a row's badge goes relative to its label.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LabelFit {
    /// The label and badge share the first line.
    Inline,
    /// The label fits one line, the badge doesn't fit beside it: under it.
    BadgeBelow,
    /// The label is too long for one line: it wraps, the badge goes under it.
    Wrap,
}

/// How a label `full_w` wide on one line fits a row whose text is `text_w`
/// wide, with a badge `badge_w` wide (0 with none) wanted beside it.
fn label_fit(full_w: f32, badge_w: f32, text_w: f32) -> LabelFit {
    if full_w + badge_w <= text_w {
        LabelFit::Inline
    } else if badge_w > 0.0 && full_w <= text_w {
        LabelFit::BadgeBelow
    } else {
        LabelFit::Wrap
    }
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
            ui.painter().rect_filled(
                rect,
                CornerRadius::same((t.spacing.s2) as u8),
                t.colors.background,
            );
            ui.painter().rect_stroke(
                rect,
                CornerRadius::same((t.spacing.s2) as u8),
                Stroke::new(t.sizes.stroke, t.colors.icon_edge()),
                StrokeKind::Inside,
            );
            match lead {
                Leading::Glyph(glyph) => {
                    ui.painter().text(
                        rect.center(),
                        egui::Align2::CENTER_CENTER,
                        glyph,
                        icons::font(t.sizes.icon_md),
                        t.colors.subtle_foreground,
                    );
                }
                Leading::Provider(mark) => {
                    paint_provider_mark(ui, t, mark, rect.center(), t.spacing.s4)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn label_fit_prefers_inline_then_badge_below_then_wrap() {
        assert_eq!(label_fit(100.0, 50.0, 200.0), LabelFit::Inline);
        assert_eq!(label_fit(100.0, 50.0, 140.0), LabelFit::BadgeBelow);
        assert_eq!(label_fit(100.0, 50.0, 150.0), LabelFit::Inline);
        assert_eq!(label_fit(100.0, 50.0, 100.0), LabelFit::BadgeBelow);
        assert_eq!(label_fit(100.0, 0.0, 140.0), LabelFit::Inline);
        assert_eq!(label_fit(300.0, 50.0, 140.0), LabelFit::Wrap);
        assert_eq!(label_fit(300.0, 0.0, 140.0), LabelFit::Wrap);
    }
}
