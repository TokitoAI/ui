//! Page navigation for a list or table split into pages.
//!
//! [`Pagination`] draws Previous and Next buttons with numbered page buttons
//! between them, or a compact "Page X of Y" summary, and edits the current page
//! number in place. [`pagination_range`] is the pure function that decides which
//! page numbers and gaps are shown, for callers that draw their own control. Reach
//! for it under a long table or search result list.

use crate::tokens::Tokens;
use crate::{icons, lerp_color};
use egui::{pos2, vec2, Align, Color32, Response, Sense, Stroke, TextStyle, Ui};
use std::hash::Hash;

/// Density preset for [`Pagination`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum PaginationSize {
    /// Compact (`sizes.control_sm`).
    Sm,
    /// Standard (`sizes.control_md`).
    #[default]
    Default,
}

impl PaginationSize {
    fn height(self, t: &Tokens) -> f32 {
        match self {
            Self::Sm => t.sizes.control_sm,
            Self::Default => t.sizes.control_md,
        }
    }
}

/// Display density of [`Pagination`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum PaginationVariant {
    /// Previous + numbered page buttons with ellipsis + Next.
    #[default]
    Full,
    /// Previous + `"Page X of Y"` summary + Next.
    Compact,
}

/// Entry produced by [`pagination_range`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum PaginationItem {
    /// A 1-based page number.
    Page(usize),
    /// Collapsed range indicator (`…`).
    Ellipsis,
}

/// Computes the visible page sequence with ellipsis gaps for `current` in `1..=total`.
///
/// `siblings` is how many pages show on each side of `current`, and `boundaries`
/// is how many always show at the start and at the end. When `total` is small
/// enough to show every page, no gaps are made. Pages are 1-based, `current` is
/// clamped into range, and a `total` of 0 gives an empty list.
///
/// ```
/// use tokito_ui::components::{pagination_range, PaginationItem::{Ellipsis, Page}};
/// assert_eq!(
///     pagination_range(5, 10, 1, 1),
///     [Page(1), Ellipsis, Page(4), Page(5), Page(6), Ellipsis, Page(10)],
/// );
/// ```
#[must_use]
pub fn pagination_range(
    current: usize,
    total: usize,
    siblings: usize,
    boundaries: usize,
) -> Vec<PaginationItem> {
    if total == 0 {
        return Vec::new();
    }
    let current = current.clamp(1, total);
    let total_visible = boundaries * 2 + siblings * 2 + 3;
    if total <= total_visible {
        return (1..=total).map(PaginationItem::Page).collect();
    }

    let left_sibling = current.saturating_sub(siblings).max(boundaries + 1);
    let right_sibling = (current + siblings).min(total.saturating_sub(boundaries));
    let show_left_ellipsis = left_sibling > boundaries + 2;
    let show_right_ellipsis = right_sibling + 1 < total.saturating_sub(boundaries);

    let mut out = Vec::new();
    for p in 1..=boundaries.min(total) {
        out.push(PaginationItem::Page(p));
    }

    if !show_left_ellipsis && show_right_ellipsis {
        let left_end = (boundaries + 2 * siblings + 2).min(total.saturating_sub(boundaries));
        for p in (boundaries + 1)..=left_end {
            out.push(PaginationItem::Page(p));
        }
        out.push(PaginationItem::Ellipsis);
    } else if show_left_ellipsis && !show_right_ellipsis {
        out.push(PaginationItem::Ellipsis);
        let right_start = total
            .saturating_sub(boundaries + 2 * siblings + 1)
            .max(boundaries + 1);
        for p in right_start..=total.saturating_sub(boundaries) {
            out.push(PaginationItem::Page(p));
        }
    } else {
        if show_left_ellipsis {
            out.push(PaginationItem::Ellipsis);
        } else {
            for p in (boundaries + 1)..left_sibling {
                out.push(PaginationItem::Page(p));
            }
        }
        for p in left_sibling..=right_sibling {
            out.push(PaginationItem::Page(p));
        }
        if show_right_ellipsis {
            out.push(PaginationItem::Ellipsis);
        } else {
            for p in (right_sibling + 1)..=total.saturating_sub(boundaries) {
                out.push(PaginationItem::Page(p));
            }
        }
    }

    for p in (total.saturating_sub(boundaries) + 1)..=total {
        if !out.contains(&PaginationItem::Page(p)) {
            out.push(PaginationItem::Page(p));
        }
    }
    out
}

