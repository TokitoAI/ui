//! Trace lines: the steps an agent took, as one-row lines that can expand,
//! link out or open a dialog.
//!
//! Reach for [`trace`] to show tool calls, sources and reasoning under an
//! assistant reply. For a single quiet note between messages, use
//! [`marker`](super::marker) or [`chat_event`](super::chat_event) instead.

use super::shimmer::{one_line, paint_text};
use crate::studio::labels::{fill, StudioLabels};
use crate::tokens::Tokens;
use crate::{icons, lerp_color};
use egui::{pos2, vec2, Align2, Id, InnerResponse, Response, Role, Sense, Stroke, Ui};
use std::hash::Hash;

/// The state of the work a [`TraceLine`] reports. Say the state in the title
/// as well ("Running pnpm build", "Failed to run pnpm lint"): colour and
/// motion are never the only signal.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum TraceStatus {
    /// Work that is done.
    #[default]
    Done,
    /// Work in progress. The title shimmers.
    Running,
    /// Work that failed.
    Error,
    /// Work that has not started. It never shows as done: the title is dimmed,
    /// a clock follows the icon, and the line's accessible description says it
    /// is pending, whatever icon the host chose.
    Pending,
}

/// The indicator after a line's title.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum TraceTrailing {
    /// No indicator. This is the default.
    #[default]
    None,
    /// A caret that opens a dialog, sheet or drawer.
    Chevron,
    /// An arrow that leaves for another page.
    ArrowUpRight,
}

/// Whether a collapsible line is open.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum TraceOpen {
    /// Closed, except while [`TraceStatus::Running`]. Once the reader toggles
    /// the line, the reader's choice wins and stays.
    #[default]
    Auto,
    /// Start in this state, then follow the reader.
    Default(bool),
    /// The host owns the state: read [`TraceCollapsibleResponse::toggled`]
    /// and pass the new value next frame.
    Controlled(bool),
}

/// One line of a trace: an icon, a title, optional description and status.
#[must_use]
#[derive(Clone, Copy, Debug)]
#[non_exhaustive]
pub struct TraceLine<'a> {
    title: &'a str,
    icon: Option<&'a str>,
    description: Option<&'a str>,
    status: TraceStatus,
    trailing: TraceTrailing,
}

impl<'a> TraceLine<'a> {
    /// `title` is one sentence that says what happened.
    pub fn new(title: &'a str) -> Self {
        Self {
            title,
            icon: None,
            description: None,
            status: TraceStatus::Done,
            trailing: TraceTrailing::None,
        }
    }
    /// A decorative glyph before the title.
    pub fn icon(mut self, glyph: &'a str) -> Self {
        self.icon = Some(glyph);
        self
    }
    /// Secondary text such as a count or a duration. It does not truncate.
    pub fn description(mut self, description: &'a str) -> Self {
        self.description = Some(description);
        self
    }
    /// Set the state of the work. It sets the ink and the shimmer, and sets
    /// the busy, invalid or pending state that assistive technology reads.
    pub fn status(mut self, status: TraceStatus) -> Self {
        self.status = status;
        self
    }
    /// Set the indicator at the end of the line. A collapsible line always
    /// shows its caret, and a link shows an up-right arrow unless this says
    /// otherwise.
    pub fn trailing(mut self, trailing: TraceTrailing) -> Self {
        self.trailing = trailing;
        self
    }
}

/// A list of [`TraceLine`]s. Create it with [`trace`].
pub struct TraceUi<'u> {
    ui: &'u mut Ui,
    t: &'u Tokens,
    id: Id,
    index: usize,
}

/// What [`TraceUi::collapsible`] returns.
#[must_use]
pub struct TraceCollapsibleResponse<R> {
    /// The line's trigger.
    pub response: Response,
    /// Whether the detail is showing.
    pub open: bool,
    /// The reader toggled the line this frame.
    pub toggled: bool,
    /// What the detail closure returned, when it ran.
    pub inner: Option<R>,
}

