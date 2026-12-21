//! The licence notices page: a filterable list of collapsible licence rows.
//!
//! [`notices_view`] draws the list. It lays out only the rows near the visible
//! part of its scroll area, so a list of hundreds stays cheap.
use super::*;
use crate::theme::text_format;
use crate::{icons, Tokens};
use egui::{pos2, vec2, CornerRadius, Rect, Response, Sense, Stroke, StrokeKind, Ui};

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
pub fn matching_notices(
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
///
/// ```
/// # use tokito_ui::studio::notices_laid_out;
/// # egui::__run_test_ctx(|ctx| {
/// assert_eq!(notices_laid_out(ctx), 0);
/// # });
/// ```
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
///
/// ```
/// # use tokito_ui::{studio::{notices::Notice, notices_view}, Tokens};
/// # egui::__run_test_ui(|ui| {
/// let t = Tokens::dark();
/// let notices = [
///     Notice::new("Inter", "OFL-1.1 · Copyright The Inter Project Authors", "licence text"),
///     Notice::new("Phosphor Icons", "MIT · Copyright (c) 2020 Phosphor Icons", "licence text"),
/// ];
/// notices_view(ui, &t, &notices);
/// # });
/// ```
///
/// # Keyboard
///
/// The filter is a search field. Each row header senses clicks: it takes Tab
/// focus, draws the focus ring, a focused row is activated like any egui
/// click target (Enter or Space) to open or close it, and a row that gains
/// focus is scrolled into view.
///
/// # Accessibility
///
/// Each header is a [`egui::Role::DisclosureTriangle`] named by the
/// notice's name, with expanded and selected states. An expanded body is a
/// label holding the sources and the licence text. Rows outside the viewport
/// keep their nodes, with ids that do not depend on scrolling.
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
    let labels = crate::studio::labels::StudioLabels::get(ui.ctx());

    // The field is narrower than the page, so it sits at the start edge.
    let layout = crate::theme::vertical(ui.ctx());
    ui.with_layout(layout, |ui| {
        crate::components::search_field(
            ui,
            t,
            (id, "filter"),
            &mut st.filter,
            &labels.filter_notices,
            w.min(t.studio.notice_search_width),
        );
    });
    ui.add_space(t.spacing.s3);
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
            text_format(
                t.typography.small,
                t.colors.subtle_foreground,
                t.typography.weight_regular,
            ),
            w,
            1,
        );
        let (rect, _) = ui.allocate_exact_size(vec2(w, g.size().y + t.spacing.s2), Sense::hover());
        ui.painter().galley(
            pos2(start_edge(ui, rect, 0.0), rect.top()),
            g,
            t.colors.subtle_foreground,
        );
    }
    if shown.is_empty() {
        let g = fit_galley(
            ui,
            &labels.no_notices,
            text_format(
                t.typography.label,
                t.colors.subtle_foreground,
                t.typography.weight_regular,
            ),
            w,
            1,
        );
        let (rect, _) = ui.allocate_exact_size(vec2(w, g.size().y), Sense::hover());
        ui.painter().galley(
            pos2(start_edge(ui, rect, 0.0), rect.top()),
            g,
            t.colors.subtle_foreground,
        );
        ui.data_mut(|d| d.insert_temp(id, st));
        return;
    }

    let visible = ui
        .clip_rect()
        .expand2(vec2(0.0, t.studio.notice_viewport_margin));
    egui::Frame::new()
        .fill(t.colors.card)
        .stroke(Stroke::new(t.sizes.stroke, t.colors.surface_edge()))
        .corner_radius(t.radius.rounding_md())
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
                let body =
                    open.then(|| expanded_body_estimate(t, st.body_h.get(&i).copied(), width));
                let total = t.studio.notice_row_height + body.unwrap_or(0.0);
                let row_id = id.with(("notice", i));
                let toggled = if top > visible.bottom() || top + total < visible.top() {
                    notice_row_gap(ui, t, row_id, notice, open, body)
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
pub fn expanded_body_estimate(t: &Tokens, known: Option<(f32, f32)>, width: f32) -> f32 {
    match known {
        Some((h, w0)) => h * (w0 / width).clamp(0.5, 2.0),
        None => t.studio.notice_body_estimate,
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
    t: &Tokens,
    id: egui::Id,
    notice: &crate::studio::notices::Notice<'_>,
    open: bool,
) -> (Rect, Response) {
    let (_, rect) = ui.allocate_space(vec2(ui.available_width(), t.studio.notice_row_height));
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
        .widget_info(|| crate::a11y::labelled(egui::Role::Label, true, notice_body_label(notice)));
    rect
}

/// A row outside the viewport: its space and its accessibility nodes.
fn notice_row_gap(
    ui: &mut Ui,
    t: &Tokens,
    id: egui::Id,
    notice: &crate::studio::notices::Notice<'_>,
    open: bool,
    body: Option<f32>,
) -> bool {
    let (_, response) = notice_header(ui, t, id, notice, open);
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
    let (rect, response) = notice_header(ui, t, id, notice, open);
    if hairline {
        ui.painter().hline(
            rect.left()..=rect.right(),
            rect.top() + 0.5,
            Stroke::new(t.sizes.stroke, t.colors.surface_edge()),
        );
    }
    let focused = response.has_focus();
    let hv = crate::motion::hover(ui, response.id, response.hovered() || focused);
    if hv > 0.001 {
        let r = (t.radius.md - 1.0) as u8;
        let radius = CornerRadius {
            nw: if first { r } else { 0 },
            ne: if first { r } else { 0 },
            sw: if last && !open { r } else { 0 },
            se: if last && !open { r } else { 0 },
        };
        ui.painter()
            .rect_filled(rect, radius, t.colors.row_hover.gamma_multiply(hv));
    }
    // Rows touch the card's border, so the ring goes inside the row.
    crate::focus::ring_inset(ui, &response, rect.shrink(t.sizes.stroke));
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let rtl = crate::theme::is_rtl(ui.ctx());
    let inner = rect.shrink2(vec2(t.spacing.s4, 0.0));
    ui.painter().text(
        pos2(
            crate::theme::start_x(rtl, inner, t.spacing.s1_5, 0.0),
            rect.center().y,
        ),
        egui::Align2::CENTER_CENTER,
        if open {
            icons::ph::CARET_DOWN
        } else if rtl {
            icons::ph::CARET_LEFT
        } else {
            icons::ph::CARET_RIGHT
        },
        icons::font(t.sizes.icon_sm),
        t.colors.muted_foreground,
    );
    let text_w = (inner.width() - t.spacing.s5).max(t.spacing.s7);
    let (first_line, rest) = notice
        .summary
        .split_once('\n')
        .map_or((notice.summary, ""), |(a, b)| (a, b));
    let lg = fit_galley(
        ui,
        notice.name,
        text_format(
            t.typography.label,
            t.colors.foreground,
            t.typography.weight_medium,
        ),
        text_w,
        1,
    );
    let sg = fit_galley(
        ui,
        first_line,
        text_format(
            t.typography.small,
            t.colors.subtle_foreground,
            t.typography.weight_regular,
        ),
        text_w,
        1,
    );
    let stack = lg.size().y + t.spacing.half + sg.size().y;
    let mut y = rect.center().y - stack / 2.0;
    let lh = lg.size().y;
    let title_x = start_edge(ui, inner, t.spacing.s5);
    ui.painter()
        .galley(pos2(title_x, y), lg, t.colors.foreground);
    y += lh + t.spacing.half;
    let summary_x = start_edge(ui, inner, t.spacing.s5);
    ui.painter()
        .galley(pos2(summary_x, y), sg, t.colors.subtle_foreground);

    if !open {
        return (response.clicked(), None);
    }
    // The body, aligned with the title (16 + 24 in): the rest of the summary,
    // then the text in an inset panel.
    let inner_w = ui.available_width() - t.spacing.s7 - t.spacing.s4;
    let rest_g = (!rest.is_empty()).then(|| {
        fit_galley(
            ui,
            rest,
            text_format(
                t.typography.small,
                t.colors.subtle_foreground,
                t.typography.weight_regular,
            ),
            inner_w,
            usize::MAX,
        )
    });
    let mut fmt = text_format(
        t.typography.micro,
        t.colors.subtle_foreground,
        t.typography.weight_regular,
    );
    fmt.font_id = egui::FontId::monospace(t.typography.micro);
    // Wrap to the viewport without discarding line breaks supplied by the host.
    let mut job = egui::text::LayoutJob::single_section(notice.text.to_owned(), fmt);
    job.wrap.max_width = (inner_w - t.spacing.s3 * 2.0).max(t.spacing.half);
    let tg = ui.fonts_mut(|fonts| fonts.layout_job(job));
    let rest_h = rest_g.as_ref().map_or(0.0, |g| g.size().y + t.spacing.s3);
    let panel_h = tg.size().y + t.spacing.s5;
    let body_h = t.spacing.s1 + rest_h + panel_h + t.spacing.s4;
    let brect = notice_body_space(ui, id, notice, body_h);
    let mut y = brect.top() + t.spacing.s1;
    if let Some(g) = rest_g {
        let h = g.size().y;
        ui.painter().galley(
            pos2(start_edge(ui, brect, t.spacing.s7), y),
            g,
            t.colors.subtle_foreground,
        );
        y += h + t.spacing.s3;
    }
    let panel = Rect::from_min_size(
        pos2(crate::theme::start_x(rtl, brect, t.spacing.s7, inner_w), y),
        vec2(inner_w, panel_h),
    );
    ui.painter().rect(
        panel,
        t.radius.rounding_sm(),
        t.colors.background,
        Stroke::new(t.sizes.stroke, t.colors.surface_edge()),
        StrokeKind::Inside,
    );
    // Licence text is Latin prose: it reads from the left in either direction.
    let text_x = panel.left() + t.spacing.s3;
    ui.painter().galley(
        pos2(text_x, panel.top() + t.spacing.s3),
        tg,
        t.colors.subtle_foreground,
    );
    (response.clicked(), Some(body_h))
}