/// Localisable text for [`Pagination`]: the visible Previous and Next captions,
/// the accessible name of every button, and the compact "Page X of Y" summary.
///
/// Defaults to English via [`PaginationLabels::english`] and [`Default::default`].
/// Set any field to localise. `page` and `summary` are templates: `{n}` in `page`
/// becomes the page number, and `{page}` and `{total}` in `summary` become the
/// current page and the page count, so a language that puts the number first
/// still reads correctly.
///
/// ```
/// let mut labels = tokito_ui::components::PaginationLabels::english();
/// labels.next_page = "Page suivante";
/// labels.page = "Page {n}";
/// assert_eq!(labels.next_page, "Page suivante");
/// ```
#[must_use]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct PaginationLabels<'a> {
    /// Visible text of the Previous button (default `"Previous"`).
    pub previous: &'a str,
    /// Visible text of the Next button (default `"Next"`).
    pub next: &'a str,
    /// Accessible name of the First button (default `"First page"`).
    pub first_page: &'a str,
    /// Accessible name of the Previous button (default `"Previous page"`).
    pub previous_page: &'a str,
    /// Accessible name of the Next button (default `"Next page"`).
    pub next_page: &'a str,
    /// Accessible name of the Last button (default `"Last page"`).
    pub last_page: &'a str,
    /// Accessible name template of a numbered button, `{n}` being the page number (default `"Page {n}"`).
    pub page: &'a str,
    /// Template of the compact summary, both visible and accessible, with `{page}` and `{total}` (default `"Page {page} of {total}"`).
    pub summary: &'a str,
}

impl Default for PaginationLabels<'static> {
    fn default() -> Self {
        Self::english()
    }
}

impl PaginationLabels<'_> {
    /// Default English labels.
    pub const fn english() -> PaginationLabels<'static> {
        PaginationLabels {
            previous: "Previous",
            next: "Next",
            first_page: "First page",
            previous_page: "Previous page",
            next_page: "Next page",
            last_page: "Last page",
            page: "Page {n}",
            summary: "Page {page} of {total}",
        }
    }
}

/// Page navigation control with Previous/Next, numbered page links, ellipsis,
/// compact mode, boundary First/Last buttons, RTL mirroring, and WAI-ARIA
/// Navigation landmark semantics.
///
/// `page` is 1-based and the control edits it in place. Read the change from
/// [`PaginationResponse::changed`].
///
/// # Keyboard
///
/// Each enabled button is a Tab stop with a focus ring, and Enter or Space counts
/// as a click on it. The button for the first page or the previous page is
/// disabled on page 1, and the buttons for the next or last page are disabled on
/// the last page.
///
/// # Accessibility
///
/// The control is a `Role::Navigation` landmark named by
/// [`accessible_label`](Pagination::accessible_label) (default "Pagination"). The
/// buttons are named "First page", "Previous page", "Next page", "Last page" and
/// "Page n", and the current page carries `aria-current="page"`. The compact
/// summary is a `Role::Status` reading "Page X of Y". Every one of these names and
/// the visible Previous and Next captions come from [`labels`](Pagination::labels)
/// and can be localised. Disabled buttons are reported disabled.
///
/// ```
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// let mut page = 3;
/// let resp = tokito_ui::components::Pagination::new(ui, "results_pages")
///     .show(ui, &t, &mut page, 10);
/// let _ = resp.changed;
/// # });
/// ```
#[must_use]
#[derive(Clone, Debug)]
pub struct Pagination<'a> {
    id: egui::Id,
    size: PaginationSize,
    variant: PaginationVariant,
    sibling_count: usize,
    boundary_count: usize,
    show_edges: bool,
    disabled: bool,
    labels: PaginationLabels<'a>,
    accessible_label: &'a str,
}

/// Result returned by [`Pagination::show`].
#[must_use]
pub struct PaginationResponse {
    /// Outer navigation landmark response.
    pub response: Response,
    /// Current 1-based page after handling clicks this frame.
    pub page: usize,
    /// `true` when the page number changed this frame.
    pub changed: bool,
}