/// Draw lines for the steps an agent takes: tool calls, sources, plans,
/// reasoning. Every line has the same shape, so they look and behave alike. A
/// line can stay plain text ([`TraceUi::line`]), expand to show detail
/// ([`TraceUi::collapsible`]), open a link ([`TraceUi::link`]) or trigger a
/// dialog the host owns ([`TraceUi::action`]). Add them in `add`.
///
/// The trace takes only product-facing text. It has no field for a model,
/// provider or prompt, and the host decides what a step is called.
///
/// # Keyboard
///
/// A plain line is not a Tab stop. A collapsible, link or action line is one
/// Tab stop with a focus ring, and Enter or Space activates it (WAI-ARIA
/// Disclosure, Link and Button patterns).
///
/// # Accessibility
///
/// A plain line is a `Role::Label` named by its title and description. A
/// collapsible line is a `Role::Button` that reports `expanded` and controls
/// its detail, which is a named `Role::Group`. A link line is a `Role::Link`
/// named "name (opens in a new tab)"; an action line is a `Role::Button`. A
/// running line is marked busy, a failed line invalid, and a pending line is
/// described as pending.
///
/// ```
/// # use tokito_ui::{icons::ph, studio::*};
/// # egui::__run_test_ui(|ui| {
/// let t = tokito_ui::Tokens::dark();
/// trace(ui, &t, "steps", |tr| {
///     tr.line(TraceLine::new("Searched the catalog").icon(ph::MAGNIFYING_GLASS));
///     tr.collapsible("detail", TraceLine::new("Checked 4 parts"), TraceOpen::Auto, |ui| {
///         ui.label("All four are in stock.");
///     });
/// });
/// # });
/// ```
pub fn trace<R>(
    ui: &mut Ui,
    t: &Tokens,
    id_salt: impl Hash + std::fmt::Debug,
    add: impl FnOnce(&mut TraceUi<'_>) -> R,
) -> InnerResponse<R> {
    let id = ui.make_persistent_id(id_salt);
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        add(&mut TraceUi {
            ui,
            t,
            id,
            index: 0,
        })
    })
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Plain,
    Disclosure(bool),
    Link,
    Action,
}

fn name_of(line: &TraceLine<'_>) -> String {
    match line.description {
        Some(d) if !d.is_empty() => format!("{} {d}", line.title),
        _ => line.title.to_owned(),
    }
}

