//! The plan picker: [`PlanOption`] columns with a [`PlanButton`] each.
use super::*;
use crate::brand::{paint_plan_icon, plan_icon_width, PlanIcon};
use crate::components::ButtonKind;
use crate::studio::settings::{row_badge, RowBadge};
use crate::theme::{text_format, weighted_galley};
use crate::{icons, Tokens};
use egui::text::LayoutJob;
use egui::{
    pos2, vec2, Align2, CornerRadius, Rect, Response, Sense, Stroke, StrokeKind, Ui, UiBuilder,
};

/// A [`PlanOption`]'s button. Build it with [`PlanButton::new`].
///
/// ```
/// # use tokito_ui::{components::ButtonKind, studio::PlanButton};
/// let mut button = PlanButton::new(ButtonKind::Secondary, "Current plan");
/// button.enabled = false;
/// ```
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
#[must_use]
pub struct PlanButton<'a> {
    /// The button style: primary for the recommended action, secondary
    /// otherwise.
    pub kind: ButtonKind,
    /// The button text. It is the accessible name.
    pub label: &'a str,
    /// A disabled button ("Current plan") has no hover and no click.
    pub enabled: bool,
    /// A spinner before the label while the action runs (it is disabled
    /// meanwhile).
    pub busy: bool,
}

impl<'a> PlanButton<'a> {
    /// An enabled plan action.
    pub fn new(kind: ButtonKind, label: &'a str) -> Self {
        Self {
            kind,
            label,
            enabled: true,
            busy: false,
        }
    }
}

/// One column of the plan picker. Build it with [`PlanOption::new`] and set
/// the optional fields on the result.
///
/// ```
/// # use tokito_ui::{components::ButtonKind, studio::{PlanButton, PlanOption, Plan, PlanIcon}};
/// let mut pro = PlanOption::new(
///     PlanIcon::Bundled(Plan::Pro),
///     "Pro",
///     "$25",
///     "a month",
///     PlanButton::new(ButtonKind::Primary, "Upgrade"),
/// );
/// pro.features = &["Weekly credits", "Priority queue"];
/// pro.recommended = true;
/// ```
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
#[must_use]
pub struct PlanOption<'a> {
    /// The plan's icon, 24 pt, before the name.
    pub icon: PlanIcon,
    /// The plan's name, 14 / 600.
    pub name: &'a str,
    /// An Info pill at the right of the header ("Current plan").
    pub badge: Option<&'a str>,
    /// The headline price, 26 / 600 ("₹2,100", "$25", "₹0").
    pub price: &'a str,
    /// After the price, 12.5 in `subtle_foreground` ("a month + GST", "forever").
    pub unit: &'a str,
    /// Under the price, 12 in `subtle_foreground`. Its line is reserved even when empty,
    /// so the columns align.
    pub tax_line: Option<&'a str>,
    /// One line per feature, each wrapped to the column and led by a check mark.
    pub features: &'a [&'a str],
    /// The action under the features.
    pub button: PlanButton<'a>,
    /// Under the button, centred, 11.5 in `subtle_foreground`.
    pub hint: Option<&'a str>,
    /// Under the button, 12 in `warning`: a problem the person didn't cause
    /// ("Payments are unavailable right now. …").
    pub error: Option<&'a str>,
    /// The recommended option: a 1 pt `primary` border at 75 % and accent
    /// check marks.
    pub recommended: bool,
}

impl<'a> PlanOption<'a> {
    /// Create an option with no recommendation, tax line or error.
    pub fn new(
        icon: PlanIcon,
        name: &'a str,
        price: &'a str,
        unit: &'a str,
        button: PlanButton<'a>,
    ) -> Self {
        Self {
            icon,
            name,
            badge: None,
            price,
            unit,
            tax_line: None,
            features: &[],
            button,
            hint: None,
            error: None,
            recommended: false,
        }
    }
}