impl<'a> Pagination<'a> {
    /// Creates a control with a stable `id_source`. It is full-size, shows numbered pages with one sibling and one boundary page, has no edge buttons, and is named "Pagination".
    pub fn new(ui: &Ui, id_source: impl Hash + std::fmt::Debug) -> Self {
        Self {
            id: ui.make_persistent_id(id_source),
            size: PaginationSize::default(),
            variant: PaginationVariant::default(),
            sibling_count: 1,
            boundary_count: 1,
            show_edges: false,
            disabled: false,
            labels: PaginationLabels::english(),
            accessible_label: "Pagination",
        }
    }

    /// Set button density.
    pub fn size(mut self, size: PaginationSize) -> Self {
        self.size = size;
        self
    }

    /// Choose full numbered links or compact summary.
    pub fn variant(mut self, variant: PaginationVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Sets how many page buttons show on each side of the current page. Default `1`.
    pub fn sibling_count(mut self, count: usize) -> Self {
        self.sibling_count = count;
        self
    }

    /// Sets how many page buttons always show at the start and at the end. Default `1`.
    pub fn boundary_count(mut self, count: usize) -> Self {
        self.boundary_count = count;
        self
    }

    /// Show First and Last jump buttons outside Previous and Next.
    pub fn show_edges(mut self, show: bool) -> Self {
        self.show_edges = show;
        self
    }

    /// Disable all pagination controls.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets the visible captions, the accessible button names and the compact summary (default English, see [`PaginationLabels`]).
    pub fn labels(mut self, labels: PaginationLabels<'a>) -> Self {
        self.labels = labels;
        self
    }

    /// Set the accessible name of the `Navigation` landmark (default `"Pagination"`).
    pub fn accessible_label(mut self, label: &'a str) -> Self {
        self.accessible_label = label;
        self
    }

    /// Draws the pagination bar. `page` is 1-based and clamped to `1..=total_pages.max(1)`, and is updated when the user picks another page.
    pub fn show(
        self,
        ui: &mut Ui,
        t: &Tokens,
        page: &mut usize,
        total_pages: usize,
    ) -> PaginationResponse {
        let total = total_pages.max(1);
        *page = (*page).clamp(1, total);
        let original = *page;
        let root_enabled = ui.is_enabled() && !self.disabled;
        let h = self.size.height(t);

        let nav_resp = crate::a11y::group(
            ui,
            self.id,
            egui::Role::Navigation,
            self.accessible_label,
            |ui| {
                ui.allocate_ui_with_layout(
                    vec2(ui.available_width(), h),
                    crate::theme::horizontal(ui.ctx(), Align::Center),
                    |ui| {
                        ui.spacing_mut().item_spacing.x = t.spacing.s1;
                        if !self.show_edges && !self.labels.previous.is_empty() {
                            // The Previous caption sits on the content edge: its padding hangs out.
                            ui.add_space(-button_pad(t, true));
                        }
                        let prev_glyph =
                            crate::theme::directional_icon(ui.ctx(), icons::ph::CARET_LEFT);
                        let next_glyph =
                            crate::theme::directional_icon(ui.ctx(), icons::ph::CARET_RIGHT);
                        let first_glyph =
                            crate::theme::directional_icon(ui.ctx(), icons::ph::CARET_DOUBLE_LEFT);
                        let last_glyph =
                            crate::theme::directional_icon(ui.ctx(), icons::ph::CARET_DOUBLE_RIGHT);

                        if self.show_edges
                            && draw_page_button(
                                ui,
                                t,
                                self.id.with("first"),
                                Some(first_glyph),
                                None,
                                None,
                                self.labels.first_page,
                                false,
                                root_enabled && *page > 1,
                                h,
                            )
                            .clicked()
                        {
                            *page = 1;
                        }

                        if draw_page_button(
                            ui,
                            t,
                            self.id.with("prev"),
                            Some(prev_glyph),
                            Some(self.labels.previous),
                            None,
                            self.labels.previous_page,
                            false,
                            root_enabled && *page > 1,
                            h,
                        )
                        .clicked()
                        {
                            *page = page.saturating_sub(1).max(1);
                        }

                        match self.variant {
                            PaginationVariant::Full => {
                                let items = pagination_range(
                                    *page,
                                    total,
                                    self.sibling_count,
                                    self.boundary_count,
                                );
                                for (slot, item) in items.into_iter().enumerate() {
                                    match item {
                                        PaginationItem::Page(num) => {
                                            let label = num.to_string();
                                            let a11y_label =
                                                self.labels.page.replace("{n}", &num.to_string());
                                            let resp = draw_page_button(
                                                ui,
                                                t,
                                                self.id.with(("page", num)),
                                                None,
                                                Some(&label),
                                                None,
                                                &a11y_label,
                                                num == *page,
                                                root_enabled,
                                                h,
                                            );
                                            if num == *page {
                                                crate::a11y::node(&resp, |n| {
                                                    n.set_aria_current(
                                                        egui::accesskit::AriaCurrent::Page,
                                                    );
                                                });
                                            }
                                            if root_enabled && resp.clicked() {
                                                *page = num;
                                            }
                                        }
                                        PaginationItem::Ellipsis => {
                                            let (rect, _) =
                                                ui.allocate_exact_size(vec2(h, h), Sense::hover());
                                            let _ = slot;
                                            ui.painter().text(
                                                rect.center(),
                                                egui::Align2::CENTER_CENTER,
                                                icons::ph::DOTS_THREE,
                                                icons::font(t.sizes.icon_base),
                                                if root_enabled {
                                                    t.colors.muted_foreground
                                                } else {
                                                    t.colors.disabled_foreground
                                                },
                                            );
                                        }
                                    }
                                }
                            }
                            PaginationVariant::Compact => {
                                let text = self
                                    .labels
                                    .summary
                                    .replace("{page}", &page.to_string())
                                    .replace("{total}", &total.to_string());
                                let font = TextStyle::Body.resolve(ui.style());
                                let ink = if root_enabled {
                                    t.colors.subtle_foreground
                                } else {
                                    t.colors.disabled_foreground
                                };
                                let g = ui.painter().layout_no_wrap(text.clone(), font, ink);
                                let (rect, r) = ui.allocate_exact_size(
                                    vec2(g.size().x + t.spacing.s3 * 2.0, h),
                                    Sense::hover(),
                                );
                                crate::a11y::describe(&r, egui::Role::Status, &text);
                                ui.painter().galley(
                                    pos2(
                                        rect.center().x - g.size().x * 0.5,
                                        rect.center().y - g.size().y * 0.5,
                                    ),
                                    g,
                                    ink,
                                );
                            }
                        }

                        if draw_page_button(
                            ui,
                            t,
                            self.id.with("next"),
                            None,
                            Some(self.labels.next),
                            Some(next_glyph),
                            self.labels.next_page,
                            false,
                            root_enabled && *page < total,
                            h,
                        )
                        .clicked()
                        {
                            *page = (*page + 1).min(total);
                        }

                        if self.show_edges
                            && draw_page_button(
                                ui,
                                t,
                                self.id.with("last"),
                                Some(last_glyph),
                                None,
                                None,
                                self.labels.last_page,
                                false,
                                root_enabled && *page < total,
                                h,
                            )
                            .clicked()
                        {
                            *page = total;
                        }
                    },
                );
            },
        )
        .response;

        PaginationResponse {
            response: nav_resp,
            page: *page,
            changed: *page != original,
        }
    }
}

/// The horizontal padding of a page button, which is wider when it pairs a caption with an icon.
fn button_pad(t: &Tokens, caption_and_icon: bool) -> f32 {
    if caption_and_icon {
        t.spacing.s2_5
    } else {
        t.spacing.s2
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_page_button(
    ui: &mut Ui,
    t: &Tokens,
    id: egui::Id,
    leading_icon: Option<&str>,
    label: Option<&str>,
    trailing_icon: Option<&str>,
    accessible_name: &str,
    active: bool,
    enabled: bool,
    height: f32,
) -> Response {
    let font = TextStyle::Button.resolve(ui.style());
    let ink = if !enabled {
        t.colors.disabled_foreground
    } else if active {
        t.colors.foreground
    } else {
        t.colors.subtle_foreground
    };
    let galley = label.map(|s| {
        crate::theme::weighted_galley(
            ui,
            s,
            font.size,
            if active {
                t.typography.weight_semibold
            } else {
                t.typography.weight_regular
            },
            ink,
        )
    });
    let icon_size = t.sizes.icon_sm;
    let pad_x = button_pad(
        t,
        label.is_some() && (leading_icon.is_some() || trailing_icon.is_some()),
    );
    let mut content_w = 0.0;
    if leading_icon.is_some() {
        content_w += icon_size;
    }
    if let Some(g) = &galley {
        if leading_icon.is_some() {
            content_w += t.spacing.s1_5;
        }
        content_w += g.size().x;
    }
    if trailing_icon.is_some() {
        if galley.is_some() || leading_icon.is_some() {
            content_w += t.spacing.s1_5;
        }
        content_w += icon_size;
    }
    let w = (content_w + pad_x * 2.0).max(height);
    let h = galley
        .as_ref()
        .map_or(height, |g| (g.size().y + t.spacing.s2).max(height));
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, _) = ui.allocate_exact_size(crate::focus::target(t, vec2(w, h)), Sense::hover());
    let response = ui.interact(rect, id, sense);
    crate::a11y::describe(&response, egui::Role::Button, accessible_name);
    if !enabled {
        crate::a11y::disabled(&response);
    }

    let hv = if enabled {
        crate::motion::hover(ui, response.id, response.hovered())
    } else {
        0.0
    };
    if enabled && response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }

    let fill = if !enabled {
        Color32::TRANSPARENT
    } else if active {
        t.colors.card
    } else {
        t.colors.row_hover.gamma_multiply(hv)
    };
    if fill.a() > 0 {
        ui.painter().rect_filled(rect, t.radius.rounding_sm(), fill);
    }
    if active {
        let border = if enabled {
            t.colors.border_strong
        } else {
            t.colors.border.gamma_multiply(t.opacity.disabled)
        };
        ui.painter().rect_stroke(
            rect,
            t.radius.rounding_sm(),
            Stroke::new(t.sizes.stroke, border),
            egui::StrokeKind::Inside,
        );
    }

    let painted_ink = if !enabled {
        t.colors.disabled_foreground
    } else if active {
        t.colors.foreground
    } else {
        lerp_color(t.colors.subtle_foreground, t.colors.foreground, hv)
    };
    let rtl = crate::theme::is_rtl(ui.ctx());
    let cy = rect.center().y;
    let start_x = rect.center().x - content_w * 0.5;
    let end_x = rect.center().x + content_w * 0.5;

    if rtl {
        let mut x = end_x;
        if let Some(glyph) = leading_icon {
            ui.painter().text(
                pos2(x - icon_size * 0.5, cy),
                egui::Align2::CENTER_CENTER,
                glyph,
                icons::font(icon_size),
                painted_ink,
            );
            x -= icon_size + t.spacing.s1_5;
        }
        if let Some(g) = galley {
            ui.painter().galley(
                pos2(x - g.size().x, cy - g.size().y * 0.5),
                g.clone(),
                painted_ink,
            );
            x -= g.size().x + t.spacing.s1_5;
        }
        if let Some(glyph) = trailing_icon {
            ui.painter().text(
                pos2(x - icon_size * 0.5, cy),
                egui::Align2::CENTER_CENTER,
                glyph,
                icons::font(icon_size),
                painted_ink,
            );
        }
    } else {
        let mut x = start_x;
        if let Some(glyph) = leading_icon {
            ui.painter().text(
                pos2(x + icon_size * 0.5, cy),
                egui::Align2::CENTER_CENTER,
                glyph,
                icons::font(icon_size),
                painted_ink,
            );
            x += icon_size + t.spacing.s1_5;
        }
        if let Some(g) = galley {
            ui.painter()
                .galley(pos2(x, cy - g.size().y * 0.5), g.clone(), painted_ink);
            x += g.size().x + t.spacing.s1_5;
        }
        if let Some(glyph) = trailing_icon {
            ui.painter().text(
                pos2(x + icon_size * 0.5, cy),
                egui::Align2::CENTER_CENTER,
                glyph,
                icons::font(icon_size),
                painted_ink,
            );
        }
    }

    crate::focus::ring(ui, &response);
    response
}