fn paint_line(ui: &mut Ui, t: &Tokens, id: Id, line: &TraceLine<'_>, kind: Kind) -> Response {
    let rtl = crate::theme::is_rtl(ui.ctx());
    let font = egui::FontId::new(t.typography.label, egui::FontFamily::Proportional);
    let gap = t.spacing.s2;
    let icon_w = t.typography.label;
    // The hover wash is the whole row; the content keeps a margin inside it.
    let inset = t.spacing.s2;
    let outer_width = ui.available_width();
    let width = (outer_width - 2.0 * inset).max(0.0);
    let trailing = match (kind, line.trailing) {
        (Kind::Disclosure(_), _) => TraceTrailing::Chevron,
        (Kind::Link, TraceTrailing::None) => TraceTrailing::ArrowUpRight,
        (_, trailing) => trailing,
    };
    let trailing_w = if trailing == TraceTrailing::None {
        0.0
    } else {
        icon_w + gap
    };
    let desc_galley = line
        .description
        .map(|d| one_line(ui, d, font.clone(), width));
    let desc_w = desc_galley.as_ref().map_or(0.0, |g| g.size().x + gap);
    let pending = line.status == TraceStatus::Pending;
    // One leading slot: the icon, or the clock of a pending line.
    let leading = line.icon.is_some() || pending;
    let leading_w = if leading { icon_w + gap } else { 0.0 };
    let title_room = (width - leading_w - trailing_w - desc_w).max(0.0);
    let title = one_line(ui, line.title, font, title_room);
    let sense = if kind == Kind::Plain {
        Sense::hover()
    } else {
        Sense::click()
    };
    let h = t.studio.kit.trace_line_height.max(title.size().y);
    let size = if kind == Kind::Plain {
        vec2(outer_width, h)
    } else {
        crate::focus::target(t, vec2(outer_width, h))
    };
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let response = ui.interact(rect, id, sense);
    let hv = if kind == Kind::Plain {
        0.0
    } else {
        crate::motion::hover(ui, response.id, response.hovered())
    };
    let base = match line.status {
        TraceStatus::Done => t.colors.subtle_foreground,
        TraceStatus::Running => t.colors.foreground,
        TraceStatus::Error => t.colors.destructive,
        TraceStatus::Pending => t.colors.muted_foreground,
    };
    let ink = if line.status == TraceStatus::Done {
        lerp_color(base, t.colors.foreground, hv)
    } else {
        base
    };
    if hv > 0.0 {
        ui.painter().rect_filled(
            rect,
            t.radius.rounding_sm(),
            t.colors.row_hover.gamma_multiply(hv),
        );
    }
    let cy = rect.center().y;
    let dir = if rtl { -1.0 } else { 1.0 };
    let mut x = if rtl {
        rect.right() - inset
    } else {
        rect.left() + inset
    };
    let at = |x: f32, w: f32| if rtl { x - w } else { x };
    if leading {
        let glyph = match line.icon {
            Some(glyph) => crate::theme::directional_icon(ui.ctx(), glyph),
            None => icons::ph::CLOCK,
        };
        ui.painter().text(
            pos2(x + dir * icon_w * 0.5, cy),
            Align2::CENTER_CENTER,
            glyph,
            icons::font(icon_w),
            ink,
        );
        x += dir * (icon_w + gap);
    }
    paint_text(
        ui,
        t,
        pos2(at(x, title.size().x), cy - title.size().y * 0.5),
        &title,
        ink,
        line.status == TraceStatus::Running,
    );
    x += dir * (title.size().x + gap);
    if let Some(g) = &desc_galley {
        ui.painter().galley(
            pos2(at(x, g.size().x), cy - g.size().y * 0.5),
            g.clone(),
            t.colors.muted_foreground,
        );
    }
    let glyph = match (kind, trailing) {
        (Kind::Disclosure(true), _) => Some(icons::ph::CARET_DOWN),
        (Kind::Disclosure(false), _) | (_, TraceTrailing::Chevron) => Some(icons::ph::CARET_RIGHT),
        (_, TraceTrailing::ArrowUpRight) => Some(icons::ph::ARROW_UP_RIGHT),
        _ => None,
    };
    if let Some(glyph) = glyph {
        let ex = if rtl {
            rect.left() + inset + icon_w * 0.5
        } else {
            rect.right() - inset - icon_w * 0.5
        };
        ui.painter().text(
            pos2(ex, cy),
            Align2::CENTER_CENTER,
            crate::theme::directional_icon(ui.ctx(), glyph),
            icons::font(icon_w),
            t.colors.muted_foreground,
        );
    }
    if kind != Kind::Plain {
        if response.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        if crate::focus::is_focus_visible(ui, &response) {
            crate::focus::paint_ring(ui, rect, t.radius.rounding_sm());
        }
    }
    let name = name_of(line);
    match kind {
        Kind::Plain => crate::a11y::describe(&response, Role::Label, &name),
        Kind::Disclosure(open) => {
            crate::a11y::button(&response, &name);
            crate::a11y::expanded(&response, open);
        }
        Kind::Link => {
            let labels = StudioLabels::get(ui.ctx());
            crate::a11y::link(
                &response,
                &fill(&labels.opens_in_new_tab, &[("name", &name)]),
            );
        }
        Kind::Action => crate::a11y::button(&response, &name),
    }
    if pending {
        let text = StudioLabels::get(ui.ctx()).trace_pending.clone();
        crate::a11y::node(&response, move |n| n.set_description(text));
    }
    if line.status == TraceStatus::Running {
        crate::a11y::busy(&response);
    }
    if line.status == TraceStatus::Error {
        crate::a11y::invalid(&response);
    }
    response
}