/// One plan option, filling the width it is given. Returns the button's
/// response. Lay out two side by side with [`plan_option_pair`].
///
/// ```
/// # use tokito_ui::{components::ButtonKind, studio::{plan_option, PlanButton, PlanOption, Plan, PlanIcon}, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// let mut free = PlanOption::new(
///     PlanIcon::Bundled(Plan::Free),
///     "Free",
///     "$0",
///     "forever",
///     PlanButton::new(ButtonKind::Secondary, "Current plan"),
/// );
/// free.features = &["Weekly credits"];
/// if plan_option(ui, &t, free).clicked() {
///     // Start the plan change.
/// }
/// # });
/// ```
///
/// # Keyboard
///
/// The button takes Tab focus and draws the focus ring while it is enabled
/// and not busy; then a focused button is activated like any egui click
/// target (Enter or Space). A disabled or busy button is out of the Tab order.
///
/// # Accessibility
///
/// The plan name is a level 3 heading. The button is an
/// [`egui::Role::Button`] named by its label, reported disabled while it is
/// disabled or busy. The price line, tax line, each feature, the error and
/// the hint are separate labels.
pub fn plan_option(ui: &mut Ui, t: &Tokens, opt: PlanOption<'_>) -> Response {
    plan_option_inner(ui, t, opt, 0.0, 0.0).0
}

/// Two plan options side by side at 0.8 : 1.2 with a 12 pt gap, their buttons
/// aligned. Returns the two buttons' responses.
///
/// The columns match each other's height from the next frame on, so the first
/// frame can be a few points off. Keyboard and accessibility behave as for
/// [`plan_option`].
///
/// ```
/// # use tokito_ui::{components::ButtonKind, studio::{plan_option_pair, PlanButton, PlanOption, Plan, PlanIcon}, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// let free = PlanOption::new(
///     PlanIcon::Bundled(Plan::Free),
///     "Free",
///     "$0",
///     "forever",
///     PlanButton::new(ButtonKind::Secondary, "Current plan"),
/// );
/// let pro = PlanOption::new(
///     PlanIcon::Bundled(Plan::Pro),
///     "Pro",
///     "$25",
///     "a month",
///     PlanButton::new(ButtonKind::Primary, "Upgrade"),
/// );
/// let [_free_button, pro_button] = plan_option_pair(ui, &t, free, pro);
/// if pro_button.clicked() {
///     // Start the upgrade.
/// }
/// # });
/// ```
pub fn plan_option_pair(
    ui: &mut Ui,
    t: &Tokens,
    left: PlanOption<'_>,
    right: PlanOption<'_>,
) -> [Response; 2] {
    let id = ui.scope_id().with("plan_option_pair");
    // Last frame's tallest top part and tallest card: both columns match them,
    // so the buttons line up and the cards end together.
    let target = ui
        .data(|d| d.get_temp::<(f32, f32)>(id))
        .unwrap_or((0.0, 0.0));
    let w = ui.available_width();
    let lw = ((w - t.spacing.s3) * t.studio.plan_label_share).floor();
    let rw = w - t.spacing.s3 - lw;
    let top = ui.cursor().min;
    let mut lc = ui.new_child(
        UiBuilder::new()
            .max_rect(Rect::from_min_size(top, vec2(lw, f32::INFINITY)))
            .id_salt("plan_option_left"),
    );
    let (lr, lh) = plan_option_inner(&mut lc, t, left, target.0, target.1);
    let mut rc = ui.new_child(
        UiBuilder::new()
            .max_rect(Rect::from_min_size(
                pos2(top.x + lw + t.spacing.s3, top.y),
                vec2(rw, f32::INFINITY),
            ))
            .id_salt("plan_option_right"),
    );
    let (rr, rh) = plan_option_inner(&mut rc, t, right, target.0, target.1);
    let want = (lh.0.max(rh.0), lh.1.max(rh.1));
    if (want.0 - target.0).abs() > 0.5 || (want.1 - target.1).abs() > 0.5 {
        ui.data_mut(|d| d.insert_temp(id, want));
        ui.ctx().request_repaint();
    }
    let bottom = lc.min_rect().bottom().max(rc.min_rect().bottom());
    ui.allocate_exact_size(vec2(w, bottom - top.y), Sense::hover());
    [lr, rr]
}