impl TraceUi<'_> {
    fn next_id(&mut self) -> Id {
        self.index += 1;
        self.id.with(self.index)
    }

    /// A step with no detail. It reads as text and is not a Tab stop.
    pub fn line(&mut self, line: TraceLine<'_>) -> Response {
        let id = self.next_id();
        paint_line(self.ui, self.t, id, &line, Kind::Plain)
    }

    /// A line that expands to show `detail`. Enter and Space toggle it (WAI-ARIA
    /// Disclosure pattern); the line is a button with an expanded state that
    /// controls the detail.
    pub fn collapsible<R>(
        &mut self,
        id_salt: impl Hash + std::fmt::Debug,
        line: TraceLine<'_>,
        open: TraceOpen,
        detail: impl FnOnce(&mut Ui) -> R,
    ) -> TraceCollapsibleResponse<R> {
        let id = self.id.with(("collapsible", egui::Id::NULL.with(id_salt)));
        let choice_id = id.with("choice");
        let mut choice = self
            .ui
            .ctx()
            .data(|d| d.get_temp::<Option<bool>>(choice_id))
            .flatten();
        let is_open = match open {
            TraceOpen::Controlled(open) => open,
            TraceOpen::Default(default) => choice.unwrap_or(default),
            TraceOpen::Auto => choice.unwrap_or(line.status == TraceStatus::Running),
        };
        let response = paint_line(self.ui, self.t, id, &line, Kind::Disclosure(is_open));
        let toggled = response.clicked();
        let mut is_open = is_open;
        if toggled {
            is_open = !is_open;
            choice = Some(is_open);
            self.ui.ctx().data_mut(|d| d.insert_temp(choice_id, choice));
        }
        let mut inner = None;
        if is_open {
            let indent = self.t.spacing.s4;
            let trigger = response.id;
            let t = self.t;
            let title = fill(
                &StudioLabels::get(self.ui.ctx()).trace_details,
                &[("name", &name_of(&line))],
            );
            let rtl = crate::theme::is_rtl(self.ui.ctx());
            let size = self.ui.available_size_before_wrap();
            let row = crate::theme::horizontal(self.ui.ctx(), egui::Align::Min);
            self.ui.allocate_ui_with_layout(size, row, |ui| {
                let guide_x = if rtl {
                    ui.cursor().right() - t.spacing.s2
                } else {
                    ui.cursor().left() + t.spacing.s2
                };
                ui.add_space(indent);
                let column = crate::theme::vertical(ui.ctx());
                let detail_rect = ui
                    .scope_builder(egui::UiBuilder::new().layout(column), |ui| {
                        crate::a11y::group(ui, id.with("detail"), Role::Group, &title, |ui| {
                            crate::a11y::set_controls(ui.ctx(), trigger, &[ui.unique_id()]);
                            ui.visuals_mut().override_text_color = Some(t.colors.muted_foreground);
                            inner = Some(detail(ui));
                        });
                    })
                    .response
                    .rect;
                ui.painter().vline(
                    guide_x,
                    detail_rect.y_range(),
                    Stroke::new(t.sizes.stroke, t.colors.surface_edge()),
                );
            });
        }
        TraceCollapsibleResponse {
            response,
            open: is_open,
            toggled,
            inner,
        }
    }

    /// A line that opens `url` in a new tab. Its accessible name gains
    /// " (opens in a new tab)".
    pub fn link(&mut self, line: TraceLine<'_>, url: &str) -> Response {
        let id = self.next_id();
        let response = paint_line(self.ui, self.t, id, &line, Kind::Link);
        if response.clicked() {
            self.ui.ctx().open_url(egui::OpenUrl::new_tab(url));
        }
        response
    }

    /// A line that triggers something the host owns, such as a dialog or a
    /// sheet. The host opens it from `response.clicked()` and returns focus to
    /// the line when it closes.
    pub fn action(&mut self, line: TraceLine<'_>) -> Response {
        let id = self.next_id();
        paint_line(self.ui, self.t, id, &line, Kind::Action)
    }
}