/// Draw one option; the part above the button is at least `top_min_h` tall
/// and the whole content at least `total_min_h`. Returns the button's
/// response and the natural heights of the top part and of the content.
fn plan_option_inner(
    ui: &mut Ui,
    t: &Tokens,
    opt: PlanOption<'_>,
    top_min_h: f32,
    total_min_h: f32,
) -> (Response, (f32, f32)) {
    let stroke = if opt.recommended {
        t.colors
            .primary
            .gamma_multiply(t.studio.opacity.plan_border)
    } else {
        t.colors.surface_edge()
    };
    let mut natural = 0.0;
    let mut natural_total = 0.0;
    let inner = egui::Frame::new()
        .fill(t.colors.card)
        .stroke(Stroke::new(t.sizes.stroke, stroke))
        .corner_radius(t.radius.rounding_md())
        .inner_margin(egui::Margin::same(t.spacing.s4 as i8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
            let w = ui.available_width();
            let start = ui.cursor().top();

            // Header: icon, name, badge on the right.
            let ng = weighted_galley(
                ui,
                opt.name,
                t.typography.body,
                t.typography.weight_semibold,
                t.colors.foreground,
            );
            let (hr, hresp) = ui.allocate_exact_size(vec2(w, t.spacing.s5), Sense::hover());
            crate::a11y::heading(&hresp, opt.name, 3);
            let rtl = crate::theme::is_rtl(ui.ctx());
            let iw = plan_icon_width(t.spacing.s5);
            paint_plan_icon(
                ui,
                t,
                opt.icon,
                Rect::from_min_size(
                    pos2(crate::theme::start_x(rtl, hr, 0.0, iw), hr.top()),
                    vec2(iw, t.spacing.s5),
                ),
            );
            let mut head = crate::theme::Run::new(rtl, hr, 0.0);
            head.advance(iw);
            head.advance(t.spacing.s2);
            ui.painter().galley(
                pos2(head.left(ng.size().x), hr.center().y - ng.size().y / 2.0),
                ng,
                t.colors.foreground,
            );
            if let Some(badge) = opt.badge {
                let mut bc = ui.new_child(UiBuilder::new().max_rect(hr).layout(if rtl {
                    egui::Layout::left_to_right(egui::Align::Center)
                } else {
                    egui::Layout::right_to_left(egui::Align::Center)
                }));
                row_badge(
                    &mut bc,
                    t,
                    RowBadge {
                        kind: crate::components::BannerKind::Info,
                        text: badge,
                        spinner: false,
                    },
                );
            }

            // Price and unit on one baseline.
            ui.add_space(t.spacing.s3);
            let pg = weighted_galley(
                ui,
                opt.price,
                t.spacing.s5 + t.spacing.half,
                t.typography.weight_semibold,
                t.colors.foreground,
            );
            let ug = weighted_galley(
                ui,
                opt.unit,
                t.typography.compact,
                t.typography.weight_regular,
                t.colors.subtle_foreground,
            );
            let (pr, presp) = ui.allocate_exact_size(vec2(w, pg.size().y), Sense::hover());
            let said = format!("{} {}", opt.price, opt.unit);
            presp.widget_info(|| crate::a11y::labelled(egui::Role::Label, true, &said));
            let px = pg.size().x;
            ui.painter().galley(
                pos2(crate::theme::start_x(rtl, pr, 0.0, px), pr.top()),
                pg.clone(),
                t.colors.foreground,
            );
            // Baselines: the bottom of each row less its descent, which is a
            // fixed share of the font size.
            let base = pr.top() + pg.rows[0].row.height() - (t.spacing.s5 + t.spacing.half) * 0.24;
            let mut unit = crate::theme::Run::new(rtl, pr, 0.0);
            unit.advance(px);
            unit.advance(t.spacing.s1_5);
            ui.painter().galley(
                pos2(
                    unit.left(ug.size().x),
                    base - (ug.size().y - t.typography.compact * 0.24),
                ),
                ug,
                t.colors.subtle_foreground,
            );
            ui.add_space(t.spacing.half);
            let tax = opt.tax_line.unwrap_or("");
            let tg = crate::theme::elided_weighted_galley(
                ui,
                tax,
                t.typography.small,
                t.typography.weight_regular,
                t.colors.subtle_foreground,
                w,
            );
            let (tr, tresp) =
                ui.allocate_exact_size(vec2(w, tg.size().y.max(t.spacing.s4)), Sense::hover());
            if !tax.is_empty() {
                tresp.widget_info(|| crate::a11y::labelled(egui::Role::Label, true, tax));
                let tx = crate::theme::start_x(rtl, tr, 0.0, tg.size().x);
                ui.painter()
                    .galley(pos2(tx, tr.top()), tg, t.colors.subtle_foreground);
            }

            // Features.
            ui.add_space(t.spacing.s3_5);
            let check_ink = if opt.recommended {
                t.colors.primary
            } else {
                t.colors.subtle_foreground
            };
            for (i, f) in opt.features.iter().enumerate() {
                if i > 0 {
                    ui.add_space(t.spacing.s2 - t.sizes.stroke);
                }
                let mut job = LayoutJob::single_section(
                    (*f).to_owned(),
                    text_format(
                        t.typography.compact,
                        t.colors.foreground,
                        t.typography.weight_regular,
                    ),
                );
                job.wrap.max_width = (w - (t.spacing.s5 - t.spacing.half)).max(1.0);
                job.halign = if rtl {
                    egui::Align::RIGHT
                } else {
                    egui::Align::LEFT
                };
                let fg = ui.fonts_mut(|fo| fo.layout_job(job));
                let (fr, fresp) = ui.allocate_exact_size(vec2(w, fg.size().y), Sense::hover());
                fresp.widget_info(|| crate::a11y::labelled(egui::Role::Label, true, *f));
                let first_h = fg.rows.first().map_or(t.spacing.s3_5, |r| r.row.height());
                ui.painter().text(
                    pos2(
                        crate::theme::start_x(rtl, fr, t.spacing.s2 - t.sizes.stroke, 0.0),
                        fr.top() + first_h / 2.0,
                    ),
                    Align2::CENTER_CENTER,
                    icons::ph::CHECK,
                    icons::font(t.sizes.icon_base),
                    check_ink,
                );
                ui.painter().galley(
                    pos2(
                        crate::theme::start_x(rtl, fr, t.spacing.s5 - t.spacing.half, 0.0),
                        fr.top(),
                    ),
                    fg,
                    t.colors.foreground,
                );
            }
            natural = ui.cursor().top() - start;
            if top_min_h > natural {
                ui.add_space(top_min_h - natural);
            }
            ui.add_space(t.spacing.s4);

            // The button, full width; a subscribe error right under it, then
            // the hint.
            let resp = plan_button(ui, t, opt.button, w);
            if let Some(err) = opt.error {
                ui.add_space(t.spacing.s2);
                let mut job = LayoutJob::single_section(
                    err.to_owned(),
                    crate::studio::settings::para_format(t, t.spacing.s3, t.colors.warning),
                );
                job.wrap.max_width = w.max(1.0);
                job.halign = egui::Align::Center;
                let eg = ui.fonts_mut(|f| f.layout_job(job));
                let (er, eresp) = ui.allocate_exact_size(vec2(w, eg.size().y), Sense::hover());
                eresp.widget_info(|| crate::a11y::labelled(egui::Role::Label, true, err));
                ui.painter()
                    .galley(pos2(er.center().x, er.top()), eg, t.colors.warning);
            }
            if let Some(hint) = opt.hint {
                ui.add_space(t.spacing.s2);
                let mut job = LayoutJob::single_section(
                    hint.to_owned(),
                    crate::studio::settings::para_format(
                        t,
                        t.typography.detail,
                        t.colors.subtle_foreground,
                    ),
                );
                job.wrap.max_width = w.max(1.0);
                job.halign = egui::Align::Center;
                let hg = ui.fonts_mut(|f| f.layout_job(job));
                let (hr, hresp) = ui.allocate_exact_size(vec2(w, hg.size().y), Sense::hover());
                hresp.widget_info(|| crate::a11y::labelled(egui::Role::Label, true, hint));
                ui.painter().galley(
                    pos2(hr.center().x, hr.top()),
                    hg,
                    t.colors.subtle_foreground,
                );
            }
            // Measured without the padding added below, so the target can
            // shrink again when the other column does.
            natural_total = ui.cursor().top() - start - (top_min_h - natural).max(0.0);
            let drawn = ui.cursor().top() - start;
            if total_min_h > drawn {
                ui.add_space(total_min_h - drawn);
            }
            resp
        });
    if opt.recommended {
        // A faint inner ring under the accent border lifts the option without
        // a tinted fill.
        ui.painter().rect_stroke(
            inner.response.rect.shrink(t.sizes.stroke),
            CornerRadius::same((t.radius.md - 1.0) as u8),
            Stroke::new(
                t.sizes.stroke,
                t.colors
                    .primary
                    .gamma_multiply(t.studio.opacity.plan_inner_border),
            ),
            StrokeKind::Inside,
        );
    }
    (inner.inner, (natural, natural_total))
}
